# Записи 23001–24000

[По модулям](README.md) · [Предыдущий том](symbols-0023.md) · [Следующий том](symbols-0025.md)

<a id="sym-23001"></a>

## ExpandPathVariables

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 466 · method

```
ExpandPathVariables(string Path, DirectoryReference EngineDir, DirectoryReference? ProjectDir)
```

AST · строки 466–481

```
468 Объявляет — const string EnginePrefix = "$(EngineDir)";
469 Если Path.StartsWith(EnginePrefix, StringComparison.InvariantCultureIgnoreCase)
471   Возвращает new FileReference(EngineDir.FullName + Path.Substring(EnginePrefix.Length))
474 Объявляет — const string ProjectPrefix = "$(ProjectDir)";
475 Если ProjectDir != null && Path.StartsWith(ProjectPrefix, StringComparison.InvariantCultureIgnoreCase)
477   Возвращает new FileReference(ProjectDir.FullName + Path.Substring(ProjectPrefix.Length))
480 Возвращает new FileReference(Path)
```

<a id="sym-23002"></a>

## GetDefaultPath

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 492 · method

```
GetDefaultPath(DirectoryReference BaseDir, string TargetName, UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, UnrealArchitectures? BuildArchitectures)
```

AST · строки 492–511

```
495 Объявляет — string ArchitectureSuffix = "";
497 Если BuildArchitectures != null && UnrealArchitectureConfig.ForPlatform(Platform).RequiresArchitectureFilenames(BuildArchitectures)
499   Записывает в ArchitectureSuffix значение BuildArchitectures.ToString()
503 Если String.IsNullOrEmpty(ArchitectureSuffix) && Configuration == UnrealTargetConfiguration.Development
505   Возвращает FileReference.Combine(BaseDir, "Binaries", Platform.ToString(), String.Format("{0}.target", TargetName))
508 Иначе
509   Возвращает FileReference.Combine(BaseDir, "Binaries", Platform.ToString(), String.Format("{0}-{1}-{2}{3}.target", TargetName, Platform.ToString(), Configuration.ToString(), ArchitectureSuffix))
```

<a id="sym-23003"></a>

## GetStageTypeFromBuildProductType

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 517 · method

```
GetStageTypeFromBuildProductType(BuildProduct BuildProduct)
```

AST · строки 517–524

```
519 Если BuildProduct.Type == BuildProductType.SymbolFile || BuildProduct.Type == BuildProductType.MapFile
521   Возвращает StagedFileType.DebugNonUFS
523 Возвращает StagedFileType.NonUFS
```

<a id="sym-23004"></a>

## HasValueForAdditionalProperty

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 532 · method

```
HasValueForAdditionalProperty(string PropertyName, string Value)
```

AST · строки 532–546

```
535 Объявляет — IEnumerable<ReceiptProperty> Results = AdditionalProperties.Where(x => PropertyName.Equals(x.Name, StringComparison.Ordinal));
536 Перебор — foreach (ReceiptProperty Property in Results)
539   Если Property.Value.Equals(Value, StringComparison.OrdinalIgnoreCase)
541     Возвращает true
545 Возвращает false
```

<a id="sym-23005"></a>

## Read

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 552 · method

```
Read(FileReference Location)
```

AST · строки 552–555

```
554 Возвращает Read(Location, Unreal.EngineDirectory)
```

<a id="sym-23006"></a>

## Read

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 562 · method

```
Read(FileReference Location, DirectoryReference EngineDir)
```

AST · строки 562–729

```
564 Объявляет — JsonObject RawObject = JsonObject.Read(Location);
567 Объявляет — string TargetName = RawObject.GetStringField("TargetName");
568 Объявляет — TargetType TargetType = RawObject.GetEnumField<TargetType>("TargetType");
569 Объявляет — UnrealTargetPlatform Platform = UnrealTargetPlatform.Parse(RawObject.GetStringField("Platform"));
570 Объявляет — UnrealTargetConfiguration Configuration = RawObject.GetEnumField<UnrealTargetConfiguration>("Configuration");
573 Объявляет — BuildVersion? Version;
574 Если !BuildVersion.TryParse(RawObject.GetObjectField("Version"), out Version)
576   Выбрасывает исключение — throw new JsonException("Invalid 'Version' field", Location.FullName, null, null);
580 Объявляет — FileReference? ProjectFile;
582 Объявляет — string? RelativeProjectFile;
583 Если RawObject.TryGetStringField("Project", out RelativeProjectFile)
585   Записывает в ProjectFile значение FileReference.Combine(Location.Directory, RelativeProjectFile)
588 Иначе
589   Записывает в ProjectFile значение null
593 Объявляет — string? Architecture;
594 Объявляет — UnrealArchitectures Architectures;
595 Если RawObject.TryGetStringField("Architecture", out Architecture)
597   Записывает в Architectures значение UnrealArchitectures.FromString(Architecture, Platform)!
600 Иначе
602   Записывает в Architectures значение UnrealArchitectureConfig.ForPlatform(Platform).ActiveArchitectures(ProjectFile, TargetName)
605 Объявляет — bool IsTestTarget;
606 Вызывает RawObject.TryGetBoolField("IsTestTarget", out IsTestTarget)
608 Объявляет — BuildSettingsVersion BuildSettingsVersion;
609 Если !RawObject.TryGetEnumField<BuildSettingsVersion>("BuildSettingsVersion", out BuildSettingsVersion)
612   Записывает в BuildSettingsVersion значение BuildSettingsVersion.Latest
615 Объявляет — TargetBuildEnvironment TargetBuildEnvironment;
616 Если !RawObject.TryGetEnumField<TargetBuildEnvironment>("TargetBuildEnvironment", out TargetBuildEnvironment)
619   Записывает в TargetBuildEnvironment значение TargetBuildEnvironment.Unique
623 Объявляет — TargetReceipt Receipt = new TargetReceipt(ProjectFile, TargetName, TargetType, Platform, Configuration, Version, Architectures, IsTestTarget, BuildSettingsVersion, TargetBuildEnvironment);
626 Объявляет — DirectoryReference? ProjectDir = Receipt.ProjectDir;
629 Объявляет — string? Launch;
630 Если RawObject.TryGetStringField("Launch", out Launch)
632   Записывает в Receipt.Launch значение ExpandPathVariables(Launch, EngineDir, ProjectDir)
634 Объявляет — string? LaunchCmd;
635 Если RawObject.TryGetStringField("LaunchCmd", out LaunchCmd)
637   Записывает в Receipt.LaunchCmd значение ExpandPathVariables(LaunchCmd, EngineDir, ProjectDir)
641 Объявляет — JsonObject[]? BuildProductObjects;
642 Если RawObject.TryGetObjectArrayField("BuildProducts", out BuildProductObjects)
644   Перебор — foreach (JsonObject BuildProductObject in BuildProductObjects)
646     Объявляет — string? Path;
647     Объявляет — BuildProductType Type;
648     Если BuildProductObject.TryGetStringField("Path", out Path) && BuildProductObject.TryGetEnumField("Type", out Type)
650       Объявляет — FileReference File = ExpandPathVariables(Path, EngineDir, ProjectDir);
652       Вызывает Receipt.AddBuildProduct(File, Type)
658 Объявляет — JsonObject[]? RuntimeDependencyObjects;
659 Если RawObject.TryGetObjectArrayField("RuntimeDependencies", out RuntimeDependencyObjects)
661   Перебор — foreach (JsonObject RuntimeDependencyObject in RuntimeDependencyObjects)
663     Объявляет — string? Path;
664     Если RuntimeDependencyObject.TryGetStringField("Path", out Path)
666       Объявляет — FileReference File = ExpandPathVariables(Path, EngineDir, ProjectDir);
668       Объявляет — StagedFileType Type;
669       Если !RuntimeDependencyObject.TryGetEnumField("Type", out Type)
672         Объявляет — bool bIgnoreIfMissing;
673         Если RuntimeDependencyObject.TryGetBoolField("IgnoreIfMissing", out bIgnoreIfMissing)
675           Записывает в bIgnoreIfMissing значение false
677         Записывает в Type значение bIgnoreIfMissing ? StagedFileType.DebugNonUFS : StagedFileType.NonUFS
680       Вызывает Receipt.RuntimeDependencies.Add(File, Type)
686 Объявляет — JsonObject[]? PluginObjects;
687 Если RawObject.TryGetObjectArrayField("Plugins", out PluginObjects)
689   Перебор — foreach (JsonObject PluginObject in PluginObjects)
691     Объявляет — string? PluginName;
692     Если PluginObject.TryGetStringField("Name", out PluginName)
694       Объявляет — bool PluginEnabled;
695       Если PluginObject.TryGetBoolField("Enabled", out PluginEnabled)
697         Вызывает Receipt.PluginNameToEnabledState.Add(PluginName, PluginEnabled)
704 Объявляет — string[]? BuildPlugins;
705 Если RawObject.TryGetStringArrayField("BuildPlugins", out BuildPlugins)
707   Вызывает Receipt.BuildPlugins.AddAll(BuildPlugins)
711 Объявляет — JsonObject[]? AdditionalPropertyObjects;
712 Если RawObject.TryGetObjectArrayField("AdditionalProperties", out AdditionalPropertyObjects)
714   Перебор — foreach (JsonObject AdditionalPropertyObject in AdditionalPropertyObjects)
716     Объявляет — string? Name;
717     Если AdditionalPropertyObject.TryGetStringField("Name", out Name)
719       Объявляет — string? Value;
720       Если AdditionalPropertyObject.TryGetStringField("Value", out Value)
722         Вызывает Receipt.AdditionalProperties.Add(new ReceiptProperty(Name, Value))
728 Возвращает Receipt
```

<a id="sym-23007"></a>

## TryRead

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 737 · method

```
TryRead(FileReference Location, [NotNullWhen(true)] out TargetReceipt? Receipt)
```

AST · строки 737–740

```
739 Возвращает TryRead(Location, Unreal.EngineDirectory, out Receipt)
```

<a id="sym-23008"></a>

## TryRead

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 749 · method

```
TryRead(FileReference Location, DirectoryReference EngineDir, [NotNullWhen(true)] out TargetReceipt? Receipt)
```

AST · строки 749–767

```
751 Если !FileReference.Exists(Location)
753   Записывает в Receipt значение null
754   Возвращает false
757 Защищённый блок — try
759   Записывает в Receipt значение Read(Location, EngineDir)
760   Возвращает true
762   Обработчик исключения — catch (Exception)
764     Записывает в Receipt значение null
765     Возвращает false
```

<a id="sym-23009"></a>

## Write

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 773 · method

```
Write(FileReference Location)
```

AST · строки 773–776

```
775 Вызывает Write(Location, Unreal.EngineDirectory)
```

<a id="sym-23010"></a>

## Write

Source/Programs/UnrealBuildTool/System/TargetReceipt.cs, строка 783 · method

```
Write(FileReference Location, DirectoryReference EngineDir)
```

AST · строки 783–869

```
785 Область использования — using (JsonWriter Writer = new JsonWriter(Location.FullName))
787   Вызывает Writer.WriteObjectStart()
788   Вызывает Writer.WriteValue("TargetName", TargetName)
789   Вызывает Writer.WriteValue("Platform", Platform.ToString())
790   Вызывает Writer.WriteValue("Configuration", Configuration.ToString())
791   Вызывает Writer.WriteValue("BuildSettingsVersion", BuildSettingsVersion.ToString())
792   Вызывает Writer.WriteValue("TargetBuildEnvironment", TargetBuildEnvironment.ToString())
793   Вызывает Writer.WriteValue("TargetType", TargetType.ToString())
794   Вызывает Writer.WriteValue("IsTestTarget", IsTestTarget)
795   Вызывает Writer.WriteValue("Architecture", Architectures.ToString())
797   Если ProjectFile != null
799     Вызывает Writer.WriteValue("Project", ProjectFile.MakeRelativeTo(Location.Directory).Replace(Path.DirectorySeparatorChar, '/'))
802   Если Launch != null
804     Вызывает Writer.WriteValue("Launch", InsertPathVariables(Launch, EngineDir, ProjectDir))
807   Если LaunchCmd != null
809     Вызывает Writer.WriteValue("LaunchCmd", InsertPathVariables(LaunchCmd, EngineDir, ProjectDir))
812   Вызывает Writer.WriteObjectStart("Version")
813   Вызывает Version.WriteProperties(Writer)
814   Вызывает Writer.WriteObjectEnd()
816   Вызывает Writer.WriteArrayStart("BuildProducts")
817   Перебор — foreach (BuildProduct BuildProduct in BuildProducts.OrderBy(x => x.Path.FullName))
819     Вызывает Writer.WriteObjectStart()
820     Вызывает Writer.WriteValue("Path", InsertPathVariables(BuildProduct.Path, EngineDir, ProjectDir))
821     Вызывает Writer.WriteValue("Type", BuildProduct.Type.ToString())
822     Вызывает Writer.WriteObjectEnd()
824   Вызывает Writer.WriteArrayEnd()
826   Вызывает Writer.WriteArrayStart("RuntimeDependencies")
827   Перебор — foreach (RuntimeDependency RuntimeDependency in RuntimeDependencies.OrderBy(x => x.Path.FullName))
829     Вызывает Writer.WriteObjectStart()
830     Вызывает Writer.WriteValue("Path", InsertPathVariables(RuntimeDependency.Path, EngineDir, ProjectDir))
831     Вызывает Writer.WriteValue("Type", RuntimeDependency.Type.ToString())
832     Вызывает Writer.WriteObjectEnd()
834   Вызывает Writer.WriteArrayEnd()
836   Если PluginNameToEnabledState.Count > 0
838     Вызывает Writer.WriteArrayStart("Plugins")
839     Перебор — foreach (KeyValuePair<string, bool> PluginNameToEnabledStatePair in PluginNameToEnabledState.OrderBy(x => x.Key))
841       Вызывает Writer.WriteObjectStart()
842       Вызывает Writer.WriteValue("Name", PluginNameToEnabledStatePair.Key)
843       Вызывает Writer.WriteValue("Enabled", PluginNameToEnabledStatePair.Value)
844       Вызывает Writer.WriteObjectEnd()
846     Вызывает Writer.WriteArrayEnd()
849   Если BuildPlugins.Count > 0
851     Вызывает Writer.WriteStringArrayField("BuildPlugins", BuildPlugins.OrderBy(x => x))
854   Если AdditionalProperties.Count > 0
856     Вызывает Writer.WriteArrayStart("AdditionalProperties")
857     Перебор — foreach (ReceiptProperty AdditionalProperty in AdditionalProperties)
859       Вызывает Writer.WriteObjectStart()
860       Вызывает Writer.WriteValue("Name", AdditionalProperty.Name)
861       Вызывает Writer.WriteValue("Value", AdditionalProperty.Value)
862       Вызывает Writer.WriteObjectEnd()
864     Вызывает Writer.WriteArrayEnd()
867   Вызывает Writer.WriteObjectEnd()
```

<a id="sym-23011"></a>

## base

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 44 · method

```
base(timestamp)
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-23012"></a>

## SetMetadata

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 48 · method

```
SetMetadata(string appId, TelemetryMetadata metadata)
```

AST · строки 48–73

```
50 Записывает в AppId значение appId
51 Записывает в AppVersion значение metadata.AppVersion
52 Записывает в AppEnvironment значение metadata.AppEnvironment
53 Записывает в UploadType значение metadata.UploadType
54 Записывает в UserId значение metadata.UserId
55 Записывает в SessionId значение metadata.SessionId
56 Записывает в Mode значение metadata.Mode
57 Записывает в Target значение metadata.Target
58 Записывает в Configuration значение metadata.Configuration
59 Записывает в Platform значение metadata.Platform
60 Записывает в Architecture значение metadata.Architecture
62 Записывает в Build_BranchName значение metadata.Build_BranchName
63 Записывает в Config_IsBuildMachine значение metadata.Config_IsBuildMachine
65 Записывает в Horde_TemplateID значение metadata.Horde_TemplateID
66 Записывает в Horde_TemplateName значение metadata.Horde_TemplateName
67 Записывает в Horde_JobURL значение metadata.Horde_JobURL
68 Записывает в Horde_JobID значение metadata.Horde_JobID
69 Записывает в Horde_StepName значение metadata.Horde_StepName
70 Записывает в Horde_StepID значение metadata.Horde_StepID
71 Записывает в Horde_StepURL значение metadata.Horde_StepURL
72 Записывает в Horde_BatchID значение metadata.Horde_BatchID
```

<a id="sym-23013"></a>

## CloneWithMetadata

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 75 · method

```
CloneWithMetadata(string appId, TelemetryMetadata metadata)
```

AST · строки 75–80

```
77 Объявляет — TelemetryEvent clone = (TelemetryEvent)MemberwiseClone();
78 Вызывает clone.SetMetadata(appId, metadata)
79 Возвращает clone
```

<a id="sym-23014"></a>

## TelemetryCompletedEvent

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 98 · method

```
TelemetryCompletedEvent(string[] arguments, DateTime sessionStartUTC, CompilationResult result, DateTime timestamp)
```

Границы Ctags · строки 98–105

```
101 Записывает в Arguments значение arguments
102 Записывает в SessionStartUTC значение sessionStartUTC
103 Записывает в Duration значение timestamp - SessionStartUTC
104 Записывает в Result значение result
```

<a id="sym-23015"></a>

## TelemetryExecutorEvent

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 136 · method

```
TelemetryExecutorEvent(string executor, DateTime startUTC, bool result, int totalActions, int succeededActions, int failedActions, int cacheHitActions, int cacheMissActions, DateTime timestamp, ulong peakProcessMemory, ulong peakTotalMemory)
```

Границы Ctags · строки 136–151

```
140 Записывает в Executor значение executor
141 Записывает в StartUTC значение startUTC
142 Записывает в Duration значение timestamp - StartUTC
143 Записывает в Result значение result
144 Записывает в TotalActions значение totalActions
145 Записывает в SucceededActions значение succeededActions
146 Записывает в FailedActions значение failedActions
147 Записывает в CacheHitActions значение cacheHitActions
148 Записывает в CacheMissActions значение cacheMissActions
149 Записывает в PeakProcessMemory значение peakProcessMemory
150 Записывает в PeakTotalMemory значение peakTotalMemory
```

<a id="sym-23016"></a>

## TelemetryExecutorUBAEvent

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 177 · method

```
TelemetryExecutorUBAEvent(string executor, DateTime startUTC, bool result, int totalActions, int succeededActions, int failedActions, int cacheHitActions, int cacheMissActions, int localActions, int remoteActions, int retriedLocalActions, int retriedDisabledActions, int totalCoordinators, int succeededCoordinators, int failedCoordinators, TimeSpan durationWaitingForRemote, string connectionMode, DateTime timestamp, ulong peakProcessMemory, ulong peakTotalMemory)
```

Границы Ctags · строки 177–194

```
185 Записывает в LocalActions значение localActions
186 Записывает в RemoteActions значение remoteActions
187 Записывает в RetriedLocalActions значение retriedLocalActions
188 Записывает в RetriedDisabledActions значение retriedDisabledActions
189 Записывает в TotalCoordinators значение totalCoordinators
190 Записывает в SucceededCoordinators значение succeededCoordinators
191 Записывает в FailedCoordinators значение failedCoordinators
192 Записывает в DurationWaitingForRemote значение durationWaitingForRemote
193 Записывает в ConnectionMode значение connectionMode
```

<a id="sym-23017"></a>

## TelemetryEndpoint

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 206 · method

```
TelemetryEndpoint(HttpClient httpClient, Uri baseAddress, string appId, Lazy<TelemetryMetadata> metadata)
```

Границы Ctags · строки 206–213

```
208 Записывает в _httpClient значение httpClient
209 Записывает в _baseAddress значение baseAddress
210 Записывает в _appId значение appId
211 Записывает в _metadata значение metadata
212 Записывает в _service значение new(_httpClient, _baseAddress)
```

<a id="sym-23018"></a>

## FlushEventsAsync

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 215 · method

```
FlushEventsAsync()
```

AST · строки 215–215

```
215 Результат выражения — await _service.FlushEventsAsync()
```

<a id="sym-23019"></a>

## Dispose

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 219 · method

```
Dispose()
```

AST · строки 219–228

```
221 Если !_disposedValue
223   Вызывает _service.Dispose()
224   Записывает в _disposedValue значение true
227 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-23020"></a>

## TelemetryMetadata

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 257 · method

```
TelemetryMetadata(string appVersion, string appEnvironment, string uploadType, string userID, string sessionId, string mode, TargetDescriptor? descriptor, string? buildBranchName, bool configIsBuildMachine, string? hordeBatchID, string? hordeJobID, string? hordeURL, string? hordeStepID, string? hordeStepName, string? hordeTemplateID, string? hordeTemplateName)
```

Границы Ctags · строки 257–294

```
261 Записывает в AppVersion значение appVersion
262 Записывает в AppEnvironment значение appEnvironment
263 Записывает в UploadType значение uploadType
264 Записывает в UserId значение userID
265 Записывает в SessionId значение sessionId
266 Записывает в Mode значение mode
267 Записывает в Target значение descriptor?.Name ?? "Unknown"
268 Записывает в Configuration значение descriptor?.Configuration.ToString() ?? "Unknown"
269 Записывает в Platform значение descriptor?.Platform.ToString() ?? "Unknown"
270 Записывает в Architecture значение descriptor?.Architectures.ToString() ?? "Unknown"
272 Записывает в Build_BranchName значение buildBranchName ?? String.Empty
273 Записывает в Config_IsBuildMachine значение configIsBuildMachine
275 Записывает в Horde_BatchID значение hordeBatchID ?? String.Empty
276 Записывает в Horde_JobID значение hordeJobID ?? String.Empty
277 Записывает в Horde_URL значение hordeURL ?? String.Empty
278 Записывает в Horde_JobURL значение !String.IsNullOrEmpty(Horde_URL) && !String.IsNullOrEmpty(Horde_JobID) ? $"{Horde_URL}job/{Horde_JobID}" : String.Empty
279 Записывает в Horde_StepID значение hordeStepID ?? String.Empty
280 Записывает в Horde_StepName значение hordeStepName ?? String.Empty
281 Записывает в Horde_StepURL значение !String.IsNullOrEmpty(Horde_JobURL) && !String.IsNullOrEmpty(Horde_StepID) ? $"{Horde_JobURL}?step={Horde_StepID}" : String.Empty
282 Записывает в Horde_TemplateID значение hordeTemplateID ?? String.Empty
283 Записывает в Horde_TemplateName значение hordeTemplateName ?? String.Empty
285 Если Mode.EndsWith("Mode", StringComparison.Ordinal)
287   Записывает в Mode значение Mode[..^4]
290 Если descriptor?.bRebuild == true && Mode == "Build"
292   Записывает в Mode значение "Rebuild"
```

<a id="sym-23021"></a>

## Get

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 350 · method

```
Get()
```

AST · строки 350–350

```
350 Результат выражения — s_instance.Value
```

<a id="sym-23022"></a>

## TelemetryService

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 352 · method

```
TelemetryService()
```

Границы Ctags · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-23023"></a>

## AddEndpointFromConfigInternal

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 398 · method

```
AddEndpointFromConfigInternal(string provider, ConfigHierarchySection section, ILogger logger)
```

AST · строки 398–412

```
400 Если section.TryGetValue("APIServerET", out string? apiServerET) && section.TryGetValue("APIKeyET", out string? apiKeyET) && section.TryGetValue("APIEndpointET", out string? apiEndpointET)
402   Объявляет — Uri baseAddress = new($"{apiServerET}{apiEndpointET}");
403   Объявляет — Tuple<Uri, string> key = new(baseAddress, apiKeyET);
404   Если _endpoints.TryAdd(key, new(_httpClient.Value, baseAddress, apiKeyET, _metadata))
406     Вызывает logger.LogDebug("Loaded telemetry endpoint Name={Name} Key={Key} Url={Url}", provider, apiKeyET, baseAddress)
407     Возвращает true
411 Возвращает false
```

<a id="sym-23024"></a>

## RecordEvent

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 416 · method

```
RecordEvent(TelemetryEvent eventData)
```

AST · строки 416–432

```
418 Ветка препроцессора — #if DEBUG
419   Если _bAllowRecordingEventsDebug
421     Перебор — foreach (KeyValuePair<Tuple<Uri, string>, TelemetryEndpoint> endpoint in _endpoints)
423       Вызывает endpoint.Value.RecordEvent(eventData)
425     Завершает вызов без значения
428 Перебор — foreach (KeyValuePair<Tuple<Uri, string>, TelemetryEndpoint> endpoint in _endpoints)
430   Вызывает endpoint.Value.RecordEvent(eventData)
```

<a id="sym-23025"></a>

## FlushEvents

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 435 · method

```
FlushEvents()
```

AST · строки 435–439

```
437 Объявляет — IEnumerable<Task> flushTasks = _endpoints.Select(x => x.Value.FlushEventsAsync());
438 Вызывает Task.WaitAll([.. flushTasks])
```

<a id="sym-23026"></a>

## Dispose

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 447 · method

```
Dispose(bool disposing)
```

AST · строки 447–466

```
449 Если !_disposed
451   Вызывает FlushEvents()
453   Если disposing
455     Перебор — foreach (TelemetryEndpoint endpoint in _endpoints.Values)
457       Вызывает endpoint.Dispose()
464   Записывает в _disposed значение true
```

<a id="sym-23027"></a>

## Dispose

Source/Programs/UnrealBuildTool/System/Telemetry.cs, строка 469 · method

```
Dispose()
```

AST · строки 469–473

```
471 Вызывает Dispose(disposing: true)
472 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-23028"></a>

## TimingData

Source/Programs/UnrealBuildTool/System/TimingData.cs, строка 56 · method

```
TimingData(string Name, TimingDataType Type)
```

Границы Ctags · строки 56–60

```
58 Записывает в this.Name значение Name
59 Записывает в this.Type значение Type
```

<a id="sym-23029"></a>

## TimingData

Source/Programs/UnrealBuildTool/System/TimingData.cs, строка 66 · method

```
TimingData(BinaryReader Reader)
```

Границы Ctags · строки 66–78

```
68 Записывает в Name значение Reader.ReadString()
69 Записывает в Type значение (TimingDataType)Reader.ReadByte()
70 Записывает в Count значение Reader.ReadInt32()
71 Записывает в ExclusiveDuration значение Reader.ReadDouble()
72 Объявляет — int ChildCount = Reader.ReadInt32();
73 Цикл — for (int i = 0; i < ChildCount; ++i)
75   Объявляет — TimingData NewChild = new TimingData(Reader);
76   Вызывает Children.Add(NewChild.Name, NewChild)
```

<a id="sym-23030"></a>

## AddChild

Source/Programs/UnrealBuildTool/System/TimingData.cs, строка 120 · method

```
AddChild(TimingData ChildData)
```

AST · строки 120–135

```
122 Объявляет — TimingData? MatchingData;
123 Если Children.TryGetValue(ChildData.Name, out MatchingData)
125   Обновляет MatchingData.ExclusiveDuration операцией += с ChildData.ExclusiveDuration
126   Перебор — foreach (TimingData ChildChildData in ChildData.Children.Values)
128     Вызывает MatchingData.AddChild(ChildChildData)
132 Иначе
133   Вызывает Children.Add(ChildData.Name, ChildData)
```

<a id="sym-23031"></a>

## Clone

Source/Programs/UnrealBuildTool/System/TimingData.cs, строка 141 · method

```
Clone()
```

AST · строки 141–154

```
143 Объявляет — TimingData ClonedTimingData = new TimingData(Name, Type) { ExclusiveDuration = ExclusiveDuration, };
148 Перебор — foreach (KeyValuePair<string, TimingData> Child in Children)
150   Вызывает ClonedTimingData.Children.Add(Child.Key, Child.Value.Clone())
153 Возвращает ClonedTimingData
```

<a id="sym-23032"></a>

## Write

Source/Programs/UnrealBuildTool/System/TimingData.cs, строка 160 · method

```
Write(BinaryWriter Writer)
```

AST · строки 160–171

```
162 Вызывает Writer.Write(Name)
163 Вызывает Writer.Write((byte)Type)
164 Вызывает Writer.Write(Count)
165 Вызывает Writer.Write(ExclusiveDuration)
166 Вызывает Writer.Write(Children.Count)
167 Перебор — foreach (TimingData Child in Children.Values)
169   Вызывает Writer.Write(Child)
```

<a id="sym-23033"></a>

## TopologicalSorter

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 84 · method

```
TopologicalSorter(List<Tuple<T, T>> Edges)
```

Границы Ctags · строки 84–87

```
86 Вызывает CreateGraph(Edges)
```

<a id="sym-23034"></a>

## Sort

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 93 · method

```
Sort()
```

AST · строки 93–115

```
95 Вызывает Result.Clear()
96 Вызывает Callstack.Clear()
98 Вызывает ClearNodesStates()
100 Перебор — foreach (GraphNode Node in Nodes)
102   Вызывает Callstack.Push(Node)
104   Если !Visit(Node)
106     Возвращает false
109   Вызывает Callstack.Pop()
112 Вызывает Result.Reverse()
114 Возвращает true
```

<a id="sym-23035"></a>

## GetResult

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 121 · method

```
GetResult()
```

AST · строки 121–124

```
123 Возвращает Result
```

<a id="sym-23036"></a>

## Visit

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 131 · method

```
Visit(GraphNode Node)
```

AST · строки 131–164

```
133 Если Node.Mark == Mark.Done
136   Возвращает true
139 Если Node.Mark == Mark.InProgress
142   Возвращает HandleCycle()
145 Записывает в Node.Mark значение Mark.InProgress
147 Перебор — foreach (GraphNode Next in Node.Links)
149   Вызывает Callstack.Push(Next)
151   Если !Visit(Next)
153     Возвращает false
156   Вызывает Callstack.Pop()
159 Записывает в Node.Mark значение Mark.Done
161 Вызывает Result.Add(Node.Data)
163 Возвращает true
```

<a id="sym-23037"></a>

## CreateGraph

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 170 · method

```
CreateGraph(List<Tuple<T, T>> Edges)
```

AST · строки 170–210

```
172 Объявляет — HashSet<T> AllNodes = new HashSet<T>();
175 Перебор — foreach (Tuple<T, T> Edge in Edges)
177   Вызывает AllNodes.Add(Edge.Item1)
178   Вызывает AllNodes.Add(Edge.Item2)
181 Объявляет — Dictionary<T, GraphNode> NodeToGraphNode = new Dictionary<T, GraphNode>();
184 Перебор — foreach (T Node in AllNodes)
186   Объявляет — GraphNode GraphNode = new GraphNode(Node);
188   Вызывает Nodes.Add(GraphNode)
189   Вызывает NodeToGraphNode.Add(Node, GraphNode)
193 Перебор — foreach (Tuple<T, T> Edge in Edges)
195   Объявляет — GraphNode? NodeSrc;
196   Объявляет — GraphNode? NodeDst;
198   Если !NodeToGraphNode.TryGetValue(Edge.Item1, out NodeSrc)
200     Выбрасывает исключение — throw new Exception($"TopologicalSorter: Failed to build graph (source node {Edge.Item1} from an edge unknown)!");
203   Если !NodeToGraphNode.TryGetValue(Edge.Item2, out NodeDst)
205     Выбрасывает исключение — throw new Exception($"TopologicalSorter: Failed to build graph (source node {Edge.Item2} from an edge unknown)!");
208   Вызывает NodeSrc.Links.Add(NodeDst)
```

<a id="sym-23038"></a>

## ClearNodesStates

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 215 · method

```
ClearNodesStates()
```

AST · строки 215–221

```
217 Перебор — foreach (GraphNode Node in Nodes)
219   Записывает в Node.Mark значение Mark.None
```

<a id="sym-23039"></a>

## HandleCycle

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 227 · method

```
HandleCycle()
```

AST · строки 227–247

```
229 Выбор ветви — switch (CycleHandling)
230   Операция — { case CycleMode.Fail: // We stop further processing and fail the whole sort. Logger?.LogError("TopologicalSorter: Cycle found in graph ({NodesInCycle})", GetNodesInCycleString()); return false; case CycleMode.Break: // Treat the 'in-progress' node as if it's been 'done' i.e. break the cycle at this point. return true; case CycleMode.BreakWithInfo: // As in Break but output log information about the cycle. Logger?.LogWarning("TopologicalSorter: Cycle found in graph ({NodesInCycle})", GetNodesInCycleString()); return true; }
246 Возвращает false
```

<a id="sym-23040"></a>

## GetNodesInCycle

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 253 · method

```
GetNodesInCycle()
```

AST · строки 253–269

```
255 Объявляет — GraphNode[] CallstackNodes = Callstack.ToArray();
258 Объявляет — int CycleStart = 1;
260 Цикл — for (; CycleStart < CallstackNodes.Length; ++CycleStart)
262   Если CallstackNodes[CycleStart] == CallstackNodes[0]
264     Выходит из ближайшего цикла или switch — break;
268 Возвращает CallstackNodes.Take(CycleStart + 1).Reverse()
```

<a id="sym-23041"></a>

## GetNodesInCycleString

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 275 · method

```
GetNodesInCycleString()
```

AST · строки 275–285

```
277 Если NodeToString == null
279   Возвращает ""
282 Объявляет — IEnumerable<GraphNode> CycleNodes = GetNodesInCycle();
284 Возвращает String.Join(", ", CycleNodes.Select(Node => NodeToString(Node.Data)))
```

<a id="sym-23042"></a>

## GraphNode

Source/Programs/UnrealBuildTool/System/TopologicalSorter.cs, строка 317 · method

```
GraphNode(T Data)
```

Границы Ctags · строки 317–321

```
319 Записывает в this.Data значение Data
320 Записывает в Mark значение Mark.None
```

<a id="sym-23043"></a>

## GetEngineModuleType

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 29 · method

```
GetEngineModuleType(this ModuleHostType ModuleType)
```

AST · строки 29–54

```
31 Возвращает ModuleType switch { ModuleHostType.Program => UHTModuleType.Program, ModuleHostType.Runtime or ModuleHostType.RuntimeNoCommandlet or ModuleHostType.RuntimeAndProgram or ModuleHostType.CookedOnly or ModuleHostType.ServerOnly or ModuleHostType.ClientOnly or ModuleHostType.ClientOnlyNoCommandlet => UHTModuleType.EngineRuntime, ModuleHostType.Developer or ModuleHostType.DeveloperTool => UHTModuleType.EngineDeveloper, ModuleHostType.Editor or ModuleHostType.EditorNoCommandlet or ModuleHostType.EditorAndProgram => UHTModuleType.EngineEditor, ModuleHostType.UncookedOnly => UHTModuleType.EngineUncooked, _ => null, }
```

<a id="sym-23044"></a>

## GetGameModuleType

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 56 · method

```
GetGameModuleType(this ModuleHostType ModuleType)
```

AST · строки 56–81

```
58 Возвращает ModuleType switch { ModuleHostType.Program => UHTModuleType.Program, ModuleHostType.Runtime or ModuleHostType.RuntimeNoCommandlet or ModuleHostType.RuntimeAndProgram or ModuleHostType.CookedOnly or ModuleHostType.ServerOnly or ModuleHostType.ClientOnly or ModuleHostType.ClientOnlyNoCommandlet => UHTModuleType.GameRuntime, ModuleHostType.Developer or ModuleHostType.DeveloperTool => UHTModuleType.GameDeveloper, ModuleHostType.Editor or ModuleHostType.EditorNoCommandlet or ModuleHostType.EditorAndProgram => UHTModuleType.GameEditor, ModuleHostType.UncookedOnly => UHTModuleType.GameUncooked, _ => null, }
```

<a id="sym-23045"></a>

## UHTModuleInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 234 · method

```
UHTModuleInfo()
```

Границы Ctags · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-23046"></a>

## UHTModuleInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 239 · method

```
UHTModuleInfo(BinaryArchiveReader Reader)
```

Границы Ctags · строки 239–269

```
241 Записывает в ModuleName значение Reader.ReadString()!
242 Записывает в ModuleRulesFile значение Reader.ReadFileReference()
243 Записывает в ModuleDirectories значение Reader.ReadArray<DirectoryItem>(() => Reader.ReadDirectoryItem()!)!
244 Записывает в ModuleIncludePaths значение Reader.ReadArray<DirectoryReference>(Reader.ReadDirectoryReferenceNotNull)!
245 Записывает в ModuleDependencies значение Reader.ReadHashSet(Reader.ReadString)!
246 Записывает в ModuleType значение Reader.ReadString()!
247 Записывает в OverrideModuleType значение Reader.ReadString()!
248 Записывает в PublicUObjectClassesHeaders значение Reader.ReadList(() => Reader.ReadFileItem())!
249 Записывает в PublicUObjectHeaders значение Reader.ReadList(() => Reader.ReadFileItem())!
250 Записывает в InternalUObjectHeaders значение Reader.ReadList(() => Reader.ReadFileItem())!
251 Записывает в PrivateUObjectHeaders значение Reader.ReadList(() => Reader.ReadFileItem())!
252 Записывает в GeneratedCPPFilenameBase значение Reader.ReadString()
253 Записывает в GeneratedCodeDirectory значение Reader.ReadDirectoryItem()!
254 Записывает в GeneratedCodeVersion значение (EGeneratedCodeVersion)Reader.ReadInt()
255 Записывает в bIsReadOnly значение Reader.ReadBool()
256 Записывает в PublicDefines значение Reader.ReadList(() => Reader.ReadString())!
257 Записывает в VersePath значение Reader.ReadString()!
258 Записывает в VerseScope значение (VerseScope)Reader.ReadInt()
259 Записывает в HasVerse значение Reader.ReadBool()
260 Записывает в VerseMountPoint значение Reader.ReadString()!
261 Записывает в VersePackageName значение Reader.ReadString()!
262 Записывает в VerseDirectoryPath значение Reader.ReadString()!
263 Записывает в VersePublicDependencies значение Reader.ReadHashSet(() => Reader.ReadString())!
264 Записывает в VersePrivateDependencies значение Reader.ReadHashSet(() => Reader.ReadString())!
265 Записывает в AlwaysExportStructs значение Reader.ReadBool()
266 Записывает в AlwaysExportEnums значение Reader.ReadBool()
267 Записывает в AllowUETypesInNamespaces значение Reader.ReadBool()
268 Записывает в MinimizeGeneratedIncludes значение Reader.ReadBool()
```

<a id="sym-23047"></a>

## Write

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 271 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 271–301

```
273 Вызывает Writer.WriteString(ModuleName)
274 Вызывает Writer.WriteFileReference(ModuleRulesFile)
275 Вызывает Writer.WriteArray<DirectoryItem>(ModuleDirectories, Writer.WriteDirectoryItem)
276 Вызывает Writer.WriteArray<DirectoryReference>(ModuleIncludePaths, Writer.WriteDirectoryReference)
277 Вызывает Writer.WriteHashSet(ModuleDependencies, Writer.WriteString)
278 Вызывает Writer.WriteString(ModuleType)
279 Вызывает Writer.WriteString(OverrideModuleType)
280 Вызывает Writer.WriteList(PublicUObjectClassesHeaders, Item => Writer.WriteFileItem(Item))
281 Вызывает Writer.WriteList(PublicUObjectHeaders, Item => Writer.WriteFileItem(Item))
282 Вызывает Writer.WriteList(InternalUObjectHeaders, Item => Writer.WriteFileItem(Item))
283 Вызывает Writer.WriteList(PrivateUObjectHeaders, Item => Writer.WriteFileItem(Item))
284 Вызывает Writer.WriteString(GeneratedCPPFilenameBase)
285 Вызывает Writer.WriteDirectoryItem(GeneratedCodeDirectory)
286 Вызывает Writer.WriteInt((int)GeneratedCodeVersion)
287 Вызывает Writer.WriteBool(bIsReadOnly)
288 Вызывает Writer.WriteList(PublicDefines, Item => Writer.WriteString(Item))
289 Вызывает Writer.WriteString(VersePath)
290 Вызывает Writer.WriteInt((int)VerseScope)
291 Вызывает Writer.WriteBool(HasVerse)
292 Вызывает Writer.WriteString(VerseMountPoint)
293 Вызывает Writer.WriteString(VersePackageName)
294 Вызывает Writer.WriteString(VerseDirectoryPath)
295 Вызывает Writer.WriteHashSet(VersePublicDependencies, Item => Writer.WriteString(Item))
296 Вызывает Writer.WriteHashSet(VersePrivateDependencies, Item => Writer.WriteString(Item))
297 Вызывает Writer.WriteBool(AlwaysExportStructs)
298 Вызывает Writer.WriteBool(AlwaysExportEnums)
299 Вызывает Writer.WriteBool(AllowUETypesInNamespaces)
300 Вызывает Writer.WriteBool(MinimizeGeneratedIncludes)
```

<a id="sym-23048"></a>

## ToString

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 303 · method

```
ToString()
```

AST · строки 303–306

```
305 Возвращает ModuleName
```

<a id="sym-23049"></a>

## UHTModuleHeaderInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 315 · method

```
UHTModuleHeaderInfo(DirectoryItem SourceFolder, List<FileItem> HeaderFiles, bool bUsePrecompiled)
```

Границы Ctags · строки 315–320

```
317 Записывает в this.SourceFolder значение SourceFolder
318 Записывает в this.HeaderFiles значение HeaderFiles
319 Записывает в this.bUsePrecompiled значение bUsePrecompiled
```

<a id="sym-23050"></a>

## UHTModuleHeaderInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 322 · method

```
UHTModuleHeaderInfo(BinaryArchiveReader Reader)
```

Границы Ctags · строки 322–327

```
324 Записывает в SourceFolder значение Reader.ReadDirectoryItem()!
325 Записывает в HeaderFiles значение Reader.ReadList(() => Reader.ReadFileItem())!
326 Записывает в bUsePrecompiled значение Reader.ReadBool()
```

<a id="sym-23051"></a>

## Write

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 329 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 329–334

```
331 Вызывает Writer.WriteDirectoryItem(SourceFolder)
332 Вызывает Writer.WriteList(HeaderFiles, Item => Writer.WriteFileItem(Item))
333 Вызывает Writer.WriteBool(bUsePrecompiled)
```

<a id="sym-23052"></a>

## GetEngineModuleTypeFromDescriptor

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 342 · method

```
GetEngineModuleTypeFromDescriptor(ModuleDescriptor Module)
```

AST · строки 342–345

```
344 Возвращает Module.Type.GetEngineModuleType() ?? throw new BuildException("Unhandled engine module type {0} for {1}", Module.Type.ToString(), Module.Name)
```

<a id="sym-23053"></a>

## GetGameModuleTypeFromDescriptor

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 347 · method

```
GetGameModuleTypeFromDescriptor(ModuleDescriptor Module)
```

AST · строки 347–350

```
349 Возвращает Module.Type.GetGameModuleType() ?? throw new BuildException("Unhandled game module type {0} for {1}", Module.Type.ToString(), Module.Name)
```

<a id="sym-23054"></a>

## GetVerseMountPointForModule

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 358 · method

```
GetVerseMountPointForModule(UEBuildModule Module)
```

AST · строки 358–376

```
360 Если Module.Rules.Plugin != null
362   Если Module.bHasVerse && !Module.Rules.Plugin.Descriptor.bCanContainVerse
364     Выбрасывает исключение — throw new BuildException("Module '{0}' has an associated Verse directory but its containing plugin '{1}' does not specify \"CanContainVerse\": true.", Module.Name, Module.Rules.Plugin.Name);
367   Возвращает Module.Rules.Plugin.Name
370 Если Module.bHasVerse && Module.Rules.Context.DefaultUHTModuleType.GetValueOrDefault(UHTModuleType.Program) != UHTModuleType.Program
372   Выбрасывает исключение — throw new BuildException("Module '{0}' has an associated Verse directory but it is neither in a plugin nor program.", Module.Name);
375 Возвращает Module.Rules.Context.Scope.Name == "Project" ? "Game" : "Engine"
```

<a id="sym-23055"></a>

## GetModuleType

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 384 · method

```
GetModuleType(ModuleRules RulesObject, ProjectDescriptor? ProjectDescriptor)
```

AST · строки 384–436

```
386 Объявляет — ModuleRulesContext Context = RulesObject.Context;
387 Если Context.bClassifyAsGameModuleForUHT
389   Если RulesObject.Type == ModuleRules.ModuleType.External
391     Возвращает UHTModuleType.GameThirdParty
393   Если Context.DefaultUHTModuleType.HasValue
395     Возвращает Context.DefaultUHTModuleType.Value
397   Если RulesObject.Plugin != null
399     Объявляет — ModuleDescriptor? Module = RulesObject.Plugin.Descriptor.Modules?.FirstOrDefault(x => x.Name == RulesObject.Name);
400     Если Module != null
402       Возвращает GetGameModuleTypeFromDescriptor(Module)
405   Если ProjectDescriptor != null && ProjectDescriptor.Modules != null
407     Объявляет — ModuleDescriptor? Module = ProjectDescriptor.Modules.FirstOrDefault(x => x.Name == RulesObject.Name);
408     Если Module != null
410       Возвращает Module.Type.GetGameModuleType() ?? UHTModuleType.GameRuntime
413   Возвращает UHTModuleType.GameRuntime
416 Иначе
417   Если RulesObject.Type == ModuleRules.ModuleType.External
419     Возвращает UHTModuleType.EngineThirdParty
421   Если Context.DefaultUHTModuleType.HasValue
423     Возвращает Context.DefaultUHTModuleType.Value
425   Если RulesObject.Plugin != null
427     Объявляет — string PluginName = !RulesObject.IsTestModule ? RulesObject.Name : TargetDescriptor.GetTestedName(RulesObject.Name);
428     Объявляет — ModuleDescriptor? Module = RulesObject.Plugin.Descriptor.Modules?.FirstOrDefault(x => x.Name == PluginName);
429     Если Module != null
431       Возвращает GetEngineModuleTypeFromDescriptor(Module)
434   Выбрасывает исключение — throw new BuildException("Unable to determine UHT module type for {0}", RulesObject.File);
```

<a id="sym-23056"></a>

## FindHeadersTest

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 446 · method

```
FindHeadersTest(DirectoryItem ModuleBaseDirectory, DirectoryItem BaseDirectory, IReadOnlySet<string> ExcludeFolders, List<FileItem> Headers, bool bShouldExcludeTestsFolder = false)
```

AST · строки 446–472

```
448 Если BaseDirectory.TryGetFile(".ubtignore", out FileItem? OutIgnoreFile)
450   Завершает вызов без значения
453 Если bShouldExcludeTestsFolder
456   Если BaseDirectory.Location.Equals(DirectoryReference.Combine(ModuleBaseDirectory.Location, "Tests"))
458     Завершает вызов без значения
463 Вызывает Headers.AddRange(BaseDirectory.EnumerateFiles().Where((fi) => fi.HasExtension(".h")))
465 Перебор — foreach (DirectoryItem SubDirectory in BaseDirectory.EnumerateDirectories())
467   Если !ExcludeFolders.Contains(SubDirectory.Name)
469     Вызывает FindHeadersTest(ModuleBaseDirectory, SubDirectory, ExcludeFolders, Headers, bShouldExcludeTestsFolder)
```

<a id="sym-23057"></a>

## FindHeaders

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 480 · method

```
FindHeaders(DirectoryItem BaseDirectory, IReadOnlySet<string> ExcludeFolders, List<FileItem> Headers)
```

AST · строки 480–497

```
482 Если BaseDirectory.TryGetFile(".ubtignore", out FileItem? OutIgnoreFile)
484   Завершает вызов без значения
488 Вызывает Headers.AddRange(BaseDirectory.EnumerateFiles().Where((fi) => fi.HasExtension(".h")))
490 Перебор — foreach (DirectoryItem SubDirectory in BaseDirectory.EnumerateDirectories())
492   Если !ExcludeFolders.Contains(SubDirectory.Name)
494     Вызывает FindHeaders(SubDirectory, ExcludeFolders, Headers)
```

<a id="sym-23058"></a>

## SetupUObjectModules

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 499 · method

```
SetupUObjectModules( IEnumerable<UEBuildModuleCPP> ModulesToGenerateHeadersFor, UnrealTargetPlatform Platform, ProjectDescriptor? ProjectDescriptor, List<UHTModuleInfo> UObjectModules, List<UHTModuleHeaderInfo> UObjectModuleHeaders, DirectoryReference ExecutableDirectory, EGeneratedCodeVersion GeneratedCodeVersion, SourceFileMetadataCache MetadataCache)
```

AST · строки 499–689

```
510 Объявляет — Dictionary<UEBuildModuleCPP, UHTModuleType> ModuleToType = [];
511 Перебор — foreach (UEBuildModuleCPP Module in ModulesToGenerateHeadersFor)
513   Записывает в ModuleToType[Module] значение GetModuleType(Module.Rules, ProjectDescriptor)
517 Объявляет — List<UEBuildModuleCPP> ModulesSortedByType = [.. ModulesToGenerateHeadersFor.OrderBy(c => ModuleToType[c])];
518 Записывает в ModulesSortedByType значение [.. UEBuildModule.StableTopologicalSort([.. ModulesSortedByType.Cast<UEBuildModule>()]).Cast<UEBuildModuleCPP>()]
521 Объявляет — Dictionary<UEBuildModule, int> ModuleToIndex = [];
522 Цикл — for (int Idx = 0; Idx < ModulesSortedByType.Count; Idx++)
524   Вызывает ModuleToIndex.Add(ModulesSortedByType[Idx], Idx)
528 Объявляет — DirectoryReference BaseDir = ExecutableDirectory;
529 Объявляет — string? RelativeBaseDir = UEBuildTarget.GetRelativeBaseDir(ExecutableDirectory, Platform);
530 Если RelativeBaseDir != null
534   Записывает в BaseDir значение DirectoryReference.Combine(ExecutableDirectory, RelativeBaseDir)
538 Объявляет — UHTModuleInfo[] ModuleInfoArray = new UHTModuleInfo[ModulesSortedByType.Count];
541 Объявляет — ParallelQueue Queue = new();
542 Объявляет — IReadOnlySet<string> ExcludedFolders = UEBuildPlatform.GetBuildPlatform(Platform).GetExcludedFolderNames();
543 Цикл — for (int Idx = 0; Idx < ModulesSortedByType.Count; Idx++)
545   Объявляет — UEBuildModuleCPP Module = ModulesSortedByType[Idx];
547   Объявляет — DirectoryItem GeneratedCodeDirectory = DirectoryItem.GetItemByDirectoryReference(Module.GeneratedCodeDirectoryUHT!);
549   Объявляет — DirectoryReference[] ModuleIncludePaths = [.. Module.PublicIncludePaths.Union(Module.InternalIncludePaths).Union(Module.PrivateIncludePaths)];
550   Объявляет — HashSet<string> ModuleDependencies = [];
551   Перебор — foreach (UEBuildModule OtherModule in Module.GetDependencies(false, false))
553     Если ModuleToIndex.ContainsKey(OtherModule)
555       Вызывает ModuleDependencies.Add(OtherModule.Name)
559   Объявляет — string VerseMountPoint = String.Empty;
560   Объявляет — string VersePackageName = String.Empty;
561   Объявляет — string VerseDirectoryPath = String.Empty;
562   Если Module.bHasVerse
564     Объявляет — DirectoryReference SourceDirectory = DirectoryReference.Combine(Module.Rules.Directory, "Verse");
565     Записывает в VerseMountPoint значение GetVerseMountPointForModule(Module)
566     Записывает в VersePackageName значение $"{VerseMountPoint}/{Module.Name}"
567     Записывает в VerseDirectoryPath значение SourceDirectory.MakeRelativeTo(BaseDir).Replace("\\", "/", StringComparison.Ordinal)
570   Объявляет — UHTModuleInfo Info = new() { ModuleName = Module.Name, ModuleRulesFile = Module.RulesFile, ModuleDirectories = Module.ModuleDirectories, ModuleIncludePaths = ModuleIncludePaths, ModuleDependencies = ModuleDependencies, ModuleType = ModuleToType[Module].ToString(), GeneratedCodeDirectory = GeneratedCodeDirectory, GeneratedCodeVersion = GeneratedCodeVersion, bIsReadOnly = Module.Rules.bUsePrecompiled, OverrideModuleType = Module.Rules.OverridePackageType.ToString(), VersePath = Module.Rules.VersePath ?? "", VerseScope = Module.Rules.VerseScope, HasVerse = Module.bHasVerse, VerseMountPoint = VerseMountPoint, VersePackageName = VersePackageName, VerseDirectoryPath = VerseDirectoryPath, AlwaysExportStructs = Module.Rules.bAlwaysExportStructs, AlwaysExportEnums = Module.Rules.bAlwaysExportEnums, AllowUETypesInNamespaces = Module.Rules.bAllowUETypesInNamespaces, MinimizeGeneratedIncludes = Module.Rules.bMinimizeGeneratedIncludes, };
593   Записывает в ModuleInfoArray[Idx] значение Info
595   Если Module.Rules.Target.IsTestTarget
597     Записывает в Info.bShouldExcludeTestsFolder значение Module.Rules.Target.SelectedTestModuleNames.Count > 0 && !Module.Rules.Target.SelectedTestModuleNames.Contains(Module.Name)
598     Вызывает Queue.Enqueue(() => SetupUObjectModuleTest(Info, ExcludedFolders, MetadataCache, Queue))
601   Иначе
602     Вызывает Queue.Enqueue(() => SetupUObjectModule(Info, ExcludedFolders, MetadataCache, Queue))
605 Вызывает Queue.Drain()
609 Объявляет — BitArray ModuleHasBeenGathered = new(ModulesSortedByType.Count, false);
610 Цикл — for (int Idx = 0; Idx < ModulesSortedByType.Count; Idx++)
612   Вызывает GatherVerseDependencies(Idx, ModulesSortedByType, ModuleInfoArray, ModuleToIndex, ModuleHasBeenGathered)
616 Цикл — for (int Idx = 0; Idx < ModulesSortedByType.Count; Idx++)
618   Объявляет — UEBuildModuleCPP Module = ModulesSortedByType[Idx];
619   Объявляет — UHTModuleInfo Info = ModuleInfoArray[Idx];
620   Вызывает Info.PublicDefines.AddRange(Module.PublicDefinitions)
622   Если Info.PublicUObjectClassesHeaders.Count > 0 || Info.PrivateUObjectHeaders.Count > 0 || Info.PublicUObjectHeaders.Count > 0 || Info.InternalUObjectHeaders.Count > 0
624     Записывает в Module.bHasUObjects значение true
628     Объявляет — DirectoryReference GeneratedCodeDirectoryUHT = Module.GeneratedCodeDirectoryUHT!;
629     Записывает в Info.GeneratedCPPFilenameBase значение Path.Combine(GeneratedCodeDirectoryUHT.FullName, Info.ModuleName) + ".gen"
630     Если !Module.Rules.bUsePrecompiled
632       Объявляет — List<FileItem> GeneratedCppFiles = [.. GetGeneratedFileNames(Info).Where(x => x.EndsWith(".gen.cpp", StringComparison.Ordinal)).Select(x => FileItem.GetItemByFileReference(FileReference.Combine(GeneratedCodeDirectoryUHT, x)))];
634       Обновляет Module.GeneratedCppDirectories операцией ??= с []
635       Вызывает Module.GeneratedCppDirectories.Add(new(Info.GeneratedCodeDirectory, GeneratedCppFiles))
638     Вызывает UObjectModules.Add(Info)
640     Объявляет — DirectoryItem ModuleDirectoryItem = DirectoryItem.GetItemByDirectoryReference(Module.ModuleDirectory);
642     Объявляет — List<FileItem> ReflectedHeaderFiles = [ .. Info.PublicUObjectClassesHeaders, .. Info.PublicUObjectHeaders, .. Info.InternalUObjectHeaders, .. Info.PrivateUObjectHeaders, ];
649     Вызывает UObjectModuleHeaders.Add(new UHTModuleHeaderInfo(ModuleDirectoryItem, ReflectedHeaderFiles, Module.Rules.bUsePrecompiled))
656 Объявляет — List<UEBuildModuleCPP> IncludePathModules = [];
657 Вызывает CollectModulesOnlyIncluded(ModulesToGenerateHeadersFor, IncludePathModules)
658 Если IncludePathModules.Count > 0
660   Объявляет — Dictionary<UEBuildModuleCPP, UHTModuleInfo> IncludePathInfo = [];
662   Объявляет — using ThreadPoolWorkQueue Queue = new();
663   Объявляет — IReadOnlySet<string> ExcludedFolders = UEBuildPlatform.GetBuildPlatform(Platform).GetExcludedFolderNames();
664   Перебор — foreach (UEBuildModuleCPP Module in IncludePathModules)
666     Вызывает Queue.Enqueue(() => { foreach (DirectoryItem ModuleDirectoryItem in Module.ModuleDirectories) { List<FileItem> HeaderFiles = []; if (Module.Rules.Target.IsTestTarget) { FindHeadersTest(DirectoryItem.GetItemByDirectoryReference(Module.ModuleDirectory), ModuleDirectoryItem, ExcludedFolders, HeaderFiles, Module.Rules.Target.SelectedTestModuleNames.Count > 0 && !Module.Rules.Target.SelectedTestModuleNames.Contains(Module.Name)); } else { FindHeaders(ModuleDirectoryItem, ExcludedFolders, HeaderFiles); } if (HeaderFiles.Any(x => MetadataCache.ContainsReflectionMarkup(x))) { Module.bHasUObjects = true; break; } } })
```

<a id="sym-23059"></a>

## GatherVerseDependencies

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 691 · method

```
GatherVerseDependencies(int Idx, List<UEBuildModuleCPP> ModulesSortedByType, UHTModuleInfo[] ModuleInfoArray, Dictionary<UEBuildModule, int> ModuleToIndex, BitArray ModuleHasBeenGathered)
```

AST · строки 691–707

```
693 Объявляет — UHTModuleInfo ModuleInfo = ModuleInfoArray[Idx];
694 Если ModuleHasBeenGathered[Idx]
696   Возвращает ModuleInfo
698 Записывает в ModuleHasBeenGathered[Idx] значение true
700 Объявляет — UEBuildModuleCPP BuildModule = ModulesSortedByType[Idx];
701 Если BuildModule.bHasVerse
703   Вызывает GatherVerseDependencies(ModulesSortedByType, ModuleInfoArray, ModuleToIndex, ModuleHasBeenGathered, BuildModule.PublicDependencyModules, ModuleInfo.VersePublicDependencies)
704   Вызывает GatherVerseDependencies(ModulesSortedByType, ModuleInfoArray, ModuleToIndex, ModuleHasBeenGathered, BuildModule.PrivateDependencyModules, ModuleInfo.VersePrivateDependencies)
706 Возвращает ModuleInfo
```

<a id="sym-23060"></a>

## GatherVerseDependencies

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 709 · method

```
GatherVerseDependencies(List<UEBuildModuleCPP> ModulesSortedByType, UHTModuleInfo[] ModuleInfoArray, Dictionary<UEBuildModule, int> ModuleToIndex, BitArray ModuleHasBeenGathered, List<UEBuildModule>? InDependencies, HashSet<string> OutDependencies)
```

AST · строки 709–727

```
712 Если InDependencies != null
714   Перебор — foreach (UEBuildModule Dependency in InDependencies)
716     Если ModuleToIndex.TryGetValue(Dependency, out int GatherIdx)
718       Объявляет — UHTModuleInfo GatherModuleInfo = GatherVerseDependencies(GatherIdx, ModulesSortedByType, ModuleInfoArray, ModuleToIndex, ModuleHasBeenGathered);
719       Если GatherModuleInfo.HasVerse
721         Вызывает OutDependencies.Add(GatherModuleInfo.VersePackageName)
723       Вызывает OutDependencies.UnionWith(GatherModuleInfo.VersePublicDependencies)
```

<a id="sym-23061"></a>

## CollectModulesOnlyIncluded

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 729 · method

```
CollectModulesOnlyIncluded(HashSet<UEBuildModuleCPP> HandledModules, List<UEBuildModule> IncludedModules, List<UEBuildModuleCPP> OutList)
```

AST · строки 729–753

```
731 Перебор — foreach (UEBuildModule pi in IncludedModules)
733   Если pi is UEBuildModuleCPP IncludedModule
735     Если IncludedModule.bHasUObjects
737       Переходит к следующей итерации — continue;
740     Если !HandledModules.Add(IncludedModule)
742       Переходит к следующей итерации — continue;
745     Вызывает OutList.Add(IncludedModule)
747     Если IncludedModule.PublicIncludePathModules != null
749       Вызывает CollectModulesOnlyIncluded(HandledModules, IncludedModule.PublicIncludePathModules, OutList)
```

<a id="sym-23062"></a>

## CollectModulesOnlyIncluded

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 755 · method

```
CollectModulesOnlyIncluded(IEnumerable<UEBuildModuleCPP> ModulesToGenerateHeadersFor, List<UEBuildModuleCPP> OutList)
```

AST · строки 755–774

```
757 Объявляет — HashSet<UEBuildModuleCPP> HandledModules = [];
758 Перебор — foreach (UEBuildModuleCPP Module in ModulesToGenerateHeadersFor)
760   Вызывает HandledModules.Add(Module)
763 Перебор — foreach (UEBuildModuleCPP Module in ModulesToGenerateHeadersFor)
765   Если Module.PublicIncludePathModules != null
767     Вызывает CollectModulesOnlyIncluded(HandledModules, Module.PublicIncludePathModules, OutList)
769   Если Module.PrivateIncludePathModules != null
771     Вызывает CollectModulesOnlyIncluded(HandledModules, Module.PrivateIncludePathModules, OutList)
```

<a id="sym-23063"></a>

## SetupUObjectModuleTest

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 776 · method

```
SetupUObjectModuleTest(UHTModuleInfo ModuleInfo, IReadOnlySet<string> ExcludedFolders, SourceFileMetadataCache MetadataCache, ParallelQueue Queue)
```

AST · строки 776–788

```
778 Перебор — foreach (DirectoryItem ModuleDirectory in ModuleInfo.ModuleDirectories)
780   Объявляет — List<FileItem> HeaderFiles = [];
781   Вызывает FindHeadersTest(ModuleInfo.ModuleDirectories[0], ModuleDirectory, ExcludedFolders, HeaderFiles, ModuleInfo.bShouldExcludeTestsFolder)
783   Перебор — foreach (FileItem HeaderFile in HeaderFiles)
785     Вызывает Queue.Enqueue(() => SetupUObjectModuleHeader(ModuleInfo, HeaderFile, MetadataCache))
```

<a id="sym-23064"></a>

## SetupUObjectModule

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 790 · method

```
SetupUObjectModule(UHTModuleInfo ModuleInfo, IReadOnlySet<string> ExcludedFolders, SourceFileMetadataCache MetadataCache, ParallelQueue Queue)
```

AST · строки 790–802

```
792 Перебор — foreach (DirectoryItem ModuleDirectory in ModuleInfo.ModuleDirectories)
794   Объявляет — List<FileItem> HeaderFiles = [];
795   Вызывает FindHeaders(ModuleDirectory, ExcludedFolders, HeaderFiles)
797   Перебор — foreach (FileItem HeaderFile in HeaderFiles)
799     Вызывает Queue.Enqueue(() => SetupUObjectModuleHeader(ModuleInfo, HeaderFile, MetadataCache))
```

<a id="sym-23065"></a>

## SetupUObjectModuleHeader

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 804 · method

```
SetupUObjectModuleHeader(UHTModuleInfo ModuleInfo, FileItem HeaderFile, SourceFileMetadataCache MetadataCache)
```

AST · строки 804–837

```
808 Если MetadataCache.ContainsReflectionMarkup(HeaderFile)
810   Под блокировкой — lock (ModuleInfo)
812     Объявляет — bool bFoundHeaderLocation = false;
813     Перебор — foreach (DirectoryItem ModuleDirectory in ModuleInfo.ModuleDirectories)
815       Если HeaderFile.Location.IsUnderDirectory(DirectoryReference.Combine(ModuleDirectory.Location, "Classes"))
817         Вызывает ModuleInfo.PublicUObjectClassesHeaders.Add(HeaderFile)
818         Записывает в bFoundHeaderLocation значение true
820       Иначе
820         Если HeaderFile.Location.IsUnderDirectory(DirectoryReference.Combine(ModuleDirectory.Location, "Public"))
822           Вызывает ModuleInfo.PublicUObjectHeaders.Add(HeaderFile)
823           Записывает в bFoundHeaderLocation значение true
825         Иначе
825           Если HeaderFile.Location.IsUnderDirectory(DirectoryReference.Combine(ModuleDirectory.Location, "Internal"))
827             Вызывает ModuleInfo.InternalUObjectHeaders.Add(HeaderFile)
828             Записывает в bFoundHeaderLocation значение true
831     Если !bFoundHeaderLocation
833       Вызывает ModuleInfo.PrivateUObjectHeaders.Add(HeaderFile)
```

<a id="sym-23066"></a>

## GetInitGenCppFileInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 839 · method

```
GetInitGenCppFileInfo(string ModuleName, string ModuleGeneratedCodeDirectory)
```

AST · строки 839–840

```
839 Результат выражения — new(Path.Combine(ModuleGeneratedCodeDirectory, ModuleName + ".init.gen.cpp"))
```

<a id="sym-23067"></a>

## GetCoreGeneratedTimestampUtc

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 846 · method

```
GetCoreGeneratedTimestampUtc(string ModuleName, string ModuleGeneratedCodeDirectory)
```

AST · строки 846–863

```
849 Если Unreal.IsEngineInstalled()
851   Возвращает DateTime.MinValue
855 Объявляет — FileInfo CoreGeneratedFileInfo = GetInitGenCppFileInfo(ModuleName, ModuleGeneratedCodeDirectory);
856 Если CoreGeneratedFileInfo.Exists
858   Возвращает CoreGeneratedFileInfo.LastWriteTimeUtc
862 Возвращает DateTime.MaxValue
```

<a id="sym-23068"></a>

## GetEngineVersionHeaderTimestampUtc

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 869 · method

```
GetEngineVersionHeaderTimestampUtc()
```

AST · строки 869–886

```
872 Если Unreal.IsEngineInstalled()
874   Возвращает DateTime.MinValue
877 Объявляет — string EngineVersionHeaderPath = Path.Combine(Unreal.EngineSourceDirectory.FullName, "Runtime", "Launch", "Resources", "Version.h");
878 Объявляет — FileInfo EngineVersionHeaderFileInfo = new(EngineVersionHeaderPath);
879 Если EngineVersionHeaderFileInfo.Exists
881   Возвращает EngineVersionHeaderFileInfo.LastWriteTimeUtc
885 Выбрасывает исключение — throw new BuildException("Could not find engine version header, expected: {0}", EngineVersionHeaderPath);
```

<a id="sym-23069"></a>

## AreGeneratedCodeFilesOutOfDate

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 896 · method

```
AreGeneratedCodeFilesOutOfDate(TimestampsFile timestampsFile, List<UHTModuleInfo> UObjectModules, DateTime HeaderToolTimestampUtc, ILogger Logger)
```

AST · строки 896–1039

```
900 Объявляет — DateTime? CoreGeneratedTimestampUtc = null;
903 Перебор — foreach (UHTModuleInfo Module in UObjectModules)
905   Если Module.ModuleName.Equals("CoreUObject", StringComparison.OrdinalIgnoreCase)
907     Записывает в CoreGeneratedTimestampUtc значение GetCoreGeneratedTimestampUtc(Module.ModuleName, Module.GeneratedCodeDirectory.FullName)
908     Выходит из ближайшего цикла или switch — break;
911 Если CoreGeneratedTimestampUtc == null
913   Выбрасывает исключение — throw new BuildException("Could not find CoreUObject in list of all UObjectModules");
918 Вызывает timestampsFile.Load(Logger)
922 Объявляет — DateTime EngineVersionHeaderTimestampUtc = GetEngineVersionHeaderTimestampUtc();
924 Объявляет — int invalidCounter = 0;
926 Вызывает Parallel2.ForEach(UObjectModules, Module => { if (invalidCounter != 0) { return; } // If we're using a precompiled engine, skip checking timestamps for modules that are under the engine directory
				if (Module.bIsReadOnly)
				{
					return;
				}

				// Make sure we have an existing init.gen.cpp for generated code. If not, then we definitely need to generate code.
				// We can't check the generated code directory for existence as this is now pre-created in PrepopulateDirectoryCache. FileInfo GenCppFileInfo = GetInitGenCppFileInfo(Module.ModuleName, Module.GeneratedCodeDirectory.FullName); if (!GenCppFileInfo.Exists) { // Generated code directory is missing entirely! if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because no generated code directory was found for module {ModuleName}", Module.ModuleName); } return; } if (!timestampsFile.GetModuleInfo(Module.ModuleName, out UInt128 moduleOldHash, out long moduleLastUpdateUtc)) { if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because module {ModuleName} was not found in timestamps file", Module.ModuleName); } return; } // Make sure the last UHT run completed after UnrealHeaderTool.exe was compiled last, and after the CoreUObject headers were touched last. DateTime SavedTimestampUtc = new(moduleLastUpdateUtc); if (HeaderToolTimestampUtc > SavedTimestampUtc) { // Generated code is older than UnrealHeaderTool.exe. Out of date! if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because UnrealHeaderTool timestamp ({Time}) is later than timestamp for module {ModuleName} ({ModuleTime})", HeaderToolTimestampUtc.ToLocalTime(), Module.ModuleName, SavedTimestampUtc.ToLocalTime()); } return; } if (CoreGeneratedTimestampUtc > SavedTimestampUtc) { // Generated code is older than CoreUObject headers. Out of date! if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because CoreUObject timestamp ({Time}) is newer than timestamp for module {ModuleName} ({ModuleTime})", CoreGeneratedTimestampUtc.Value.ToLocalTime(), Module.ModuleName, SavedTimestampUtc.ToLocalTime()); } return; } if (EngineVersionHeaderTimestampUtc > SavedTimestampUtc) { // Generated code is older than engine version header. Out of date! if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because engine version header timestamp ({Time}) is newer than timestamp for module {ModuleName} ({ModuleTime})", EngineVersionHeaderTimestampUtc.ToLocalTime(), Module.ModuleName, SavedTimestampUtc.ToLocalTime()); } return; } // Has the .build.cs file changed since we last generated headers successfully? FileInfo ModuleRulesFile = new(Module.ModuleRulesFile.FullName); if (!ModuleRulesFile.Exists || ModuleRulesFile.LastWriteTimeUtc > SavedTimestampUtc) { if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because SavedTimestamp is older than the rules file ({ModuleModuleRulesFile}) for module {ModuleModuleName}", Module.ModuleRulesFile, Module.ModuleName); } return; } UInt128 moduleHash = CalculateHash(Module); if (moduleHash != moduleOldHash) { if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because module {ModuleName} had different hash than what was found in timestamps file", Module.ModuleName); } return; } // Iterate over our UObjects headers and figure out if any of them have changed List <FileItem> AllUObjectHeaders = [ .. Module.PublicUObjectClassesHeaders, .. Module.PublicUObjectHeaders, .. Module.InternalUObjectHeaders, .. Module.PrivateUObjectHeaders, ]; foreach (FileItem HeaderFile in AllUObjectHeaders) { DateTime HeaderFileTimestampUtc = HeaderFile.LastWriteTimeUtc; // Has the source header changed since we last generated headers successfully? if (HeaderFileTimestampUtc > SavedTimestampUtc) { if (Interlocked.Increment(ref invalidCounter) == 1) { Logger.LogDebug("UnrealHeaderTool needs to run because SavedTimestamp is older than HeaderFileTimestamp ({HeaderFileAbsolutePath}) for module {ModuleModuleName}", HeaderFile.AbsolutePath, Module.ModuleName); } return; } } })
1038 Возвращает invalidCounter != 0
```

<a id="sym-23070"></a>

## AreExternalDependenciesOutOfDate

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1046 · method

```
AreExternalDependenciesOutOfDate(FileReference ExternalDependenciesFile)
```

AST · строки 1046–1069

```
1048 Если !FileReference.Exists(ExternalDependenciesFile)
1050   Возвращает true
1053 Объявляет — DateTime LastWriteTime = File.GetLastWriteTimeUtc(ExternalDependenciesFile.FullName);
1055 Объявляет — string[] Lines = File.ReadAllLines(ExternalDependenciesFile.FullName);
1056 Перебор — foreach (string Line in Lines)
1058   Объявляет — string ExternalDependencyFile = Line.Trim();
1059   Если ExternalDependencyFile.Length > 0
1061     Если !File.Exists(ExternalDependencyFile) || File.GetLastWriteTimeUtc(ExternalDependencyFile) > LastWriteTime
1063       Возвращает true
1068 Возвращает false
```

<a id="sym-23071"></a>

## GetUHTModuleInfoFileName

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1077 · method

```
GetUHTModuleInfoFileName(TargetMakefile Makefile, string TargetName)
```

AST · строки 1077–1080

```
1079 Возвращает FileReference.Combine(Makefile.ProjectIntermediateDirectoryNoArch.ParentDirectory!, TargetName + ".uhtmanifest")
```

<a id="sym-23072"></a>

## GetUHTSettingsFileName

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1088 · method

```
GetUHTSettingsFileName(TargetMakefile Makefile, string TargetName)
```

AST · строки 1088–1091

```
1090 Возвращает FileReference.Combine(Makefile.ProjectIntermediateDirectoryNoArch.ParentDirectory!, TargetName + ".uhtsettings")
```

<a id="sym-23073"></a>

## GetUHTDepsFileName

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1098 · method

```
GetUHTDepsFileName(FileReference ModuleInfoFileName)
```

AST · строки 1098–1101

```
1100 Возвращает ModuleInfoFileName.ChangeExtension(".deps")
```

<a id="sym-23074"></a>

## CreateUHTManifest

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1110 · method

```
CreateUHTManifest(TargetMakefile Makefile, string TargetName, FileReference DepsFileName)
```

AST · строки 1110–1171

```
1112 Объявляет — List<UHTManifest.Module> Modules = [];
1113 Перебор — foreach (UHTModuleInfo UObjectModule in Makefile.UObjectModules)
1115   Объявляет — List<string> VerseDependencies = [.. UObjectModule.VersePublicDependencies.Union(UObjectModule.VersePrivateDependencies)];
1116   Вызывает VerseDependencies.Sort(StringComparer.Ordinal)
1118   Вызывает Modules.Add( new UHTManifest.Module { Name = UObjectModule.ModuleName, ModuleType = (UHTModuleType)Enum.Parse(typeof(UHTModuleType), UObjectModule.ModuleType), OverrideModuleType = (EPackageOverrideType)Enum.Parse(typeof(EPackageOverrideType), UObjectModule.OverrideModuleType), BaseDirectory = UObjectModule.ModuleDirectories[0].FullName, IncludePaths = [.. UObjectModule.ModuleIncludePaths.Select(IncludePath => IncludePath.FullName)], OutputDirectory = Path.GetDirectoryName(UObjectModule.GeneratedCPPFilenameBase)!, ClassesHeaders = [.. UObjectModule.PublicUObjectClassesHeaders.Select((Header) => Header.AbsolutePath)], PublicHeaders = [.. UObjectModule.PublicUObjectHeaders.Select((Header) => Header.AbsolutePath)], InternalHeaders = [.. UObjectModule.InternalUObjectHeaders.Select((Header) => Header.AbsolutePath)], PrivateHeaders = [.. UObjectModule.PrivateUObjectHeaders.Select((Header) => Header.AbsolutePath)], ModuleDependencies = [.. UObjectModule.ModuleDependencies ], PublicDefines = UObjectModule.PublicDefines, GeneratedCPPFilenameBase = UObjectModule.GeneratedCPPFilenameBase, SaveExportedHeaders = !UObjectModule.bIsReadOnly, GeneratedCodeVersion = UObjectModule.GeneratedCodeVersion, VersePath = UObjectModule.VersePath, VerseScope = (UHTVerseScope)Enum.Parse(typeof(UHTVerseScope), UObjectModule.VerseScope.ToString()), HasVerse = UObjectModule.HasVerse, VerseMountPoint = UObjectModule.VerseMountPoint, VersePackageName = UObjectModule.VersePackageName, VerseDirectoryPath = UObjectModule.VerseDirectoryPath, VerseDependencies = VerseDependencies, AlwaysExportStructs = UObjectModule.AlwaysExportStructs, AlwaysExportEnums = UObjectModule.AlwaysExportEnums, AllowUETypesInNamespaces = UObjectModule.AllowUETypesInNamespaces, MinimizeGeneratedIncludes = UObjectModule.MinimizeGeneratedIncludes, })
1150 Объявляет — List<string> UhtPlugins = [];
1151 Если Makefile.EnabledUhtPlugins != null
1153   Перебор — foreach (FileReference UhtPlugin in Makefile.EnabledUhtPlugins)
1155     Вызывает UhtPlugins.Add(UhtPlugin.FullName)
1159 Объявляет — UHTManifest Manifest = new() { TargetName = TargetName, IsGameTarget = Makefile.TargetType != TargetType.Program, RootLocalPath = Unreal.RootDirectory.FullName, ExternalDependenciesFile = DepsFileName.FullName, TargetSettings = Makefile.UHTTargetSettings, Modules = Modules, UhtPlugins = UhtPlugins, };
1170 Возвращает Manifest
```

<a id="sym-23075"></a>

## WriteUHTManifest

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1180 · method

```
WriteUHTManifest(TargetMakefile Makefile, string TargetName, FileReference ModuleInfoFileName, FileReference DepsFileName)
```

AST · строки 1180–1203

```
1183 Объявляет — UHTManifest Manifest = CreateUHTManifest(Makefile, TargetName, DepsFileName);
1184 Вызывает Directory.CreateDirectory(ModuleInfoFileName.Directory.FullName)
1186 Объявляет — int retry = 0;
1187 Цикл с условием — while (true)
1189   Защищённый блок — try
1191     Вызывает System.IO.File.WriteAllText(ModuleInfoFileName.FullName, JsonSerializer.Serialize(Manifest, new JsonSerializerOptions { WriteIndented = true }))
1192     Выходит из ближайшего цикла или switch — break;
1194     Обработчик исключения — catch (IOException) // I have no idea what could cause this. Something is holding on to the file but I can't see what. and it goes away when waiting a little bit
1196       Если retry++ > 5
1198         Выбрасывает исключение — throw;
1200       Вызывает System.Threading.Thread.Sleep(500)
```

<a id="sym-23076"></a>

## GetGeneratedFileNames

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1209 · method

```
GetGeneratedFileNames(UHTModuleInfo mi)
```

AST · строки 1209–1223

```
1211 Объявляет — List<string> outputFiles = [];
1212 Вызывает outputFiles.Add(mi.ModuleName + ".init.gen.cpp")
1213 Вызывает outputFiles.Add(mi.ModuleName + "Classes.h")
1215 Перебор — foreach (FileItem? f in mi.PublicUObjectClassesHeaders.Concat(mi.PublicUObjectHeaders).Concat(mi.InternalUObjectHeaders).Concat(mi.PrivateUObjectHeaders))
1217   Объявляет — string fileName = f.Location.GetFileNameWithoutExtension();
1218   Вызывает outputFiles.Add(fileName + ".generated.h")
1219   Вызывает outputFiles.Add(fileName + ".gen.cpp")
1222 Возвращает outputFiles
```

<a id="sym-23077"></a>

## PrepopulateDirectoryCache

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1230 · method

```
PrepopulateDirectoryCache(List<UHTModuleInfo> moduleInfos)
```

AST · строки 1230–1233

```
1232 Вызывает Parallel2.ForEach(moduleInfos, mi => mi.GeneratedCodeDirectory.PrepopulateCache(GetGeneratedFileNames(mi)))
```

<a id="sym-23078"></a>

## CalculateHash

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1235 · method

```
CalculateHash(UHTModuleInfo mi)
```

AST · строки 1235–1248

```
1237 Объявляет — XxHash128 xx = new();
1238 Объявляет — List<FileItem> files = new(mi.PublicUObjectClassesHeaders.Concat(mi.PublicUObjectHeaders).Concat(mi.InternalUObjectHeaders).Concat(mi.PrivateUObjectHeaders));
1239 Вызывает files.Sort(FileItem.SortByPath)
1240 Перебор — foreach (FileItem file in files)
1242   Вызывает xx.Append(MemoryMarshal.AsBytes(file.FullName.AsSpan()))
1244 Объявляет — byte[] hash16 = xx.GetHashAndReset();
1245 Объявляет — ulong lo = BinaryPrimitives.ReadUInt64LittleEndian(hash16.AsSpan()[..8]);
1246 Объявляет — ulong hi = BinaryPrimitives.ReadUInt64LittleEndian(hash16.AsSpan()[8..]);
1247 Возвращает ((UInt128)hi << 64) | lo
```

<a id="sym-23079"></a>

## TimestampsFile

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1252 · method

```
TimestampsFile(FileReference location)
```

Границы Ctags · строки 1252–1255

```
1254 Записывает в _location значение location
```

<a id="sym-23080"></a>

## Load

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1259 · method

```
Load(ILogger logger)
```

AST · строки 1259–1289

```
1261 Защищённый блок — try
1263   Если FileReference.Exists(_location)
1265     Объявляет — using FileStream stream = FileReference.Open(_location, FileMode.Open);
1266     Объявляет — using BinaryReader reader = new(stream);
1267     Объявляет — uint version = reader.ReadUInt32();
1268     Если version != CurrentVersion
1270       Вызывает logger.LogInformation("UHT timestamps file version mismatch")
1271       Завершает вызов без значения
1274     Объявляет — int moduleCount = reader.ReadInt32();
1275     Цикл — for (int i = 0; i < moduleCount; i++)
1277       Объявляет — string moduleName = reader.ReadString();
1278       Объявляет — ulong hashA = reader.ReadUInt64();
1279       Объявляет — UInt128 hashB = reader.ReadUInt64();
1280       Объявляет — UInt128 hash = (hashB << 64) + hashA;
1281       Объявляет — long lastUpdateUtc = reader.ReadInt64();
1282       Вызывает _modules.Add(moduleName, (hash, lastUpdateUtc))
1286   Обработчик исключения — catch
```

<a id="sym-23081"></a>

## GetModuleInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1291 · method

```
GetModuleInfo(string module, out UInt128 hash, out long lastUpdateUtc)
```

AST · строки 1291–1302

```
1293 Если _modules.TryGetValue(module, out (UInt128 hash, long lastUpdateUtc) entry)
1295   Записывает в hash значение entry.hash
1296   Записывает в lastUpdateUtc значение entry.lastUpdateUtc
1297   Возвращает true
1299 Записывает в hash значение 0
1300 Записывает в lastUpdateUtc значение 0
1301 Возвращает false
```

<a id="sym-23082"></a>

## Update

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1304 · method

```
Update(List<UHTModuleInfo> modules)
```

AST · строки 1304–1311

```
1306 Объявляет — DateTime now = DateTime.UtcNow;
1307 Перебор — foreach (UHTModuleInfo module in modules)
1309   Записывает в _modules[module.ModuleName] значение (CalculateHash(module), now.Ticks)
```

<a id="sym-23083"></a>

## Save

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1313 · method

```
Save()
```

AST · строки 1313–1326

```
1315 Объявляет — using FileStream stream = FileReference.Open(_location, FileMode.Create, FileAccess.Write);
1316 Объявляет — using BinaryWriter writer = new(stream);
1317 Вызывает writer.Write(CurrentVersion)
1318 Вызывает writer.Write(_modules.Count)
1319 Перебор — foreach (KeyValuePair<string, (UInt128 hash, long lastUpdateUtc)> kv in _modules)
1321   Вызывает writer.Write(kv.Key)
1322   Вызывает writer.Write((ulong)kv.Value.hash)
1323   Вызывает writer.Write((ulong)(kv.Value.hash >> 64))
1324   Вызывает writer.Write(kv.Value.lastUpdateUtc)
```

<a id="sym-23084"></a>

## ExecuteHeaderToolIfNecessary

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1336 · method

```
ExecuteHeaderToolIfNecessary(BuildConfiguration BuildConfiguration, FileReference? ProjectFile, TargetMakefile Makefile, string TargetName, ILogger Logger)
```

AST · строки 1336–1548

```
1338 Объявляет — bool runTimestamp = false;
1340 Объявляет — TimestampsFile timestampsFile = new(FileReference.Combine(Makefile.ProjectIntermediateDirectoryNoArch.ParentDirectory!, TargetName + ".uhttimestamps"));
1342 Объявляет — Task runTask = new Task(() => { if (ProgressWriter.bWriteMarkup) { Logger.LogInformation("@progress push 5%"); } using (ProgressWriter Progress = new("Generating code...", false, Logger)) { using ITimelineEvent uhtManifestScope = Timeline.ScopeEvent("UHTManifest"); string RootLocalPath = Unreal.RootDirectory.FullName; // Get the path to the assemblies we care about string UhtAssemblyPath = typeof(UhtSession).Assembly.Location; // Get a composite date/time for critical assemblies being used DateTime CompositeTimestamp = UhtUtilities.GetLatestAssemblyDateTime(Makefile.EnabledUhtPlugins?.Select(x => x.FullName)); bool bUHTNeedsToRun = false; // Check explicit settings passed to UHT - this info is also saved in the manifest but we load just the settings here FileReference UHTSettingsFileName = GetUHTSettingsFileName(Makefile, TargetName); if (!FileReference.Exists(UHTSettingsFileName)) { bUHTNeedsToRun = true; } else { using (BinaryArchiveReader reader = new(UHTSettingsFileName)) { // Note that even if default/omitted values cause the settings to compare equal here, the UHT module version check below // will ensure that we rerun UHT when new properties are added to UHTTargetSettings try { UHTTargetSettings settings = new(reader); if (settings != Makefile.UHTTargetSettings) { bUHTNeedsToRun = true; } } catch (Exception) { bUHTNeedsToRun = true; } } } // ensure the headers are up to date if (BuildConfiguration.bForceHeaderGeneration) { bUHTNeedsToRun = true; } else if (!bUHTNeedsToRun && AreGeneratedCodeFilesOutOfDate(timestampsFile, Makefile.UObjectModules, CompositeTimestamp, Logger)) { bUHTNeedsToRun = true; } // Check we're not using a different version of UHT
					FileReference ModuleInfoFileName = GetUHTModuleInfoFileName(Makefile, TargetName);
					FileReference ToolInfoFile = ModuleInfoFileName.ChangeExtension(".uhtpath");
					if (!bUHTNeedsToRun)
					{
						if (!FileReference.Exists(ToolInfoFile))
						{
							bUHTNeedsToRun = true;
						}
						else if (FileReference.ReadAllText(ToolInfoFile) != UhtAssemblyPath)
						{
							bUHTNeedsToRun = true;
						}
					}

					// Get the file containing dependencies for the generated code
					FileReference ExternalDependenciesFile = GetUHTDepsFileName(ModuleInfoFileName);
					if (AreExternalDependenciesOutOfDate(ExternalDependenciesFile))
					{
						bUHTNeedsToRun = true;
					}

					if (bUHTNeedsToRun)
					{
						Progress.Write(1, 3);

						WriteUHTManifest(Makefile, TargetName, ModuleInfoFileName, ExternalDependenciesFile);
						string ActualTargetName = String.IsNullOrEmpty(TargetName) ? "UE5" : TargetName;
						Logger.LogDebug("Parsing headers for {ActualTargetName}", ActualTargetName);

						// Generate the command line
						List<string> CmdArgs = [
							(ProjectFile != null) ? ProjectFile.FullName : TargetName,
							ModuleInfoFileName.FullName,
							"-WarningsAsErrors",
						];

						if (Unreal.IsEngineInstalled())
						{
							CmdArgs.Add("-installed");
						}

						if (BuildConfiguration.bFailIfGeneratedCodeChanges)
						{
							CmdArgs.Add("-FailIfGeneratedCodeChanges");
						}

						if (Makefile.UHTAdditionalArguments != null)
						{
							foreach (string Arg in Makefile.UHTAdditionalArguments)
							{
								if (Arg[0] == '"' && Arg[^1] == '"') { CmdArgs.Add(Arg[1..^1]); } else { CmdArgs.Add(Arg); } } } CommandLineArguments Arguments = new([.. CmdArgs]); StringBuilder CmdLine = new(); foreach (string Arg in CmdArgs) { CmdLine.AppendArgument(Arg); } uhtManifestScope.Finish(); Logger.LogDebug("  Running Internal UnrealHeaderTool {CmdLine}", CmdLine); using ITimelineEvent uhtExecute = Timeline.ScopeEvent("UHT"); // Run UHT IScope Timer = GlobalTracer.Instance.BuildSpan("Executing UnrealHeaderTool").StartActive(); UnrealHeaderToolMode UHTTool = new(); CompilationResult UHTResult = (CompilationResult)UHTTool.ExecuteAsync(Arguments, Logger).Result; Timer.Span.Finish(); uhtExecute.Dispose(); if (UHTResult != CompilationResult.Succeeded) { // On Linux and Mac, the shell will return 128+signal number exit codes if UHT gets a signal (e.g. crashes or is interrupted) if ((BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Linux || BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac) && (int)(UHTResult) >= 128 ) { // SIGINT is 2, so 128 + SIGINT is 130 UHTResult = ((int)(UHTResult) == 130) ? CompilationResult.Canceled : CompilationResult.CrashOrAssert; } if (BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64 && (int)(UHTResult) < 0) { Logger.LogError("UnrealHeaderTool failed with exit code 0x{Result:X} - check that Unreal Engine prerequisites are installed.", (int)UHTResult); } throw new CompilationResultException(UHTResult); } // Update the tool info file DirectoryReference.CreateDirectory(ToolInfoFile.Directory); FileReference.WriteAllText(ToolInfoFile, UhtAssemblyPath); // Update saved UHT settings using (BinaryArchiveWriter writer = new(UHTSettingsFileName)) { Makefile.UHTTargetSettings.Write(writer); } } else { uhtManifestScope.Finish(); Logger.LogDebug("Generated code is up to date."); } Progress.Write(2, 3); runTimestamp = true; Progress.Write(3, 3); } if (ProgressWriter.bWriteMarkup) { Logger.LogInformation("@progress pop"); } });
1532 Объявляет — Task timestampTask = runTask.ContinueWith((prev) => { if (runTimestamp) { using (GlobalTracer.Instance.BuildSpan("UHTExecution.UpdateTimestamps()").StartActive()) { using ITimelineEvent uhtExecute = Timeline.ScopeEvent("UHTTimestamps"); timestampsFile.Update(Makefile.UObjectModules); timestampsFile.Save(); } } }, TaskScheduler.Current);
1545 Вызывает runTask.Start()
1547 Возвращает (runTask, timestampTask)
```

<a id="sym-23085"></a>

## WaitForExecution

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1555 · method

```
WaitForExecution(Task executionTask, TargetMakefile Makefile)
```

AST · строки 1555–1560

```
1557 Объявляет — using ITimelineEvent uhtManifestScope = Timeline.ScopeEvent("UHTWait");
1558 Вызывает executionTask.Wait()
1559 Вызывает ResetCachedHeaderInfo(Makefile.UObjectModules)
```

<a id="sym-23086"></a>

## ResetCachedHeaderInfo

Source/Programs/UnrealBuildTool/System/UHTExecution.cs, строка 1562 · method

```
ResetCachedHeaderInfo(List<UHTModuleInfo> UObjectModules)
```

AST · строки 1562–1568

```
1564 Перебор — foreach (UHTModuleInfo ModuleInfo in UObjectModules)
1566   Вызывает ModuleInfo.GeneratedCodeDirectory.ResetCachedInfo()
```

<a id="sym-23087"></a>

## UniqueStringRegistry

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 27 · method

```
UniqueStringRegistry()
```

Границы Ctags · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-23088"></a>

## HasString

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 35 · method

```
HasString(string Name)
```

AST · строки 35–38

```
37 Возвращает StringToInstanceMap.ContainsKey(Name)
```

<a id="sym-23089"></a>

## FindOrAddByName

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 44 · method

```
FindOrAddByName(string Name)
```

AST · строки 44–66

```
47 Если !StringToInstanceMap.TryGetValue(Name, out int Instance)
49   Под блокировкой — lock (LockObject)
51     Если !StringToInstanceMap.TryGetValue(Name, out Instance)
54       Объявляет — Dictionary<string, int> NewStringToInstanceMap = new Dictionary<string, int>(StringToInstanceMap, StringComparer.OrdinalIgnoreCase);
57       Записывает в Instance значение StringToInstanceMap.Count
58       Записывает в NewStringToInstanceMap[Name] значение Instance
61       Записывает в StringToInstanceMap значение NewStringToInstanceMap
65 Возвращает Instance
```

<a id="sym-23090"></a>

## GetStringNames

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 72 · method

```
GetStringNames()
```

AST · строки 72–75

```
74 Возвращает StringToInstanceMap.Keys.ToArray()
```

<a id="sym-23091"></a>

## GetStringIds

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 81 · method

```
GetStringIds()
```

AST · строки 81–84

```
83 Возвращает StringToInstanceMap.Values.ToArray()
```

<a id="sym-23092"></a>

## GetStringForId

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 90 · method

```
GetStringForId(int Id)
```

AST · строки 90–93

```
92 Возвращает StringToInstanceMap.First(x => x.Value == Id).Key
```

<a id="sym-23093"></a>

## HasAlias

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 99 · method

```
HasAlias(string Alias)
```

AST · строки 99–102

```
101 Возвращает AliasToStringMap.ContainsKey(Alias)
```

<a id="sym-23094"></a>

## FindExistingAlias

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 108 · method

```
FindExistingAlias(string Alias)
```

AST · строки 108–117

```
110 Объявляет — string? Name;
111 Если !AliasToStringMap.TryGetValue(Alias, out Name) || Name == null
113   Выбрасывает исключение — throw new BuildException($"Alias {Alias} not found");
116 Возвращает FindOrAddByName(Name)
```

<a id="sym-23095"></a>

## FindOrAddAlias

Source/Programs/UnrealBuildTool/System/UniqueStringRegistry.cs, строка 123 · method

```
FindOrAddAlias(string Alias, string OriginalName)
```

AST · строки 123–150

```
125 Объявляет — string? Name;
126 Если !AliasToStringMap.TryGetValue(Alias, out Name)
128   Под блокировкой — lock (LockObject)
131     Объявляет — Dictionary<string, string> NewAliasToStringMap = new Dictionary<string, string>(AliasToStringMap, StringComparer.OrdinalIgnoreCase);
134     Записывает в NewAliasToStringMap[Alias] значение OriginalName
137     Записывает в AliasToStringMap значение NewAliasToStringMap
139   Записывает в Name значение OriginalName
142 Иначе
143   Если Name != OriginalName || Name == null
145     Выбрасывает исключение — throw new BuildException($"{Alias} is already an alias for {Name}. Can't associate with {OriginalName}");
149 Возвращает FindOrAddByName(Name)
```

<a id="sym-23096"></a>

## FileLength

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 32 · method

```
FileLength(FileItem file)
```

AST · строки 32–44

```
38 Если file.Location.ContainsName("Intermediate", 0)
40   Возвращает PlaceholderFileSize
43 Возвращает file.Length
```

<a id="sym-23097"></a>

## FileCollection

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 59 · method

```
FileCollection()
```

Границы Ctags · строки 59–65

```
61 Записывает в Files значение new List<FileItem>()
62 Записывает в VirtualFiles значение new List<FileItem>()
63 Записывает в TotalLength значение 0
64 Записывает в VirtualLength значение 0
```

<a id="sym-23098"></a>

## AddFile

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 67 · method

```
AddFile(FileItem File)
```

AST · строки 67–74

```
69 Вызывает Files.Add(File)
71 Объявляет — long Length = FileLength(File);
72 Обновляет TotalLength операцией += с Length
73 Обновляет VirtualLength операцией += с Length
```

<a id="sym-23099"></a>

## AddVirtualFile

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 83 · method

```
AddVirtualFile(FileItem File)
```

AST · строки 83–87

```
85 Вызывает VirtualFiles.Add(File)
86 Обновляет VirtualLength операцией += с File.Length
```

<a id="sym-23100"></a>

## UnityFileBuilder

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 104 · method

```
UnityFileBuilder(int InSplitLength)
```

Границы Ctags · строки 104–109

```
106 Записывает в UnityFiles значение new List<FileCollection>()
107 Записывает в CurrentCollection значение new FileCollection()
108 Записывает в SplitLength значение InSplitLength
```

<a id="sym-23101"></a>

## AddFile

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 116 · method

```
AddFile(FileItem File)
```

AST · строки 116–127

```
118 Если SplitLength != -1 && FileLength(File) > SplitLength
120   Вызывает EndCurrentUnityFile()
122 Вызывает CurrentCollection.AddFile(File)
123 Если SplitLength != -1 && CurrentCollection.VirtualLength > SplitLength
125   Вызывает EndCurrentUnityFile()
```

<a id="sym-23102"></a>

## AddVirtualFile

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 134 · method

```
AddVirtualFile(FileItem File)
```

AST · строки 134–145

```
136 Если SplitLength != -1 && FileLength(File) > SplitLength
138   Вызывает EndCurrentUnityFile()
140 Вызывает CurrentCollection.AddVirtualFile(File)
141 Если SplitLength != -1 && CurrentCollection.VirtualLength > SplitLength
143   Вызывает EndCurrentUnityFile()
```

<a id="sym-23103"></a>

## EndCurrentUnityFile

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 150 · method

```
EndCurrentUnityFile()
```

AST · строки 150–159

```
152 Если CurrentCollection.Files.Count == 0
154   Завершает вызов без значения
157 Вызывает UnityFiles.Add(CurrentCollection)
158 Записывает в CurrentCollection значение new FileCollection()
```

<a id="sym-23104"></a>

## GetUnityFiles

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 165 · method

```
GetUnityFiles()
```

AST · строки 165–176

```
167 Вызывает EndCurrentUnityFile()
169 Объявляет — List<FileCollection> Result = UnityFiles;
172 Записывает в CurrentCollection значение null!
173 Записывает в UnityFiles значение null!
175 Возвращает Result
```

<a id="sym-23105"></a>

## GenerateUnitySource

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 196 · method

```
GenerateUnitySource( ReadOnlyTargetRules Target, List<FileItem> SourceFiles, List<FileItem> HeaderFiles, CppCompileEnvironment CompileEnvironment, ISourceFileWorkingSet WorkingSet, string BaseName, DirectoryReference IntermediateDirectory, IActionGraphBuilder Graph, Dictionary<FileItem, FileItem> SourceFileToUnityFile, out List<FileItem> NormalFiles, out List<FileItem> AdaptiveFiles, int NumIncludedBytesPerUnitySource)
```

AST · строки 196–350

```
210 Объявляет — List<FileItem> NewSourceFiles = new List<FileItem>();
213 Объявляет — long TotalBytesInSourceFiles = SourceFiles.Sum(F => FileLength(F));
219 Объявляет — bool bForceIntoSingleUnityFile = Target.bStressTestUnity || (TotalBytesInSourceFiles < NumIncludedBytesPerUnitySource * 2 && Target.bUsePCHFiles);
222 Вызывает GetAdaptiveFiles(Target, SourceFiles, HeaderFiles, CompileEnvironment, WorkingSet, IntermediateDirectory, Graph, out NormalFiles, out AdaptiveFiles)
225 Объявляет — List<FileCollection> AllUnityFiles;
231 Объявляет — List<FileItem> SortedSourceFiles = [.. SourceFiles];
232 Вызывает SortedSourceFiles.Sort((A, B) => { // Generated files from UHT need to be first in the list because they implement templated functions that aren't
					// declared in the header but are required to link. If they are placed later in the list, you will see
					// compile errors because the templated function is instantiated but is defined later in the same translation unit
					// which results in 'error C2908: explicit specialization; '*****' has already been instantiated' bool bAIsGenerated = A.AbsolutePath.EndsWith(".gen.cpp", StringComparison.Ordinal) || CompileEnvironment.FileMatchesExtraGeneratedCPPTypes(A.AbsolutePath); bool bBIsGenerated = B.AbsolutePath.EndsWith(".gen.cpp", StringComparison.Ordinal) || CompileEnvironment.FileMatchesExtraGeneratedCPPTypes(B.AbsolutePath); if (bAIsGenerated != bBIsGenerated) { return bAIsGenerated && !bBIsGenerated ? -1 : 1; } // Sort oversized files to the end of the list so they will be placed into their own unity file if (!bForceIntoSingleUnityFile) { bool bAIsOversized = FileLength(A) > NumIncludedBytesPerUnitySource; bool bBIsOversized = FileLength(B) > NumIncludedBytesPerUnitySource; if (bAIsOversized != bBIsOversized) { return !bAIsOversized && bBIsOversized ? -1 : 1; } } return String.Compare(A.AbsolutePath, B.AbsolutePath, StringComparison.OrdinalIgnoreCase); })
259 Объявляет — HashSet<FileItem> AdaptiveFileSet = [.. AdaptiveFiles];
260 Объявляет — UnityFileBuilder SourceUnityFileBuilder = new(bForceIntoSingleUnityFile ? -1 : NumIncludedBytesPerUnitySource);
261 Перебор — foreach (FileItem SourceFile in SortedSourceFiles)
263   Если !bForceIntoSingleUnityFile && SourceFile.AbsolutePath.Contains(".GeneratedWrapper.", StringComparison.InvariantCultureIgnoreCase)
265     Вызывает NewSourceFiles.Add(SourceFile)
269   Если AdaptiveFileSet.Contains(SourceFile)
275     Вызывает SourceUnityFileBuilder.AddVirtualFile(SourceFile)
278   Иначе
280     Вызывает SourceUnityFileBuilder.AddFile(SourceFile)
284 Записывает в AllUnityFiles значение SourceUnityFileBuilder.GetUnityFiles()
289 Объявляет — int CurrentUnityFileCount = 0;
290 Перебор — foreach (FileCollection UnityFile in AllUnityFiles)
292   Операция — ++CurrentUnityFileCount
294   Объявляет — FileItem FirstFile = UnityFile.Files.FirstOrDefault() ?? UnityFile.VirtualFiles.First();
295   Операция — #pragma warning disable CA1308 // Normalize strings to uppercase - File extensions are safe to lowercase under normal usage
296   Объявляет — string UnityExt = FirstFile.Location.GetExtension().ToLowerInvariant();
297   Операция — #pragma warning restore CA1308
298   Объявляет — StringWriter OutputUnitySourceWriter = new();
300   Вызывает OutputUnitySourceWriter.WriteLine($"// This file is automatically generated at compile-time to include some subset of the user-created {UnityExt.Trim('.')} files.")
303   Объявляет — string UnitySourceFileName = AllUnityFiles.Count > 1 ? $"{ModulePrefix}{BaseName}.{CurrentUnityFileCount}{UnityExt}" : $"{ModulePrefix}{BaseName}{UnityExt}";
306   Объявляет — FileReference UnitySourceFilePath = FileReference.Combine(IntermediateDirectory, UnitySourceFileName);
308   Объявляет — HashSet<FileItem> InlinedSourceFilesInUnity = [];
311   Перебор — foreach (FileItem SourceFile in UnityFile.Files)
313     Объявляет — string SourceFileString = SourceFile.AbsolutePath;
314     Если CompileEnvironment.RootPaths.GetVfsOverlayPath(SourceFile.Location, out string? vfsPath)
316       Записывает в SourceFileString значение vfsPath
318     Иначе
318       Если SourceFile.Location.IsUnderDirectory(Unreal.RootDirectory)
320         Записывает в SourceFileString значение SourceFile.Location.MakeRelativeTo(Unreal.EngineSourceDirectory)
322     Вызывает OutputUnitySourceWriter.WriteLine("#include \"{0}\"", SourceFileString.Replace('\\', '/'))
324     Если CompileEnvironment.FileInlineSourceMap.TryGetValue(SourceFile, out HashSet<FileItem>? InlinedFiles)
326       Вызывает InlinedSourceFilesInUnity.UnionWith(InlinedFiles)
328     Вызывает InlinedSourceFilesInUnity.Add(SourceFile)
332   Объявляет — FileItem UnitySourceFile = Graph.CreateIntermediateTextFile(UnitySourceFilePath, OutputUnitySourceWriter.ToString());
333   Вызывает NewSourceFiles.Add(UnitySourceFile)
336   Записывает в CompileEnvironment.FileInlineSourceMap[UnitySourceFile] значение InlinedSourceFilesInUnity
339   Перебор — foreach (FileItem SourceFile in UnityFile.Files)
341     Записывает в SourceFileToUnityFile[SourceFile] значение UnitySourceFile
343   Перебор — foreach (FileItem SourceFile in UnityFile.VirtualFiles)
345     Записывает в SourceFileToUnityFile[SourceFile] значение UnitySourceFile
349 Записывает в NormalFiles значение NewSourceFiles
```

<a id="sym-23106"></a>

## GetAdaptiveFiles

Source/Programs/UnrealBuildTool/System/Unity.cs, строка 352 · method

```
GetAdaptiveFiles( ReadOnlyTargetRules Target, List<FileItem> CPPFiles, List<FileItem> HeaderFiles, CppCompileEnvironment CompileEnvironment, ISourceFileWorkingSet WorkingSet, DirectoryReference IntermediateDirectory, IActionGraphBuilder Graph, out List<FileItem> NormalFiles, out List<FileItem> AdaptiveFiles)
```

AST · строки 352–462

```
363 Записывает в NormalFiles значение new List<FileItem>()
364 Записывает в AdaptiveFiles значение new List<FileItem>()
366 Если !Target.bUseAdaptiveUnityBuild || Target.bStressTestUnity
368   Записывает в NormalFiles значение CPPFiles
369   Завершает вызов без значения
372 Объявляет — HashSet<FileItem> HeaderFilesInWorkingSet = new HashSet<FileItem>(HeaderFiles.Where(WorkingSet.Contains));
376 Объявляет — Dictionary<string, FileItem> NameToHeaderFileInWorkingSet = new Dictionary<string, FileItem>();
377 Объявляет — List<string> DuplicateHeaderNames = new List<string>();
378 Объявляет — HashSet<string> HeaderNames = new HashSet<string>();
379 Перебор — foreach (FileItem HeaderFile in HeaderFiles)
381   Объявляет — string HeaderFileName = HeaderFile.Location.GetFileName();
382   Если !HeaderNames.Add(HeaderFileName)
384     Вызывает DuplicateHeaderNames.Add(HeaderFileName)
386   Иначе
386     Если HeaderFilesInWorkingSet.Contains(HeaderFile)
388       Записывает в NameToHeaderFileInWorkingSet[HeaderFileName] значение HeaderFile
391 Перебор — foreach (string Name in DuplicateHeaderNames)
393   Вызывает NameToHeaderFileInWorkingSet.Remove(Name)
396 Объявляет — HashSet<FileItem> UnhandledHeaderFilesInWorkingSet = new(HeaderFilesInWorkingSet);
399 Перебор — foreach (FileItem CPPFile in CPPFiles)
401   Объявляет — bool bHeaderInWorkingSet = false;
402   Если CPPFile.Name.EndsWith(".gen.cpp", StringComparison.Ordinal)
406   Иначе
406     Если CompileEnvironment.MetadataCache.GetFirstInclude(CPPFile) is string FirstInclude && NameToHeaderFileInWorkingSet.TryGetValue(Path.GetFileName(FirstInclude), out FileItem? HeaderFile)
409       Записывает в bHeaderInWorkingSet значение true
410       Вызывает UnhandledHeaderFilesInWorkingSet.Remove(HeaderFile)
413   Объявляет — bool bAdaptive = (bHeaderInWorkingSet || WorkingSet.Contains(CPPFile)) && !CompileEnvironment.FileMatchesExtraGeneratedCPPTypes(CPPFile.FullName);
414   Объявляет — List<FileItem> Files = bAdaptive ? AdaptiveFiles : NormalFiles;
415   Вызывает Files.Add(CPPFile)
419 Перебор — foreach (FileItem File in AdaptiveFiles)
421   Вызывает Graph.AddFileToWorkingSet(File)
425 Перебор — foreach (FileItem File in HeaderFilesInWorkingSet)
427   Вызывает Graph.AddFileToWorkingSet(File)
431 Если Target.bAdaptiveUnityCompilesHeaderFiles
433   Перебор — foreach (FileItem HeaderFile in UnhandledHeaderFilesInWorkingSet)
436     Если CompileEnvironment.MetadataCache.GetHeaderUnitType(HeaderFile) != HeaderUnitType.Valid
438       Переходит к следующей итерации — continue;
441     Объявляет — StringWriter OutputHeaderCPPWriter = new StringWriter();
442     Вызывает OutputHeaderCPPWriter.WriteLine("// This file is automatically generated at compile-time to include a modified header file.")
443     Вызывает OutputHeaderCPPWriter.WriteLine($"#include \"{HeaderFile.AbsolutePath.Replace('\\', '/')}\"")
445     Объявляет — string HeaderCPPFileName = $"{HeaderFile.Location.GetFileNameWithoutExtension()}.h.cpp";
446     Объявляет — FileReference HeaderCPPFilePath = FileReference.Combine(IntermediateDirectory, HeaderCPPFileName);
448     Вызывает AdaptiveFiles.Add(Graph.CreateIntermediateTextFile(HeaderCPPFilePath, OutputHeaderCPPWriter.ToString()))
452 Объявляет — HashSet<FileItem> CandidateAdaptiveFiles = new HashSet<FileItem>();
453 Вызывает CandidateAdaptiveFiles.UnionWith(CPPFiles)
454 Вызывает CandidateAdaptiveFiles.UnionWith(HeaderFiles)
455 Вызывает CandidateAdaptiveFiles.ExceptWith(AdaptiveFiles)
456 Вызывает CandidateAdaptiveFiles.ExceptWith(HeaderFilesInWorkingSet)
458 Перебор — foreach (FileItem File in CandidateAdaptiveFiles)
460   Вызывает Graph.AddCandidateForWorkingSet(File)
```

<a id="sym-23107"></a>

## ToString

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 509 · method

```
ToString()
```

AST · строки 509–512

```
511 Возвращает String.Format("xmlns:{0}=\"{1}\"", Alias, Url)
```

<a id="sym-23108"></a>

## UPLContext

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 550 · method

```
UPLContext(string inFilename, (string UEArch, string NativeArch) Arch, string PluginDir)
```

Границы Ctags · строки 550–571

```
552 Записывает в Filename значение inFilename
554 Записывает в BoolVariables значение new Dictionary<string, bool>()
555 Записывает в IntVariables значение new Dictionary<string, int>()
556 Записывает в StringVariables значение new Dictionary<string, string>()
557 Записывает в ElementVariables значение new Dictionary<string, XElement>()
559 Если PluginDir == null || String.IsNullOrEmpty(PluginDir)
561   Записывает в PluginDir значение "."
563 Записывает в StringVariables["PluginDir"] значение PluginDir.Replace("\\", "/", StringComparison.Ordinal)
564 Записывает в StringVariables["AbsPluginDir"] значение Path.GetFullPath(PluginDir).Replace("\\", "/", StringComparison.Ordinal)
566 Записывает в StringVariables["UnrealArch"] значение Arch.UEArch
567 Записывает в StringVariables["Architecture"] значение Arch.NativeArch
569 Записывает в bTrace значение false
570 Записывает в bTraceFilename значение false
```

<a id="sym-23109"></a>

## GetLastError

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 644 · method

```
GetLastError()
```

AST · строки 644–644

```
644 Возвращает LastError
```

<a id="sym-23110"></a>

## GetTrace

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 646 · method

```
GetTrace()
```

AST · строки 646–646

```
646 Возвращает bGlobalTrace
```

<a id="sym-23111"></a>

## SetTrace

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 647 · method

```
SetTrace()
```

AST · строки 647–647

```
647 Записывает в bGlobalTrace значение true
```

<a id="sym-23112"></a>

## ClearTrace

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 648 · method

```
ClearTrace()
```

AST · строки 648–648

```
648 Записывает в bGlobalTrace значение false
```

<a id="sym-23113"></a>

## GetTraceFilename

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 649 · method

```
GetTraceFilename()
```

AST · строки 649–649

```
649 Возвращает bGlobalTraceFilename
```

<a id="sym-23114"></a>

## SetTraceFilename

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 650 · method

```
SetTraceFilename()
```

AST · строки 650–650

```
650 Записывает в bGlobalTraceFilename значение true
```

<a id="sym-23115"></a>

## ClearTraceFilename

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 651 · method

```
ClearTraceFilename()
```

AST · строки 651–651

```
651 Записывает в bGlobalTraceFilename значение false
```

<a id="sym-23116"></a>

## GetUPLHash

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 653 · method

```
GetUPLHash()
```

AST · строки 653–656

```
655 Возвращает ContentHash.MD5(XDoc.ToString()).ToString()
```

<a id="sym-23117"></a>

## MergeXML

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 658 · method

```
MergeXML(XDocument MergeDoc, string Filename, string PluginDir, List<(string UEArch, string NativeArch)> Archs)
```

AST · строки 658–703

```
660 Если MergeDoc == null
662   Возвращает false
666 Операция — ContextIndex++
667 Перебор — foreach ((string UEArch, string NativeArch) Arch in Archs)
669   Объявляет — UPLContext Context = new UPLContext(Filename, Arch, PluginDir);
670   Записывает в Contexts[Arch.NativeArch + "_" + ContextIndex] значение Context
674 Перебор — foreach (XElement Element in MergeDoc.Root!.Descendants())
676   Если ((IXmlLineInfo)Element).HasLineInfo()
678     Вызывает Element.Add(new XAttribute("__line", ((IXmlLineInfo)Element).LineNumber))
683 Перебор — foreach (XElement Element in MergeDoc.Root!.Elements())
685   Объявляет — XElement? Parent = XDoc.Root!.Element(Element.Name);
686   Если Parent != null
688     Объявляет — XElement Entry = new XElement("Context", new XAttribute("index", ContextIndex.ToString()));
689     Вызывает Entry.Add(Element.Elements())
690     Вызывает Parent.Add(Entry)
693   Иначе
694     Объявляет — XElement Entry = new XElement("Context", new XAttribute("index", ContextIndex.ToString()));
695     Вызывает Entry.Add(Element.Elements())
696     Объявляет — XElement Base = new XElement(Element.Name);
697     Вызывает Base.Add(Entry)
698     Вызывает XDoc.Root.Add(Base)
702 Возвращает true
```

<a id="sym-23118"></a>

## SaveXML

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 705 · method

```
SaveXML(string Filename)
```

AST · строки 705–708

```
707 Вызывает XDoc?.Save(Filename)
```

<a id="sym-23119"></a>

## DumpContext

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 710 · method

```
DumpContext(UPLContext Context)
```

AST · строки 710–730

```
712 Объявляет — StringBuilder Text = new StringBuilder();
713 Перебор — foreach (KeyValuePair<string, bool> Variable in Context.BoolVariables)
715   Вызывает Text.AppendLine(String.Format("\tbool {0} = {1}", Variable.Key, Variable.Value ? "true" : "false"))
717 Перебор — foreach (KeyValuePair<string, int> Variable in Context.IntVariables)
719   Вызывает Text.AppendLine(String.Format("\tint {0} = {1}", Variable.Key, Variable.Value))
721 Перебор — foreach (KeyValuePair<string, string> Variable in Context.StringVariables)
723   Вызывает Text.AppendLine(String.Format("\tstring {0} = {1}", Variable.Key, Variable.Value))
725 Перебор — foreach (KeyValuePair<string, XElement> Variable in Context.ElementVariables)
727   Вызывает Text.AppendLine(String.Format("\telement {0} = {1}", Variable.Key, Variable.Value))
729 Возвращает Text.ToString()
```

<a id="sym-23120"></a>

## DumpVariables

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 732 · method

```
DumpVariables()
```

AST · строки 732–740

```
734 Объявляет — string Result = "Global Context:\n" + DumpContext(GlobalContext);
735 Перебор — foreach (KeyValuePair<string, UPLContext> Context in Contexts)
737   Обновляет Result операцией += с "Context " + Context.Key + ": " + Context.Value.StringVariables["PluginDir"] + "\n" + DumpContext(Context.Value)
739 Возвращает Result
```

<a id="sym-23121"></a>

## GetCondition

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 742 · method

```
GetCondition(UPLContext Context, XElement Node, string? Condition, out bool Result)
```

AST · строки 742–760

```
744 Записывает в Result значение false
746 Если Condition == null
748   Возвращает false
751 Если !Context.BoolVariables.TryGetValue(Condition, out Result)
753   Если !GlobalContext.BoolVariables.TryGetValue(Condition, out Result)
755     Вызывает Logger.LogWarning("\nMissing condition '{Condition}' in '{Node}' (skipping instruction)", Condition, TraceNodeString(Context, Node))
756     Возвращает false
759 Возвращает true
```

<a id="sym-23122"></a>

## ExpandVariables

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 762 · method

```
ExpandVariables(UPLContext Context, string InputString)
```

AST · строки 762–870

```
764 Объявляет — string Result = InputString;
765 Цикл — for (int Idx = Result.IndexOf("$B(", StringComparison.Ordinal); Idx != -1; Idx = Result.IndexOf("$B(", Idx, StringComparison.Ordinal))
768   Объявляет — int EndIdx = Result.IndexOf(')', Idx + 3);
769   Если EndIdx == -1
771     Выходит из ближайшего цикла или switch — break;
775   Объявляет — string Name = Result.Substring(Idx + 3, EndIdx - (Idx + 3));
778   Объявляет — bool Value;
779   Если !Context.BoolVariables.TryGetValue(Name, out Value)
781     Если !GlobalContext.BoolVariables.TryGetValue(Name, out Value)
783       Записывает в Idx значение EndIdx + 1
784       Переходит к следующей итерации — continue;
789   Записывает в Result значение Result.Substring(0, Idx) + (Value ? "true" : "false") + Result.Substring(EndIdx + 1)
791 Цикл — for (int Idx = Result.IndexOf("$I(", StringComparison.Ordinal); Idx != -1; Idx = Result.IndexOf("$I(", Idx, StringComparison.Ordinal))
794   Объявляет — int EndIdx = Result.IndexOf(')', Idx + 3);
795   Если EndIdx == -1
797     Выходит из ближайшего цикла или switch — break;
801   Объявляет — string Name = Result.Substring(Idx + 3, EndIdx - (Idx + 3));
804   Объявляет — int Value;
805   Если !Context.IntVariables.TryGetValue(Name, out Value)
807     Если !GlobalContext.IntVariables.TryGetValue(Name, out Value)
809       Записывает в Idx значение EndIdx + 1
810       Переходит к следующей итерации — continue;
815   Записывает в Result значение Result.Substring(0, Idx) + Value.ToString() + Result.Substring(EndIdx + 1)
817 Цикл — for (int Idx = Result.IndexOf("$S(", StringComparison.Ordinal); Idx != -1; Idx = Result.IndexOf("$S(", Idx, StringComparison.Ordinal))
820   Объявляет — int EndIdx = Result.IndexOf(')', Idx + 3);
821   Если EndIdx == -1
823     Выходит из ближайшего цикла или switch — break;
827   Объявляет — string Name = Result.Substring(Idx + 3, EndIdx - (Idx + 3));
830   Объявляет — string? Value;
831   Если !Context.StringVariables.TryGetValue(Name, out Value)
833     Если !GlobalContext.StringVariables.TryGetValue(Name, out Value)
835       Записывает в Idx значение EndIdx + 1
836       Переходит к следующей итерации — continue;
841   Записывает в Result значение Result.Substring(0, Idx) + Value + Result.Substring(EndIdx + 1)
843 Цикл — for (int Idx = Result.IndexOf("$E(", StringComparison.Ordinal); Idx != -1; Idx = Result.IndexOf("$E(", Idx, StringComparison.Ordinal))
846   Объявляет — int EndIdx = Result.IndexOf(')', Idx + 3);
847   Если EndIdx == -1
849     Выходит из ближайшего цикла или switch — break;
853   Объявляет — string Name = Result.Substring(Idx + 3, EndIdx - (Idx + 3));
856   Объявляет — XElement? Value;
857   Если !Context.ElementVariables.TryGetValue(Name, out Value)
859     Если !GlobalContext.ElementVariables.TryGetValue(Name, out Value)
861       Записывает в Idx значение EndIdx + 1
862       Переходит к следующей итерации — continue;
867   Записывает в Result значение Result.Substring(0, Idx) + Value + Result.Substring(EndIdx + 1)
869 Возвращает Result
```

<a id="sym-23123"></a>

## TraceNodeString

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 872 · method

```
TraceNodeString(UPLContext Context, XElement Node, bool ShowFilename = true)
```

AST · строки 872–899

```
874 Объявляет — XAttribute? LineAttrib = null;
875 Объявляет — string Result = Node.Name.ToString();
876 Перебор — foreach (XAttribute Attrib in Node.Attributes())
878   Объявляет — string AttribStr = Attrib.ToString();
879   Если AttribStr.StartsWith("__line=", StringComparison.Ordinal)
881     Записывает в LineAttrib значение Attrib
884   Иначе
885     Обновляет Result операцией += с " " + AttribStr
889 Если ShowFilename
891   Обновляет Result операцией += с ", File: " + Context.Filename
893 Если LineAttrib != null
895   Обновляет Result операцией += с ", Line: " + LineAttrib.Value
898 Возвращает Result
```

<a id="sym-23124"></a>

## StringToBool

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 901 · method

```
StringToBool(string? Input)
```

AST · строки 901–913

```
903 Если Input == null
905   Возвращает false
907 Возвращает !( Input.Equals("0", StringComparison.OrdinalIgnoreCase) || Input.Equals("false", StringComparison.OrdinalIgnoreCase) || Input.Equals("off", StringComparison.OrdinalIgnoreCase) || Input.Equals("no", StringComparison.OrdinalIgnoreCase) )
```

<a id="sym-23125"></a>

## StringToInt

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 915 · method

```
StringToInt(UPLContext Context, XElement Node, string? Input)
```

AST · строки 915–922

```
917 Если !Int32.TryParse(Input, out int Result)
919   Вызывает Logger.LogWarning("\nInvalid integer '{Input}' in '{Node}' (defaulting to 0)", Input, TraceNodeString(Context, Node))
921 Возвращает Result
```

<a id="sym-23126"></a>

## GetAttribute

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 925 · method

```
GetAttribute(UPLContext Context, XElement Node, string AttributeName, bool bExpand = true, bool bRequired = true, string? Fallback = null)
```

AST · строки 925–938

```
927 Объявляет — XAttribute? Attribute = Node.Attribute(AttributeName);
928 Если Attribute == null
930   Если bRequired
932     Вызывает Logger.LogWarning("\nMissing attribute '{Attribute}' in '{Node}' (skipping instruction)", AttributeName, TraceNodeString(Context, Node))
934   Возвращает Fallback
936 Объявляет — string Result = Attribute.Value;
937 Возвращает bExpand ? ExpandVariables(Context, Result) : Result
```

<a id="sym-23127"></a>

## GetAttributeWithNamespace

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 941 · method

```
GetAttributeWithNamespace(UPLContext Context, XElement Node, XNamespace Namespace, string AttributeName, bool bExpand = true, bool bRequired = true, string? Fallback = null)
```

AST · строки 941–954

```
943 Объявляет — XAttribute? Attribute = Node.Attribute(Namespace + AttributeName);
944 Если Attribute == null
946   Если bRequired
948     Вызывает Logger.LogWarning("\nMissing attribute '{Attribute}' in '{Node}' (skipping instruction)", AttributeName, TraceNodeString(Context, Node))
950   Возвращает Fallback
952 Объявляет — string Result = Attribute.Value;
953 Возвращает bExpand ? ExpandVariables(Context, Result) : Result
```

<a id="sym-23128"></a>

## GetConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 958 · method

```
GetConfigCacheIni_UPL(string baseIniName)
```

AST · строки 958–968

```
960 Обновляет ConfigCache операцией ??= с new Dictionary<string, ConfigCacheIni_UPL>()
961 Если !ConfigCache.TryGetValue(baseIniName, out ConfigCacheIni_UPL? config)
964   Записывает в config значение ConfigCacheIni_UPL.CreateConfigCacheIni_UPL(TargetPlatform, baseIniName, DirectoryReference.FromFile(ProjectFile), Logger)
965   Вызывает ConfigCache.Add(baseIniName, config)
967 Возвращает config
```

<a id="sym-23129"></a>

## FilesAreDifferent

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 970 · method

```
FilesAreDifferent(string SourceFilename, string DestFilename, ILogger Logger)
```

AST · строки 970–1002

```
973 Объявляет — FileInfo SourceInfo = new FileInfo(SourceFilename);
974 Если !SourceInfo.Exists
976   Вызывает Logger.LogInformation("File {SourceFilename} does not exist", SourceFilename)
977   Возвращает false
981 Объявляет — FileInfo DestInfo = new FileInfo(DestFilename);
982 Если !DestInfo.Exists
984   Возвращает true
988 Если SourceInfo.Length != DestInfo.Length
990   Возвращает true
994 Объявляет — TimeSpan Diff = DestInfo.LastWriteTimeUtc - SourceInfo.LastWriteTimeUtc;
995 Если Diff.TotalSeconds < -1 || Diff.TotalSeconds > 1
997   Возвращает true
1001 Возвращает false
```

<a id="sym-23130"></a>

## CopyFileDirectory

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1004 · method

```
CopyFileDirectory(string SourceDir, string DestDir, ILogger Logger, bool bForce = false)
```

AST · строки 1004–1040

```
1006 Если !Directory.Exists(SourceDir)
1008   Завершает вызов без значения
1011 Объявляет — string[] Files = Directory.GetFiles(SourceDir, "*.*", SearchOption.AllDirectories);
1012 Перебор — foreach (string Filename in Files)
1015   Объявляет — string DestFilename = Path.Combine(DestDir, Utils.MakePathRelativeTo(Filename, SourceDir));
1017   Если bForce || FilesAreDifferent(Filename, DestFilename, Logger)
1019     Если File.Exists(DestFilename)
1021       Вызывает File.SetAttributes(DestFilename, FileAttributes.Normal)
1022       Вызывает File.Delete(DestFilename)
1026     Объявляет — string DestSubdir = Path.GetDirectoryName(DestFilename)!;
1027     Если !Directory.Exists(DestSubdir)
1029       Вызывает Directory.CreateDirectory(DestSubdir)
1032     Вызывает File.Copy(Filename, DestFilename)
1035     Объявляет — FileInfo DestFileInfo = new FileInfo(DestFilename);
1036     Обновляет DestFileInfo.Attributes операцией &= с ~FileAttributes.ReadOnly
1037     Вызывает File.SetLastWriteTimeUtc(DestFilename, File.GetLastWriteTimeUtc(Filename))
```

<a id="sym-23131"></a>

## DeleteFiles

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1042 · method

```
DeleteFiles(string Filespec, bool Recursive, ILogger Logger)
```

AST · строки 1042–1059

```
1044 Объявляет — string BaseDir = Path.GetDirectoryName(Filespec)!;
1045 Объявляет — string Mask = Path.GetFileName(Filespec);
1047 Если !Directory.Exists(BaseDir)
1049   Завершает вызов без значения
1052 Объявляет — string[] Files = Directory.GetFiles(BaseDir, Mask, Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly);
1053 Перебор — foreach (string Filename in Files)
1055   Вызывает File.SetAttributes(Filename, FileAttributes.Normal)
1056   Вызывает File.Delete(Filename)
1057   Вызывает Logger.LogInformation("\nDeleted file {Filename}", Filename)
```

<a id="sym-23132"></a>

## TrimNamespaceAliasFromName

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1061 · method

```
TrimNamespaceAliasFromName(ref string Name)
```

AST · строки 1061–1079

```
1063 Объявляет — int Index = Name.IndexOf(':', StringComparison.Ordinal);
1064 Если Index >= 0
1066   Объявляет — XNamespace? Namespace;
1067   Объявляет — string NamespaceAlias = Name.Substring(0, Index);
1068   Если !XMLNameSpaceAliases.TryGetValue(NamespaceAlias, out Namespace)
1070     Записывает в Namespace значение XMLDefaultNameSpace
1072   Записывает в Name значение Name.Substring(Index + 1)
1073   Возвращает Namespace
1076 Иначе
1077   Возвращает null
```

<a id="sym-23133"></a>

## AddAttribute

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1080 · method

```
AddAttribute(XElement Element, string Name, string Value)
```

AST · строки 1080–1093

```
1082 Объявляет — XNamespace? XMLNameSpace = TrimNamespaceAliasFromName(ref Name);
1083 Объявляет — XAttribute? Attribute = Element.Attribute(XMLNameSpace != null? XMLNameSpace + Name : Name);
1085 Если Attribute != null
1087   Вызывает Attribute.SetValue(Value)
1090 Иначе
1091   Вызывает Element.Add(new XAttribute(XMLNameSpace != null ? XMLNameSpace + Name : Name, Value))
```

<a id="sym-23134"></a>

## RemoveAttribute

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1095 · method

```
RemoveAttribute(XElement Element, string Name)
```

AST · строки 1095–1101

```
1097 Объявляет — XNamespace? XMLNameSpace = TrimNamespaceAliasFromName(ref Name);
1098 Объявляет — XAttribute? Attribute = Element.Attribute(XMLNameSpace != null ? XMLNameSpace + Name : Name);
1100 Вызывает Attribute?.Remove()
```

<a id="sym-23135"></a>

## AddElements

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1103 · method

```
AddElements(XElement Target, XElement Source)
```

AST · строки 1103–1115

```
1105 Если Source.HasElements
1107   Перебор — foreach (XElement Index in Source.Elements())
1111     Вызывает Target.Add(Index)
```

<a id="sym-23136"></a>

## ProcessPluginNode

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1117 · method

```
ProcessPluginNode(string Architecture, string NodeName, string Input)
```

AST · строки 1117–1120

```
1119 Возвращает ProcessPluginNode(Architecture, NodeName, Input, ref XMLDummy)
```

<a id="sym-23137"></a>

## ProcessPluginNode

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 1122 · method

```
ProcessPluginNode(string Architecture, string NodeName, string Input, ref XDocument XMLWork)
```

AST · строки 1122–2649

```
1125 Объявляет — Stack<XElement> ExecutionStack = new Stack<XElement>();
1126 Объявляет — XElement? StartNode = XDoc.Root!.Element(NodeName);
1127 Если StartNode != null
1129   Перебор — foreach (XElement Instruction in StartNode.Elements().Reverse())
1131     Вызывает ExecutionStack.Push(Instruction)
1135 Если ExecutionStack.Count == 0
1137   Возвращает Input
1140 Объявляет — Stack<UPLContext> ContextStack = new Stack<UPLContext>();
1141 Объявляет — UPLContext CurrentContext = GlobalContext;
1144 Записывает в GlobalContext.StringVariables["Output"] значение Input
1146 Объявляет — Stack<XElement> ElementStack = new Stack<XElement>();
1147 Объявляет — XElement CurrentElement = XMLWork.Elements().First();
1150 Цикл с условием — while (ExecutionStack.Count > 0)
1152   Объявляет — XElement Node = ExecutionStack.Pop();
1153   Если bGlobalTrace || CurrentContext.bTrace
1155     Вызывает Logger.LogInformation("Execute: '{Node}'", TraceNodeString(CurrentContext, Node, bGlobalTraceFilename || CurrentContext.bTraceFilename))
1157   Выбор ветви — switch (Node.Name.ToString())
1158     Операция — { case "trace": { string? TraceFilename = GetAttribute(CurrentContext, Node, "filename"); if (TraceFilename != null) { CurrentContext.bTraceFilename = StringToBool(TraceFilename); } string? Enable = GetAttribute(CurrentContext, Node, "enable"); if (Enable != null) { CurrentContext.bTrace = StringToBool(Enable); if (!bGlobalTrace && CurrentContext.bTrace) { Logger.LogInformation("Context: '{Context}' using Architecture='{Arch}', NodeName='{NodeName}', Input='{Input}'", CurrentContext.StringVariables["PluginDir"], Architecture, NodeName, Input); } } } break; case "dumpvars": { if (!bGlobalTrace && !CurrentContext.bTrace) { Logger.LogInformation("Context: '{Context}' using Architecture='{Arch}', NodeName='{NodeName}', Input='{Input}'", CurrentContext.StringVariables["PluginDir"], Architecture, NodeName, Input); } Logger.LogInformation("Variables:\n{Variables}", DumpContext(CurrentContext)); } break; case "Context": { ContextStack.Push(CurrentContext); string? index = GetAttribute(CurrentContext, Node, "index"); CurrentContext = Contexts[Architecture + "_" + index]; ExecutionStack.Push(new XElement("PopContext")); foreach (XElement instruction in Node.Elements().Reverse()) { ExecutionStack.Push(instruction); } if (bGlobalTrace || CurrentContext.bTrace) { Logger.LogInformation("Context: '{Context}' using Architecture='{Arch}', NodeName='{NodeName}', Input='{Input}'", CurrentContext.StringVariables["PluginDir"], Architecture, NodeName, Input); } } break; case "PopContext": { CurrentContext = ContextStack.Pop(); } break; case "PopElement": { CurrentElement = ElementStack.Pop(); } break; case "isArch": { string? arch = GetAttribute(CurrentContext, Node, "arch"); if (arch != null && arch.Equals(Architecture, StringComparison.Ordinal)) { foreach (XElement instruction in Node.Elements().Reverse()) { ExecutionStack.Push(instruction); } } } break; case "isDistribution": { if (GetCondition(CurrentContext, Node, "Distribution", out bool Result)) { if (Result) { foreach (XElement Instruction in Node.Elements().Reverse()) { ExecutionStack.Push(Instruction); } } } } break; case "if": { bool Result; if (GetCondition(CurrentContext, Node, GetAttribute(CurrentContext, Node, "condition"), out Result)) { XElement? ResultNode = Node.Element(Result ? "true" : "false"); if (ResultNode != null) { foreach (XElement Instruction in ResultNode.Elements().Reverse()) { ExecutionStack.Push(Instruction); } } } } break; case "while": { bool Result; if (GetCondition(CurrentContext, Node, GetAttribute(CurrentContext, Node, "condition"), out Result)) { if (Result) { IEnumerable<XElement> ResultNode = Node.Elements(); if (ResultNode != null) { ExecutionStack.Push(Node); foreach (XElement Instruction in ResultNode.Reverse()) { ExecutionStack.Push(Instruction); } } } } } break; case "return": { while (ExecutionStack.Count > 0) { ExecutionStack.Pop(); } } break; case "break": { // remove up to while (or acts like a return if outside by removing everything) while (ExecutionStack.Count > 0) { Node = ExecutionStack.Pop(); if (Node.Name.ToString().Equals("while", StringComparison.Ordinal)) { break; } } } break; case "continue": { // remove up to while (or acts like a return if outside by removing everything) while (ExecutionStack.Count > 0) { Node = ExecutionStack.Pop(); if (Node.Name.ToString().Equals("while", StringComparison.Ordinal)) { ExecutionStack.Push(Node); break; } } } break; case "log": { string? Text = GetAttribute(CurrentContext, Node, "text"); if (Text != null) { Logger.LogInformation("{Message}", Text); } } break; case "loopElements": { string? Tag = GetAttribute(CurrentContext, Node, "tag"); ElementStack.Push(CurrentElement); ExecutionStack.Push(new XElement("PopElement")); IEnumerable<XElement> WorkList = (Tag == "$") ? CurrentElement.Elements().Reverse() : CurrentElement.Descendants(Tag).Reverse(); foreach (XElement WorkNode in WorkList) { foreach (XElement Instruction in Node.Elements().Reverse()) { ExecutionStack.Push(Instruction); } ElementStack.Push(WorkNode); ExecutionStack.Push(new XElement("PopElement")); } } break; case "addAttribute": { string? Tag = GetAttribute(CurrentContext, Node, "tag"); string? Name = GetAttribute(CurrentContext, Node, "name"); string? Value = GetAttribute(CurrentContext, Node, "value"); if (Tag != null && Name != null && Value != null) { if (Tag.StartsWith('$')) { XElement? Target = CurrentElement; if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { Logger.LogWarning("Missing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } AddAttribute(Target!, Name, Value); } else { if (CurrentElement.Name.ToString().Equals(Tag, StringComparison.Ordinal)) { AddAttribute(CurrentElement, Name, Value); } foreach (XElement WorkNode in CurrentElement.Descendants(Tag)) { AddAttribute(WorkNode, Name, Value); } } } } break; case "removeAttribute": { string? Tag = GetAttribute(CurrentContext, Node, "tag"); string? Name = GetAttribute(CurrentContext, Node, "name"); if (Tag != null && Name != null) { if (Tag.StartsWith('$')) { XElement? Target = CurrentElement; if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { Logger.LogInformation("\nMissing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } RemoveAttribute(Target, Name); } else { if (CurrentElement.Name.ToString().Equals(Tag, StringComparison.Ordinal)) { RemoveAttribute(CurrentElement, Name); } foreach (XElement WorkNode in CurrentElement.Descendants(Tag)) { RemoveAttribute(WorkNode, Name); } } } } break; case "addPermission": { string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name"); if (Name != null) { // make sure it isn't already added
								bool bFound = false;
								foreach (XElement Element in XMLWork.Descendants("uses-permission"))
								{
									XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name");
									if (Attribute != null)
									{
										if (Attribute.Value == Name)
										{
											bFound = true;
											break;
										}
									}
								}

								// add it if not found
								if (!bFound)
								{
									// Get the attributes and apply any variable expansion needed
									List<XAttribute> AttributeList = Node.Attributes().ToList();
									foreach (XAttribute Attribute in AttributeList)
									{
										string NewValue = ExpandVariables(CurrentContext, Attribute.Value);
										Attribute.SetValue(NewValue);
									}

									XMLWork.Element("manifest")?.Add(new XElement("uses-permission", AttributeList));
								}
							}
						}
						break;

					case "removePermission":
						{
							string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name");
							if (Name != null)
							{
								foreach (XElement Element in XMLWork.Descendants("uses-permission"))
								{
									XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name");
									if (Attribute != null)
									{
										if (Attribute.Value == Name)
										{
											Element.Remove();
											break;
										}
									}
								}
							}
						}
						break;

					case "addFeature":
						{
							string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name");
							if (Name != null)
							{
								// make sure it isn't already added bool bFound = false; foreach (XElement Element in XMLWork.Descendants("uses-feature")) { XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name"); if (Attribute != null) { if (Attribute.Value == Name) { bFound = true; break; } } } // add it if not found if (!bFound) { // Get the attributes and apply any variable expansion needed List<XAttribute> AttributeList = Node.Attributes().ToList(); foreach (XAttribute Attribute in AttributeList) { string NewValue = ExpandVariables(CurrentContext, Attribute.Value); Attribute.SetValue(NewValue); } XMLWork.Element("manifest")?.Add(new XElement("uses-feature", AttributeList)); } } } break; case "removeFeature": { string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name"); if (Name != null) { foreach (XElement Element in XMLWork.Descendants("uses-feature")) { XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name"); if (Attribute != null) { if (Attribute.Value == Name) { Element.Remove(); break; } } } } } break; case "addLibrary": { string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name"); if (Name != null) { // make sure it isn't already added
								bool bFound = false;
								foreach (XElement Element in XMLWork.Descendants("uses-library"))
								{
									XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name");
									if (Attribute != null)
									{
										if (Attribute.Value == Name)
										{
											bFound = true;
											break;
										}
									}
								}

								// add it if not found
								if (!bFound)
								{
									// Get the attributes and apply any variable expansion needed
									List<XAttribute> AttributeList = Node.Attributes().ToList();
									foreach (XAttribute Attribute in AttributeList)
									{
										string NewValue = ExpandVariables(CurrentContext, Attribute.Value);
										Attribute.SetValue(NewValue);
									}

									XMLWork.Element("manifest")?.Element("application")?.Add(new XElement("uses-library", AttributeList));
								}
							}
						}
						break;

					case "removeLibrary":
						{
							string? Name = GetAttributeWithNamespace(CurrentContext, Node, XMLDefaultNameSpace, "name");
							if (Name != null)
							{
								foreach (XElement Element in XMLWork.Descendants("uses-library"))
								{
									XAttribute? Attribute = Element.Attribute(XMLDefaultNameSpace + "name");
									if (Attribute != null)
									{
										if (Attribute.Value == Name)
										{
											Element.Remove();
											break;
										}
									}
								}
							}
						}
						break;

					case "removeElement":
						{
							string? Tag = GetAttribute(CurrentContext, Node, "tag");
							bool bOnce = StringToBool(GetAttribute(CurrentContext, Node, "once", true, false));
							if (Tag != null)
							{
								if (Tag == "$")
								{
									XElement Parent = CurrentElement.Parent!;
									CurrentElement.Remove();
									CurrentElement = Parent;
								}
								else
								{
									// use a list since Remove() may modify it
									foreach (XElement Element in XMLWork.Descendants(Tag).ToList())
									{
										Element.Remove();
										if (bOnce)
										{
											break;
										}
									}
								}
							}
						}
						break;

					case "addElement":
						{
							string? Tag = GetAttribute(CurrentContext, Node, "tag");
							string? Name = GetAttribute(CurrentContext, Node, "name");
							bool bOnce = StringToBool(GetAttribute(CurrentContext, Node, "once", true, false));
							if (Tag != null && Name != null)
							{
								XElement? Element;
								if (!CurrentContext.ElementVariables.TryGetValue(Name, out Element))
								{
									if (!GlobalContext.ElementVariables.TryGetValue(Name, out Element))
									{
										Logger.LogWarning("Missing element variable '{Name}' in '{Node}' (skipping instruction)", Name, TraceNodeString(CurrentContext, Node));
										continue;
									}
								}
								if (Tag.StartsWith('$'))
								{
									XElement? Target = CurrentElement;
									if (Tag.Length > 1)
									{
										if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target))
										{
											if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target))
											{
												Logger.LogWarning("Missing element variable '{Name}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node));
												continue;
											}
										}
									}
									Target.Add(new XElement(Element));
								}
								else
								{
									if (CurrentElement.Name.ToString().Equals(Tag, StringComparison.Ordinal))
									{
										CurrentElement.Add(new XElement(Element));
									}

									// make sure we don't recurse forever if Tag is in Element List<XElement> AddSet = new List<XElement>(); foreach (XElement WorkNode in CurrentElement.Descendants(Tag)) { AddSet.Add(WorkNode); if (bOnce) { break; } } foreach (XElement WorkNode in AddSet) { WorkNode.Add(new XElement(Element)); } } } } break; case "addElements": { string? Tag = GetAttribute(CurrentContext, Node, "tag"); bool bOnce = StringToBool(GetAttribute(CurrentContext, Node, "once", true, false)); if (Tag != null) { if (Tag.StartsWith('$')) { XElement? Target = CurrentElement; if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Target)) { Logger.LogWarning("Missing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } AddElements(Target, Node); } else { if (CurrentElement.Name.ToString().Equals(Tag, StringComparison.Ordinal)) { AddElements(CurrentElement, Node); } // make sure we don't recurse forever if Tag is in Node
									List<XElement> AddSet = new List<XElement>();
									foreach (XElement WorkNode in CurrentElement.Descendants(Tag))
									{
										AddSet.Add(WorkNode);
										if (bOnce)
										{
											break;
										}
									}
									foreach (XElement WorkNode in AddSet)
									{
										AddElements(WorkNode, Node);
									}
								}
							}
						}
						break;

					case "insert":
						{
							if (Node.HasElements)
							{
								foreach (XElement Element in Node.Elements())
								{
									string Value = Element.ToString().Replace(" " + XMLRootDefinition + " ", "", StringComparison.Ordinal);
									GlobalContext.StringVariables["Output"] += Value + "\n";
								}
							}
							else
							{
								string Value = Node.Value.ToString();

								// trim trailing tabs
								int Index = Value.Length;
								while (Index > 0 && Value[Index - 1] == '\t')
								{
									Index--;
								}
								if (Index < Value.Length)
								{
									Value = Value.Substring(0, Index);
								}

								// trim leading newlines
								Index = 0;
								while (Index < Value.Length && Value[Index] == '\n')
								{
									Index++;
								}

								if (Index < Value.Length)
								{
									GlobalContext.StringVariables["Output"] += Value.Substring(Index);
								}
							}
						}
						break;

					case "insertNewline":
						GlobalContext.StringVariables["Output"] += "\n";
						break;

					case "insertValue":
						{
							string? Value = GetAttribute(CurrentContext, Node, "value");
							if (Value != null)
							{
								GlobalContext.StringVariables["Output"] += Value;
							}
						}
						break;

					case "replace":
						{
							string? Find = GetAttribute(CurrentContext, Node, "find");
							string? With = GetAttribute(CurrentContext, Node, "with");
							if (Find != null && With != null)
							{
								GlobalContext.StringVariables["Output"] = GlobalContext.StringVariables["Output"].Replace(Find, With, StringComparison.Ordinal);
							}
						}
						break;

					case "copyFile":
						{
							string? Src = GetAttribute(CurrentContext, Node, "src");
							string? Dst = GetAttribute(CurrentContext, Node, "dst");
							bool bForce = StringToBool(GetAttribute(CurrentContext, Node, "force", true, false, "true"));
							if (Src != null && Dst != null)
							{
								if (File.Exists(Src))
								{
									// check to see if newer than last time we copied
									if (bForce || FilesAreDifferent(Src, Dst, Logger))
									{
										if (File.Exists(Dst))
										{
											File.SetAttributes(Dst, FileAttributes.Normal);
											File.Delete(Dst);
										}
										Directory.CreateDirectory(Path.GetDirectoryName(Dst)!);
										File.Copy(Src, Dst, true);
										Logger.LogInformation("File {Src} copied to {Dst}", Src, Dst);

										// remove any read only flags and keep timestamp
										FileInfo DestFileInfo = new FileInfo(Dst);
										DestFileInfo.Attributes &= ~FileAttributes.ReadOnly;
										File.SetLastWriteTimeUtc(Dst, File.GetLastWriteTimeUtc(Src));
									}
								}
								else
								{
									Logger.LogInformation("File {Src} does not exist, not copied!", Src);
								}
							}
						}
						break;

					case "copyDir":
						{
							string? Src = GetAttribute(CurrentContext, Node, "src");
							string? Dst = GetAttribute(CurrentContext, Node, "dst");
							bool bForce = StringToBool(GetAttribute(CurrentContext, Node, "force", true, false, "true"));
							if (Src != null && Dst != null)
							{
								CopyFileDirectory(Src, Dst, Logger, bForce);
								Logger.LogInformation("\nDirectory {Src} copied to {Dst} ({Force})", Src, Dst, bForce);
							}
						}
						break;

					case "deleteFiles":
						{
							string? Filespec = GetAttribute(CurrentContext, Node, "filespec");
							bool bRecursive = StringToBool(GetAttribute(CurrentContext, Node, "recursive", true, false, "false"));
							if (Filespec != null)
							{
								if (Filespec.Contains(':', StringComparison.Ordinal) || Filespec.Contains("..", StringComparison.Ordinal))
								{
									Logger.LogInformation("\nFilespec {FileSpec} not allowed; ignored.", Filespec);
								}
								else
								{
									// force relative to BuildDir (and only from global context so someone doesn't try to be clever) DeleteFiles(Path.Combine(GlobalContext.StringVariables["BuildDir"], Filespec), bRecursive, Logger); } } } break; case "loadLibrary": { string? Name = GetAttribute(CurrentContext, Node, "name"); string? FailMsg = GetAttribute(CurrentContext, Node, "failmsg", true, false); if (Name != null) { string Work = "\t\ttry\n" + "\t\t{\n" + "\t\t\tSystem.loadLibrary(\"" + Name + "\");\n" + "\t\t}\n" + "\t\tcatch (java.lang.UnsatisfiedLinkError e)\n" + "\t\t{\n"; if (FailMsg != null) { Work += "\t\t\tLog.debug(e.toString());\n"; Work += "\t\t\tLog.debug(\"" + FailMsg + "\");\n"; } GlobalContext.StringVariables["Output"] += Work + "\t\t}\n"; } } break; case "setBool": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, "false"); if (Result != null) { CurrentContext.BoolVariables[Result] = StringToBool(Value); } } break; case "setBoolEnvVarDefined": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Value = GetAttribute(CurrentContext, Node, "value"); if (Result != null) { CurrentContext.BoolVariables[Result] = (Value != null && Environment.ExpandEnvironmentVariables(Value).Length > 0); } } break; case "setBoolFrom": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, "false"); if (Result != null) { Value = ExpandVariables(CurrentContext, "$B(" + Value + ")"); CurrentContext.BoolVariables[Result] = StringToBool(Value); } } break; case "setBoolFromProperty": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, "false"); if (Result != null && Ini != null && Section != null && Property != null) { bool Value = StringToBool(DefaultVal); ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { if (!ConfigIni.GetBool(Section, Property, out Value)) { Value = StringToBool(DefaultVal); } } CurrentContext.BoolVariables[Result] = Value; } } break; case "setBoolFromPropertyContains": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, "false"); string Contains = GetAttribute(CurrentContext, Node, "contains", true, true, ""); if (Result != null && Ini != null && Section != null && Property != null) { bool Value = StringToBool(DefaultVal); ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { List<string>? StringList; if (ConfigIni.GetArray(Section, Property, out StringList)) { Value = false; foreach (string Entry in StringList) { if (Entry.Equals(Contains, StringComparison.Ordinal)) { Value = true; break; } } } } CurrentContext.BoolVariables[Result] = Value; } } break; case "setBoolContains": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Find = GetAttribute(CurrentContext, Node, "find", true, false, ""); if (Result != null) { CurrentContext.BoolVariables[Result] = Source.Contains(Find, StringComparison.Ordinal); } } break; case "setBoolStartsWith": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Find = GetAttribute(CurrentContext, Node, "find", true, false, ""); if (Result != null) { CurrentContext.BoolVariables[Result] = Source.StartsWith(Find, StringComparison.Ordinal); } } break; case "setBoolEndsWith": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Find = GetAttribute(CurrentContext, Node, "find", true, false, ""); if (Result != null) { CurrentContext.BoolVariables[Result] = Source.EndsWith(Find, StringComparison.Ordinal); } } break; case "setBoolNot": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, "false"); if (Result != null) { CurrentContext.BoolVariables[Result] = !StringToBool(Source); } } break; case "setBoolAnd": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "false"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "false"); if (Result != null) { CurrentContext.BoolVariables[Result] = StringToBool(Arg1) && StringToBool(Arg2); } } break; case "setBoolOr": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "false"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "false"); if (Result != null) { CurrentContext.BoolVariables[Result] = StringToBool(Arg1) || StringToBool(Arg2); } } break; case "setBoolIsEqual": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, ""); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, ""); if (Result != null) { CurrentContext.BoolVariables[Result] = Arg1.Equals(Arg2, StringComparison.Ordinal); } } break; case "setBoolIsLess": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false); string? Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false); if (Result != null) { CurrentContext.BoolVariables[Result] = (StringToInt(CurrentContext, Node, Arg1) < StringToInt(CurrentContext, Node, Arg2)); } } break; case "setBoolIsLessEqual": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false); string? Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false); if (Result != null) { CurrentContext.BoolVariables[Result] = (StringToInt(CurrentContext, Node, Arg1) <= StringToInt(CurrentContext, Node, Arg2)); } } break; case "setBoolIsGreater": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false); string? Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false); if (Result != null) { CurrentContext.BoolVariables[Result] = (StringToInt(CurrentContext, Node, Arg1) > StringToInt(CurrentContext, Node, Arg2)); } } break; case "setBoolIsGreaterEqual": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false); string? Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false); if (Result != null) { CurrentContext.BoolVariables[Result] = (StringToInt(CurrentContext, Node, Arg1) >= StringToInt(CurrentContext, Node, Arg2)); } } break; case "setBoolFileExists": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? FilePath = GetAttribute(CurrentContext, Node, "file"); if (Result != null && FilePath != null) { CurrentContext.BoolVariables[Result] = File.Exists(FilePath); } } break; case "setInt": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, "0"); if (Result != null) { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Value); } } break; case "setIntFrom": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, "0"); if (Result != null) { Value = ExpandVariables(CurrentContext, "$I(" + Value + ")"); CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Value); } } break; case "setIntFromProperty": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, "0"); if (Result != null && Ini != null && Section != null && Property != null) { int DefaultInt = StringToInt(CurrentContext, Node, DefaultVal); int Value = DefaultInt; ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { if (!ConfigIni.GetInt32(Section, Property, out Value)) { Value = DefaultInt; } } CurrentContext.IntVariables[Result] = Value; } } break; case "setIntFromPropertyArrayNum": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); if (Result != null && Ini != null && Section != null && Property != null) { int Value = 0; ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { List<string>? StringList; if (ConfigIni.GetArray(Section, Property, out StringList)) { Value = StringList.Count; } } CurrentContext.IntVariables[Result] = Value; } } break; case "setIntAdd": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "0"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "0"); if (Result != null) { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Arg1) + StringToInt(CurrentContext, Node, Arg2); } } break; case "setIntSubtract": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "0"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "0"); if (Result != null) { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Arg1) - StringToInt(CurrentContext, Node, Arg2); } } break; case "setIntMultiply": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "1"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "1"); if (Result != null) { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Arg1) * StringToInt(CurrentContext, Node, Arg2); } } break; case "setIntDivide": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, "1"); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, "1"); if (Result != null) { int Denominator = StringToInt(CurrentContext, Node, Arg2); if (Denominator == 0) { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Arg1); } else { CurrentContext.IntVariables[Result] = StringToInt(CurrentContext, Node, Arg1) / Denominator; } } } break; case "setIntLength": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); if (Result != null) { CurrentContext.IntVariables[Result] = Source.Length; } } break; case "setIntFindString": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Find = GetAttribute(CurrentContext, Node, "find", true, false, ""); if (Result != null) { CurrentContext.IntVariables[Result] = Source.IndexOf(Find, StringComparison.Ordinal); } } break; case "setString": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, ""); if (Result != null) { if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringFrom": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Value = GetAttribute(CurrentContext, Node, "value", true, false, "0"); if (Result != null) { Value = ExpandVariables(CurrentContext, "$S(" + Value + ")"); CurrentContext.StringVariables[Result] = Value; } } break; case "setStringFromEnvVar": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Value = GetAttribute(CurrentContext, Node, "value"); if (Result != null && Value != null) { CurrentContext.StringVariables[Result] = Environment.ExpandEnvironmentVariables(Value); } } break; case "setStringFromTag": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Tag = GetAttribute(CurrentContext, Node, "tag", true, false, "$"); if (Result != null) { XElement? Element = CurrentElement; if (Tag.StartsWith('$')) { if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { Logger.LogWarning("Missing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } } CurrentContext.StringVariables[Result] = Element.Name.ToString(); } } break; case "setStringFromAttribute": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Tag = GetAttribute(CurrentContext, Node, "tag"); string? Name = GetAttribute(CurrentContext, Node, "name"); if (Result != null && Tag != null && Name != null) { XElement? Element = CurrentElement; if (Tag.StartsWith('$')) { if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { Logger.LogWarning("Missing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } } XNamespace? XMLNameSpace = TrimNamespaceAliasFromName(ref Name); XAttribute? Attribute = Element.Attribute(XMLNameSpace != null ? XMLNameSpace + Name : Name); CurrentContext.StringVariables[Result] = (Attribute != null) ? Attribute.Value : ""; } } break; case "setStringFromTagText": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Tag = GetAttribute(CurrentContext, Node, "tag", true, false, "$"); if (Result != null) { XElement? Element = CurrentElement; if (Tag.StartsWith('$')) { if (Tag.Length > 1) { if (!CurrentContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { if (!GlobalContext.ElementVariables.TryGetValue(Tag.Substring(1), out Element)) { Logger.LogWarning("Missing element variable '{Tag}' in '{Node}' (skipping instruction)", Tag, TraceNodeString(CurrentContext, Node)); continue; } } } } if (Element.Value == null) { Logger.LogWarning("Expected text in element '{Element}' in '{Node}' but found none (skipping instruction)", Element.Name.ToString(), TraceNodeString(CurrentContext, Node)); continue; } CurrentContext.StringVariables[Result] = Element.Value; } } break; case "setStringFromProperty": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, ""); if (Result != null && Ini != null && Section != null && Property != null) { string Value = DefaultVal; ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { if (!ConfigIni.GetString(Section, Property, out Value)) { // If the string was not found in the config, Value will have been set to an empty string // Set it back to the DefaultVal Value = DefaultVal; } } if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringFromPropertyArray": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Ini = GetAttribute(CurrentContext, Node, "ini"); string? Section = GetAttribute(CurrentContext, Node, "section"); string? Property = GetAttribute(CurrentContext, Node, "property"); string? IndexStr = GetAttribute(CurrentContext, Node, "index", true); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, ""); if (Result != null && Ini != null && Section != null && Property != null && IndexStr != null) { string Value = DefaultVal; ConfigCacheIni_UPL ConfigIni = GetConfigCacheIni_UPL(Ini); if (ConfigIni != null) { List<string>? StringList; if (ConfigIni.GetArray(Section, Property, out StringList)) { int Index = StringToInt(CurrentContext, Node, IndexStr); if (Index >= 0 && Index < StringList.Count) { Value = StringList.ElementAt(Index); } } } if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringAdd": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Arg1 = GetAttribute(CurrentContext, Node, "arg1", true, false, ""); string Arg2 = GetAttribute(CurrentContext, Node, "arg2", true, false, ""); if (Result != null) { string Value = Arg1 + Arg2; if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringSubstring": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Start = GetAttribute(CurrentContext, Node, "start", true, false, "0"); string Length = GetAttribute(CurrentContext, Node, "length", true, false, "0"); if (Result != null && Source != null) { int Index = StringToInt(CurrentContext, Node, Start); int Count = StringToInt(CurrentContext, Node, Length); Index = (Index < 0) ? 0 : (Index > Source.Length) ? Source.Length : Index; Count = (Index + Count > Source.Length) ? Source.Length - Index : Count; string Value = Source.Substring(Index, Count); if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringSubstringAfterFind": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string Find = GetAttribute(CurrentContext, Node, "find", true, false, ""); string Length = GetAttribute(CurrentContext, Node, "length", true, false, "-1"); string DefaultVal = GetAttribute(CurrentContext, Node, "default", true, false, ""); if (Result != null) { string Value = DefaultVal; int Index = Source.IndexOf(Find, StringComparison.Ordinal); if (Index != -1) { Index += Find.Length; int Count = StringToInt(CurrentContext, Node, Length); Count = Count == -1 || (Index + Count > Source.Length) ? Source.Length - Index : Count; Value = Source.Substring(Index, Count); } if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringReplace": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); string? Find = GetAttribute(CurrentContext, Node, "find"); string With = GetAttribute(CurrentContext, Node, "with", true, false, ""); if (Result != null && Find != null) { string Value = Source.Replace(Find, With, StringComparison.Ordinal); if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringToLower": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); if (Result != null) { #pragma warning disable CA1308 // Normalize strings to uppercase - specifically implementing a method of lowercasing a string string Value = Source.ToLowerInvariant(); #pragma warning restore CA1308 if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setStringToUpper": { string? Result = GetAttribute(CurrentContext, Node, "result"); string Source = GetAttribute(CurrentContext, Node, "source", true, false, ""); if (Result != null) { string Value = Source.ToUpperInvariant(); if (Result == "Output") { GlobalContext.StringVariables["Output"] = Value; } else { CurrentContext.StringVariables[Result] = Value; } } } break; case "setElement": { string? Result = GetAttribute(CurrentContext, Node, "result"); string? Value = GetAttribute(CurrentContext, Node, "value", true, false); string? Text = GetAttribute(CurrentContext, Node, "text", true, false); string? Parse = GetAttribute(CurrentContext, Node, "xml", true, false); if (Result != null) { if (Value != null) { XNamespace? XMLNameSpace = TrimNamespaceAliasFromName(ref Value); XElement NewElement = new XElement(XMLNameSpace != null ? XMLNameSpace + Value : Value); if (Text != null) { NewElement.Value = Text; } CurrentContext.ElementVariables[Result] = NewElement; } else if (Parse != null) { try { CurrentContext.ElementVariables[Result] = XElement.Parse(Parse); } catch (Exception e) { Logger.LogError(e, "XML parsing {Parse} failed! {Ex} (skipping instruction)", Parse, e); } } } } break; default: Logger.LogWarning("Unknown command: {Name}", Node.Name); break; }
2648 Возвращает GlobalContext.StringVariables["Output"]
```

<a id="sym-23138"></a>

## Init

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2651 · method

```
Init(IEnumerable<string> Architectures, bool bDistribution, string EngineDirectory, string BuildDirectory, string ProjectDirectory, string Configuration, bool bIsEmbedded, bool bPerArchBuildDir = false, Dictionary<string, string>? ArchRemapping = null)
```

AST · строки 2651–2717

```
2654 Записывает в GlobalContext.BoolVariables["Distribution"] значение bDistribution
2655 Записывает в GlobalContext.BoolVariables["IsEmbedded"] значение bIsEmbedded
2656 Записывает в GlobalContext.StringVariables["Configuration"] значение Configuration
2658 Записывает в GlobalContext.StringVariables["EngineDir"] значение EngineDirectory.Replace("\\", "/", StringComparison.Ordinal)
2659 Записывает в GlobalContext.StringVariables["BuildDir"] значение BuildDirectory.Replace("\\", "/", StringComparison.Ordinal)
2660 Записывает в GlobalContext.StringVariables["ProjectDir"] значение ProjectDirectory.Replace("\\", "/", StringComparison.Ordinal)
2662 Объявляет — ReadOnlyBuildVersion Version = ReadOnlyBuildVersion.Current;
2663 Записывает в GlobalContext.IntVariables["EngineMajorVersion"] значение Version.MajorVersion
2664 Записывает в GlobalContext.IntVariables["EngineMinorVersion"] значение Version.MinorVersion
2665 Записывает в GlobalContext.IntVariables["EnginePatchVersion"] значение Version.PatchVersion
2666 Записывает в GlobalContext.IntVariables["EngineChangelist"] значение Version.Changelist
2667 Записывает в GlobalContext.StringVariables["EngineVersion"] значение Version.MajorVersion.ToString() + "." + Version.MinorVersion.ToString() + "." + Version.PatchVersion.ToString()
2668 Записывает в GlobalContext.StringVariables["EngineBranchName"] значение Version.BranchName ?? ""
2670 Если GlobalContext.StringVariables["EngineDir"].Length < 1
2672   Записывает в GlobalContext.StringVariables["EngineDir"] значение "./"
2674 Если GlobalContext.StringVariables["BuildDir"].Length < 1
2676   Записывает в GlobalContext.StringVariables["BuildDir"] значение "./"
2678 Если GlobalContext.StringVariables["ProjectDir"].Length < 1
2680   Записывает в GlobalContext.StringVariables["ProjectDir"] значение "./"
2683 Записывает в GlobalContext.StringVariables["AbsEngineDir"] значение Path.GetFullPath(GlobalContext.StringVariables["EngineDir"]).Replace("\\", "/", StringComparison.Ordinal)
2684 Записывает в GlobalContext.StringVariables["AbsBuildDir"] значение Path.GetFullPath(GlobalContext.StringVariables["BuildDir"]).Replace("\\", "/", StringComparison.Ordinal)
2685 Записывает в GlobalContext.StringVariables["AbsProjectDir"] значение Path.GetFullPath(GlobalContext.StringVariables["ProjectDir"]).Replace("\\", "/", StringComparison.Ordinal)
2687 Перебор — foreach (string Arch in Architectures)
2689   Если bPerArchBuildDir
2691     Объявляет — string ActiveArch = Arch;
2692     Если ArchRemapping != null && ArchRemapping.ContainsKey(ActiveArch)
2694       Записывает в ActiveArch значение ArchRemapping[ActiveArch]
2696     Объявляет — string ArchBuildDirectory = Path.Combine(GlobalContext.StringVariables["BuildDir"], ActiveArch.Replace("-", "_", StringComparison.Ordinal));
2697     Объявляет — string ArchBuildDir = ArchBuildDirectory.Replace("\\", "/", StringComparison.Ordinal);
2698     Объявляет — string ArchAbsBuildDir = Path.GetFullPath(ArchBuildDir).Replace("\\", "/", StringComparison.Ordinal);
2701     Цикл — for (int Index = 1; Index <= ContextIndex; Index++)
2703       Объявляет — UPLContext ArchContext = Contexts[Arch + "_" + Index];
2704       Записывает в ArchContext.StringVariables["BuildDir"] значение ArchBuildDir
2705       Записывает в ArchContext.StringVariables["AbsBuildDir"] значение ArchAbsBuildDir
2709   Вызывает Logger.LogInformation("UPL Init: {Arch}", Arch)
2710   Вызывает ProcessPluginNode(Arch, "init", "")
2713 Если bGlobalTrace
2715   Вызывает Logger.LogInformation("\nVariables:\n{Variables}", DumpVariables())
```

<a id="sym-23139"></a>

## SetGlobalContextVariable

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2719 · method

```
SetGlobalContextVariable(string VariableName, bool Value)
```

AST · строки 2719–2725

```
2721 Если VariableName != null
2723   Записывает в GlobalContext.BoolVariables[VariableName] значение Value
```

<a id="sym-23140"></a>

## SetGlobalContextVariable

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2727 · method

```
SetGlobalContextVariable(string VariableName, int Value)
```

AST · строки 2727–2733

```
2729 Если VariableName != null
2731   Записывает в GlobalContext.IntVariables[VariableName] значение Value
```

<a id="sym-23141"></a>

## SetGlobalContextVariable

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2735 · method

```
SetGlobalContextVariable(string VariableName, string Value)
```

AST · строки 2735–2741

```
2737 Если VariableName != null && Value != null
2739   Записывает в GlobalContext.StringVariables[VariableName] значение Value
```

<a id="sym-23142"></a>

## IniParsingException

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2754 · method

```
IniParsingException(string Message)
```

Границы Ctags · строки 2754–2756

```
2756 Пустое тело функции.
```

<a id="sym-23143"></a>

## IniParsingException

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2757 · method

```
IniParsingException(string Format, params object[] Args)
```

Границы Ctags · строки 2757–2759

```
2759 Пустое тело функции.
```

<a id="sym-23144"></a>

## CreateConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2788 · method

```
CreateConfigCacheIni_UPL(UnrealTargetPlatform Platform, string BaseIniName, DirectoryReference? ProjectDirectory, ILogger Logger, DirectoryReference? EngineDirectory = null)
```

AST · строки 2788–2802

```
2790 Если EngineDirectory == null
2792   Записывает в EngineDirectory значение Unreal.EngineDirectory
2796 Объявляет — string Key = ConfigHierarchy.GetIniPlatformName(Platform) + BaseIniName + EngineDirectory.FullName + (ProjectDirectory != null ? ProjectDirectory.FullName : "");
2797 Если !IniCache.ContainsKey(Key)
2799   Вызывает IniCache.Add(Key, new ConfigCacheIni_UPL(Platform, BaseIniName, ProjectDirectory, Logger))
2801 Возвращает IniCache[Key]
```

<a id="sym-23145"></a>

## IniValues

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2809 · method

```
IniValues()
```

Границы Ctags · строки 2809–2811

```
2810 Пустое тело функции.
```

<a id="sym-23146"></a>

## IniValues

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2812 · method

```
IniValues(IniValues Other)
```

Границы Ctags · строки 2812–2815

```
2814 Пустое тело функции.
```

<a id="sym-23147"></a>

## ToString

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2816 · method

```
ToString()
```

AST · строки 2816–2819

```
2818 Возвращает String.Join(",", ToArray())
```

<a id="sym-23148"></a>

## IniSection

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2827 · method

```
IniSection()
```

Границы Ctags · строки 2827–2829

```
2829 Пустое тело функции.
```

<a id="sym-23149"></a>

## IniSection

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2830 · method

```
IniSection(IniSection Other)
```

Границы Ctags · строки 2830–2837

```
2833 Перебор — foreach (KeyValuePair<string, IniValues> Pair in Other)
2835   Вызывает Add(Pair.Key, new IniValues(Pair.Value))
```

<a id="sym-23150"></a>

## ToString

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2838 · method

```
ToString()
```

AST · строки 2838–2841

```
2840 Возвращает "IniSection"
```

<a id="sym-23151"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2854 · method

```
ConfigCacheIni_UPL()
```

Границы Ctags · строки 2854–2857

```
2856 Записывает в Sections значение new Dictionary<string, IniSection>(StringComparer.InvariantCultureIgnoreCase)
```

<a id="sym-23152"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2864 · method

```
ConfigCacheIni_UPL(FileReference Filename, ILogger Logger)
```

Границы Ctags · строки 2864–2868

```
2866 Записывает в bIsMergingConfigs значение false
2867 Вызывает ParseIniFile(Filename, Logger)
```

<a id="sym-23153"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2876 · method

```
ConfigCacheIni_UPL(string BaseIniName, string? ProjectDirectory, ILogger Logger)
```

Границы Ctags · строки 2876–2879

```
2878 Пустое тело функции.
```

<a id="sym-23154"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2887 · method

```
ConfigCacheIni_UPL(string BaseIniName, DirectoryReference ProjectDirectory, ILogger Logger)
```

Границы Ctags · строки 2887–2890

```
2889 Пустое тело функции.
```

<a id="sym-23155"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2899 · method

```
ConfigCacheIni_UPL(UnrealTargetPlatform Platform, string BaseIniName, string? ProjectDirectory, ILogger Logger)
```

Границы Ctags · строки 2899–2902

```
2901 Пустое тело функции.
```

<a id="sym-23156"></a>

## ConfigCacheIni_UPL

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2911 · method

```
ConfigCacheIni_UPL(UnrealTargetPlatform Platform, string BaseIniName, DirectoryReference? ProjectDirectory, ILogger Logger)
```

Границы Ctags · строки 2911–2922

```
2913 Записывает в bIsMergingConfigs значение true
2915 Перебор — foreach (FileReference IniFileName in EnumerateConfigFileLocations(Platform, BaseIniName, ProjectDirectory))
2917   Если FileReference.Exists(IniFileName)
2919     Вызывает ParseIniFile(IniFileName, Logger)
```

<a id="sym-23157"></a>

## FindSection

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2929 · method

```
FindSection(string SectionName)
```

AST · строки 2929–2934

```
2931 Объявляет — IniSection? Section;
2932 Вызывает Sections.TryGetValue(SectionName, out Section)
2933 Возвращает Section
```

<a id="sym-23158"></a>

## GetList

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2939 · method

```
GetList(string SectionName, string Key, [NotNullWhen(true)] out IniValues? Value)
```

AST · строки 2939–2955

```
2941 Записывает в Value значение null
2943 Объявляет — IniSection? Section = FindSection(SectionName);
2944 Если Section == null
2946   Возвращает false
2949 Если Section.TryGetValue(Key, out Value) && Value != null
2951   Возвращает true
2954 Возвращает false
```

<a id="sym-23159"></a>

## GetArray

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2964 · method

```
GetArray(string SectionName, string Key, [NotNullWhen(true)] out List<string>? Value)
```

AST · строки 2964–2973

```
2966 Записывает в Value значение null
2967 Если GetList(SectionName, Key, out IniValues? ValueList) && ValueList != null
2969   Записывает в Value значение new List<string>(ValueList)
2970   Возвращает true
2972 Возвращает false
```

<a id="sym-23160"></a>

## GetString

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 2982 · method

```
GetString(string SectionName, string Key, out string Value)
```

AST · строки 2982–2997

```
2984 Записывает в Value значение String.Empty
2985 Объявляет — IniValues? ValueList;
2986 Объявляет — bool Result = GetList(SectionName, Key, out ValueList);
2987 Если Result && ValueList != null && ValueList.Count > 0
2989   Записывает в Value значение ValueList[0]
2990   Записывает в Result значение true
2993 Иначе
2994   Записывает в Result значение false
2996 Возвращает Result
```

<a id="sym-23161"></a>

## GetBool

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3006 · method

```
GetBool(string SectionName, string Key, out bool Value)
```

AST · строки 3006–3029

```
3008 Записывает в Value значение false
3009 Объявляет — string TextValue;
3010 Объявляет — bool Result = GetString(SectionName, Key, out TextValue);
3011 Если Result
3014   Если String.Equals(TextValue, "true", StringComparison.OrdinalIgnoreCase) || String.Equals(TextValue, "1", StringComparison.Ordinal)
3016     Записывает в Value значение true
3018   Иначе
3018     Если String.Equals(TextValue, "false", StringComparison.OrdinalIgnoreCase) || String.Equals(TextValue, "0", StringComparison.Ordinal)
3020       Записывает в Value значение false
3023     Иначе
3025       Записывает в Result значение false
3028 Возвращает Result
```

<a id="sym-23162"></a>

## GetInt32

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3038 · method

```
GetInt32(string SectionName, string Key, out int Value)
```

AST · строки 3038–3048

```
3040 Записывает в Value значение 0
3041 Объявляет — string TextValue;
3042 Объявляет — bool Result = GetString(SectionName, Key, out TextValue);
3043 Если Result
3045   Записывает в Result значение Int32.TryParse(TextValue, out Value)
3047 Возвращает Result
```

<a id="sym-23163"></a>

## GetGUID

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3057 · method

```
GetGUID(string SectionName, string Key, out Guid Value)
```

AST · строки 3057–3095

```
3059 Записывает в Value значение Guid.Empty
3060 Объявляет — string TextValue;
3061 Объявляет — bool Result = GetString(SectionName, Key, out TextValue);
3062 Если Result
3064   Объявляет — string HexString = "";
3065   Если TextValue.Contains("A=", StringComparison.Ordinal) && TextValue.Contains("B=", StringComparison.Ordinal) && TextValue.Contains("C=", StringComparison.Ordinal) && TextValue.Contains("D=", StringComparison.Ordinal)
3067     Объявляет — char[] Separators = new char[] { '(', ')', '=', ',', ' ', 'A', 'B', 'C', 'D' };
3068     Объявляет — string[] ComponentValues = TextValue.Split(Separators, StringSplitOptions.RemoveEmptyEntries);
3069     Если ComponentValues.Length == 4
3071       Цикл — for (int ComponentIndex = 0; ComponentIndex < 4; ComponentIndex++)
3073         Объявляет — int IntegerValue;
3074         Обновляет Result операцией &= с Int32.TryParse(ComponentValues[ComponentIndex], out IntegerValue)
3075         Обновляет HexString операцией += с IntegerValue.ToString("X8")
3080   Иначе
3081     Записывает в HexString значение TextValue
3084   Защищённый блок — try
3086     Записывает в Value значение Guid.ParseExact(HexString, "N")
3087     Записывает в Result значение true
3089     Обработчик исключения — catch (Exception)
3091       Записывает в Result значение false
3094 Возвращает Result
```

<a id="sym-23164"></a>

## GetSingle

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3104 · method

```
GetSingle(string SectionName, string Key, out float Value)
```

AST · строки 3104–3114

```
3106 Записывает в Value значение 0.0f
3107 Объявляет — string TextValue;
3108 Объявляет — bool Result = GetString(SectionName, Key, out TextValue);
3109 Если Result
3111   Записывает в Result значение Single.TryParse(TextValue, out Value)
3113 Возвращает Result
```

<a id="sym-23165"></a>

## GetDouble

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3123 · method

```
GetDouble(string SectionName, string Key, out double Value)
```

AST · строки 3123–3133

```
3125 Записывает в Value значение 0.0
3126 Объявляет — string TextValue;
3127 Объявляет — bool Result = GetString(SectionName, Key, out TextValue);
3128 Если Result
3130   Записывает в Result значение Double.TryParse(TextValue, out Value)
3132 Возвращает Result
```

<a id="sym-23166"></a>

## ExtractPath

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3135 · method

```
ExtractPath(string Source, out string Path)
```

AST · строки 3135–3151

```
3137 Объявляет — int start = Source.IndexOf('"', StringComparison.Ordinal);
3138 Объявляет — int end = Source.LastIndexOf('"');
3139 Если start != 1 && end != -1 && start < end
3141   Операция — ++start
3142   Записывает в Path значение Source.Substring(start, end - start)
3143   Возвращает true
3146 Иначе
3147   Записывает в Path значение ""
3150 Возвращает false
```

<a id="sym-23167"></a>

## GetPath

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3153 · method

```
GetPath(string SectionName, string Key, out string Value)
```

AST · строки 3153–3166

```
3155 Объявляет — string temp;
3156 Если GetString(SectionName, Key, out temp)
3158   Возвращает ExtractPath(temp, out Value)
3161 Иначе
3162   Записывает в Value значение ""
3165 Возвращает false
```

<a id="sym-23168"></a>

## GetActionForLine

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3182 · method

```
GetActionForLine(ref string Line)
```

AST · строки 3182–3204

```
3184 Если String.IsNullOrEmpty(Line) || Line.StartsWith(';') || Line.StartsWith("//", StringComparison.Ordinal)
3186   Возвращает ParseAction.None
3188 Иначе
3188   Если Line.StartsWith('-')
3190     Записывает в Line значение Line.Substring(1).TrimStart()
3191     Возвращает ParseAction.Remove
3193   Иначе
3193     Если Line.StartsWith('+')
3195       Записывает в Line значение Line.Substring(1).TrimStart()
3196       Возвращает ParseAction.Add
3199     Иначе
3202       Возвращает (bIsMergingConfigs) ? ParseAction.New : ParseAction.Add
```

<a id="sym-23169"></a>

## ParseIniFile

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3209 · method

```
ParseIniFile(FileReference Filename, ILogger Logger)
```

AST · строки 3209–3326

```
3211 Объявляет — string[]? IniLines = null;
3212 Объявляет — List<Command>? Commands = null;
3213 Если !FileCache.ContainsKey(Filename.FullName)
3215   Защищённый блок — try
3217     Записывает в IniLines значение File.ReadAllLines(Filename.FullName)
3218     Записывает в Commands значение new List<Command>()
3219     Вызывает FileCache.Add(Filename.FullName, Commands)
3221     Обработчик исключения — catch (Exception ex)
3223       Вызывает Logger.LogInformation("Error reading ini file: {Filename} Exception: {Ex}", Filename, ex.Message)
3227 Иначе
3228   Записывает в Commands значение FileCache[Filename.FullName]
3230 Если IniLines != null && Commands != null
3232   Объявляет — IniSection? CurrentSection = null;
3235   Объявляет — int LineIndex = 1;
3236   Объявляет — bool bMultiLine = false;
3237   Объявляет — string SingleValue = "";
3238   Объявляет — string Key = "";
3239   Объявляет — ParseAction LastAction = ParseAction.None;
3242   Перебор — foreach (string Line in IniLines)
3244     Объявляет — string TrimmedLine = Line.Trim();
3246     Объявляет — bool bWasMultiLine = bMultiLine;
3247     Записывает в bMultiLine значение TrimmedLine.EndsWith('\\')
3248     Если bMultiLine
3250       Записывает в TrimmedLine значение TrimmedLine.Substring(0, TrimmedLine.Length - 1).TrimEnd()
3252     Если !bWasMultiLine
3254       Если TrimmedLine.StartsWith('[')
3256         Записывает в CurrentSection значение FindOrAddSection(TrimmedLine, Filename, LineIndex)
3257         Записывает в LastAction значение ParseAction.None
3258         Если CurrentSection != null
3260           Объявляет — SectionCommand Command = new SectionCommand();
3261           Записывает в Command.Filename значение Filename
3262           Записывает в Command.LineIndex значение LineIndex
3263           Записывает в Command.TrimmedLine значение TrimmedLine
3264           Вызывает Commands.Add(Command)
3268       Иначе
3269         Если LastAction != ParseAction.None
3271           Выбрасывает исключение — throw new IniParsingException("Parsing new key/value pair when the previous one has not yet been processed ({0}, {1}) in {2}, line {3}: {4}", Key, SingleValue, Filename, LineIndex, TrimmedLine);
3274         Записывает в LastAction значение GetActionForLine(ref TrimmedLine)
3275         Если LastAction != ParseAction.None
3281           Вызывает ParseKeyValuePair(TrimmedLine, Filename, LineIndex, out Key, out SingleValue)
3285     Если bWasMultiLine
3287       Обновляет SingleValue операцией += с TrimmedLine
3289     Если !bMultiLine && LastAction != ParseAction.None && CurrentSection != null
3291       Вызывает ProcessKeyValuePair(CurrentSection, Key, SingleValue, LastAction)
3292       Объявляет — KeyValueCommand Command = new KeyValueCommand();
3293       Записывает в Command.Key значение Key
3294       Записывает в Command.Value значение SingleValue
3295       Записывает в Command.LastAction значение LastAction
3296       Вызывает Commands.Add(Command)
3297       Записывает в LastAction значение ParseAction.None
3298       Записывает в SingleValue значение ""
3299       Записывает в Key значение ""
3301     Иначе
3301       Если CurrentSection == null
3303         Записывает в LastAction значение ParseAction.None
3305     Операция — LineIndex++
3308 Иначе
3308   Если Commands != null
3310     Объявляет — IniSection? CurrentSection = null;
3313     Цикл — for (int Idx = 0; Idx < Commands.Count; ++Idx)
3315       Объявляет — Command Command = Commands[Idx];
3316       Если Command is SectionCommand SectionCommand
3318         Записывает в CurrentSection значение FindOrAddSection(SectionCommand.TrimmedLine!, SectionCommand.Filename!, SectionCommand.LineIndex)
3320       Иначе
3320         Если Command is KeyValueCommand KeyValueCommand
3322           Вызывает ProcessKeyValuePair(CurrentSection!, KeyValueCommand.Key!, KeyValueCommand.Value!, KeyValueCommand.LastAction)
```

<a id="sym-23170"></a>

## ParseKeyValuePair

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3331 · method

```
ParseKeyValuePair(string TrimmedLine, FileReference Filename, int LineIndex, out string Key, out string Value)
```

AST · строки 3331–3354

```
3333 Объявляет — int AssignIndex = TrimmedLine.IndexOf('=', StringComparison.Ordinal);
3334 Если AssignIndex < 0
3336   Выбрасывает исключение — throw new IniParsingException("Failed to find value when parsing {0}, line {1}: {2}", Filename, LineIndex, TrimmedLine);
3338 Записывает в Key значение TrimmedLine.Substring(0, AssignIndex).Trim()
3339 Если String.IsNullOrEmpty(Key)
3341   Выбрасывает исключение — throw new IniParsingException("Empty key when parsing {0}, line {1}: {2}", Filename, LineIndex, TrimmedLine);
3343 Записывает в Value значение TrimmedLine.Substring(AssignIndex + 1).Trim()
3344 Если Value.StartsWith('\"')
3347   Объявляет — int QuoteEnd = Value.LastIndexOf('\"');
3348   Если QuoteEnd == 0
3350     Выбрасывает исключение — throw new IniParsingException("Mismatched quotes when parsing {0}, line {1}: {2}", Filename, LineIndex, TrimmedLine);
3352   Записывает в Value значение Value.Substring(1, Value.Length - 2)
```

<a id="sym-23171"></a>

## ProcessKeyValuePair

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3359 · method

```
ProcessKeyValuePair(IniSection CurrentSection, string Key, string SingleValue, ParseAction Action)
```

AST · строки 3359–3401

```
3361 Выбор ветви — switch (Action)
3362   Операция — { case ParseAction.New: { // New/replace IniValues? Value; if (CurrentSection.TryGetValue(Key, out Value) == false) { Value = new IniValues(); CurrentSection.Add(Key, Value); } Value.Clear(); Value.Add(SingleValue); } break; case ParseAction.Add: { IniValues? Value; if (CurrentSection.TryGetValue(Key, out Value) == false) { Value = new IniValues(); CurrentSection.Add(Key, Value); } Value.Add(SingleValue); } break; case ParseAction.Remove: { IniValues? Value; if (CurrentSection.TryGetValue(Key, out Value)) { int ExistingIndex = Value.FindIndex(X => (String.Equals(SingleValue, X, StringComparison.OrdinalIgnoreCase))); if (ExistingIndex >= 0) { Value.RemoveAt(ExistingIndex); } } } break; }
```

<a id="sym-23172"></a>

## FindOrAddSection

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3406 · method

```
FindOrAddSection(string TrimmedLine, FileReference Filename, int LineIndex)
```

AST · строки 3406–3429

```
3408 Объявляет — int SectionEndIndex = TrimmedLine.IndexOf(']', StringComparison.Ordinal);
3409 Если SectionEndIndex < 1
3411   Выбрасывает исключение — throw new IniParsingException("Mismatched brackets when parsing section name in {0}, line {1}: {2}", Filename, LineIndex, TrimmedLine);
3415 Объявляет — string SectionName = TrimmedLine.Substring(1, SectionEndIndex - 1);
3416 Если String.IsNullOrEmpty(SectionName)
3418   Выбрасывает исключение — throw new IniParsingException("Empty section name when parsing {0}, line {1}: {2}", Filename, LineIndex, TrimmedLine);
3421 Объявляет — IniSection? CurrentSection;
3422 Если Sections.TryGetValue(SectionName, out CurrentSection) == false
3424   Записывает в CurrentSection значение new IniSection()
3425   Вызывает Sections.Add(SectionName, CurrentSection)
3427 Возвращает CurrentSection
```

<a id="sym-23173"></a>

## EnumerateConfigFileLocations

Source/Programs/UnrealBuildTool/System/UnrealPluginLanguage.cs, строка 3440 · method

```
EnumerateConfigFileLocations(UnrealTargetPlatform Platform, string BaseIniName, DirectoryReference? ProjectDirectory)
```

AST · строки 3440–3444

```
3442 Объявляет — ConfigHierarchyType Type = Enum.Parse<ConfigHierarchyType>(BaseIniName, ignoreCase: true);
3443 Возвращает ConfigHierarchy.EnumerateConfigFileLocations(Type, ProjectDirectory, Platform, CustomConfig: String.Empty, IncludePluginsForTargetType: null)
```

<a id="sym-23174"></a>

## ParseCommandLineFlag

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 31 · method

```
ParseCommandLineFlag(string[] Arguments, string FlagName, out int ArgumentIndex)
```

AST · строки 31–43

```
34 Цикл — for (ArgumentIndex = 0; ArgumentIndex < Arguments.Length; ArgumentIndex++)
36   Объявляет — string Argument = Arguments[ArgumentIndex].ToUpperInvariant();
37   Если Argument == FlagName.ToUpperInvariant()
39     Возвращает true
42 Возвращает false
```

<a id="sym-23175"></a>

## ResolveEnvironmentVariable

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 55 · method

```
ResolveEnvironmentVariable(string InString)
```

AST · строки 55–85

```
57 Объявляет — string Result = InString;
60 Объявляет — Match M = EnvironmentVariableRegex.Match(InString);
63 Цикл с условием — while (M.Success)
66   Объявляет — string EnvironmentVariable = M.ToString();
67   Если EnvironmentVariable.StartsWith('$') && EnvironmentVariable.EndsWith(')')
69     Записывает в EnvironmentVariable значение EnvironmentVariable.Substring(1, EnvironmentVariable.Length - 2).Replace("(", "", StringComparison.Ordinal)
72   Если EnvironmentVariable.StartsWith('%') && EnvironmentVariable.EndsWith('%')
74     Записывает в EnvironmentVariable значение EnvironmentVariable.Substring(1, EnvironmentVariable.Length - 2)
78   Записывает в Result значение Result.Replace(M.ToString(), Environment.GetEnvironmentVariable(EnvironmentVariable), StringComparison.Ordinal)
81   Записывает в M значение M.NextMatch()
84 Возвращает Result
```

<a id="sym-23176"></a>

## ExpandVariables

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 95 · method

```
ExpandVariables(string InputString, Dictionary<string, string>? AdditionalVariables = null, bool bUseAdditionalVariablesOnly = false)
```

AST · строки 95–129

```
97 Объявляет — string Result = InputString;
98 Цикл — for (int Idx = Result.IndexOf("$(", StringComparison.Ordinal); Idx != -1; Idx = Result.IndexOf("$(", Idx, StringComparison.Ordinal))
101   Объявляет — int EndIdx = Result.IndexOf(')', Idx + 2);
102   Если EndIdx == -1
104     Выходит из ближайшего цикла или switch — break;
108   Объявляет — string Name = Result.Substring(Idx + 2, EndIdx - (Idx + 2));
111   Объявляет — string? Value = null;
112   Если AdditionalVariables == null || !AdditionalVariables.TryGetValue(Name, out Value)
114     Если bUseAdditionalVariablesOnly == false
116       Записывает в Value значение Environment.GetEnvironmentVariable(Name)
118     Если Value == null
120       Записывает в Idx значение EndIdx + 1
121       Переходит к следующей итерации — continue;
126   Записывает в Result значение Result.Substring(0, Idx) + Value + Result.Substring(EndIdx + 1)
128 Возвращает Result
```

<a id="sym-23177"></a>

## MakePathSafeToUseWithCommandLine

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 136 · method

```
MakePathSafeToUseWithCommandLine(string InPath)
```

AST · строки 136–144

```
139 Если InPath[0] != '\"'
141   Записывает в InPath значение "\"" + InPath + "\""
143 Возвращает InPath
```

<a id="sym-23178"></a>

## MakePathSafeToUseWithCommandLine

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 151 · method

```
MakePathSafeToUseWithCommandLine(FileReference InPath)
```

AST · строки 151–154

```
153 Возвращает MakePathSafeToUseWithCommandLine(InPath.FullName)
```

<a id="sym-23179"></a>

## EscapeShellArgument

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 161 · method

```
EscapeShellArgument(string Argument)
```

AST · строки 161–164

```
163 Возвращает Argument.Replace(" ", "\\ ", StringComparison.Ordinal)
```

<a id="sym-23180"></a>

## ReadAllText

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 173 · method

```
ReadAllText(string SourceFile)
```

AST · строки 173–179

```
175 Область использования — using (StreamReader Reader = new StreamReader(SourceFile, System.Text.Encoding.UTF8))
177   Возвращает Reader.ReadToEnd()
```

<a id="sym-23181"></a>

## GetEnvironmentVariable

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 187 · method

```
GetEnvironmentVariable(string VarName, bool bDefault)
```

AST · строки 187–196

```
189 Объявляет — string? Value = Environment.GetEnvironmentVariable(VarName);
190 Если Value != null
193   Возвращает Convert.ToBoolean(Value)
195 Возвращает bDefault
```

<a id="sym-23182"></a>

## GetStringEnvironmentVariable

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 204 · method

```
GetStringEnvironmentVariable(string VarName, string Default)
```

AST · строки 204–212

```
206 Объявляет — string? Value = Environment.GetEnvironmentVariable(VarName);
207 Если Value != null
209   Возвращает Value
211 Возвращает Default
```

<a id="sym-23183"></a>

## GetEnvironmentVariable

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 220 · method

```
GetEnvironmentVariable(string VarName, double Default)
```

AST · строки 220–228

```
222 Объявляет — string? Value = Environment.GetEnvironmentVariable(VarName);
223 Если Value != null
225   Возвращает Convert.ToDouble(Value)
227 Возвращает Default
```

<a id="sym-23184"></a>

## GetEnvironmentVariable

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 236 · method

```
GetEnvironmentVariable(string VarName, string Default)
```

AST · строки 236–244

```
238 Объявляет — string? Value = Environment.GetEnvironmentVariable(VarName);
239 Если Value != null
241   Возвращает Value
243 Возвращает Default
```

<a id="sym-23185"></a>

## RunLocalProcess

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 251 · method

```
RunLocalProcess(Process LocalProcess, bool bProvideEmptyStandardInput = false)
```

AST · строки 251–289

```
253 Объявляет — int ExitCode = -1;
256 Область использования — using (LocalProcess)
258   Записывает в LocalProcess.StartInfo.UseShellExecute значение false
259   Записывает в LocalProcess.StartInfo.RedirectStandardOutput значение true
260   Записывает в LocalProcess.StartInfo.RedirectStandardError значение true
261   Если bProvideEmptyStandardInput
264     Записывает в LocalProcess.StartInfo.RedirectStandardInput значение true
267   Защищённый блок — try
270     Вызывает LocalProcess.Start()
271     Если bProvideEmptyStandardInput
275       Вызывает LocalProcess.StandardInput.Close()
277     Вызывает LocalProcess.BeginOutputReadLine()
278     Вызывает LocalProcess.BeginErrorReadLine()
279     Вызывает LocalProcess.WaitForExit()
280     Записывает в ExitCode значение LocalProcess.ExitCode
282     Обработчик исключения — catch (Exception ex)
284       Выбрасывает исключение — throw new BuildException(ex, "Failed to start local process for action (\"{0}\"): {1} {2}", ex.Message, LocalProcess.StartInfo.FileName, LocalProcess.StartInfo.Arguments);
288 Возвращает ExitCode
```

<a id="sym-23186"></a>

## RunLocalProcessAndLogOutput

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 294 · method

```
RunLocalProcessAndLogOutput(ProcessStartInfo StartInfo, ILogger Logger)
```

AST · строки 294–301

```
296 Объявляет — Process LocalProcess = new Process();
297 Записывает в LocalProcess.StartInfo значение StartInfo
298 Обновляет LocalProcess.OutputDataReceived операцией += с (Sender, Args) => { LocalProcessOutput(Args, false, Logger); }
299 Обновляет LocalProcess.ErrorDataReceived операцией += с (Sender, Args) => { LocalProcessOutput(Args, true, Logger); }
300 Возвращает RunLocalProcess(LocalProcess)
```

<a id="sym-23187"></a>

## LocalProcessOutput

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 306 · method

```
LocalProcessOutput(DataReceivedEventArgs Args, bool bIsError, ILogger Logger)
```

AST · строки 306–319

```
308 Если Args != null && Args.Data != null
310   Если bIsError
312     Вызывает Logger.LogError("{Message}", Args.Data.TrimEnd())
315   Иначе
316     Вызывает Logger.LogInformation("{Message}", Args.Data.TrimEnd())
```

<a id="sym-23188"></a>

## RunLocalProcessAndPrintfOutput

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 324 · method

```
RunLocalProcessAndPrintfOutput(ProcessStartInfo StartInfo, ILogger Logger)
```

AST · строки 324–402

```
326 Объявляет — string AppName = Path.GetFileNameWithoutExtension(StartInfo.FileName);
327 Объявляет — string LogFilenameBase = String.Format("{0}_{1}", AppName, DateTime.Now.ToString("yyyy.MM.dd-HH.mm.ss"));
328 Объявляет — string LogDir = Path.Combine(Unreal.EngineDirectory.FullName, "Programs", "AutomationTool", "Saved", "Logs");
329 Объявляет — string LogFilename = "";
330 Цикл — for (int Attempt = 1; Attempt < 100; ++Attempt)
332   Защищённый блок — try
334     Если !Directory.Exists(LogDir)
336       Объявляет — string? IniPath = UnrealBuildTool.GetRemoteIniPath();
337       Если String.IsNullOrEmpty(IniPath)
339         Выходит из ближайшего цикла или switch — break;
342       Записывает в LogDir значение Path.Combine(IniPath, "Saved", "Logs")
343       Если !Directory.Exists(LogDir) && !Directory.CreateDirectory(LogDir).Exists
345         Выходит из ближайшего цикла или switch — break;
349     Объявляет — string LogFilenameBaseToCreate = LogFilenameBase;
350     Если Attempt > 1
352       Обновляет LogFilenameBaseToCreate операцией += с "_" + Attempt
354     Обновляет LogFilenameBaseToCreate операцией += с ".txt"
355     Объявляет — string LogFilenameToCreate = Path.Combine(LogDir, LogFilenameBaseToCreate);
356     Если File.Exists(LogFilenameToCreate)
358       Переходит к следующей итерации — continue;
360     Вызывает File.CreateText(LogFilenameToCreate).Close()
361     Записывает в LogFilename значение LogFilenameToCreate
362     Выходит из ближайшего цикла или switch — break;
364     Обработчик исключения — catch (IOException)
367       Выходит из ближайшего цикла или switch — break;
371 Объявляет — DataReceivedEventHandler Output = (object sender, DataReceivedEventArgs Args) => { if (Args != null && Args.Data != null) { string data = Args.Data.TrimEnd(); if (String.IsNullOrEmpty(data)) { return; } if (!String.IsNullOrEmpty(LogFilename)) { File.AppendAllLines(LogFilename, data.Split('\n')); } else { Logger.LogInformation("{Output}", data); } } };
391 Объявляет — Process LocalProcess = new Process();
392 Записывает в LocalProcess.StartInfo значение StartInfo
393 Обновляет LocalProcess.OutputDataReceived операцией += с Output
394 Обновляет LocalProcess.ErrorDataReceived операцией += с Output
395 Объявляет — int ExitCode = RunLocalProcess(LocalProcess);
396 Если ExitCode != 0 && !String.IsNullOrEmpty(LogFilename)
398   Вызывает Logger.LogError("Process \'{AppName}\' failed. Details are in \'{LogFilename}\'", AppName, LogFilename)
401 Возвращает ExitCode
```

<a id="sym-23189"></a>

## RunLocalProcessAndLogOutput

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 407 · method

```
RunLocalProcessAndLogOutput(string Command, string Args, ILogger Logger)
```

AST · строки 407–410

```
409 Возвращает RunLocalProcessAndLogOutput(new ProcessStartInfo(Command, Args), Logger)
```

<a id="sym-23190"></a>

## RunLocalProcessAndReturnStdOut

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 418 · method

```
RunLocalProcessAndReturnStdOut(string Command, string Args)
```

AST · строки 418–418

```
418 Результат выражения — RunLocalProcessAndReturnStdOut(Command, Args, null)
```

<a id="sym-23191"></a>

## RunLocalProcessAndReturnStdOut

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 427 · method

```
RunLocalProcessAndReturnStdOut(string Command, string Args, ILogger? Logger)
```

AST · строки 427–430

```
429 Возвращает RunLocalProcessAndReturnStdOut(Command, Args, Logger, out _)
```

<a id="sym-23192"></a>

## RunLocalProcessAndReturnStdOut

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 439 · method

```
RunLocalProcessAndReturnStdOut(string Command, string? Args, out int ExitCode)
```

AST · строки 439–439

```
439 Результат выражения — RunLocalProcessAndReturnStdOut(Command, Args, null, out ExitCode)
```

<a id="sym-23193"></a>

## RunLocalProcessAndReturnStdOut

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 449 · method

```
RunLocalProcessAndReturnStdOut(string Command, string? Args, out int ExitCode, bool LogOutput)
```

AST · строки 449–449

```
449 Результат выражения — RunLocalProcessAndReturnStdOut(Command, Args, LogOutput ? Log.Logger : null, out ExitCode)
```

<a id="sym-23194"></a>

## RunLocalProcessAndReturnStdOut

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 459 · method

```
RunLocalProcessAndReturnStdOut(string Command, string? Args, ILogger? Logger, out int ExitCode)
```

AST · строки 459–514

```
466 Записывает в Args значение Args?.Replace('\'', '\"') ?? String.Empty
468 Объявляет — ProcessStartInfo StartInfo = new ProcessStartInfo(Command, Args);
469 Записывает в StartInfo.UseShellExecute значение false
470 Записывает в StartInfo.RedirectStandardInput значение true
471 Записывает в StartInfo.RedirectStandardOutput значение true
472 Записывает в StartInfo.RedirectStandardError значение true
473 Записывает в StartInfo.CreateNoWindow значение true
474 Записывает в StartInfo.StandardOutputEncoding значение Encoding.UTF8
476 Объявляет — string FullOutput = "";
477 Объявляет — string ErrorOutput = "";
478 Область использования — using (Process LocalProcess = Process.Start(StartInfo)!)
480   Объявляет — StreamReader OutputReader = LocalProcess.StandardOutput;
482   Записывает в FullOutput значение OutputReader.ReadToEnd().Trim()
484   Объявляет — StreamReader ErrorReader = LocalProcess.StandardError;
486   Записывает в ErrorOutput значение ErrorReader.ReadToEnd().Trim()
487   Если Logger != null
489     Если FullOutput.Length > 0
491       Вызывает Logger.LogInformation("{Output}", FullOutput)
494     Если ErrorOutput.Length > 0
496       Вызывает Logger.LogError("{Output}", ErrorOutput)
500   Вызывает LocalProcess.WaitForExit()
501   Записывает в ExitCode значение LocalProcess.ExitCode
505 Если ErrorOutput.Length > 0
507   Если FullOutput.Length > 0
509     Обновляет FullOutput операцией += с Environment.NewLine
511   Обновляет FullOutput операцией += с ErrorOutput
513 Возвращает FullOutput
```

<a id="sym-23195"></a>

## GetPlatformsInClass

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 521 · method

```
GetPlatformsInClass(UnrealPlatformClass Class)
```

AST · строки 521–527

```
523 Возвращает s_PlatformsInClass.TryGetValue(Class, out Lazy<UnrealTargetPlatform[]>? LazyArray) ? LazyArray.Value : throw new ArgumentException($"'{(int)Class}' is not a valid value for {typeof(UnrealPlatformClass).Name}")
```

<a id="sym-23196"></a>

## GetPlatformsInGroup

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 539 · method

```
GetPlatformsInGroup(UnrealPlatformGroup Group)
```

AST · строки 539–542

```
541 Возвращает UEBuildPlatform.GetPlatformsInGroup(Group)
```

<a id="sym-23197"></a>

## MakeListOfUnsupportedPlatforms

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 552 · method

```
MakeListOfUnsupportedPlatforms(List<UnrealTargetPlatform> SupportedPlatforms, bool bIncludeUnbuildablePlatforms, ILogger Logger)
```

AST · строки 552–620

```
556 Объявляет — List<string> OtherPlatformNameStrings = new List<string>();
558 Объявляет — List<UnrealPlatformGroup> SupportedGroups = new List<UnrealPlatformGroup>();
561 Перебор — foreach (UnrealPlatformGroup Group in UnrealPlatformGroup.GetValidGroups())
564   Объявляет — List<UnrealTargetPlatform> Platforms = UEBuildPlatform.GetPlatformsInGroup(Group);
565   Если Platforms != null
568     Перебор — foreach (UnrealTargetPlatform Platform in Platforms)
571       Если SupportedPlatforms.Contains(Platform)
573         Вызывает SupportedGroups.Add(Group)
580 Перебор — foreach (UnrealPlatformGroup Group in UnrealPlatformGroup.GetValidGroups())
582   Если SupportedGroups.Contains(Group) == false
584     Вызывает OtherPlatformNameStrings.Add(Group.ToString())
588 Перебор — foreach (UnrealTargetPlatform CurPlatform in UnrealTargetPlatform.GetValidPlatforms())
590   Объявляет — bool ShouldConsider = true;
595   Объявляет — string CurPlatformString = CurPlatform.ToString();
596   Перебор — foreach (UnrealPlatformGroup Group in UnrealPlatformGroup.GetValidGroups())
598     Если Group.ToString().Equals(CurPlatformString, StringComparison.Ordinal)
600       Записывает в ShouldConsider значение false
601       Выходит из ближайшего цикла или switch — break;
607   Если ShouldConsider && !SupportedPlatforms.Contains(CurPlatform)
609     Вызывает OtherPlatformNameStrings.Add(CurPlatform.ToString())
612   Иначе
612     Если bIncludeUnbuildablePlatforms && !UEBuildPlatform.IsPlatformAvailable(CurPlatform)
614       Вызывает OtherPlatformNameStrings.Add(CurPlatform.ToString())
618 Возвращает OtherPlatformNameStrings
```

<a id="sym-23198"></a>

## CleanDirectorySeparators

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 628 · method

```
CleanDirectorySeparators(string FilePath, char UseDirectorySeparatorChar = '\0')
```

AST · строки 628–665

```
630 Объявляет — StringBuilder? CleanPath = null;
631 Если UseDirectorySeparatorChar == '\0'
633   Записывает в UseDirectorySeparatorChar значение Path.DirectorySeparatorChar
635 Объявляет — char PrevC = '\0';
637 Объявляет — bool bCanCheckDoubleSeparators = false;
638 Цикл — for (int Index = 0; Index < FilePath.Length; ++Index)
640   Объявляет — char C = FilePath[Index];
641   Если C == '/' || C == '\\'
643     Если C != UseDirectorySeparatorChar
645       Записывает в C значение UseDirectorySeparatorChar
646       Обновляет CleanPath операцией ??= с new StringBuilder(FilePath.Substring(0, Index), FilePath.Length)
649     Если bCanCheckDoubleSeparators && C == PrevC
651       Обновляет CleanPath операцией ??= с new StringBuilder(FilePath.Substring(0, Index), FilePath.Length)
652       Переходит к следующей итерации — continue;
656   Иначе
658     Записывает в bCanCheckDoubleSeparators значение true
661   Вызывает CleanPath?.Append(C)
662   Записывает в PrevC значение C
664 Возвращает CleanPath != null ? CleanPath.ToString() : FilePath
```

<a id="sym-23199"></a>

## CollapseRelativeDirectories

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 672 · method

```
CollapseRelativeDirectories(string InPath)
```

AST · строки 672–746

```
674 Объявляет — string LocalString = InPath;
675 Объявляет — bool bHadBackSlashes = false;
677 Если LocalString.Contains('\\', StringComparison.Ordinal)
679   Записывает в LocalString значение LocalString.Replace("\\", "/", StringComparison.Ordinal)
680   Записывает в bHadBackSlashes значение true
683 Объявляет — string ParentDir = "/..";
684 Объявляет — int ParentDirLength = ParentDir.Length;
686 Цикл — for (; ; )
689   Если String.IsNullOrEmpty(LocalString)
691     Выходит из ближайшего цикла или switch — break;
695   Если LocalString.StartsWith("..", StringComparison.Ordinal) || LocalString.StartsWith(ParentDir, StringComparison.Ordinal)
697     Возвращает InPath
701   Объявляет — int Index = LocalString.IndexOf(ParentDir, StringComparison.Ordinal);
702   Если Index == -1
704     Выходит из ближайшего цикла или switch — break;
707   Объявляет — int PreviousSeparatorIndex = Index;
708   Цикл — for (; ; )
711     Записывает в PreviousSeparatorIndex значение Math.Max(0, LocalString.LastIndexOf('/', PreviousSeparatorIndex - 1))
714     Если PreviousSeparatorIndex == 0
716       Выходит из ближайшего цикла или switch — break;
720     Если (Index - PreviousSeparatorIndex) > 1 && (LocalString[PreviousSeparatorIndex + 1] != '.' || LocalString[PreviousSeparatorIndex + 2] != '/')
722       Выходит из ближайшего цикла или switch — break;
727   Объявляет — int Colon = LocalString.IndexOf(':', PreviousSeparatorIndex);
728   Если Colon >= 0 && Colon < Index
730     Возвращает InPath
733   Записывает в LocalString значение LocalString.Substring(0, PreviousSeparatorIndex) + LocalString.Substring(Index + ParentDirLength)
736 Записывает в LocalString значение LocalString.Replace("./", "", StringComparison.Ordinal)
739 Если bHadBackSlashes
741   Записывает в LocalString значение LocalString.Replace("/", "\\", StringComparison.Ordinal)
745 Возвращает LocalString
```

<a id="sym-23200"></a>

## MakePathRelativeTo

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 755 · method

```
MakePathRelativeTo(string SourcePath, string RelativeToDirectory, bool AlwaysTreatSourceAsDirectory = false)
```

AST · строки 755–803

```
757 Если String.IsNullOrEmpty(RelativeToDirectory)
760   Записывает в RelativeToDirectory значение "."
763 Объявляет — string AbsolutePath = SourcePath;
764 Если !Path.IsPathRooted(AbsolutePath)
766   Записывает в AbsolutePath значение Path.GetFullPath(SourcePath)
768 Объявляет — bool SourcePathEndsWithDirectorySeparator = AbsolutePath.EndsWith(Path.DirectorySeparatorChar) || AbsolutePath.EndsWith(Path.AltDirectorySeparatorChar);
769 Если AlwaysTreatSourceAsDirectory && !SourcePathEndsWithDirectorySeparator
771   Обновляет AbsolutePath операцией += с Path.DirectorySeparatorChar
774 Объявляет — Uri AbsolutePathUri = new Uri(AbsolutePath);
776 Объявляет — string AbsoluteRelativeDirectory = RelativeToDirectory;
777 Если !Path.IsPathRooted(AbsoluteRelativeDirectory)
779   Записывает в AbsoluteRelativeDirectory значение Path.GetFullPath(AbsoluteRelativeDirectory)
784 Если !AbsoluteRelativeDirectory.EndsWith(Path.DirectorySeparatorChar) && !AbsoluteRelativeDirectory.EndsWith(Path.AltDirectorySeparatorChar)
786   Обновляет AbsoluteRelativeDirectory операцией += с Path.DirectorySeparatorChar
790 Объявляет — Uri AbsoluteRelativeDirectoryUri = new Uri(AbsoluteRelativeDirectory);
793 Объявляет — Uri UriRelativePath = AbsoluteRelativeDirectoryUri.MakeRelativeUri(AbsolutePathUri);
794 Объявляет — string RelativePath = Uri.UnescapeDataString(UriRelativePath.ToString()).Replace('/', Path.DirectorySeparatorChar);
797 Если !SourcePathEndsWithDirectorySeparator && AlwaysTreatSourceAsDirectory && RelativePath.EndsWith(Path.DirectorySeparatorChar)
799   Записывает в RelativePath значение RelativePath.Substring(0, RelativePath.Length - 1)
802 Возвращает RelativePath
```

<a id="sym-23201"></a>

## WriteClass

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 864 · method

```
WriteClass(T Data, string FileName, string DefaultNameSpace, ILogger Logger)
```

AST · строки 864–895

```
866 Защищённый блок — try
868   Объявляет — FileInfo Info = new FileInfo(FileName);
869   Если Info.Exists
871     Записывает в Info.IsReadOnly значение false
875   Вызывает Directory.CreateDirectory(Path.GetDirectoryName(FileName)!)
877   Объявляет — XmlSerializerNamespaces EmptyNameSpace = new();
878   Вызывает EmptyNameSpace.Add("", DefaultNameSpace)
880   Объявляет — using StreamWriter XmlStream = new(FileName, false, Encoding.Unicode);
881   Объявляет — XmlSerializer Serialiser = new(typeof(T));
884   Обновляет Serialiser.UnknownNode операцией += с new XmlNodeEventHandler(UnknownNodeDelegate)
885   Обновляет Serialiser.UnknownAttribute операцией += с new XmlAttributeEventHandler(UnknownAttributeDelegate)
887   Вызывает Serialiser.Serialize(XmlStream, Data, EmptyNameSpace)
888   Возвращает true
890   Обработчик исключения — catch (Exception E)
892     Вызывает Logger.LogInformation("{Message}", E.Message)
893     Возвращает false
```

<a id="sym-23202"></a>

## GetFilenameWithoutAnyExtensions

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 902 · method

```
GetFilenameWithoutAnyExtensions(string Filename)
```

AST · строки 902–915

```
904 Записывает в Filename значение Path.GetFileName(Filename)
906 Объявляет — int DotIndex = Filename.IndexOf('.', StringComparison.Ordinal);
907 Если DotIndex == -1
909   Возвращает Filename
912 Иначе
913   Возвращает Filename.Substring(0, DotIndex)
```

<a id="sym-23203"></a>

## GetPathWithoutExtension

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 922 · method

```
GetPathWithoutExtension(string Filename)
```

AST · строки 922–932

```
924 Если !String.IsNullOrEmpty(Path.GetExtension(Filename))
926   Возвращает Path.Combine(Path.GetDirectoryName(Filename)!, Path.GetFileNameWithoutExtension(Filename))
929 Иначе
930   Возвращает Filename
```

<a id="sym-23204"></a>

## IsFileUnderDirectory

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 940 · method

```
IsFileUnderDirectory(string FilePath, string Directory)
```

AST · строки 940–948

```
942 Объявляет — string DirectoryPathPlusSeparator = Path.GetFullPath(Directory);
943 Если !DirectoryPathPlusSeparator.EndsWith(Path.DirectorySeparatorChar)
945   Обновляет DirectoryPathPlusSeparator операцией += с Path.DirectorySeparatorChar
947 Возвращает Path.GetFullPath(FilePath).StartsWith(DirectoryPathPlusSeparator, StringComparison.OrdinalIgnoreCase)
```

<a id="sym-23205"></a>

## ImplementsInterface

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 956 · method

```
ImplementsInterface(Type TestType)
```

AST · строки 956–959

```
958 Возвращает Array.IndexOf(TestType.GetInterfaces(), typeof(TInterface)) != -1
```

<a id="sym-23206"></a>

## GetUserSettingDirectory

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 967 · method

```
GetUserSettingDirectory()
```

AST · строки 967–967

```
967 Результат выражения — Unreal.UserSettingDirectory
```

<a id="sym-23207"></a>

## GetLogicalProcessorCount

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 974 · method

```
GetLogicalProcessorCount()
```

AST · строки 974–974

```
974 Результат выражения — SystemUtils.GetLogicalProcessorCount()
```

<a id="sym-23208"></a>

## GetPhysicalProcessorCount

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 981 · method

```
GetPhysicalProcessorCount()
```

AST · строки 981–981

```
981 Результат выражения — SystemUtils.GetPhysicalProcessorCount()
```

<a id="sym-23209"></a>

## IsAsymmetricalProcessor

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 988 · method

```
IsAsymmetricalProcessor()
```

AST · строки 988–988

```
988 Результат выражения — SystemUtils.IsAsymmetricalProcessor()
```

<a id="sym-23210"></a>

## GetAvailableMemoryBytes

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 996 · method

```
GetAvailableMemoryBytes()
```

AST · строки 996–996

```
996 Результат выражения — SystemUtils.GetAvailableMemoryBytes()
```

<a id="sym-23211"></a>

## GetTotalSystemMemoryBytes

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1004 · method

```
GetTotalSystemMemoryBytes()
```

AST · строки 1004–1004

```
1004 Результат выражения — SystemUtils.GetTotalSystemMemoryBytes()
```

<a id="sym-23212"></a>

## GetFreeMemoryBytes

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1012 · method

```
GetFreeMemoryBytes()
```

AST · строки 1012–1012

```
1012 Результат выражения — SystemUtils.GetFreeMemoryBytes()
```

<a id="sym-23213"></a>

## GetTotalCpuUtilization

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1020 · method

```
GetTotalCpuUtilization(out float Utilization)
```

AST · строки 1020–1020

```
1020 Результат выражения — SystemUtils.GetTotalCpuUtilization(out Utilization)
```

<a id="sym-23214"></a>

## GetMaxActionsToExecuteInParallel

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1030 · method

```
GetMaxActionsToExecuteInParallel(int MaxProcessorCount, double ProcessorCountMultiplier, bool ConsiderLogicalCores, long MemoryPerActionBytes)
```

AST · строки 1030–1099

```
1034 Если MaxProcessorCount != 0
1036   Вызывает Log.TraceInformationOnce($"Executing up to {MaxProcessorCount} actions based on MaxProcessorCount override")
1037   Возвращает MaxProcessorCount
1041 Объявляет — int NumLogicalCores = SystemUtils.GetLogicalProcessorCount();
1044 Объявляет — int NumPhysicalCores = SystemUtils.GetPhysicalProcessorCount();
1045 Если NumPhysicalCores == -1
1047   Записывает в NumPhysicalCores значение NumLogicalCores
1050 Вызывает Log.TraceInformationOnce($"Determining max actions to execute in parallel ({NumPhysicalCores} physical cores, {NumLogicalCores} logical cores)")
1053 Объявляет — int MaxActionsToExecuteInParallel;
1054 Если ProcessorCountMultiplier != 1.0
1058   Записывает в MaxActionsToExecuteInParallel значение (int)(NumPhysicalCores * ProcessorCountMultiplier)
1061   Записывает в MaxActionsToExecuteInParallel значение Math.Min(MaxActionsToExecuteInParallel, Math.Max(NumLogicalCores, NumPhysicalCores))
1063   Вызывает Log.TraceInformationOnce($"  Requested {ProcessorCountMultiplier} process count multiplier: limiting max parallel actions to {MaxActionsToExecuteInParallel}")
1065 Иначе
1065   Если ConsiderLogicalCores && NumLogicalCores > NumPhysicalCores
1067     Вызывает Log.TraceInformationOnce($"  Executing up to {NumLogicalCores} processes, one per logical core")
1068     Записывает в MaxActionsToExecuteInParallel значение NumLogicalCores
1072   Иначе
1073     Вызывает Log.TraceInformationOnce($"  Executing up to {NumPhysicalCores} processes, one per physical core")
1074     Записывает в MaxActionsToExecuteInParallel значение NumPhysicalCores
1078 Если MemoryPerActionBytes > 0
1085   Объявляет — long AvailableMemoryBytes = OperatingSystem.IsMacOS() ? SystemUtils.GetTotalSystemMemoryBytes() : SystemUtils.GetFreeMemoryBytes();
1087   Если AvailableMemoryBytes != -1
1089     Объявляет — int TotalMemoryActions = Convert.ToInt32(AvailableMemoryBytes / MemoryPerActionBytes);
1090     Если TotalMemoryActions < MaxActionsToExecuteInParallel
1092       Записывает в MaxActionsToExecuteInParallel значение Math.Max(1, Math.Min(MaxActionsToExecuteInParallel, TotalMemoryActions))
1093       Вызывает Log.TraceInformationOnce($"  Requested {StringUtils.FormatBytesString(MemoryPerActionBytes)} memory per action, {StringUtils.FormatBytesString(AvailableMemoryBytes)} available: limiting max parallel actions to {MaxActionsToExecuteInParallel}")
1098 Возвращает MaxActionsToExecuteInParallel
```

<a id="sym-23215"></a>

## ExecuteCustomBuildSteps

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1107 · method

```
ExecuteCustomBuildSteps(FileReference[] ScriptFiles, ILogger Logger)
```

AST · строки 1107–1139

```
1109 Перебор — foreach (FileReference ScriptFile in ScriptFiles)
1111   Объявляет — using ITimelineEvent _ = Timeline.ScopeEvent(ScriptFile.GetFileName());
1113   Объявляет — ProcessStartInfo StartInfo = new ProcessStartInfo();
1114   Записывает в StartInfo.FileName значение BuildHostPlatform.Current.Shell.FullName
1116   Если BuildHostPlatform.Current.ShellType == ShellType.Cmd
1118     Записывает в StartInfo.Arguments значение String.Format("/C \"{0}\"", ScriptFile.FullName)
1121   Иначе
1122     Записывает в StartInfo.Arguments значение String.Format("\"{0}\"", ScriptFile.FullName)
1125   Объявляет — int ReturnCode = Utils.RunLocalProcessAndLogOutput(StartInfo, Logger);
1126   Если ReturnCode != 0
1128     Выбрасывает исключение — throw new BuildException("Custom build step {0} {1} terminated with exit code {2}", StartInfo.FileName, StartInfo.Arguments, ReturnCode);
1132 Если ScriptFiles.Length > 0
1134   Объявляет — using ITimelineEvent _ = Timeline.ScopeEvent("ResetCachedInfo");
1137   Вызывает DirectoryItem.ResetAllCachedInfo_SLOW()
```

<a id="sym-23216"></a>

## ParseArgumentList

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1146 · method

```
ParseArgumentList(string CommandLine)
```

AST · строки 1146–1179

```
1148 Объявляет — List<string> Arguments = new List<string>();
1150 Объявляет — StringBuilder CurrentArgument = new StringBuilder();
1151 Цикл — for (int Idx = 0; Idx < CommandLine.Length; Idx++)
1153   Если !Char.IsWhiteSpace(CommandLine[Idx])
1155     Вызывает CurrentArgument.Clear()
1157     Объявляет — bool bInQuotes = false;
1158     Цикл — for (; Idx < CommandLine.Length; Idx++)
1160       Если CommandLine[Idx] == '\"'
1162         Обновляет bInQuotes операцией ^= с true
1164       Иначе
1164         Если CommandLine[Idx] == ' ' && !bInQuotes
1166           Выходит из ближайшего цикла или switch — break;
1169         Иначе
1170           Вызывает CurrentArgument.Append(CommandLine[Idx])
1174     Вызывает Arguments.Add(CurrentArgument.ToString())
1178 Возвращает Arguments
```

<a id="sym-23217"></a>

## TryParseProjectFileArgument

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1189 · method

```
TryParseProjectFileArgument(CommandLineArguments Arguments, ILogger Logger, [NotNullWhen(true)] out FileReference? ProjectFile, bool MarkArgumentAsUsed = true)
```

AST · строки 1189–1302

```
1191 Объявляет — string? CandidateProjectPath = null;
1194 Если !Arguments.TryGetValue("-Project=", out CandidateProjectPath)
1196   Вызывает Logger.LogDebug("No project argument provided while trying to parse Project File. Attempting fallback parsing to attempt to find a Project File.")
1202   Объявляет — List<FileReference> TargetProjectFiles = new List<FileReference>();
1203   Цикл — for (int Idx = 0; Idx < Arguments.Count; Idx++)
1205     Если !Arguments[Idx].StartsWith('-') && Arguments[Idx].EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
1207       Записывает в CandidateProjectPath значение Arguments[Idx]
1209       Если MarkArgumentAsUsed
1211         Вызывает Arguments.MarkAsUsed(Idx)
1213       Выходит из ближайшего цикла или switch — break;
1215     Иначе
1215       Если Arguments[Idx].StartsWith("-Target", StringComparison.OrdinalIgnoreCase)
1217         Вызывает Logger.LogDebug("-Target argument detected in original command line args. Will attempt to subparse in search of ProjectFile.")
1219         Объявляет — FileReference? targetProjectFile = null;
1220         Объявляет — CommandLineArguments subCommand = new CommandLineArguments(ParseArgumentList(Arguments[Idx]).ToArray());
1222         Если Arguments[Idx].Contains("-Project", StringComparison.OrdinalIgnoreCase)
1224           Вызывает TryParseProjectFileArgument(subCommand, Logger, out targetProjectFile, MarkArgumentAsUsed)
1227         Иначе
1228           Объявляет — string? potentialTarget;
1229           Если subCommand.TryGetValue("-Target=", out potentialTarget)
1231             Вызывает NativeProjects.TryGetProjectForTarget(potentialTarget, Logger, out targetProjectFile)
1235         Если targetProjectFile != null
1237           Вызывает TargetProjectFiles.Add(targetProjectFile)
1240       Иначе
1240         Если !Arguments[Idx].StartsWith("-Target", StringComparison.OrdinalIgnoreCase)
1242           Объявляет — FileReference? targetProjectFile = null;
1243           Если NativeProjects.TryGetProjectForTarget(Arguments[Idx], Logger, out targetProjectFile) && targetProjectFile != null
1245             Вызывает TargetProjectFiles.Add(targetProjectFile)
1250   Если TargetProjectFiles.Count > 0 && TargetProjectFiles.GroupBy(x => x.FullName.ToUpperInvariant()).Count() == 1
1253     Записывает в ProjectFile значение TargetProjectFiles[0]
1254     Вызывает Logger.LogDebug("Resolved project argument {CandidateProjectPath} to {CandidateProjectFile} through -Target resolution.", ProjectFile, ProjectFile.ToNormalizedPath())
1256     Возвращает true
1258   Иначе
1258     Если TargetProjectFiles.Count > 0 && TargetProjectFiles.GroupBy(x => x.FullName.ToUpperInvariant()).Count() > 1
1260       Вызывает Logger.LogInformation("Multiple unique uprojects provided. Cannot determine a single project file to use from command line: will not apply a project scope BuildConfiguration.xml.")
1266 Если !String.IsNullOrEmpty(CandidateProjectPath)
1268   Объявляет — FileReference? CandidateProjectFile = FileReference.FindCorrectCase(new FileReference(CandidateProjectPath));
1271   Если !FileReference.Exists(CandidateProjectFile)
1274     Объявляет — string ProjectName = CandidateProjectFile.ChangeExtension("uproject").GetFileName();
1277     Объявляет — IEnumerable<FileReference> NativeProjectFiles = NativeProjects.EnumerateProjectFiles(Logger);
1279     Записывает в CandidateProjectFile значение NativeProjectFiles.Where(F => F.GetFileName().Equals(ProjectName, StringComparison.OrdinalIgnoreCase)).FirstOrDefault()
1282   Если CandidateProjectFile == null || !FileReference.Exists(CandidateProjectFile)
1285     Выбрасывает исключение — throw new Exception(String.Format("Unable to find project file based on argument {0}", CandidateProjectPath));
1288   Вызывает Logger.LogDebug("Resolved project argument {CandidateProjectPath} to {CandidateProjectFile}", CandidateProjectPath, CandidateProjectFile)
1289   Записывает в ProjectFile значение CandidateProjectFile
1290   Возвращает true
1293 Объявляет — FileReference? InstalledProjectFile = Unreal.GetInstalledProjectFile();
1294 Если InstalledProjectFile != null
1296   Записывает в ProjectFile значение InstalledProjectFile
1297   Возвращает true
1300 Записывает в ProjectFile значение null
1301 Возвращает false
```

<a id="sym-23218"></a>

## FormatCommandLine

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1309 · method

```
FormatCommandLine(List<string> Arguments)
```

AST · строки 1309–1342

```
1311 Объявляет — StringBuilder CommandLine = new StringBuilder();
1312 Перебор — foreach (string Argument in Arguments)
1314   Если CommandLine.Length > 0
1316     Вызывает CommandLine.Append(' ')
1319   Если !Argument.Contains(' ', StringComparison.Ordinal)
1321     Вызывает CommandLine.Append(Argument)
1324   Иначе
1325     Объявляет — int EqualsIdx = Argument.IndexOf('=', StringComparison.Ordinal);
1326     Если EqualsIdx != -1 && Argument[0] == '-'
1328       Вызывает CommandLine.Append(Argument, 0, EqualsIdx + 1)
1329       Вызывает CommandLine.Append('\"')
1330       Вызывает CommandLine.Append(Argument, EqualsIdx + 1, Argument.Length - (EqualsIdx + 1))
1331       Вызывает CommandLine.Append('\"')
1334     Иначе
1335       Вызывает CommandLine.Append('\"')
1336       Вызывает CommandLine.Append(Argument)
1337       Вызывает CommandLine.Append('\"')
1341 Возвращает CommandLine.ToString()
```

<a id="sym-23219"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1350 · method

```
WriteFileIfChanged(FileReference Location, string Contents, ILogger Logger)
```

AST · строки 1350–1353

```
1352 Вызывает WriteFileIfChanged(Location, Contents, StringComparison.Ordinal, Logger)
```

<a id="sym-23220"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1362 · method

```
WriteFileIfChanged(FileReference Location, string Contents, StringComparison Comparison, ILogger Logger)
```

AST · строки 1362–1366

```
1364 Объявляет — FileItem FileItem = FileItem.GetItemByFileReference(Location);
1365 Вызывает WriteFileIfChanged(FileItem, Contents, Comparison, Logger)
```

<a id="sym-23221"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1374 · method

```
WriteFileIfChanged(FileReference Location, IEnumerable<string> ContentLines, ILogger Logger)
```

AST · строки 1374–1377

```
1376 Вызывает WriteFileIfChanged(Location, ContentLines, StringComparison.Ordinal, Logger)
```

<a id="sym-23222"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1386 · method

```
WriteFileIfChanged(FileReference Location, IEnumerable<string> ContentLines, StringComparison Comparison, ILogger Logger)
```

AST · строки 1386–1390

```
1388 Объявляет — FileItem FileItem = FileItem.GetItemByFileReference(Location);
1389 Вызывает WriteFileIfChanged(FileItem, ContentLines, Comparison, Logger)
```

<a id="sym-23223"></a>

## RecordWriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1400 · method

```
RecordWriteFileIfChanged(FileReference File, bool bNew, bool bChanged, ILogger Logger)
```

AST · строки 1400–1502

```
1402 Объявляет — int NewWriteRequestCount = 1;
1403 Объявляет — int NewActualWriteCount = bChanged ? 1 : 0;
1405 Объявляет — bool bOverrideLogEventType = FileReference.Equals(WriteFileIfChangedTrace, File);
1406 Объявляет — LogLevel OverrideType = LogLevel.Information;
1408 Объявляет — string Prefix = "";
1409 Если bOverrideLogEventType
1411   Записывает в Prefix значение "[TraceWrites] "
1414 Объявляет — string Context = "";
1415 Если !String.IsNullOrEmpty(WriteFileIfChangedContext)
1417   Записывает в Context значение $" ({WriteFileIfChangedContext})"
1420 Под блокировкой — lock (WriteFileIfChangedRecord)
1422   Если WriteFileIfChangedRecord.TryGetValue(File, out (int WriteRequestCount, int ActualWriteCount) WriteRecord)
1426     Обновляет NewWriteRequestCount операцией += с WriteRecord.WriteRequestCount
1427     Обновляет NewActualWriteCount операцией += с WriteRecord.ActualWriteCount
1429     Если WriteRecord.ActualWriteCount == 0
1431       Если bNew
1433         Вызывает Logger.Log(bOverrideLogEventType ? OverrideType : LogLevel.Warning, "{Prefix}Writing a file that previously existed was not overwritten and then removed: \"{File}\"{Context}", Prefix, File, Context)
1437       Иначе
1438         Если bChanged
1440           Вызывает Logger.Log(bOverrideLogEventType ? OverrideType : LogLevel.Warning, "{Prefix}Writing a file that previously was not written \"{File}\"{Context}", Prefix, File, Context)
1444         Иначе
1445           Если bOverrideLogEventType
1447             Вызывает Logger.Log(OverrideType, "{Prefix}Not writing a file that was previously not written: \"{File}\"{Context}", Prefix, File, Context)
1454     Иначе
1455       Если bNew
1457         Вызывает Logger.Log(bOverrideLogEventType ? OverrideType : LogLevel.Warning, "{Prefix}Re-writing a file that was previously written and then removed: \"{File}\"{Context}", Prefix, File, Context)
1461       Иначе
1462         Если bChanged
1464           Вызывает Logger.Log(bOverrideLogEventType ? OverrideType : LogLevel.Warning, "{Prefix}Re-writing a file that was previously written: \"{File}\"{Context}", Prefix, File, Context)
1468         Иначе
1469           Если bOverrideLogEventType
1471             Вызывает Logger.Log(OverrideType, "{Prefix}Not writing a file that was previously written: \"{File}\"{Context}", Prefix, File, Context)
1479   Иначе
1480     Если FileReference.Equals(WriteFileIfChangedTrace, File)
1482       Если bNew
1484         Вызывает Logger.LogInformation("{Prefix}Writing new file: \"{File}\"{Context}", Prefix, File, Context)
1487       Иначе
1488         Если bChanged
1490           Вызывает Logger.LogInformation("{Prefix}Writing changed file: \"{File}\"{Context}", Prefix, File, Context)
1493         Иначе
1494           Вызывает Logger.LogInformation("{Prefix}Not writing unchanged file: \"{File}\"{Context}", Prefix, File, Context)
1500   Записывает в WriteFileIfChangedRecord[File] значение (NewWriteRequestCount, NewActualWriteCount)
```

<a id="sym-23224"></a>

## LogWriteFileIfChangedActivity

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1504 · method

```
LogWriteFileIfChangedActivity(ILogger Logger)
```

AST · строки 1504–1515

```
1506 Объявляет — int TotalRequests = 0;
1507 Объявляет — int TotalWrites = 0;
1508 Перебор — foreach ((int Requested, int Actual) in WriteFileIfChangedRecord.Values)
1510   Обновляет TotalRequests операцией += с Requested
1511   Обновляет TotalWrites операцией += с Actual
1514 Вызывает Logger.LogDebug("WriteFileIfChanged() wrote {TotalWrites} changed files of {TotalRequests} requested writes.", TotalWrites, TotalRequests)
```

<a id="sym-23225"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1523 · method

```
WriteFileIfChanged(FileItem FileItem, string Contents, ILogger Logger)
```

AST · строки 1523–1526

```
1525 Вызывает WriteFileIfChanged(FileItem, Contents, StringComparison.Ordinal, Logger)
```

<a id="sym-23226"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1535 · method

```
WriteFileIfChanged(FileItem FileItem, string Contents, StringComparison Comparison, ILogger Logger)
```

AST · строки 1535–1574

```
1538 Объявляет — FileReference Location = FileItem.Location;
1539 Если !FileItem.Exists
1541   Вызывает DirectoryReference.CreateDirectory(Location.Directory)
1542   Вызывает FileReference.WriteAllText(Location, Contents, GetEncodingForString(Contents))
1543   Вызывает FileItem.ResetCachedInfo()
1545   Вызывает RecordWriteFileIfChanged(FileItem.Location, bNew: true, bChanged: true, Logger)
1548 Иначе
1549   Объявляет — string CurrentContents = Utils.ReadAllText(FileItem.FullName);
1550   Если !String.Equals(CurrentContents, Contents, Comparison)
1552     Объявляет — FileReference BackupFile = new FileReference(FileItem.FullName + ".old");
1553     Защищённый блок — try
1555       Вызывает Logger.LogDebug("Updating {File}: contents have changed. Saving previous version to {BackupFile}.", FileItem.Location, BackupFile)
1556       Вызывает FileReference.Delete(BackupFile)
1557       Вызывает FileReference.Move(Location, BackupFile)
1559       Обработчик исключения — catch (Exception Ex)
1561         Вызывает Logger.LogWarning("Unable to rename {FileItem} to {BackupFile}", FileItem, BackupFile)
1562         Вызывает Logger.LogDebug(Ex, "{Ex}", ExceptionUtils.FormatExceptionDetails(Ex))
1564     Вызывает FileReference.WriteAllText(Location, Contents, GetEncodingForString(Contents))
1565     Вызывает FileItem.ResetCachedInfo()
1567     Вызывает RecordWriteFileIfChanged(FileItem.Location, bNew: false, bChanged: true, Logger)
1570   Иначе
1571     Вызывает RecordWriteFileIfChanged(FileItem.Location, bNew: false, bChanged: false, Logger)
```

<a id="sym-23227"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1582 · method

```
WriteFileIfChanged(FileItem FileItem, IEnumerable<string> ContentLines, ILogger Logger)
```

AST · строки 1582–1585

```
1584 Вызывает WriteFileIfChanged(FileItem, ContentLines, StringComparison.Ordinal, Logger)
```

<a id="sym-23228"></a>

## WriteFileIfChanged

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1594 · method

```
WriteFileIfChanged(FileItem FileItem, IEnumerable<string> ContentLines, StringComparison Comparison, ILogger Logger)
```

AST · строки 1594–1598

```
1596 Объявляет — string Contents = String.Join(Environment.NewLine, ContentLines);
1597 Вызывает WriteFileIfChanged(FileItem, Contents, Comparison, Logger)
```

<a id="sym-23229"></a>

## GetEncodingForString

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1607 · method

```
GetEncodingForString(string Str)
```

AST · строки 1607–1612

```
1611 Возвращает (Encoding.UTF8.GetByteCount(Str) != Str.Length) ? new UTF8Encoding(false) : Encoding.ASCII
```

<a id="sym-23230"></a>

## HardLinkOrCopyIfDifferent

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1621 · method

```
HardLinkOrCopyIfDifferent(string Path, string PathToTarget)
```

AST · строки 1621–1661

```
1623 Объявляет — FileInfo Info = new(Path), TargetInfo = new(PathToTarget);
1625 Если Info.Exists
1627   Если OperatingSystem.IsWindows()
1629     Область использования — using (SafeFileHandle Handle = File.OpenHandle(Path), HandleToTarget = File.OpenHandle(PathToTarget))
1631       Если !Windows.GetFileInformationByHandle(Handle, out Windows.BY_HANDLE_FILE_INFORMATION FileInformation) || !Windows.GetFileInformationByHandle(HandleToTarget, out Windows.BY_HANDLE_FILE_INFORMATION FileInformationToTarget)
1633         Выбрасывает исключение — throw Marshal.GetExceptionForHR(Marshal.GetHRForLastWin32Error())!;
1636       Если FileInformation.dwVolumeSerialNumber == FileInformationToTarget.dwVolumeSerialNumber && FileInformation.nFileIndexHigh == FileInformationToTarget.nFileIndexHigh && FileInformation.nFileIndexLow == FileInformationToTarget.nFileIndexLow
1638         Возвращает false
1644   Если Info.Length == TargetInfo.Length && Math.Abs((Info.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds) <= 1
1646     Возвращает false
1649   Вызывает Info.Delete()
1652 Если OperatingSystem.IsWindows() && Windows.CreateHardLink(Path, PathToTarget)
1654   Возвращает true
1657 Записывает в Info значение TargetInfo.CopyTo(Path)
1659 Записывает в Info.LastWriteTimeUtc значение TargetInfo.LastWriteTimeUtc
1660 Возвращает true
```

<a id="sym-23231"></a>

## LinkOrCopyIfDifferent

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1670 · method

```
LinkOrCopyIfDifferent(string Path, string PathToTarget)
```

AST · строки 1670–1731

```
1672 Объявляет — FileInfo Info = new(Path), TargetInfo = new(PathToTarget);
1674 Если Info.Exists
1676   Если Info.LinkTarget == null
1678     Если OperatingSystem.IsWindows()
1680       Область использования — using (SafeFileHandle Handle = File.OpenHandle(Path), HandleToTarget = File.OpenHandle(PathToTarget))
1682         Если !Windows.GetFileInformationByHandle(Handle, out Windows.BY_HANDLE_FILE_INFORMATION FileInformation) || !Windows.GetFileInformationByHandle(HandleToTarget, out Windows.BY_HANDLE_FILE_INFORMATION FileInformationToTarget)
1684           Выбрасывает исключение — throw Marshal.GetExceptionForHR(Marshal.GetHRForLastWin32Error())!;
1687         Если FileInformation.dwVolumeSerialNumber == FileInformationToTarget.dwVolumeSerialNumber && FileInformation.nFileIndexHigh == FileInformationToTarget.nFileIndexHigh && FileInformation.nFileIndexLow == FileInformationToTarget.nFileIndexLow
1689           Возвращает false
1695     Если Info.Length == TargetInfo.Length && Math.Abs((Info.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds) <= 1
1697       Возвращает false
1700   Иначе
1700     Если Info.LinkTarget == TargetInfo.FullName
1703       Если Math.Abs((Info.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds) <= 1
1705         Возвращает false
1708       Записывает в Info.LastWriteTimeUtc значение TargetInfo.LastWriteTimeUtc
1709       Возвращает true
1712   Вызывает Info.Delete()
1715 Если OperatingSystem.IsWindows() && Windows.CreateHardLink(Path, PathToTarget)
1717   Возвращает true
1720 Защищённый блок — try
1722   Вызывает Info.CreateAsSymbolicLink(TargetInfo.FullName)
1724   Обработчик исключения — catch (IOException)
1726     Записывает в Info значение TargetInfo.CopyTo(Path)
1729 Записывает в Info.LastWriteTimeUtc значение TargetInfo.LastWriteTimeUtc
1730 Возвращает true
```

<a id="sym-23232"></a>

## CreateHardLink

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1736 · method

```
CreateHardLink(string lpFileName, string lpExistingFileName, [Optional] nuint lpSecurityAttributes)
```

Явное объявление · строки 1736–1736

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-23233"></a>

## GetFileInformationByHandle

Source/Programs/UnrealBuildTool/System/Utils.cs, строка 1761 · method

```
GetFileInformationByHandle(SafeFileHandle hFile, out BY_HANDLE_FILE_INFORMATION lpFileInformation)
```

Явное объявление · строки 1761–1761

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-23234"></a>

## ToCpp

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 31 · method

```
ToCpp(this Role TheRole)
```

AST · строки 31–47

```
33 Выбор ветви — switch (TheRole)
34   Операция — { case Role.Use: return "EOperandRole::Use"; case Role.Immediate: return "EOperandRole::Immediate"; case Role.UnifyDef: return "EOperandRole::UnifyDef"; case Role.ClobberDef: return "EOperandRole::ClobberDef"; default: break; }
46 Возвращает "#error \"Unknown role.\""
```

<a id="sym-23235"></a>

## DefCppType

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 49 · method

```
DefCppType(this Argument TheArg)
```

AST · строки 49–63

```
51 Выбор ветви — switch (TheArg.Role)
52   Операция — { case Role.Use: return "FValueOperand"; case Role.Immediate: return $"{TheArg.CppTypeName}"; case Role.UnifyDef: // fallthrough case Role.ClobberDef: return "FRegisterIndex"; default: throw new ArgumentException("Unknown role."); }
```

<a id="sym-23236"></a>

## ToCpp

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 65 · method

```
ToCpp(this bool Bool)
```

AST · строки 65–68

```
67 Возвращает Bool ? "true" : "false"
```

<a id="sym-23237"></a>

## Yield

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 70 · method

```
Yield(this T item)
```

AST · строки 70–73

```
72 Передаёт управление итератору — yield return item;
```

<a id="sym-23238"></a>

## Argument

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 88 · method

```
Argument(string InName, Role InRole, Arity InArity, string InCppTypeName)
```

Границы Ctags · строки 88–94

```
90 Записывает в Name значение InName
91 Записывает в Role значение InRole
92 Записывает в Arity значение InArity
93 Записывает в CppTypeName значение InCppTypeName
```

<a id="sym-23239"></a>

## Constant

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 104 · method

```
Constant(string InName, string InCppType, Arity InArity, string InDefault)
```

Границы Ctags · строки 104–110

```
106 Записывает в Name значение InName
107 Записывает в CppType значение InCppType
108 Записывает в Arity значение InArity
109 Записывает в Default значение InDefault
```

<a id="sym-23240"></a>

## IsJump

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 112 · method

```
IsJump()
```

AST · строки 112–115

```
114 Возвращает CppType == "FLabelOffset"
```

<a id="sym-23241"></a>

## ToCpp

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 117 · method

```
ToCpp()
```

AST · строки 117–120

```
119 Возвращает CppType
```

<a id="sym-23242"></a>

## Instruction

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 135 · method

```
Instruction(string _Name)
```

Границы Ctags · строки 135–138

```
137 Записывает в Name значение _Name
```

<a id="sym-23243"></a>

## Arg

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 144 · method

```
Arg(string InName, Role InRole, Arity InArity, string InCppTypeName)
```

AST · строки 144–148

```
146 Вызывает Args.Add(new Argument(InName, InRole, InArity, InCppTypeName))
147 Возвращает this
```

<a id="sym-23244"></a>

## Arg

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 150 · method

```
Arg(string InName, Role InRole, Arity InArity)
```

AST · строки 150–153

```
152 Возвращает Arg(InName, InRole, InArity, "")
```

<a id="sym-23245"></a>

## Arg

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 155 · method

```
Arg(in string InName, in Role InRole)
```

AST · строки 155–158

```
157 Возвращает Arg(InName, InRole, Arity.Fixed)
```

<a id="sym-23246"></a>

## Const

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 160 · method

```
Const(string Name, string CppType, Arity InArity, string Default = "")
```

AST · строки 160–164

```
162 Вызывает Consts.Add(new Constant(Name, CppType, InArity, Default))
163 Возвращает this
```

<a id="sym-23247"></a>

## Const

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 166 · method

```
Const(string Name, string CppType, string Default = "")
```

AST · строки 166–169

```
168 Возвращает Const(Name, CppType, Arity.Fixed, Default)
```

<a id="sym-23248"></a>

## Jump

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 171 · method

```
Jump(string Name, Arity InArity)
```

AST · строки 171–175

```
173 Записывает в _Jumps значение true
174 Возвращает Const(Name, "FLabelOffset", InArity)
```

<a id="sym-23249"></a>

## Jump

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 177 · method

```
Jump(string Name)
```

AST · строки 177–180

```
179 Возвращает Jump(Name, Arity.Fixed)
```

<a id="sym-23250"></a>

## CapturesReturnEffectToken

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 182 · method

```
CapturesReturnEffectToken()
```

AST · строки 182–186

```
184 Записывает в _CapturesReturnEffectToken значение true
185 Возвращает this
```

<a id="sym-23251"></a>

## CapturesEffectTokens

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 188 · method

```
CapturesEffectTokens()
```

AST · строки 188–193

```
190 Записывает в _CapturesIncomingEffectToken значение true
191 Записывает в _CapturesReturnEffectToken значение true
192 Возвращает this
```

<a id="sym-23252"></a>

## CapturesBatchedRefs

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 195 · method

```
CapturesBatchedRefs()
```

AST · строки 195–199

```
197 Записывает в _CapturesBatchedRefs значение true
198 Возвращает this
```

<a id="sym-23253"></a>

## Suspends

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 201 · method

```
Suspends()
```

AST · строки 201–205

```
203 Записывает в _Suspends значение true
204 Возвращает this
```

<a id="sym-23254"></a>

## Yields

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 207 · method

```
Yields()
```

AST · строки 207–211

```
209 Записывает в _Yields значение true
210 Возвращает this
```

<a id="sym-23255"></a>

## Inst

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 227 · method

```
Inst(string Name)
```

AST · строки 227–232

```
229 Объявляет — Instruction I = new Instruction(Name);
230 Вызывает Instructions.Add(I)
231 Возвращает I
```

<a id="sym-23256"></a>

## Preamble

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 234 · method

```
Preamble()
```

AST · строки 234–241

```
236 Объявляет — StringBuilder S = new StringBuilder();
237 Вызывает S.Append("// Copyright Epic Games, Inc. All Rights Reserved.\n\n")
238 Вызывает S.Append("// WARNING: This code is autogenerated by VerseVMBytecodeGenerator.cs. Do not edit directly\n\n")
239 Вызывает S.Append("#pragma once\n\n")
240 Возвращает S.ToString()
```

<a id="sym-23257"></a>

## EmitBytecodeMacroList

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 243 · method

```
EmitBytecodeMacroList()
```

AST · строки 243–258

```
245 Объявляет — StringBuilder S = new StringBuilder();
246 Вызывает S.Append(Preamble())
248 Вызывает S.Append("// IWYU pragma: private, include \"VVMBytecodeOps.h\"\n\n")
250 Вызывает S.Append("#define VERSE_ENUM_OPS(v) \\\n")
251 Перебор — foreach (Instruction Inst in Instructions)
253   Вызывает S.Append($"    v({Inst.Name}) \\\n")
255 Вызывает S.Append('\n')
257 Возвращает S.ToString()
```

<a id="sym-23258"></a>

## EmitBytecodeAndCaptureDefs

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 260 · method

```
EmitBytecodeAndCaptureDefs()
```

AST · строки 260–621

```
262 Объявляет — StringBuilder S = new StringBuilder();
263 Вызывает S.Append(Preamble())
265 Вызывает S.Append("// IWYU pragma: private, include \"VVMBytecodesAndCaptures.h\"\n")
266 Вызывает S.Append("#include \"VerseVM/VVMSuspension.h\"\n\n")
268 Вызывает S.Append("namespace Verse {\n")
271 Перебор — foreach (Instruction Inst in Instructions)
273   Вызывает S.Append($"struct {Inst.CppName} : public FOp\n")
274   Вызывает S.Append("{\n")
277   Перебор — foreach (Argument Arg in Inst.Args)
279     Выбор ветви — switch (Arg.Arity)
280       Операция — { case Arity.Fixed: case Arity.Optional: if (Arg.Role == Role.Immediate) { S.Append($"    TWriteBarrier<{Arg.DefCppType()}> {Arg.Name};\n"); } else { S.Append($"    {Arg.DefCppType()} {Arg.Name};\n"); } break; case Arity.Variadic: if (Arg.Role == Role.Immediate) { S.Append($"    TOperandRange<TWriteBarrier<{Arg.DefCppType()}>> {Arg.Name};\n"); } else { S.Append($"    TOperandRange<{Arg.DefCppType()}> {Arg.Name};\n"); } break; }
304   Перебор — foreach (Constant Const in Inst.Consts)
306     Выбор ветви — switch (Const.Arity)
307       Операция — { case Arity.Fixed: S.Append($"    {Const.ToCpp()} {Const.Name};\n"); break; case Arity.Optional: S.Append($"    TOptional<{Const.ToCpp()}> {Const.Name};\n"); break; case Arity.Variadic: S.Append($"    TOperandRange<{Const.ToCpp()}> {Const.Name};\n"); break; }
319   Вызывает S.Append('\n')
321   Вызывает S.Append($"    static constexpr EOpcode StaticOpcode = EOpcode::{Inst.Name};\n")
322   Вызывает S.Append($"    static constexpr bool bHasJumps = {Inst._Jumps.ToCpp()};\n\n")
323   Вызывает S.Append($"    static constexpr bool bYields = {Inst._Yields.ToCpp()};\n\n")
326   Объявляет — bool bWriteBarrier = Inst.Args.Any(Arg => Arg.Role == Role.Immediate && Arg.Arity != Arity.Variadic);
327   Объявляет — IEnumerable<string> Context = bWriteBarrier ? Extensions.Yield("FAccessContext Context") : Enumerable.Empty<string>();
328   Объявляет — IEnumerable<string> Operands = Inst.Args.Select(Arg => { switch (Arg.Arity) { case Arity.Fixed: case Arity.Optional: if (Arg.Role == Role.Immediate) { if (Arg.CppTypeName == "VValue") { return $"VValue {Arg.Name}"; } else if (Arg.Arity == Arity.Fixed) { return $"{Arg.DefCppType()}& {Arg.Name}"; } else { return $"{Arg.DefCppType()}* {Arg.Name}"; } } else { return $"{Arg.DefCppType()} {Arg.Name}"; } case Arity.Variadic: if (Arg.Role == Role.Immediate) { return $"TOperandRange<TWriteBarrier<{Arg.DefCppType()}>> {Arg.Name}"; } else { return $"TOperandRange<{Arg.DefCppType()}> {Arg.Name}"; } default: return "UnknownArity"; } });
366   Объявляет — IEnumerable<string> Constants = Inst.Consts.Select(Const => { string Default = Const.Default.Length > 0 ? $" = {Const.Default}" : ""; switch (Const.Arity) { case Arity.Fixed: return $"{Const.ToCpp()} {Const.Name} {Default}"; case Arity.Optional: return $"TOptional<{Const.ToCpp()}> {Const.Name} {Default}"; case Arity.Variadic: return $"TOperandRange<{Const.ToCpp()}> {Const.Name} {Default}"; default: return "UnknownArity"; } });
381   Вызывает S.Append($"    {Inst.CppName}({String.Join(", ", Context.Concat(Operands).Concat(Constants))})\n")
382   Вызывает S.Append("        : FOp(StaticOpcode)\n")
383   Перебор — foreach (Argument Arg in Inst.Args)
385     Объявляет — string ContextString = (Arg.Role == Role.Immediate && Arg.Arity != Arity.Variadic) ? "Context, " : "";
386     Вызывает S.Append($"        , {Arg.Name}({ContextString}{Arg.Name})\n")
388   Перебор — foreach (Constant Const in Inst.Consts)
390     Вызывает S.Append($"        , {Const.Name}({Const.Name})\n")
392   Вызывает S.Append("    {}\n\n")
395   Вызывает EmitReflectionMethods(S, Inst, false)
396   Вызывает S.Append('\n')
398   Вызывает S.Append("    template <typename FunctionType>\n")
399   Вызывает S.Append("    AUTORTFM_INFER void ForEachJump(FunctionType&& Function)\n")
400   Вызывает S.Append("    {\n")
401   Перебор — foreach (Constant Const in Inst.Consts.Where(C => C.IsJump()))
403     Вызывает S.Append($"        Function({Const.Name}, TEXT(\"{Const.Name}\"));\n")
405   Вызывает S.Append("    }\n")
407   Вызывает S.Append("};\n")
408   Вызывает S.Append($"static_assert(alignof({Inst.CppName}) == OpAlignment);\n\n")
412 Перебор — foreach (Instruction Inst in Instructions.Where(I => I._Suspends))
414   Вызывает S.Append($"struct {Inst.CppCapturesName} : public FBytecodeSuspensionCaptures\n")
415   Вызывает S.Append("{\n")
418   Перебор — foreach (Argument Arg in Inst.Args)
420     Выбор ветви — switch (Arg.Arity)
421       Операция — { case Arity.Fixed: case Arity.Optional: if (Arg.Role == Role.Immediate) { S.Append($"    TWriteBarrier<{Arg.DefCppType()}> {Arg.Name};\n"); } else { S.Append($"    TWriteBarrier<VValue> {Arg.Name};  \n"); } break; case Arity.Variadic: if (Arg.Role == Role.Immediate) { S.Append($"    TArray<TWriteBarrier<{Arg.DefCppType()}>> {Arg.Name};\n"); } else { S.Append($"    TArray<TWriteBarrier<VValue>> {Arg.Name};\n"); } break; }
445   Если Inst._CapturesIncomingEffectToken
447     Вызывает S.Append($"    TWriteBarrier<VValue> IncomingEffectToken;\n")
449   Если Inst._CapturesReturnEffectToken
451     Вызывает S.Append($"    TWriteBarrier<VValue> ReturnEffectToken;\n")
453   Если Inst._CapturesBatchedRefs
455     Вызывает S.Append($"    TWriteBarrier<VBatchedRefs> BatchedRefs;\n")
457   Перебор — foreach (Constant Const in Inst.Consts)
459     Выбор ветви — switch (Const.Arity)
460       Операция — { case Arity.Fixed: S.Append($"    {Const.ToCpp()} {Const.Name};\n"); break; case Arity.Optional: S.Append($"    TOptional<{Const.ToCpp()}> {Const.Name};\n"); break; case Arity.Variadic: S.Append($"    TOperandRange<{Const.ToCpp()}> {Const.Name};\n"); break; }
472   Вызывает S.Append('\n')
476   Объявляет — IEnumerable<string> Context = Extensions.Yield("FAccessContext Context");
477   Объявляет — IEnumerable<string> Operands = Inst.Args.Select(Arg => { switch (Arg.Arity) { case Arity.Fixed: case Arity.Optional: if (Arg.Role == Role.Immediate) { if (Arg.CppTypeName == "VValue") { return $"VValue {Arg.Name}"; } else if (Arg.Arity == Arity.Fixed) { return $"{Arg.DefCppType()}& {Arg.Name}"; } else { return $"{Arg.DefCppType()}* {Arg.Name}"; } } else { return $"VValue {Arg.Name}"; } case Arity.Variadic: if (Arg.Role == Role.Immediate) { return $"TArray<TWriteBarrier<{Arg.DefCppType()}>>&& {Arg.Name}"; } else { return $"TArray<TWriteBarrier<VValue>>&& {Arg.Name}"; } default: return $"UnknownArity {Arg.Name}"; } });
515   Объявляет — IEnumerable<string> IncomingEffectToken = Inst._CapturesIncomingEffectToken ? Extensions.Yield("VValue IncomingEffectToken") : Enumerable.Empty<string>();
516   Объявляет — IEnumerable<string> ReturnEffectToken = Inst._CapturesReturnEffectToken ? Extensions.Yield("VValue ReturnEffectToken") : Enumerable.Empty<string>();
517   Объявляет — IEnumerable<string> BatchedRefs = Inst._CapturesBatchedRefs ? Extensions.Yield("VBatchedRefs* BatchedRefs") : Enumerable.Empty<string>();
518   Объявляет — IEnumerable<string> Constants = Inst.Consts.Select(Const => { switch (Const.Arity) { case Arity.Fixed: return $"{Const.ToCpp()} {Const.Name}"; case Arity.Optional: return $"TOptional<{Const.ToCpp()}> {Const.Name}"; case Arity.Variadic: return $"TOperandRange<{Const.ToCpp()}> {Const.Name}"; default: return $"UnknownArity {Const.Name}"; } });
532   Вызывает S.Append($"    {Inst.CppCapturesName}({String.Join(", ", Context.Concat(Operands).Concat(IncomingEffectToken).Concat(ReturnEffectToken).Concat(BatchedRefs).Concat(Constants))})\n")
533   Объявляет — string Prefix = ":";
534   Перебор — foreach (Argument Arg in Inst.Args)
536     Выбор ветви — switch (Arg.Arity)
537       Операция — { case Arity.Fixed: case Arity.Optional: S.Append($"        {Prefix} {Arg.Name}(Context, {Arg.Name})\n"); break; case Arity.Variadic: S.Append($"        {Prefix} {Arg.Name}(MoveTemp({Arg.Name}))\n"); break; }
546     Записывает в Prefix значение ","
548   Если Inst._CapturesIncomingEffectToken
550     Вызывает S.Append($"        {Prefix} IncomingEffectToken(Context, IncomingEffectToken)\n")
551     Записывает в Prefix значение ","
553   Если Inst._CapturesReturnEffectToken
555     Вызывает S.Append($"        {Prefix} ReturnEffectToken(Context, ReturnEffectToken)\n")
556     Записывает в Prefix значение ","
558   Если Inst._CapturesBatchedRefs
560     Вызывает S.Append($"        {Prefix} BatchedRefs(Context, BatchedRefs)\n")
561     Записывает в Prefix значение ","
563   Перебор — foreach (Constant Const in Inst.Consts)
565     Вызывает S.Append($"        {Prefix} {Const.Name}({Const.Name})\n")
566     Записывает в Prefix значение ","
568   Вызывает S.Append("    {}\n")
570   Вызывает S.Append('\n')
574   Вызывает S.Append($"    {Inst.CppCapturesName}(FAccessContext Context, const {Inst.CppCapturesName}& Other)\n")
575   Объявляет — string Prefix = ":";
576   Перебор — foreach (Argument Arg in Inst.Args)
578     Выбор ветви — switch (Arg.Arity)
579       Операция — { case Arity.Fixed: case Arity.Optional: S.Append($"        {Prefix} {Arg.Name}(Context, Other.{Arg.Name}.Get())\n"); break; case Arity.Variadic: S.Append($"        {Prefix} {Arg.Name}(Other.{Arg.Name})\n"); break; }
588     Записывает в Prefix значение ","
590   Если Inst._CapturesIncomingEffectToken
592     Вызывает S.Append($"        {Prefix} IncomingEffectToken(Context, Other.IncomingEffectToken.Get())\n")
593     Записывает в Prefix значение ","
595   Если Inst._CapturesReturnEffectToken
597     Вызывает S.Append($"        {Prefix} ReturnEffectToken(Context, Other.ReturnEffectToken.Get())\n")
598     Записывает в Prefix значение ","
600   Если Inst._CapturesBatchedRefs
602     Вызывает S.Append($"        {Prefix} BatchedRefs(Context, Other.BatchedRefs.Get())\n")
603     Записывает в Prefix значение ","
605   Перебор — foreach (Constant Const in Inst.Consts)
607     Вызывает S.Append($"        {Prefix} {Const.Name}(Other.{Const.Name})\n")
608     Записывает в Prefix значение ","
610   Вызывает S.Append("    {}\n")
612   Вызывает S.Append('\n')
614   Вызывает EmitReflectionMethods(S, Inst, true)
615   Вызывает S.Append("};\n\n")
618 Вызывает S.Append("} // namespace Verse\n")
620 Возвращает S.ToString()
```

<a id="sym-23259"></a>

## EmitReflectionMethods

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 623 · method

```
EmitReflectionMethods(StringBuilder S, Instruction Inst, bool bIsSuspensionCapture)
```

AST · строки 623–648

```
625 Вызывает S.Append("    template <typename FunctionType>\n")
626 Вызывает S.Append("    AUTORTFM_INFER void ForEachOperand(FunctionType&& Function)\n")
627 Вызывает S.Append("    {\n")
628 Перебор — foreach (Argument Arg in Inst.Args)
630   Вызывает S.Append($"        Function({Arg.Role.ToCpp()}, {Arg.Name}, TEXT(\"{Arg.Name}\"));\n")
632 Если bIsSuspensionCapture
634   Если Inst._CapturesIncomingEffectToken
636     Вызывает S.Append($"        Function({Role.Use.ToCpp()}, IncomingEffectToken, TEXT(\"IncomingEffectToken\"));\n")
638   Если Inst._CapturesReturnEffectToken
640     Вызывает S.Append($"        Function({Role.UnifyDef.ToCpp()}, ReturnEffectToken, TEXT(\"ReturnEffectToken\"));\n")
642   Если Inst._CapturesBatchedRefs
644     Вызывает S.Append($"        Function({Role.Use.ToCpp()}, BatchedRefs, TEXT(\"BatchedRefs\"));\n")
647 Вызывает S.Append("    }\n")
```

<a id="sym-23260"></a>

## EmitMakeCapturesFunctions

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 650 · method

```
EmitMakeCapturesFunctions()
```

AST · строки 650–748

```
652 Объявляет — StringBuilder S = new StringBuilder();
653 Вызывает S.Append(Preamble())
655 Перебор — foreach (Instruction Inst in Instructions.Where(I => I._Suspends))
657   Вызывает S.Append($"FORCEINLINE {Inst.CppCapturesName} MakeCaptures({Inst.CppName}& Op)\n{{\n")
659   Если Inst._CapturesIncomingEffectToken
661     Вызывает S.Append("    VValue IncomingEffectToken = EffectToken.Get(Context);\n")
662     Вызывает S.Append("    BumpEffectEpoch();\n")
664   Если Inst._CapturesReturnEffectToken
666     Вызывает S.Append("    VValue ReturnEffectToken = EffectToken.Get(Context);\n")
668   Перебор — foreach (Argument Arg in Inst.Args.Where(A => A.Arity == Arity.Variadic))
670     Если Arg.Role == Role.Immediate
672       Вызывает S.Append($"    TArray<TWriteBarrier<{Arg.DefCppType()}>> Array{Arg.Name};\n")
673       Вызывает S.Append($"    for (auto& CurrentValue : GetOperands(Op.{Arg.Name}))\n")
674       Вызывает S.Append($"    {{\n")
675       Если Arg.CppTypeName == "VValue"
677         Вызывает S.Append($"        Array{Arg.Name}.Add({{Context, CurrentValue.Get()}});\n")
680       Иначе
681         Вызывает S.Append($"        Array{Arg.Name}.Add({{Context, *CurrentValue}});\n")
683       Вызывает S.Append($"    }}\n")
686     Иначе
687       Вызывает S.Append($"    TArray<TWriteBarrier<VValue>> Array{Arg.Name};\n")
688       Вызывает S.Append($"    for (auto& CurrentValue : GetOperands(Op.{Arg.Name}))\n")
689       Вызывает S.Append($"    {{\n")
690       Вызывает S.Append($"        Array{Arg.Name}.Add({{Context, GetOperand(CurrentValue)}});\n")
691       Вызывает S.Append($"    }}\n")
694   Вызывает S.Append($"    return {Inst.CppCapturesName}(Context")
695   Перебор — foreach (Argument Arg in Inst.Args)
697     Выбор ветви — switch (Arg.Arity)
698       Операция — { case Arity.Fixed: case Arity.Optional: if (Arg.Role == Role.Immediate) { if (Arg.CppTypeName == "VValue") { S.Append($", Op.{Arg.Name}.Get()"); } else if (Arg.Arity == Arity.Fixed) { S.Append($", *Op.{Arg.Name}"); } else { S.Append($", Op.{Arg.Name}.Get()"); } } else { S.Append($", GetOperand(Op.{Arg.Name})"); } break; case Arity.Variadic: S.Append($", MoveTemp(Array{Arg.Name})"); break; }
726   Если Inst._CapturesIncomingEffectToken
728     Вызывает S.Append(", IncomingEffectToken")
730   Если Inst._CapturesReturnEffectToken
732     Вызывает S.Append(", ReturnEffectToken")
734   Если Inst._CapturesBatchedRefs
736     Вызывает S.Append(", BatchedRefs")
738   Перебор — foreach (Constant Const in Inst.Consts)
740     Вызывает S.Append($", Op.{Const.Name}")
742   Вызывает S.Append(");\n")
744   Вызывает S.Append("}\n\n")
747 Возвращает S.ToString()
```

<a id="sym-23261"></a>

## EmitCaptureSwitch

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 750 · method

```
EmitCaptureSwitch()
```

AST · строки 750–781

```
752 Объявляет — StringBuilder S = new StringBuilder();
753 Вызывает S.Append(Preamble())
755 Вызывает S.Append("// IWYU pragma: private, include \"VVMCaptureSwitch.h\"\n\n")
757 Вызывает S.Append("namespace Verse {\n")
758 Вызывает S.Append("template <typename TFunc>\n")
759 Вызывает S.Append("void VBytecodeSuspension::CaptureSwitch(const TFunc& Func)\n")
760 Вызывает S.Append("{\n")
761 Вызывает S.Append("    switch (Opcode)\n")
762 Вызывает S.Append("    {\n")
763 Перебор — foreach (Instruction Inst in Instructions.Where(I => I._Suspends))
765   Вызывает S.Append($"        case EOpcode::{Inst.Name}:\n")
766   Вызывает S.Append("        {\n")
767   Вызывает S.Append($"            Func(GetCaptures<{Inst.CppCapturesName}>());\n")
768   Вызывает S.Append("            break;\n")
769   Вызывает S.Append("        }\n")
771 Вызывает S.Append("        default:\n")
772 Вызывает S.Append("        {\n")
773 Вызывает S.Append("            V_DIE(\"Opcode doesn't have a captures\");\n")
774 Вызывает S.Append("            break;\n")
775 Вызывает S.Append("        }\n")
776 Вызывает S.Append("    }\n")
777 Вызывает S.Append("}\n")
778 Вызывает S.Append("} // namespace Verse\n")
780 Возвращает S.ToString()
```

<a id="sym-23262"></a>

## VerseVMBytecodeGenerator

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 783 · method

```
VerseVMBytecodeGenerator(ILogger Logger, DirectoryReference GenDirectory)
```

Границы Ctags · строки 783–798

```
785 Вызывает DefineOps()
787 Объявляет — Action<string, Func<string>> GenFile = (FileName, Method) => { FileReference File = FileReference.Combine(GenDirectory, FileName); bool bWritten = FileReference.WriteAllTextIfDifferent(File, Method()); Logger.LogDebug("\tWriting out generated header file. Changed:{Changed} Path:'{Path}'", bWritten, File); };
794 Вызывает GenFile("VVMBytecodeOps.gen.h", EmitBytecodeMacroList)
795 Вызывает GenFile("VVMBytecodesAndCaptures.gen.h", EmitBytecodeAndCaptureDefs)
796 Вызывает GenFile("VVMMakeCapturesFuncs.gen.h", EmitMakeCapturesFunctions)
797 Вызывает GenFile("VVMCaptureSwitch.gen.h", EmitCaptureSwitch)
```

<a id="sym-23263"></a>

## Generate

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 803 · method

```
Generate(ILogger Logger, DirectoryReference Directory)
```

AST · строки 803–807

```
805 Вызывает Logger.LogDebug("VerseVMBytecodeGenerator.Generate, generating CPP headers in: '{OutputDirectory}'", Directory)
806 Записывает в _ значение new VerseVMBytecodeGenerator(Logger, Directory)
```

<a id="sym-23264"></a>

## DefineOps

Source/Programs/UnrealBuildTool/System/VerseVMBytecodeGenerator.cs, строка 809 · method

```
DefineOps()
```

AST · строки 809–1353

```
811 Объявляет — string[] BinOps = { "Add", "Sub", "Mul", "Div", "Mod" };
815 Перебор — foreach (string Op in BinOps)
817   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("LeftSource", Role.Use) .Arg("RightSource", Role.Use) .Suspends()
824 Вызывает Inst("CanFastAppendToArrayFastFail") .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Ref", Role.Use) .Arg("MaybeMutableArray", Role.Use) .Jump("OnFailure") .Suspends()
831 Вызывает Inst("FastAppendToArray") .Arg("LeftSource", Role.Use) .Arg("RightSource", Role.Use) .CapturesReturnEffectToken() .Suspends()
837 Вызывает Inst("MutableAdd") .Arg("Dest", Role.UnifyDef) .Arg("LeftSource", Role.Use) .Arg("RightSource", Role.Use) .Suspends()
843 Объявляет — string[] UnaryOps = { "Neg", "Query" };
848 Перебор — foreach (string Op in UnaryOps)
850   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("Source", Role.Use) .Suspends()
856 Вызывает Inst("Err")
857 Вызывает Inst("Tracepoint") .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString")
860 Вызывает Inst("Move") .Arg("Dest", Role.UnifyDef) .Arg("Source", Role.Use)
863 Вызывает Inst("MoveTrailed") .Arg("Dest", Role.UnifyDef) .Arg("Source", Role.Use)
867 Вызывает Inst("MoveNonComparable") .Arg("Dest", Role.UnifyDef) .Arg("Source", Role.Use)
873 Вызывает Inst("Reset") .Arg("Dest", Role.ClobberDef) .Const("LiveRange", "BytecodeAnalysis::FLiveRange", "{}")
876 Вызывает Inst("ResetNonTrailed") .Arg("Dest", Role.ClobberDef) .Const("LiveRange", "BytecodeAnalysis::FLiveRange", "{}")
880 Вызывает Inst("Jump") .Jump("JumpOffset")
883 Вызывает Inst("JumpIfInitialized") .Arg("Source", Role.Use) .Jump("JumpOffset")
887 Вызывает Inst("Switch") .Arg("Which", Role.Use) .Jump("JumpOffsets", Arity.Variadic)
891 Объявляет — string[] FastFailBinaryOps = { "LtFastFail", "LteFastFail", "GtFastFail", "GteFastFail", "EqFastFail", "NeqFastFail", };
899 Перебор — foreach (string Op in FastFailBinaryOps)
901   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Lhs", Role.Use) .Arg("Rhs", Role.Use) .Jump("OnFailure") .Suspends()
910 Вызывает Inst("ArrayIndexFastFail") .Arg("Dest", Role.UnifyDef) .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Array", Role.Use) .Arg("Index", Role.Use) .Jump("OnFailure") .Suspends()
918 Вызывает Inst("TypeCastFastFail") .Arg("Dest", Role.UnifyDef) .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Type", Role.Use) .Arg("Value", Role.Use) .Jump("OnFailure") .Suspends()
926 Вызывает Inst("QueryFastFail") .Arg("Dest", Role.UnifyDef) .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Source", Role.Use) .Jump("OnFailure") .Suspends()
933 Вызывает Inst("EndFastFailureContext") .Arg("OuterLeniencyIndicator", Role.UnifyDef) .Arg("LeniencyIndicator", Role.Use) .Jump("OnDone")
943 Вызывает Inst("BeginFailureContext") .Jump("OnFailure") .Const("Id", "FFailureContextId")
946 Вызывает Inst("EndFailureContext") .Jump("Done") .Const("Id", "FFailureContextId")
950 Вызывает Inst("SelfTask") .Arg("Dest", Role.UnifyDef)
953 Вызывает Inst("BeginTask") .Arg("Dest", Role.UnifyDef) .Arg("Parent", Role.Use) .Const("bAddToTaskGroup", "bool") .Jump("OnYield")
958 Вызывает Inst("CallTask") .Arg("Dest", Role.UnifyDef) .Arg("Parent", Role.Use) .Arg("Callee", Role.Use) .Arg("Arguments", Role.Use, Arity.Variadic)
963 Вызывает Inst("EndTask") .Arg("Write", Role.ClobberDef, Arity.Optional) .Arg("Switch", Role.ClobberDef, Arity.Optional) .Arg("Value", Role.Use) .Arg("Which", Role.Use) .Arg("Signal", Role.Use, Arity.Optional) .Yields()
971 Вызывает Inst("BeginAwait") .CapturesReturnEffectToken() .Suspends()
974 Вызывает Inst("AwaitSuccess") .CapturesReturnEffectToken() .Suspends()
977 Вызывает Inst("EndAwait") .CapturesReturnEffectToken() .Suspends()
981 Вызывает Inst("BeginBatch") .CapturesReturnEffectToken() .CapturesBatchedRefs() .Suspends()
985 Вызывает Inst("EndBatch") .CapturesReturnEffectToken() .CapturesBatchedRefs() .Suspends()
990 Вызывает Inst("Yield") .Jump("ResumeOffset") .Yields()
994 Вызывает Inst("NewSemaphore") .Arg("Dest", Role.UnifyDef)
996 Вызывает Inst("WaitSemaphore") .Arg("Source", Role.Use) .Const("Count", "int32") .Yields()
1001 Вызывает Inst("Call") .Arg("Dest", Role.UnifyDef) .Arg("Callee", Role.Use) .Arg("Arguments", Role.Use, Arity.Variadic) .Arg("NamedArguments", Role.Immediate, Arity.Variadic, "VUniqueString") .Arg("NamedArgumentValues", Role.Use, Arity.Variadic) .Const("bCalleeYields", "bool", "true") .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1012 Вызывает Inst("CallWithSelf") .Arg("Dest", Role.UnifyDef) .Arg("Callee", Role.Use) .Arg("Self", Role.Use) .Arg("Arguments", Role.Use, Arity.Variadic) .Arg("NamedArguments", Role.Immediate, Arity.Variadic, "VUniqueString") .Arg("NamedArgumentValues", Role.Use, Arity.Variadic) .Const("bCalleeYields", "bool") .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1024 Вызывает Inst("Return") .Arg("Value", Role.Use)
1026 Вызывает Inst("ReturnTrailed") .Arg("Value", Role.Use)
1028 Вызывает Inst("ResumeUnwind")
1030 Вызывает Inst("NewRef") .Arg("Dest", Role.UnifyDef) .Arg("Domain", Role.Use, Arity.Optional)
1033 Вызывает Inst("NewPersistentOrSessionWeakMapRef") .Arg("Dest", Role.UnifyDef)
1036 Вызывает Inst("RefGet") .Arg("Dest", Role.UnifyDef) .Arg("Ref", Role.Use) .CapturesReturnEffectToken() .Suspends()
1042 Вызывает Inst("RefSet") .Arg("Ref", Role.Use) .Arg("Value", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1049 Вызывает Inst("RefSetLive") .Arg("Ref", Role.Use) .Arg("Value", Role.Use) .Arg("Task", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1057 Вызывает Inst("RefCallDomain") .Arg("Dest", Role.UnifyDef) .Arg("Ref", Role.Use) .Arg("Argument", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1065 Вызывает Inst("Freeze") .Arg("Dest", Role.UnifyDef) .Arg("Value", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1072 Вызывает Inst("Melt") .Arg("Dest", Role.UnifyDef) .Arg("Value", Role.Use) .Suspends()
1077 Вызывает Inst("Length") .Arg("Dest", Role.UnifyDef) .Arg("Container", Role.Use) .Suspends()
1082 Вызывает Inst("CallSet") .Arg("Container", Role.Use) .Arg("Index", Role.Use) .Arg("ValueToSet", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1090 Вызывает Inst("CallSetLive") .Arg("Container", Role.Use) .Arg("Index", Role.Use) .Arg("ValueToSet", Role.Use) .Arg("Task", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1099 Вызывает Inst("NewArray") .Arg("Dest", Role.UnifyDef) .Arg("Values", Role.Use, Arity.Variadic) .Suspends()
1104 Вызывает Inst("NewMutableArray") .Arg("Dest", Role.UnifyDef) .Arg("Values", Role.Use, Arity.Variadic) .Suspends()
1109 Вызывает Inst("NewMutableArrayWithCapacity") .Arg("Dest", Role.UnifyDef) .Arg("Size", Role.Use) .Suspends()
1117 Вызывает Inst("ArrayAdd") .Arg("Dest", Role.UnifyDef) .Arg("Container", Role.Use) .Arg("ValueToAdd", Role.Use) .Suspends()
1127 Вызывает Inst("InPlaceMakeImmutable") .Arg("Dest", Role.UnifyDef) .Arg("Container", Role.Use) .Suspends()
1132 Вызывает Inst("NewOption") .Arg("Dest", Role.UnifyDef) .Arg("Value", Role.Use) .Suspends()
1137 Вызывает Inst("NewMap") .Arg("Dest", Role.UnifyDef) .Arg("Keys", Role.Use, Arity.Variadic) .Arg("Values", Role.Use, Arity.Variadic) .Suspends()
1143 Вызывает Inst("MapKey") .Arg("Dest", Role.UnifyDef) .Arg("Map", Role.Use) .Arg("Index", Role.Use) .Suspends()
1149 Вызывает Inst("MapValue") .Arg("Dest", Role.UnifyDef) .Arg("Map", Role.Use) .Arg("Index", Role.Use) .Suspends()
1155 Вызывает Inst("NewClass") // This is what the newly-created class will unify to. .Arg("ClassDest", Role.UnifyDef) // This gets unified once the class finishes construction and clones the archetype with the new functions that are bound to new scopes. .Arg("ArchetypeDest", Role.UnifyDef) // This is the placeholder for the `VFunction` that contains the bytecode initializing the class fields. .Arg("ConstructorDest", Role.UnifyDef) .Arg("BlocksDest", Role.UnifyDef) .Arg("Package", Role.Immediate, Arity.Fixed, "VPackage") .Arg("RelativePath", Role.Immediate, Arity.Fixed, "VArray") .Arg("ClassName", Role.Immediate, Arity.Fixed, "VArray") .Arg("AttributeIndices", Role.Immediate, Arity.Variadic, "VValue") .Arg("Attributes", Role.Use, Arity.Variadic) .Arg("ImportStruct", Role.Immediate, Arity.Optional, "VValue") .Const("bNativeBound", "bool") .Const("ClassKind", "VClass::EKind") .Const("Flags", "VClass::EFlags") .Arg("Inherited", Role.Use, Arity.Variadic) .Arg("Archetype", Role.Immediate, Arity.Fixed, "VArchetype") // This is the `VProcedure` that actually contains the bytecode for creating/initializing the class fields. .Arg("ConstructorBody", Role.Immediate, Arity.Optional, "VProcedure") .Arg("Blocks", Role.Immediate, Arity.Optional, "VProcedure") .Suspends()
1179 Вызывает Inst("BindNativeClass") .Arg("Class", Role.Use) .Const("bImported", "bool") .Suspends()
1183 Вызывает Inst("ConstructNativeDefaultObject") .Arg("Class", Role.Use)
1185 Вызывает Inst("LoadImport") .Arg("Class", Role.Use) .Const("ImportPath", "FTopLevelAssetPath") .Yields()
1189 Вызывает Inst("JumpIfDefaultSubObject") .Arg("Object", Role.Use) .Jump("OnDefaultSubObject")
1192 Вызывает Inst("BeginModule") .Arg("Dest", Role.UnifyDef) .Arg("Package", Role.Use) .Arg("ModuleName", Role.Immediate, Arity.Fixed, "VUniqueString")
1196 Вызывает Inst("EndModule") .Arg("Module", Role.Use)
1198 Вызывает Inst("EndModuleData") .Arg("FieldName", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("Value", Role.Use) .Suspends()
1203 Объявляет — string[] NewObjectOps = ["NewObject", "NewObjectICClass"];
1204 Перебор — foreach (string Op in NewObjectOps)
1206   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("Archetype", Role.Use) .Arg("Class", Role.Use) .Const("CachedClass", "VClass*", "nullptr") .Const("EmergentTypeOffset", "uint32", "0") .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1217 Объявляет — string[] LoadFieldOps = ["LoadField", "LoadFieldICOffset", "LoadFieldICConstant", "LoadFieldICFunction", "LoadFieldICNativeFunction", "LoadFieldICAccessor"];
1218 Перебор — foreach (string Op in LoadFieldOps)
1220   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Const("EmergentTypeOffset", "uint32", "0") .Const("ICPayload", "uint64", "0") .Suspends()
1229 Вызывает Inst("LoadFieldFromSuper") .Arg("Dest", Role.UnifyDef) .Arg("Scope", Role.Use) .Arg("Self", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Suspends()
1238 Объявляет — string[] CreateFieldOps = ["CreateField", "CreateFieldICValueObjectConstant", "CreateFieldICValueObjectField", "CreateFieldICNativeStruct", "CreateFieldICUObject"];
1239 Перебор — foreach (string Op in CreateFieldOps)
1241   Вызывает Inst(Op) .Arg("LeniencyIndicator", Role.UnifyDef) .Arg("Token", Role.Use) .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .CapturesReturnEffectToken() .Jump("OnFailure") .Const("SourceEmergentTypeOffset", "uint32", "0") .Const("FieldIndex", "uint32", "0") .Const("NextEmergentTypeOffset", "uint32", "0") .Suspends()
1253 Вызывает Inst("UnifyField") .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("Value", Role.Use) .CapturesReturnEffectToken() .Suspends()
1259 Вызывает Inst("InitializeVar") .Arg("TokenDest", Role.UnifyDef) .Arg("Token", Role.Use) .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("Value", Role.Use) .Arg("ValueDomain", Role.Use, Arity.Optional) .Const("bCheckIfVariableAllocationIsAllowed", "bool") .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1271 Вызывает Inst("SetField") .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("Value", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1279 Вызывает Inst("SetFieldLive") .Arg("Object", Role.Use) .Arg("Name", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("Value", Role.Use) .Arg("Task", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1288 Вызывает Inst("UnifyNativeObject") .Arg("Token", Role.Use) .Arg("Object", Role.Use) .CapturesEffectTokens() .CapturesBatchedRefs() .Suspends()
1294 Вызывает Inst("UnwrapNativeConstructorWrapper") .Arg("Dest", Role.UnifyDef) .Arg("Object", Role.Use) .Suspends()
1299 Вызывает Inst("NewScope") .Arg("Dest", Role.UnifyDef) .Arg("ParentScope", Role.Use) .Arg("Captures", Role.Use, Arity.Variadic) .Suspends()
1305 Вызывает Inst("NewFunction") .Arg("Dest", Role.UnifyDef) .Arg("Procedure", Role.Use) .Arg("Self", Role.Use) .Arg("ParentScope", Role.Use) .Suspends()
1312 Вызывает Inst("LoadParentScope") .Arg("Dest", Role.UnifyDef) .Arg("Scope", Role.Use) .Suspends()
1317 Вызывает Inst("LoadCapture") .Arg("Dest", Role.UnifyDef) .Arg("Scope", Role.Use) .Const("Index", "uint32") .Suspends()
1323 Вызывает Inst("BeginProfileBlock") .Arg("Dest", Role.UnifyDef) .Suspends()
1326 Вызывает Inst("EndProfileBlock") .Arg("WallTimeStart", Role.Use) .Arg("UserTag", Role.Use) // Locus Info .Arg("SnippetPath", Role.Immediate, Arity.Fixed, "VUniqueString") .Arg("BeginRow", Role.Use) .Arg("BeginColumn", Role.Use) .Arg("EndRow", Role.Use) .Arg("EndColumn", Role.Use) .Suspends()
1336 Вызывает Inst("LoadConstructor") .Arg("Dest", Role.UnifyDef) .Arg("Class", Role.Use) .Suspends()
1341 Объявляет — string[] ComparisonOps = { "Neq", "Lt", "Lte", "Gt", "Gte" };
1345 Перебор — foreach (string Op in ComparisonOps)
1347   Вызывает Inst(Op) .Arg("Dest", Role.UnifyDef) .Arg("LeftSource", Role.Use) .Arg("RightSource", Role.Use) .Suspends()
```

<a id="sym-23265"></a>

## ISPCToolChain

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 19 · method

```
ISPCToolChain(ILogger InLogger)
```

Границы Ctags · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-23266"></a>

## GetVersionInfo

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 29 · method

```
GetVersionInfo(List<string> Lines)
```

AST · строки 29–40

```
31 Вызывает base.GetVersionInfo(Lines)
33 Если TargetRules?.bCompileISPC == true
35   Объявляет — string version = GetISPCHostCompilerVersion(BuildHostPlatform.Current.Platform).ReplaceLineEndings(" ");
36   Объявляет — string path = GetISPCHostCompilerPath(BuildHostPlatform.Current.Platform);
37   Вызывает Lines.Add($"Using ISPC compiler ({path})")
38   Вызывает Lines.Add($"  {version}")
```

<a id="sym-23267"></a>

## SetUpGlobalEnvironment

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 42 · method

```
SetUpGlobalEnvironment(ReadOnlyTargetRules Target, CppCompileEnvironment GlobalCompileEnvironment, LinkEnvironment GlobalLinkEnvironment)
```

AST · строки 42–49

```
44 Вызывает base.SetUpGlobalEnvironment(Target, GlobalCompileEnvironment, GlobalLinkEnvironment)
45 Записывает в ProjectFile значение Target.ProjectFile
46 Записывает в bMergeModules значение Target.bMergeModules
47 Записывает в bAllowUbaCompression значение Target.bAllowUbaCompression
48 Записывает в TargetRules значение Target
```

<a id="sym-23268"></a>

## GetExternalDependencies

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 51 · method

```
GetExternalDependencies(HashSet<FileItem> ExternalDependencies)
```

AST · строки 51–67

```
53 Вызывает base.GetExternalDependencies(ExternalDependencies)
55 Вызывает ExternalDependencies.Add(FileItem.GetItemByPath(GetISPCHostCompilerPath(BuildHostPlatform.Current.Platform)))
56 Объявляет — string? ISPCHostBytecodeCompilerPath = GetISPCHostBytecodeCompilerPath(BuildHostPlatform.Current.Platform);
57 Если ISPCHostBytecodeCompilerPath != null
59   Вызывает ExternalDependencies.Add(FileItem.GetItemByPath(ISPCHostBytecodeCompilerPath))
62 Если TargetRules != null
64   Объявляет — UEBuildPlatformSDK? SDK = UEBuildPlatformSDK.GetSDKForPlatform(TargetRules.Platform.ToString());
65   Вызывает ExternalDependencies.UnionWith(SDK?.ExternalDependencies ?? [])
```

<a id="sym-23269"></a>

## GetISPCCompileTargets

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 75 · method

```
GetISPCCompileTargets(UnrealTargetPlatform Platform, UnrealArch Arch)
```

AST · строки 75–113

```
77 Объявляет — List<string> ISPCTargets = [];
79 Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Windows) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Unix) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Apple)
83   Если Arch.bIsX64 || Arch == UnrealArch.Arm64ec
85     Вызывает ISPCTargets.AddRange(["avx512skx-i32x8", "avx2", "avx", "sse4"])
88   Иначе
89     Вызывает ISPCTargets.Add("neon")
92 Иначе
92   Если Platform == UnrealTargetPlatform.Android
94     Если Arch == UnrealArch.X64
96       Вызывает ISPCTargets.Add("sse4")
98     Иначе
98       Если Arch == UnrealArch.Arm64
100         Вызывает ISPCTargets.Add("neon")
103       Иначе
104         Вызывает Logger.LogWarning("Invalid Android architecture for ISPC. At least one architecture (arm64, x64) needs to be selected in the project settings to build")
108   Иначе
109     Вызывает Logger.LogWarning("Unsupported ISPC platform target!")
112 Возвращает ISPCTargets
```

<a id="sym-23270"></a>

## GetISPCOSTarget

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 120 · method

```
GetISPCOSTarget(UnrealTargetPlatform Platform)
```

AST · строки 120–145

```
122 Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Windows)
124   Возвращает "windows"
126 Иначе
126   Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Unix)
128     Возвращает "linux"
130   Иначе
130     Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Android)
132       Возвращает "android"
134     Иначе
134       Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.IOS)
136         Возвращает "ios"
138       Иначе
138         Если Platform == UnrealTargetPlatform.Mac
140           Возвращает "macos"
143 Вызывает Logger.LogWarning("Unsupported ISPC platform target!")
144 Возвращает String.Empty
```

<a id="sym-23271"></a>

## GetISPCArchTarget

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 153 · method

```
GetISPCArchTarget(UnrealTargetPlatform Platform, UnrealArch Arch)
```

AST · строки 153–169

```
155 Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Windows) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Unix) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Apple) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Android)
160   Если Arch.bIsX64 || Arch == UnrealArch.Arm64ec
162     Возвращает "x86-64"
164   Возвращает "aarch64"
167 Вызывает Logger.LogWarning("Unsupported ISPC platform target!")
168 Возвращает String.Empty
```

<a id="sym-23272"></a>

## GetISPCCpuTarget

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 176 · method

```
GetISPCCpuTarget(UnrealTargetPlatform Platform)
```

AST · строки 176–179

```
178 Возвращает null
```

<a id="sym-23273"></a>

## GetISPCHostCompilerPath

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 186 · method

```
GetISPCHostCompilerPath(UnrealTargetPlatform HostPlatform)
```

AST · строки 186–212

```
188 Объявляет — string ISPCCompilerPathCommon = Path.Combine(Unreal.EngineSourceDirectory.FullName, "ThirdParty", "Intel", "ISPC", "bin");
189 Объявляет — string ISPCArchitecturePath = "";
190 Объявляет — string ExeExtension = ".exe";
192 Если UEBuildPlatform.IsPlatformInGroup(HostPlatform, UnrealPlatformGroup.Windows)
194   Записывает в ISPCArchitecturePath значение "Windows"
196 Иначе
196   Если HostPlatform == UnrealTargetPlatform.Linux
198     Записывает в ISPCArchitecturePath значение "Linux"
199     Записывает в ExeExtension значение ""
201   Иначе
201     Если HostPlatform == UnrealTargetPlatform.Mac
203       Записывает в ISPCArchitecturePath значение "Mac"
204       Записывает в ExeExtension значение ""
207     Иначе
208       Вызывает Logger.LogWarning("Unsupported ISPC host!")
211 Возвращает Path.Combine(ISPCCompilerPathCommon, ISPCArchitecturePath, "ispc" + ExeExtension)
```

<a id="sym-23274"></a>

## GetISPCHostBytecodeCompilerPath

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 219 · method

```
GetISPCHostBytecodeCompilerPath(UnrealTargetPlatform HostPlatform)
```

AST · строки 219–223

```
222 Возвращает null
```

<a id="sym-23275"></a>

## GetISPCHostCompilerVersion

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 233 · method

```
GetISPCHostCompilerVersion(UnrealTargetPlatform platform)
```

AST · строки 233–248

```
235 Объявляет — string compilerPath = GetISPCHostCompilerPath(platform);
236 Возвращает s_ISPCCompilerVersions.GetOrAdd(compilerPath, new Lazy<string>(() => { if (File.Exists(compilerPath)) { return RunToolAndCaptureOutput(new FileReference(compilerPath), "--version", "(.*)")!; } else { Logger.LogWarning("No ISPC compiler at {CompilerPath}", compilerPath); return "-1"; } })).Value
```

<a id="sym-23276"></a>

## GetISPCObjectFileFormat

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 255 · method

```
GetISPCObjectFileFormat(UnrealTargetPlatform Platform)
```

AST · строки 255–267

```
257 Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Windows) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Unix) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Apple) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Android)
262   Возвращает "obj"
265 Вызывает Logger.LogWarning("Unsupported ISPC platform target!")
266 Возвращает String.Empty
```

<a id="sym-23277"></a>

## GetISPCObjectFileSuffix

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 274 · method

```
GetISPCObjectFileSuffix(UnrealTargetPlatform Platform)
```

AST · строки 274–289

```
276 Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Windows)
278   Возвращает ".obj"
280 Иначе
280   Если UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Unix) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Apple) || UEBuildPlatform.IsPlatformInGroup(Platform, UnrealPlatformGroup.Android)
284     Возвращает ".o"
287 Вызывает Logger.LogWarning("Unsupported ISPC platform target!")
288 Возвращает String.Empty
```

<a id="sym-23278"></a>

## EscapeDefinitionForISPC

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 291 · method

```
EscapeDefinitionForISPC(string Definition)
```

AST · строки 291–361

```
303 Объявляет — int DoubleQuoteCount = Definition.Count(c => c == '"');
304 Объявляет — bool bHasSingleQuote = Definition.Contains('\'', StringComparison.Ordinal);
305 Объявляет — bool bHasSpace = Definition.Contains(' ', StringComparison.Ordinal);
307 Объявляет — string Escaped = Definition;
309 Если DoubleQuoteCount > 0 || bHasSingleQuote || bHasSpace
311   Объявляет — int EqualsIndex = Definition.IndexOf('=', StringComparison.Ordinal);
312   Объявляет — string Name = Definition[0..EqualsIndex];
313   Объявляет — string Value = Definition[(EqualsIndex + 1)..];
315   Объявляет — string UnquotedValue = Value;
318   Если Value.StartsWith('"') && Value.EndsWith('"') && Value.Length != 1
320     Записывает в UnquotedValue значение Value[1..^1]
321     Обновляет DoubleQuoteCount операцией -= с 2
324   Если DoubleQuoteCount == 0 && (bHasSingleQuote || bHasSpace)
326     Записывает в Escaped значение $"{Name}=\"{UnquotedValue}\""
328   Иначе
328     Если !bHasSingleQuote && (bHasSpace || DoubleQuoteCount > 0)
331       Записывает в Escaped значение $"{Name}='{UnquotedValue}'"
334     Иначе
336       Объявляет — StringBuilder Requoted = new();
337       Перебор — foreach (char c in UnquotedValue)
339         Если c == '"'
341           Вызывает Requoted.Append("'\"'")
343         Иначе
343           Если c == '\''
345             Вызывает Requoted.Append("\"'\"")
347           Иначе
347             Если c == ' '
349               Вызывает Requoted.Append("\" \"")
352             Иначе
353               Вызывает Requoted.Append(c)
356       Записывает в Escaped значение $"{Name}={Requoted}"
360 Возвращает Escaped
```

<a id="sym-23279"></a>

## GetStringHash

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 369 · method

```
GetStringHash(string str, uint hash = 5381)
```

AST · строки 369–376

```
371 Цикл — for (int idx = 0; idx < str.Length; idx++)
373   Обновляет hash операцией += с (hash << 5) + str[idx]
375 Возвращает hash
```

<a id="sym-23280"></a>

## GetCacheBucket

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 383 · method

```
GetCacheBucket(ReadOnlyTargetRules target)
```

AST · строки 383–391

```
385 Объявляет — IEnumerable<string> strings = [ target.CacheSalt ?? String.Empty, // Optional salt target.BuildEnvironment.ToString(), // Unique or Share environment target.bMergeModules ? "MM2" : String.Empty // Merged modules will modify all object files ];
390 Возвращает strings.Aggregate(GetStringHash(String.Empty), (acc, str) => GetStringHash(str, acc))
```

<a id="sym-23281"></a>

## GenerateISPCHeaders

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 498 · method

```
GenerateISPCHeaders(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 498–668

```
500 Объявляет — CPPOutput Result = new();
502 Если !CompileEnvironment.bCompileISPC
504   Возвращает Result
507 Объявляет — CppRootPaths RootPaths = CompileEnvironment.RootPaths;
509 Объявляет — List<string> CompileTargets = GetISPCCompileTargets(CompileEnvironment.Platform, CompileEnvironment.Architecture);
511 Объявляет — List<string> GlobalArguments = [];
514 Объявляет — string TargetString = String.Join(',', CompileTargets);
516 Объявляет — string ISPCArch = GetISPCArchTarget(CompileEnvironment.Platform, CompileEnvironment.Architecture);
519 Вызывает GlobalArguments.Add($"--target-os={GetISPCOSTarget(CompileEnvironment.Platform)}")
520 Вызывает GlobalArguments.Add($"--arch={ISPCArch}")
521 Вызывает GlobalArguments.Add($"--target={TargetString}")
522 Вызывает GlobalArguments.Add($"--emit-{GetISPCObjectFileFormat(CompileEnvironment.Platform)}")
524 Объявляет — string? CpuTarget = GetISPCCpuTarget(CompileEnvironment.Platform);
525 Если !String.IsNullOrEmpty(CpuTarget)
527   Вызывает GlobalArguments.Add($"--cpu={CpuTarget}")
531 Если (CompileEnvironment.bIsBuildingDLL || CompileEnvironment.bIsBuildingLibrary) && !UEBuildPlatform.IsPlatformInGroup(CompileEnvironment.Platform, UnrealPlatformGroup.Microsoft) || UEBuildPlatform.IsPlatformInGroup(CompileEnvironment.Platform, UnrealPlatformGroup.Android)
536   Вызывает GlobalArguments.Add("--pic")
541 Перебор — foreach (DirectoryReference IncludePath in CompileEnvironment.UserIncludePaths)
543   Вызывает GlobalArguments.Add($"-I\"{NormalizeCommandLinePath(IncludePath, RootPaths)}\"")
547 Перебор — foreach (DirectoryReference SystemIncludePath in CompileEnvironment.SystemIncludePaths)
549   Вызывает GlobalArguments.Add($"-I\"{NormalizeCommandLinePath(SystemIncludePath, RootPaths)}\"")
553 Перебор — foreach (string Definition in CompileEnvironment.Definitions)
556   Если !Definition.Contains("\\\\U", StringComparison.Ordinal) && !Definition.Contains("\\\\u", StringComparison.Ordinal)
558     Вызывает GlobalArguments.Add($"-D{EscapeDefinitionForISPC(Definition)}")
562 Перебор — foreach (FileItem ISPCFile in InputFiles)
564   Объявляет — Action CompileAction = Graph.CreateAction(ActionType.Compile);
565   Записывает в CompileAction.RootPaths значение CompileEnvironment.RootPaths
567   Записывает в CompileAction.CommandDescription значение $"Generate Header [{ISPCArch}]"
568   Записывает в CompileAction.WorkingDirectory значение Unreal.EngineSourceDirectory
569   Записывает в CompileAction.CommandPath значение new FileReference(GetISPCHostCompilerPath(BuildHostPlatform.Current.Platform))
570   Записывает в CompileAction.StatusDescription значение Path.GetFileName(ISPCFile.AbsolutePath)
571   Записывает в CompileAction.CommandVersion значение GetISPCHostCompilerVersion(BuildHostPlatform.Current.Platform)
572   Записывает в CompileAction.ArtifactMode значение ArtifactMode.Enabled
573   Записывает в CompileAction.CacheBucket значение GetISPCCacheBucket(TargetRules, CompileEnvironment)
575   Записывает в CompileAction.bCanExecuteRemotely значение true
576   Записывает в CompileAction.bCanExecuteInUBACrossArchitecture значение false
578   Если RuntimeInformation.ProcessArchitecture == Architecture.Arm64
580     Записывает в CompileAction.bCanExecuteInUBA значение false
584   Записывает в CompileAction.bCanExecuteRemotelyWithXGE значение false
587   Записывает в CompileAction.bCanExecuteRemotelyWithSNDBS значение false
589   Объявляет — List<string> Arguments = [ // Add the ISPC obj file as a prerequisite of the action. $"\"{NormalizeCommandLinePath(ISPCFile, RootPaths)}\"", ];
596   Объявляет — FileItem ISPCIncludeHeaderFile = FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, Path.GetFileName(ISPCFile.AbsolutePath) + ".generated.dummy.h" ) );
604   Вызывает CompileAction.ProducedItems.Add(ISPCIncludeHeaderFile)
608   Если CompileTargets.Count > 1
610     Перебор — foreach (string Target in CompileTargets)
612       Объявляет — string HeaderTarget = Target;
614       Если Target.Contains('-', StringComparison.Ordinal)
617         Записывает в HeaderTarget значение Target.Split('-')[0]
620       Объявляет — FileItem ISPCTargetIncludeHeaderFile = FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, Path.GetFileName(ISPCFile.AbsolutePath) + ".generated.dummy_" + HeaderTarget + ".h" ) );
626       Вызывает CompileAction.ProducedItems.Add(ISPCTargetIncludeHeaderFile)
631   Вызывает Arguments.Add($"-h \"{NormalizeCommandLinePath(ISPCIncludeHeaderFile, RootPaths)}\"")
634   Объявляет — FileItem DependencyListFile = FileItem.GetItemByFileReference(FileReference.Combine(OutputDir, Path.GetFileName(ISPCFile.AbsolutePath) + ".txt"));
635   Вызывает Arguments.Add($"-MMM \"{NormalizeCommandLinePath(DependencyListFile, RootPaths)}\"")
636   Записывает в CompileAction.DependencyListFile значение DependencyListFile
637   Вызывает CompileAction.ProducedItems.Add(DependencyListFile)
639   Вызывает Arguments.AddRange(GlobalArguments)
641   Объявляет — FileReference ResponseFileName = GetResponseFileName(ISPCIncludeHeaderFile);
642   Записывает в CompileAction.ResponseFileContents значение [.. Arguments.Select(x => Utils.ExpandVariables(x))]
643   Объявляет — FileItem ResponseFileItem = Graph.CreateIntermediateTextFile(ResponseFileName, CompileAction.ResponseFileContents);
644   Записывает в CompileAction.CommandArguments значение $"@\"{NormalizeCommandLinePath(ResponseFileName, RootPaths)}\""
645   Вызывает CompileAction.PrerequisiteItems.Add(ResponseFileItem)
648   Вызывает CompileAction.PrerequisiteItems.Add(ISPCFile)
650   Объявляет — FileItem ISPCFinalHeaderFile = FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, Path.GetFileName(ISPCFile.AbsolutePath) + ".generated.h" ) );
658   Объявляет — Action CopyAction = Graph.CreateCopyAction(ISPCIncludeHeaderFile, ISPCFinalHeaderFile);
659   Записывает в CopyAction.CommandDescription значение $"{CopyAction.CommandDescription} [{ISPCArch}]"
660   Вызывает CopyAction.DeleteItems.Clear()
661   Вызывает CopyAction.PrerequisiteItems.Add(ISPCFile)
662   Записывает в CopyAction.bShouldOutputStatusDescription значение false
664   Вызывает Result.GeneratedHeaderFiles.Add(ISPCFinalHeaderFile)
667 Возвращает Result
```

<a id="sym-23282"></a>

## CompileISPCFiles

Source/Programs/UnrealBuildTool/ToolChain/ISPCToolChain.cs, строка 670 · method

```
CompileISPCFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 670–975

```
672 Объявляет — CPPOutput Result = new();
674 Если !CompileEnvironment.bCompileISPC
676   Возвращает Result
679 Объявляет — CppRootPaths RootPaths = CompileEnvironment.RootPaths;
681 Объявляет — List<string> CompileTargets = GetISPCCompileTargets(CompileEnvironment.Platform, CompileEnvironment.Architecture);
683 Объявляет — List<string> GlobalArguments = [];
686 Объявляет — string TargetString = "";
687 Перебор — foreach (string Target in CompileTargets)
689   Если Target == CompileTargets[^1]
691     Обновляет TargetString операцией += с Target
694   Иначе
695     Обновляет TargetString операцией += с Target + ","
700 Объявляет — string PlatformObjectFileFormat = GetISPCObjectFileFormat(CompileEnvironment.Platform);
701 Объявляет — string ISPCArch = GetISPCArchTarget(CompileEnvironment.Platform, CompileEnvironment.Architecture);
703 Вызывает GlobalArguments.Add($"--target-os={GetISPCOSTarget(CompileEnvironment.Platform)}")
704 Вызывает GlobalArguments.Add($"--arch={ISPCArch}")
705 Вызывает GlobalArguments.Add($"--target={TargetString}")
706 Вызывает GlobalArguments.Add($"--emit-{PlatformObjectFileFormat}")
708 Объявляет — string? CpuTarget = GetISPCCpuTarget(CompileEnvironment.Platform);
709 Если !String.IsNullOrEmpty(CpuTarget)
711   Вызывает GlobalArguments.Add($"--cpu={CpuTarget}")
714 Объявляет — bool bByteCodeOutput = (PlatformObjectFileFormat == "llvm");
716 Объявляет — List<string> CommonArgs = [];
717 Если CompileEnvironment.Configuration == CppConfiguration.Debug
719   Если CompileEnvironment.Platform == UnrealTargetPlatform.Mac
722     Вызывает CommonArgs.Add("-O0")
729   Иначе
730     Вызывает CommonArgs.Add("-g -O0")
734 Иначе
735   Вызывает CommonArgs.Add("-O3")
737 Вызывает GlobalArguments.AddRange(CommonArgs)
740 Если (CompileEnvironment.bIsBuildingDLL || CompileEnvironment.bIsBuildingLibrary) && !UEBuildPlatform.IsPlatformInGroup(CompileEnvironment.Platform, UnrealPlatformGroup.Microsoft) || UEBuildPlatform.IsPlatformInGroup(CompileEnvironment.Platform, UnrealPlatformGroup.Android)
745   Вызывает GlobalArguments.Add("--pic")
749 Перебор — foreach (DirectoryReference IncludePath in CompileEnvironment.UserIncludePaths)
751   Вызывает GlobalArguments.Add($"-I\"{NormalizeCommandLinePath(IncludePath, RootPaths)}\"")
755 Перебор — foreach (DirectoryReference SystemIncludePath in CompileEnvironment.SystemIncludePaths)
757   Вызывает GlobalArguments.Add($"-I\"{NormalizeCommandLinePath(SystemIncludePath, RootPaths)}\"")
761 Перебор — foreach (string Definition in CompileEnvironment.Definitions)
764   Если !Definition.Contains("\\\\U", StringComparison.Ordinal) && !Definition.Contains("\\\\u", StringComparison.Ordinal)
766     Вызывает GlobalArguments.Add($"-D{EscapeDefinitionForISPC(Definition)}")
770 Перебор — foreach (FileItem ISPCFile in InputFiles)
772   Объявляет — Action CompileAction = Graph.CreateAction(ActionType.Compile);
773   Записывает в CompileAction.RootPaths значение RootPaths
774   Записывает в CompileAction.CommandDescription значение $"Compile [{ISPCArch}]"
775   Записывает в CompileAction.WorkingDirectory значение Unreal.EngineSourceDirectory
776   Записывает в CompileAction.CommandPath значение new FileReference(GetISPCHostCompilerPath(BuildHostPlatform.Current.Platform))
777   Записывает в CompileAction.StatusDescription значение Path.GetFileName(ISPCFile.AbsolutePath)
778   Записывает в CompileAction.CommandVersion значение GetISPCHostCompilerVersion(BuildHostPlatform.Current.Platform).ToString()
779   Если bAllowUbaCompression
781     Записывает в CompileAction.CommandVersion значение $"{CompileAction.CommandVersion} Compressed"
784   Записывает в CompileAction.bCanExecuteRemotely значение true
785   Записывает в CompileAction.bCanExecuteInUBACrossArchitecture значение false
787   Если RuntimeInformation.ProcessArchitecture == Architecture.Arm64
789     Записывает в CompileAction.bCanExecuteInUBA значение false
793   Записывает в CompileAction.bCanExecuteRemotelyWithXGE значение false
796   Записывает в CompileAction.bCanExecuteRemotelyWithSNDBS значение false
798   Записывает в CompileAction.ArtifactMode значение ArtifactMode.Enabled
799   Записывает в CompileAction.CacheBucket значение GetISPCCacheBucket(TargetRules, CompileEnvironment)
801   Объявляет — List<string> Arguments = [ // Add the ISPC file to be compiled. $"\"{NormalizeCommandLinePath(ISPCFile, RootPaths)}\"", ];
807   Объявляет — List<FileItem> CompiledISPCObjFiles = [];
809   Объявляет — string FileName = Path.GetFileName(ISPCFile.AbsolutePath);
811   Объявляет — string CompiledISPCObjFileSuffix = bByteCodeOutput ? ".bc" : GetISPCObjectFileSuffix(CompileEnvironment.Platform);
812   Перебор — foreach (string Target in CompileTargets)
814     Объявляет — string ObjTarget = Target;
816     Если Target.Contains('-', StringComparison.Ordinal)
819       Записывает в ObjTarget значение Target.Split('-')[0]
822     Объявляет — FileItem CompiledISPCObjFile;
824     Если CompileTargets.Count > 1
826       Записывает в CompiledISPCObjFile значение FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, FileName + "_" + ObjTarget + CompiledISPCObjFileSuffix ) )
834     Иначе
835       Записывает в CompiledISPCObjFile значение FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, FileName + CompiledISPCObjFileSuffix ) )
844     Вызывает CompiledISPCObjFiles.Add(CompiledISPCObjFile)
848   Объявляет — FileItem CompiledISPCObjFileNoISA = FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, FileName + CompiledISPCObjFileSuffix ) );
855   Если CompileTargets.Count > 1
857     Вызывает CompiledISPCObjFiles.Add(CompiledISPCObjFileNoISA)
861   Вызывает Arguments.Add($"-o \"{NormalizeCommandLinePath(CompiledISPCObjFileNoISA, RootPaths)}\"")
864   Если CompileEnvironment.bPrintTimingInfo
866     Объявляет — FileItem TraceFile = FileItem.GetItemByFileReference(new($"{CompiledISPCObjFileNoISA}.json"));
867     Вызывает Arguments.Add("--time-trace")
868     Вызывает CompileAction.ProducedItems.Add(TraceFile)
871   Вызывает Arguments.AddRange(GlobalArguments)
874   Объявляет — FileItem DependencyListFile = FileItem.GetItemByFileReference(FileReference.Combine(OutputDir, FileName + ".txt"));
875   Записывает в CompileAction.DependencyListFile значение DependencyListFile
876   Вызывает CompileAction.PrerequisiteItems.Add(DependencyListFile)
878   Вызывает CompileAction.ProducedItems.UnionWith(CompiledISPCObjFiles)
880   Объявляет — FileReference ResponseFileName = GetResponseFileName(CompiledISPCObjFileNoISA);
881   Записывает в CompileAction.ResponseFileContents значение [.. Arguments.Select(x => Utils.ExpandVariables(x))]
882   Объявляет — FileItem ResponseFileItem = Graph.CreateIntermediateTextFile(ResponseFileName, CompileAction.ResponseFileContents);
884   Объявляет — string AdditionalArguments = "";
886   Если !bByteCodeOutput && bMergeModules
889     Записывает в AdditionalArguments значение " /EXTRACTEXPORTS"
890     Вызывает CompileAction.ProducedItems.Add(FileItem.GetItemByFileReference(FileReference.Combine(OutputDir, FileName + ".exi")))
892     Перебор — foreach (FileItem file in CompiledISPCObjFiles)
894       Вызывает CompileAction.ProducedItems.Add(FileItem.GetItemByFileReference(file.Location.ChangeExtension(".exi")))
898   Записывает в CompileAction.CommandArguments значение $"@\"{NormalizeCommandLinePath(ResponseFileName, RootPaths)}\"{AdditionalArguments}"
899   Вызывает CompileAction.PrerequisiteItems.Add(ResponseFileItem)
902   Вызывает CompileAction.PrerequisiteItems.Add(ISPCFile)
904   Если bByteCodeOutput
907     Объявляет — string? ByteCodeCompilerPath = GetISPCHostBytecodeCompilerPath(BuildHostPlatform.Current.Platform);
908     Если ByteCodeCompilerPath != null
910       Объявляет — List<FileItem> FinalObjectFiles = [];
911       Перебор — foreach (FileItem CompiledBytecodeObjFile in CompiledISPCObjFiles)
913         Объявляет — string FileNameWithoutExtension = Path.GetFileNameWithoutExtension(CompiledBytecodeObjFile.AbsolutePath);
914         Объявляет — FileItem FinalCompiledISPCObjFile = FileItem.GetItemByFileReference( FileReference.Combine( OutputDir, FileNameWithoutExtension + GetISPCObjectFileSuffix(CompileEnvironment.Platform) ) );
921         Объявляет — Action PostCompileAction = Graph.CreateAction(ActionType.Compile);
923         Объявляет — List<string> PostCompileArgs = [ $"\"{NormalizeCommandLinePath(CompiledBytecodeObjFile, RootPaths)}\"", "-c", .. CommonArgs, $"-o \"{NormalizeCommandLinePath(FinalCompiledISPCObjFile, RootPaths)}\"", ];
931         Если bMergeModules
934           Записывает в AdditionalArguments значение " /EXTRACTEXPORTS"
935           Вызывает PostCompileAction.ProducedItems.Add(FileItem.GetItemByFileReference(FileReference.Combine(OutputDir, FileNameWithoutExtension + ".exi")))
939         Объявляет — FileReference PostCompileResponseFileName = GetResponseFileName(FinalCompiledISPCObjFile);
940         Записывает в PostCompileAction.ResponseFileContents значение [.. PostCompileArgs.Select(x => Utils.ExpandVariables(x))]
941         Объявляет — FileItem PostCompileResponseFileItem = Graph.CreateIntermediateTextFile(PostCompileResponseFileName, PostCompileAction.ResponseFileContents);
942         Записывает в PostCompileAction.CommandArguments значение $"@\"{NormalizeCommandLinePath(PostCompileResponseFileName, RootPaths)}\"{AdditionalArguments}"
943         Вызывает PostCompileAction.PrerequisiteItems.Add(PostCompileResponseFileItem)
945         Вызывает PostCompileAction.PrerequisiteItems.Add(CompiledBytecodeObjFile)
946         Вызывает PostCompileAction.ProducedItems.Add(FinalCompiledISPCObjFile)
947         Записывает в PostCompileAction.CommandDescription значение $"CompileByteCode [{ISPCArch}]"
948         Записывает в PostCompileAction.WorkingDirectory значение Unreal.EngineSourceDirectory
949         Записывает в PostCompileAction.CommandPath значение new FileReference(ByteCodeCompilerPath)
950         Записывает в PostCompileAction.StatusDescription значение Path.GetFileName(ISPCFile.AbsolutePath)
951         Записывает в CompileAction.CommandVersion значение GetISPCHostCompilerVersion(BuildHostPlatform.Current.Platform).ToString()
952         Если bAllowUbaCompression
954           Записывает в CompileAction.CommandVersion значение $"{CompileAction.CommandVersion} Compressed"
957         Записывает в PostCompileAction.RootPaths значение RootPaths
958         Записывает в PostCompileAction.ArtifactMode значение ArtifactMode.Enabled
959         Записывает в PostCompileAction.CacheBucket значение GetISPCCacheBucket(TargetRules, CompileEnvironment)
962         Записывает в PostCompileAction.bCanExecuteRemotelyWithXGE значение false
964         Вызывает FinalObjectFiles.Add(FinalCompiledISPCObjFile)
967       Записывает в CompiledISPCObjFiles значение FinalObjectFiles
971   Вызывает Result.ObjectFiles.AddRange(CompiledISPCObjFiles)
974 Возвращает Result
```

<a id="sym-23283"></a>

## ValidateTarget

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 20 · method

```
ValidateTarget(TargetRules Target)
```

AST · строки 20–28

```
22 Записывает в Target.DebugInfo значение DebugInfoMode.None
23 Записывает в Target.bDisableLinking значение true
24 Записывает в Target.bUsePCHFiles значение false
25 Записывает в Target.bUseSharedPCHs значение false
26 Записывает в Target.bUseUnityBuild значение false
27 Записывает в Target.bCompileISPC значение false
```

<a id="sym-23284"></a>

## IWYUToolChain

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 30 · method

```
IWYUToolChain(ReadOnlyTargetRules target, ISPCToolChain internalToolChain, ILogger InLogger)
```

Границы Ctags · строки 30–52

```
32 Если !OperatingSystem.IsWindows()
34   Выбрасывает исключение — throw new BuildException("IWYU only works on win64 x64 platform");
36 Если target.Platform != UnrealTargetPlatform.Win64
38   Выбрасывает исключение — throw new BuildException("IWYU only works on win64 targets. Epic is using UnrealEditor win64 development when running iwyu");
41 Записывает в TargetPlatform значение target.Platform
42 Записывает в InnerToolChain значение internalToolChain
45 Записывает в IWYUMappingFile значение FileReference.Combine(Unreal.EngineDirectory, RelativePathToIWYUDirectory, "ue_mapping.imp").ToNormalizedPath()
46 Если IWYUMappingFile == null
48   Выбрасывает исключение — throw new BuildException("It seems you don't have access to NotForLicensees folder.\n" + "IWYU is not yet released to the public." + "We are working on validating so we can release the modified iwyu exe");
```

<a id="sym-23285"></a>

## GetToolChainInfo

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 54 · method

```
GetToolChainInfo()
```

AST · строки 54–78

```
56 Если TargetPlatform == UnrealTargetPlatform.Linux
58   Объявляет — LinuxPlatformSDK PlatformSDK = new LinuxPlatformSDK(Logger);
59   Объявляет — DirectoryReference? BaseLinuxPath = PlatformSDK.GetBaseLinuxPathForArchitecture(LinuxPlatform.DefaultHostArchitecture);
61   Объявляет — SourceFileMetadataCache MetadataCache = SourceFileMetadataCache.CreateHierarchy(null, Logger);
62   Объявляет — CppCompileEnvironment CrossCompileEnvironment = new CppCompileEnvironment(UnrealTargetPlatform.Linux, CppConfiguration.Development, new(LinuxPlatform.DefaultHostArchitecture), MetadataCache);
64   Вызывает CrossCompilingArguments.Add($"--sysroot=\"{NormalizeCommandLinePath(BaseLinuxPath!, CrossCompileEnvironment.RootPaths)}\"")
66   Объявляет — FileReference ClangPath = FileReference.Combine(BaseLinuxPath!, "bin", $"clang++{BuildHostPlatform.Current.BinarySuffix}");
67   Объявляет — ClangToolChainInfo CompilerToolChainInfo = new ClangToolChainInfo(BaseLinuxPath, ClangPath, null!, Logger);
70   Объявляет — string ClangVersionString = (CompilerToolChainInfo.ClangVersion.Major >= 16) ? CompilerToolChainInfo.ClangVersion.Major.ToString() : CompilerToolChainInfo.ClangVersion.ToString();
71   Объявляет — DirectoryReference SystemPath = DirectoryReference.Combine(BaseLinuxPath!, "lib", "clang", ClangVersionString, "include");
72   Вызывает CrossCompilingArguments.Add(GetSystemIncludePathArgument(SystemPath, CrossCompileEnvironment))
75 Объявляет — FileReference IWYUPath = FileReference.Combine(Unreal.EngineDirectory, RelativePathToIWYUDirectory, @"include-what-you-use.exe");
77 Возвращает new ClangToolChainInfo(IWYUPath.Directory, IWYUPath, IWYUPath, Logger)
```

<a id="sym-23286"></a>

## GetFileNameFromExtension

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 80 · method

```
GetFileNameFromExtension(string AbsolutePath, string Extension)
```

AST · строки 80–90

```
82 Объявляет — string FileName = Path.GetFileName(AbsolutePath);
84 Если Extension == ".o"
86   Записывает в Extension значение ".iwyu"
89 Возвращает FileName + Extension
```

<a id="sym-23287"></a>

## NormalizeCommandLinePath

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 93 · method

```
NormalizeCommandLinePath(FileSystemReference Reference, CppRootPaths RootPath)
```

AST · строки 93–100

```
95 Если RootPath.GetVfsOverlayPath(Reference, out string? VfsPath)
97   Возвращает VfsPath
99 Возвращает Reference.FullName.Replace('\\', '/')
```

<a id="sym-23288"></a>

## NormalizeCommandLinePath

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 103 · method

```
NormalizeCommandLinePath(FileItem Item, CppRootPaths RootPath)
```

AST · строки 103–106

```
105 Возвращает NormalizeCommandLinePath(Item.Location, RootPath)
```

<a id="sym-23289"></a>

## ShouldUseLibcxx

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 111 · method

```
ShouldUseLibcxx()
```

AST · строки 111–120

```
114 Объявляет — string? UseLibcxxEnvVarOverride = Environment.GetEnvironmentVariable("UE_LINUX_USE_LIBCXX");
115 Если String.IsNullOrEmpty(UseLibcxxEnvVarOverride) || UseLibcxxEnvVarOverride == "1"
117   Возвращает true
119 Возвращает false
```

<a id="sym-23290"></a>

## GetCompileArguments_Global

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 122 · method

```
GetCompileArguments_Global(CppCompileEnvironment CompileEnvironment, List<string> Arguments)
```

AST · строки 122–187

```
124 Если CompileEnvironment.bHasSharedResponseFile
126   Завершает вызов без значения
129 Вызывает Arguments.Add(GetPreprocessorDefinitionArgument("UE_DIRECT_HEADER_COMPILE=1"))
130 Вызывает Arguments.Add(GetPreprocessorDefinitionArgument("PLATFORM_COMPILER_IWYU=1"))
132 Вызывает Arguments.Add("-Xiwyu --mapping_file=" + IWYUMappingFile)
133 Вызывает Arguments.Add("-Xiwyu --no_default_mappings")
135 Вызывает Arguments.Add("-Xiwyu --prefix_header_includes=keep")
138 Вызывает Arguments.Add("-Xiwyu --cxx17ns")
140 Записывает в CompileEnvironment.CppCompileWarnings.UnusedWarningLevel значение WarningLevel.Off
142 Вызывает Arguments.Add("-Wno-delete-incomplete")
143 Вызывает Arguments.Add("-Wno-unknown-warning-option")
145 Если TargetPlatform == UnrealTargetPlatform.Win64
147   Вызывает Arguments.Add("--driver-mode=cl")
148   Объявляет — VCToolChain vcToolChain = (VCToolChain)InnerToolChain;
149   Вызывает vcToolChain.AppendCLArguments_GlobalIWYU(CompileEnvironment, Arguments)
152 Иначе
153   Вызывает base.GetCompileArguments_Global(CompileEnvironment, Arguments)
155   Если TargetPlatform == UnrealTargetPlatform.Linux
157     Если ShouldUseLibcxx()
159       Вызывает Arguments.Add("-nostdinc++")
161       Объявляет — LinuxPlatformSDK PlatformSDK = new(Logger);
162       Объявляет — DirectoryReference? BaseLinuxPath = PlatformSDK.GetBaseLinuxPathForArchitecture(CompileEnvironment.Architecture);
163       Если BaseLinuxPath != null
165         Вызывает Arguments.Add(GetSystemIncludePathArgument(DirectoryReference.Combine(BaseLinuxPath, "include"), CompileEnvironment))
166         Вызывает Arguments.Add(GetSystemIncludePathArgument(DirectoryReference.Combine(BaseLinuxPath, "include", "c++", "v1"), CompileEnvironment))
170     Вызывает Arguments.Add("-fno-math-errno")
172     Вызывает Arguments.Add(GetRTTIFlag(CompileEnvironment))
174     Если true
176       Вызывает Arguments.Add($"-target {CompileEnvironment.Architecture.LinuxName}")
177       Вызывает Arguments.AddRange(CrossCompilingArguments)
180     Если CompileEnvironment.bHideSymbolsByDefault
182       Вызывает Arguments.Add("-fvisibility-ms-compat")
183       Вызывает Arguments.Add("-fvisibility-inlines-hidden")
```

<a id="sym-23291"></a>

## GetCompileArguments_WarningsAndErrors

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 189 · method

```
GetCompileArguments_WarningsAndErrors(CppCompileEnvironment CompileEnvironment, List<string> Arguments)
```

AST · строки 189–200

```
191 Если TargetPlatform == UnrealTargetPlatform.Linux
193   Записывает в CompileEnvironment.CppCompileWarnings.ShadowVariableWarningLevel значение WarningLevel.Off
194   Вызывает base.GetCompileArguments_WarningsAndErrors(CompileEnvironment, Arguments)
195   Вызывает Arguments.Add("-Wno-undefined-bool-conversion")
196   Вызывает Arguments.Add("-Wno-deprecated-anon-enum-enum-conversion")
197   Вызывает Arguments.Add("-Wno-ambiguous-reversed-operator")
198   Вызывает ClangWarnings.GetHeaderDisabledWarnings(Arguments)
```

<a id="sym-23292"></a>

## LinkFiles

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 203 · method

```
LinkFiles(LinkEnvironment LinkEnvironment, bool bBuildImportLibraryOnly, IActionGraphBuilder Graph)
```

AST · строки 203–206

```
205 Выбрасывает исключение — throw new BuildException("Unable to link with IWYU toolchain.");
```

<a id="sym-23293"></a>

## GetCompileArguments_H

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 208 · method

```
GetCompileArguments_H(CppCompileEnvironment CompileEnvironment, List<string> Arguments)
```

AST · строки 208–218

```
210 Если TargetPlatform == UnrealTargetPlatform.Linux
212   Вызывает base.GetCompileArguments_H(CompileEnvironment, Arguments)
215 Иначе
216   Вызывает ((VCToolChain)InnerToolChain).AppendCLArguments_H(CompileEnvironment, Arguments)
```

<a id="sym-23294"></a>

## GetCompileArguments_CPP

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 220 · method

```
GetCompileArguments_CPP(CppCompileEnvironment CompileEnvironment, List<string> Arguments)
```

AST · строки 220–230

```
222 Если TargetPlatform == UnrealTargetPlatform.Linux
224   Вызывает base.GetCompileArguments_CPP(CompileEnvironment, Arguments)
227 Иначе
228   Вызывает ((VCToolChain)InnerToolChain).AppendCLArguments_CPP(CompileEnvironment, Arguments)
```

<a id="sym-23295"></a>

## GetCompileArguments_C

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 232 · method

```
GetCompileArguments_C(CppCompileEnvironment CompileEnvironment, List<string> Arguments)
```

AST · строки 232–242

```
234 Если TargetPlatform == UnrealTargetPlatform.Linux
236   Вызывает base.GetCompileArguments_C(CompileEnvironment, Arguments)
239 Иначе
240   Вызывает ((VCToolChain)InnerToolChain).AppendCLArguments_C(CompileEnvironment, Arguments)
```

<a id="sym-23296"></a>

## GetForceIncludeFileArgument

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 244 · method

```
GetForceIncludeFileArgument(FileReference ForceIncludeFile, CppCompileEnvironment CompileEnvironment)
```

AST · строки 244–254

```
246 Если TargetPlatform == UnrealTargetPlatform.Linux
248   Возвращает base.GetForceIncludeFileArgument(ForceIncludeFile, CompileEnvironment)
251 Иначе
252   Возвращает $"/FI\"{NormalizeCommandLinePath(ForceIncludeFile, CompileEnvironment.RootPaths)}\""
```

<a id="sym-23297"></a>

## GetCompileArguments_FileType

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 256 · method

```
GetCompileArguments_FileType(CppCompileEnvironment CompileEnvironment, FileItem SourceFile, DirectoryReference OutputDir, List<string> Arguments, Action CompileAction, CPPOutput CompileResult)
```

AST · строки 256–290

```
258 Объявляет — FileItem fileItem = base.GetCompileArguments_FileType(CompileEnvironment, SourceFile, OutputDir, Arguments, CompileAction, CompileResult);
260 Вызывает Arguments.Add($"-Xiwyu --write_json_path=\"{fileItem.AbsolutePath.Replace('\\', '/')}\"")
261 Объявляет — bool bIsHeaderCpp = SourceFile.HasExtension(".cpp") && SourceFile.Name.EndsWith(".h.cpp", StringComparison.Ordinal);
262 Если SourceFile.HasExtension(".cpp") && !bIsHeaderCpp
264   Если CompileEnvironment.FileInlineSourceMap.TryGetValue(SourceFile, out HashSet<FileItem>? InlinedFiles)
266     Перебор — foreach (FileItem InlinedFile in InlinedFiles)
268       Вызывает Arguments.Add($"-Xiwyu --check_also=\"{InlinedFile.FullName.Replace('\\', '/')}\"")
272   Если SourceFile.Name != "SingleFile.cpp" && !SourceFile.Name.EndsWith(".gen.cpp", StringComparison.Ordinal)
274     Перебор — foreach (string include in CompileEnvironment.MetadataCache.GetHeaderIncludes(SourceFile))
276       Если include.EndsWith(".ipp", StringComparison.Ordinal)
278         Вызывает Arguments.Add($"-Xiwyu --check_also=*/{include.Replace('\\', '/')}")
284 Иначе
286   Записывает в CompileAction.bIsHighPriority значение true
287   Вызывает Arguments.Add($"-Xiwyu --check_also=*/{SourceFile.Location.GetFileNameWithoutAnyExtensions()}.generated.h")
289 Возвращает fileItem
```

<a id="sym-23298"></a>

## GetDepencenciesListFileArgument

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 292 · method

```
GetDepencenciesListFileArgument(FileItem DependencyListFile, CppCompileEnvironment CompileEnvironment)
```

AST · строки 292–301

```
294 Объявляет — string result = base.GetDepencenciesListFileArgument(DependencyListFile, CompileEnvironment);
296 Если TargetPlatform == UnrealTargetPlatform.Win64
298   Записывает в result значение result.Replace("-MD", "/clang:-MD", StringComparison.Ordinal).Replace("-MF", "/clang:-MF", StringComparison.Ordinal)
300 Возвращает result
```

<a id="sym-23299"></a>

## SetEnvironmentVariables

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 303 · method

```
SetEnvironmentVariables()
```

AST · строки 303–303

```
303 Результат выражения — InnerToolChain.SetEnvironmentVariables()
```

<a id="sym-23300"></a>

## GenerateTypeLibraryHeader

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 304 · method

```
GenerateTypeLibraryHeader(CppCompileEnvironment CompileEnvironment, ModuleRules.TypeLibrary TypeLibrary, FileReference OutputFile, FileReference? OutputHeader, IActionGraphBuilder Graph)
```

AST · строки 304–304

```
304 Результат выражения — InnerToolChain.GenerateTypeLibraryHeader(CompileEnvironment, TypeLibrary, OutputFile, OutputHeader, Graph)
```

<a id="sym-23301"></a>

## GetISPCCompileTargets

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 305 · method

```
GetISPCCompileTargets(UnrealTargetPlatform Platform, UnrealArch Arch)
```

AST · строки 305–305

```
305 Результат выражения — InnerToolChain.GetISPCCompileTargets(Platform, Arch)
```

<a id="sym-23302"></a>

## GetISPCArchTarget

Source/Programs/UnrealBuildTool/ToolChain/IWYUToolChain.cs, строка 307 · method

```
GetISPCArchTarget(UnrealTargetPlatform Platform, UnrealArch Arch)
```

AST · строки 307–307

```
307 Результат выражения — InnerToolChain.GetISPCArchTarget(Platform, Arch)
```

<a id="sym-23303"></a>

## UEToolChain

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 21 · method

```
UEToolChain(ILogger InLogger)
```

Границы Ctags · строки 21–24

```
23 Записывает в Logger значение InLogger
```

<a id="sym-23304"></a>

## SetEnvironmentVariables

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 29 · method

```
SetEnvironmentVariables()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-23305"></a>

## GetVersionInfo

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 37 · method

```
GetVersionInfo(List<string> Lines)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-23306"></a>

## GetExternalDependencies

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 41 · method

```
GetExternalDependencies(HashSet<FileItem> ExternalDependencies)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-23307"></a>

## NormalizeCommandLinePath

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 50 · method

```
NormalizeCommandLinePath(FileSystemReference Reference)
```

AST · строки 50–63

```
52 Объявляет — string path = Reference.FullName;
54 Если Reference.IsUnderDirectory(Unreal.RootDirectory)
56   Записывает в path значение Reference.MakeRelativeTo(Unreal.EngineSourceDirectory)
58 Если Path.DirectorySeparatorChar == '\\'
60   Записывает в path значение path.Replace("\\", "/", StringComparison.Ordinal)
62 Возвращает path
```

<a id="sym-23308"></a>

## NormalizeCommandLinePath

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 78 · method

```
NormalizeCommandLinePath(FileSystemReference Reference, CppRootPaths RootPaths)
```

AST · строки 78–79

```
78 Результат выражения — RootPaths.GetVfsOverlayPath(Reference, out string? vfsPath) ? vfsPath : NormalizeCommandLinePath(Reference)
```

<a id="sym-23309"></a>

## NormalizeCommandLinePath

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 87 · method

```
NormalizeCommandLinePath(FileItem Item, CppRootPaths RootPaths)
```

AST · строки 87–87

```
87 Результат выражения — NormalizeCommandLinePath(Item.Location, RootPaths)
```

<a id="sym-23310"></a>

## GetModuleInterfaceDir

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 89 · method

```
GetModuleInterfaceDir(DirectoryReference OutputDir)
```

AST · строки 89–92

```
91 Возвращает DirectoryReference.Combine(OutputDir, "Ifc")
```

<a id="sym-23311"></a>

## GetCppCompilerPath

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 95 · method

```
GetCppCompilerPath()
```

AST · строки 95–98

```
97 Возвращает null
```

<a id="sym-23312"></a>

## CopyDebuggerVisualizer

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 100 · method

```
CopyDebuggerVisualizer(FileItem SourceFile, DirectoryReference IntermediateDirectory, IActionGraphBuilder Graph)
```

AST · строки 100–103

```
102 Возвращает null
```

<a id="sym-23313"></a>

## LinkDebuggerVisualizer

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 105 · method

```
LinkDebuggerVisualizer(FileItem SourceFile, DirectoryReference IntermediateDirectory)
```

AST · строки 105–108

```
107 Возвращает null
```

<a id="sym-23314"></a>

## CompileCPPFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 110 · method

```
CompileCPPFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, string ModuleName, IActionGraphBuilder Graph)
```

Явное объявление · строки 110–110

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-23315"></a>

## CompileAllCPPFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 112 · method

```
CompileAllCPPFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, string ModuleName, IActionGraphBuilder Graph)
```

AST · строки 112–141

```
114 Объявляет — UnrealArchitectureConfig ArchConfig = UnrealArchitectureConfig.ForPlatform(CompileEnvironment.Platform);
116 Если ArchConfig.Mode == UnrealArchitectureMode.SingleTargetCompileSeparately || ArchConfig.Mode == UnrealArchitectureMode.SingleTargetLinkSeparately
118   Объявляет — CPPOutput Result = new();
119   Перебор — foreach (UnrealArch Arch in CompileEnvironment.Architectures.Architectures)
126     Объявляет — string PlatformArchitecturesString = ArchConfig.GetFolderNameForArchitectures(CompileEnvironment.Architectures);
127     Объявляет — DirectoryReference ArchOutputDir = new(OutputDir.FullName.Replace(PlatformArchitecturesString, ArchConfig.GetFolderNameForArchitecture(Arch), StringComparison.Ordinal));
129     Объявляет — CppCompileEnvironment ArchEnvironment = new(CompileEnvironment, Arch);
130     Если ArchEnvironment.UserIncludePaths.Remove(OutputDir)
132       Вызывает ArchEnvironment.UserIncludePaths.Add(ArchOutputDir)
134     Объявляет — CPPOutput ArchResult = CompileCPPFiles(ArchEnvironment, InputFiles, ArchOutputDir, ModuleName, Graph);
135     Вызывает Result.Merge(ArchResult, Arch)
137   Возвращает Result
140 Возвращает CompileCPPFiles(CompileEnvironment, InputFiles, OutputDir, ModuleName, Graph)
```

<a id="sym-23316"></a>

## CompileRCFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 143 · method

```
CompileRCFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 143–146

```
145 Возвращает new()
```

<a id="sym-23317"></a>

## ConvertRCFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 148 · method

```
ConvertRCFiles(LinkEnvironment LinkEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 148–153

```
150 Объявляет — CPPOutput Result = new();
151 Вызывает Result.ObjectFiles.AddRange(InputFiles)
152 Возвращает Result
```

<a id="sym-23318"></a>

## CompileISPCFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 155 · method

```
CompileISPCFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

Явное объявление · строки 155–155

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-23319"></a>

## CompileAllISPCFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 157 · method

```
CompileAllISPCFiles(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 157–177

```
159 Объявляет — UnrealArchitectureConfig ArchConfig = UnrealArchitectureConfig.ForPlatform(CompileEnvironment.Platform);
161 Если ArchConfig.Mode == UnrealArchitectureMode.SingleTargetCompileSeparately || ArchConfig.Mode == UnrealArchitectureMode.SingleTargetLinkSeparately
163   Объявляет — CPPOutput Result = new();
164   Перебор — foreach (UnrealArch Arch in CompileEnvironment.Architectures.Architectures)
166     Объявляет — string PlatformArchitecturesString = ArchConfig.GetFolderNameForArchitectures(CompileEnvironment.Architectures);
167     Объявляет — DirectoryReference ArchOutputDir = new(OutputDir.FullName.Replace(PlatformArchitecturesString, ArchConfig.GetFolderNameForArchitecture(Arch), StringComparison.Ordinal));
169     Объявляет — CppCompileEnvironment ArchEnvironment = new(CompileEnvironment, Arch);
170     Объявляет — CPPOutput ArchResult = CompileISPCFiles(ArchEnvironment, InputFiles, ArchOutputDir, Graph);
171     Вызывает Result.Merge(ArchResult, Arch)
173   Возвращает Result
176 Возвращает CompileISPCFiles(CompileEnvironment, InputFiles, OutputDir, Graph)
```

<a id="sym-23320"></a>

## GenerateISPCHeaders

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 179 · method

```
GenerateISPCHeaders(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

Явное объявление · строки 179–179

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-23321"></a>

## GenerateAllISPCHeaders

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 181 · method

```
GenerateAllISPCHeaders(CppCompileEnvironment CompileEnvironment, IEnumerable<FileItem> InputFiles, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 181–201

```
183 Объявляет — UnrealArchitectureConfig ArchConfig = UnrealArchitectureConfig.ForPlatform(CompileEnvironment.Platform);
185 Если ArchConfig.Mode == UnrealArchitectureMode.SingleTargetCompileSeparately || ArchConfig.Mode == UnrealArchitectureMode.SingleTargetLinkSeparately
187   Объявляет — CPPOutput Result = new();
188   Перебор — foreach (UnrealArch Arch in CompileEnvironment.Architectures.Architectures)
190     Объявляет — string PlatformArchitecturesString = ArchConfig.GetFolderNameForArchitectures(CompileEnvironment.Architectures);
191     Объявляет — DirectoryReference ArchOutputDir = new(OutputDir.FullName.Replace(PlatformArchitecturesString, ArchConfig.GetFolderNameForArchitecture(Arch), StringComparison.Ordinal));
193     Объявляет — CppCompileEnvironment ArchEnvironment = new(CompileEnvironment, Arch);
194     Объявляет — CPPOutput ArchResult = GenerateISPCHeaders(ArchEnvironment, InputFiles, ArchOutputDir, Graph);
195     Вызывает Result.Merge(ArchResult, Arch)
197   Возвращает Result
200 Возвращает GenerateISPCHeaders(CompileEnvironment, InputFiles, OutputDir, Graph)
```

<a id="sym-23322"></a>

## GenerateTypeLibraryHeader

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 203 · method

```
GenerateTypeLibraryHeader(CppCompileEnvironment CompileEnvironment, ModuleRules.TypeLibrary TypeLibrary, FileReference OutputFile, FileReference? OutputHeader, IActionGraphBuilder Graph)
```

AST · строки 203–206

```
205 Выбрасывает исключение — throw new NotSupportedException("This platform does not support type libraries.");
```

<a id="sym-23323"></a>

## LinkImportLibrary

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 214 · method

```
LinkImportLibrary(LinkEnvironment LinkEnvironment, IActionGraphBuilder Graph)
```

AST · строки 214–217

```
216 Возвращает []
```

<a id="sym-23324"></a>

## LinkFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 219 · method

```
LinkFiles(LinkEnvironment LinkEnvironment, bool bBuildImportLibraryOnly, IActionGraphBuilder Graph)
```

Явное объявление · строки 219–219

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-23325"></a>

## LinkAllFiles

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 220 · method

```
LinkAllFiles(LinkEnvironment LinkEnvironment, bool bBuildImportLibraryOnly, IActionGraphBuilder Graph)
```

AST · строки 220–255

```
222 Объявляет — List<FileItem> Result = [];
225 Объявляет — UnrealArchitectureConfig ArchConfig = UnrealArchitectureConfig.ForPlatform(LinkEnvironment.Platform);
226 Если ArchConfig.Mode == UnrealArchitectureMode.SingleTargetLinkSeparately
228   Перебор — foreach (UnrealArch Arch in LinkEnvironment.Architectures.Architectures)
230     Объявляет — LinkEnvironment ArchEnvironment = new(LinkEnvironment, Arch);
235     Объявляет — string PlatformArchitecturesString = ArchConfig.GetFolderNameForArchitectures(LinkEnvironment.Architectures);
237     Записывает в ArchEnvironment.OutputFilePaths значение [.. LinkEnvironment.OutputFilePaths.Select(x => new FileReference(x.FullName.Replace(PlatformArchitecturesString, ArchConfig.GetFolderNameForArchitecture(Arch), StringComparison.Ordinal)))]
239     Объявляет — FileItem? LinkFile = LinkFiles(ArchEnvironment, bBuildImportLibraryOnly, Graph);
240     Если LinkFile != null
242       Вызывает Result.Add(LinkFile)
247 Иначе
248   Объявляет — FileItem? LinkFile = LinkFiles(LinkEnvironment, bBuildImportLibraryOnly, Graph);
249   Если LinkFile != null
251     Вызывает Result.Add(LinkFile)
254 Возвращает [.. Result]
```

<a id="sym-23326"></a>

## GetGlobalCommandLineArgs

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 257 · method

```
GetGlobalCommandLineArgs(CppCompileEnvironment CompileEnvironment)
```

AST · строки 257–260

```
259 Возвращает []
```

<a id="sym-23327"></a>

## GetCPPCommandLineArgs

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 262 · method

```
GetCPPCommandLineArgs(CppCompileEnvironment CompileEnvironment)
```

AST · строки 262–265

```
264 Возвращает []
```

<a id="sym-23328"></a>

## GetCCommandLineArgs

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 267 · method

```
GetCCommandLineArgs(CppCompileEnvironment CompileEnvironment)
```

AST · строки 267–270

```
269 Возвращает []
```

<a id="sym-23329"></a>

## CreateSharedResponseFile

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 272 · method

```
CreateSharedResponseFile(CppCompileEnvironment CompileEnvironment, FileReference OutResponseFile, IActionGraphBuilder Graph)
```

AST · строки 272–275

```
274 Возвращает CompileEnvironment
```

<a id="sym-23330"></a>

## CreateSpecificFileAction

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 277 · method

```
CreateSpecificFileAction(CppCompileEnvironment CompileEnvironment, DirectoryReference SourceDir, DirectoryReference OutputDir, IActionGraphBuilder Graph)
```

AST · строки 277–279

```
278 Пустое тело функции.
```

<a id="sym-23331"></a>

## GetResponseFileName

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 297 · method

```
GetResponseFileName(LinkEnvironment LinkEnvironment, FileItem OutputFile)
```

AST · строки 297–301

```
300 Возвращает GetResponseFileName(FileReference.Combine(LinkEnvironment.IntermediateDirectory ?? OutputFile.Directory.Location, OutputFile.Location.GetFileName()))
```

<a id="sym-23332"></a>

## PostBuild

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 303 · method

```
PostBuild(ReadOnlyTargetRules Target, FileItem Executable, LinkEnvironment ExecutableLinkEnvironment, IActionGraphBuilder Graph)
```

AST · строки 303–306

```
305 Возвращает []
```

<a id="sym-23333"></a>

## PostBuild

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 308 · method

```
PostBuild(ReadOnlyTargetRules Target, IEnumerable<FileItem> Executables, LinkEnvironment ExecutableLinkEnvironment, IActionGraphBuilder Graph)
```

AST · строки 308–312

```
311 Возвращает [.. Executables.SelectMany(x => PostBuild(Target, x, ExecutableLinkEnvironment, Graph))]
```

<a id="sym-23334"></a>

## SetUpGlobalEnvironment

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 314 · method

```
SetUpGlobalEnvironment(ReadOnlyTargetRules Target, CppCompileEnvironment GlobalCompileEnvironment, LinkEnvironment GlobalLinkEnvironment)
```

AST · строки 314–328

```
316 Записывает в GlobalCompileEnvironment.RootPaths.bUseVfs значение Target.bUseVFS
317 Записывает в GlobalLinkEnvironment.RootPaths.bUseVfs значение Target.bUseVFS
319 Записывает в GlobalCompileEnvironment.RootPaths[CppRootPathFolder.Root] значение Unreal.RootDirectory
320 Записывает в GlobalLinkEnvironment.RootPaths[CppRootPathFolder.Root] значение Unreal.RootDirectory
322 Объявляет — DirectoryReference? thinLtoCache = DirectoryReference.FromString(Target.ThinLTOCacheDirectory);
323 Если thinLtoCache != null
325   Вызывает GlobalLinkEnvironment.RootPaths.AddExtraPath(("ThinLTOCache", thinLtoCache.FullName))
326   Вызывает EpicGames.UBA.Utils.RegisterPathHash(thinLtoCache, $"{Target.Platform}-ThinLTOCache")
```

<a id="sym-23335"></a>

## ModifyBuildProducts

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 330 · method

```
ModifyBuildProducts(ReadOnlyTargetRules Target, UEBuildBinary Binary, IEnumerable<string> Libraries, IEnumerable<UEBuildBundleResource> BundleResources, Dictionary<FileReference, BuildProductType> BuildProducts)
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-23336"></a>

## ModifyTargetReceipt

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 334 · method

```
ModifyTargetReceipt(ReadOnlyTargetRules Target, TargetReceipt Receipt)
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-23337"></a>

## FinalizeOutput

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 338 · method

```
FinalizeOutput(ReadOnlyTargetRules Target, TargetMakefileBuilder MakefileBuilder, DirectoryReference ExeDir)
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-23338"></a>

## PrepareRuntimeDependencies

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 342 · method

```
PrepareRuntimeDependencies(List<RuntimeDependency> RuntimeDependencies, Dictionary<FileReference, FileReference> TargetFileToSourceFile, DirectoryReference ExeDir)
```

AST · строки 342–344

```
343 Пустое тело функции.
```

<a id="sym-23339"></a>

## ShouldAddDebugFileToReceipt

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 351 · method

```
ShouldAddDebugFileToReceipt(FileReference OutputFile, BuildProductType OutputType)
```

AST · строки 351–354

```
353 Возвращает true
```

<a id="sym-23340"></a>

## GetDebugFile

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 362 · method

```
GetDebugFile(FileReference OutputFile, string DebugExtension)
```

AST · строки 362–366

```
365 Возвращает OutputFile.ChangeExtension(DebugExtension)
```

<a id="sym-23341"></a>

## SetupBundleDependencies

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 368 · method

```
SetupBundleDependencies(ReadOnlyTargetRules Target, IEnumerable<UEBuildBinary> Binaries, string GameName)
```

AST · строки 368–370

```
369 Пустое тело функции.
```

<a id="sym-23342"></a>

## GetSDKVersion

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 372 · method

```
GetSDKVersion()
```

AST · строки 372–375

```
374 Возвращает "Not Applicable"
```

<a id="sym-23343"></a>

## GetExtraLinkFileExtension

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 381 · method

```
GetExtraLinkFileExtension()
```

AST · строки 381–384

```
383 Выбрасывает исключение — throw new NotSupportedException("This platform does not support merged modules.");
```

<a id="sym-23344"></a>

## GetExtraLinkFileAdditionalSymbols

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 386 · method

```
GetExtraLinkFileAdditionalSymbols(UEBuildBinaryType binaryType)
```

AST · строки 386–389

```
388 Возвращает []
```

<a id="sym-23345"></a>

## RunToolAndCaptureOutput

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 398 · method

```
RunToolAndCaptureOutput(FileReference Command, string ToolArg, string? Expression = null)
```

AST · строки 398–409

```
400 Объявляет — string ProcessOutput = Utils.RunLocalProcessAndReturnStdOut(Command.FullName, ToolArg, null);
402 Если String.IsNullOrEmpty(Expression)
404   Возвращает ProcessOutput
407 Объявляет — Match M = Regex.Match(ProcessOutput, Expression);
408 Возвращает M.Success ? M.Groups[1].ToString() : null
```

<a id="sym-23346"></a>

## RunToolAndCaptureVersion

Source/Programs/UnrealBuildTool/ToolChain/UEToolChain.cs, строка 418 · method

```
RunToolAndCaptureVersion(FileReference Command, string VersionArg, string VersionExpression = "(\d+\.\d+(\.\d+)?(\.\d+)?)")
```

AST · строки 418–430

```
420 Объявляет — string? ProcessOutput = RunToolAndCaptureOutput(Command, VersionArg, VersionExpression);
422 Если Version.TryParse(ProcessOutput, out Version? ToolVersion)
424   Возвращает ToolVersion
427 Вызывает Logger.LogWarning("Unable to retrieve version from {Command} {Arg}", Command, VersionArg)
429 Возвращает new Version(0, 0)
```

<a id="sym-23347"></a>

## GetRemoteIniPath

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 58 · method

```
GetRemoteIniPath()
```

AST · строки 58–58

```
58 Результат выражения — _RemoteIniPath
```

<a id="sym-23348"></a>

## SetRemoteIniPath

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 64 · method

```
SetRemoteIniPath(string Path)
```

AST · строки 64–64

```
64 Результат выражения — _RemoteIniPath = Path
```

<a id="sym-23349"></a>

## GetModes

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 75 · method

```
GetModes()
```

AST · строки 75–91

```
77 Объявляет — Dictionary<string, ModeDescriptor> modeNameToDescriptor = new(StringComparer.OrdinalIgnoreCase);
78 Перебор — foreach (Type type in Assembly.GetExecutingAssembly().GetTypes().Where(x => x.IsClass && !x.IsAbstract))
80   Объявляет — bool isToolMode = type.GetInterfaces().FirstOrDefault(x => x.IsGenericType && x.GetGenericTypeDefinition() == typeof(IToolMode<>)) is Type ToolModeType;
81   Если !isToolMode
83     Переходит к следующей итерации — continue;
86   Объявляет — string name = (string)type.GetProperty("Name", BindingFlags.Public | BindingFlags.Static)!.GetValue(null)!;
87   Объявляет — ToolModeOptions options = (ToolModeOptions)type.GetProperty("Options", BindingFlags.Public | BindingFlags.Static)!.GetValue(null)!;
88   Вызывает modeNameToDescriptor.Add(name, new(type, options))
90 Возвращает modeNameToDescriptor
```

<a id="sym-23350"></a>

## PrintUsage

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 96 · method

```
PrintUsage()
```

AST · строки 96–147

```
98 Объявляет — IEnumerable<CommandLineAttribute> attributes = [ .. typeof(GlobalOptions).GetProperties().SelectMany(x => x.GetCustomAttributes<CommandLineAttribute>()), .. typeof(GlobalOptions).GetFields().SelectMany(x => x.GetCustomAttributes<CommandLineAttribute>()) ];
102 Если !attributes.Any()
104   Выбрасывает исключение — throw new BuildLogEventException("Unable to load properties and fields from {Type}", typeof(GlobalOptions));
106 Объявляет — int longestPrefix = attributes.Select(x => x.Prefix?.Length ?? 0).Max();
108 Вызывает Console.WriteLine("Global Options:")
109 Перебор — foreach (CommandLineAttribute Att in attributes)
111   Если Att.Prefix != null && Att.Description != null
113     Вызывает Console.WriteLine($" {Att.Prefix.PadRight(longestPrefix)} :  {Att.Description}")
117 Объявляет — Dictionary<string, ModeDescriptor> modes = GetModes();
118 Если modes.Count == 0
120   Выбрасывает исключение — throw new BuildLogEventException("No valid subclasses of {Type} found", typeof(IToolMode<>));
124 Объявляет — XDocument? doc = null;
125 Защищённый блок — try
127   Объявляет — FileReference xmlDocPath = new FileReference(Assembly.GetExecutingAssembly().Location).ChangeExtension(".xml");
128   Записывает в doc значение FileReference.Exists(xmlDocPath) ? XDocument.Load(xmlDocPath.FullName) : null
130   Обработчик исключения — catch (Exception ex)
132     Выбрасывает исключение — throw new BuildLogEventException(ex, "Documentation malformed for {Assembly}", Assembly.GetExecutingAssembly().Location);
135 Записывает в longestPrefix значение modes.Select(x => x.Key.Length).Max()
136 Вызывает Console.WriteLine()
137 Вызывает Console.WriteLine("Available Tool Modes:")
138 Перебор — foreach ((string name, ModeDescriptor descriptor) in modes)
140   Объявляет — string summary = doc?.Descendants("member") .FirstOrDefault(x => x.Attribute("name")?.Value == $"T:{descriptor.ModeType.FullName}")? .Element("summary")?.Value.Trim() ?? "Summary unavailable";
144   Вызывает Console.WriteLine($" {name.PadRight(longestPrefix)} : {Regex.Replace(summary, @"\s+", " ")}")
146 Вызывает Console.WriteLine()
```

<a id="sym-23351"></a>

## GetExtraArgsFromEnvVar

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 154 · method

```
GetExtraArgsFromEnvVar()
```

AST · строки 154–158

```
156 Объявляет — string? extraArgs = Environment.GetEnvironmentVariable("UBT_EXTRA_ARGS");
157 Возвращает String.IsNullOrEmpty(extraArgs) ? [] : CommandLineArguments.Split(extraArgs)
```

<a id="sym-23352"></a>

## Main

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 184 · method

```
Main(string[] ArgumentsArray)
```

AST · строки 184–582

```
186 Объявляет — ToolModeOptions ModeOptions = ToolModeOptions.None;
187 Объявляет — FileReference? RunFile = null;
188 Объявляет — DirectoryReference? TempDirectory = null;
189 Объявляет — IDisposable? Mutex = null;
191 Объявляет — ILogger Logger = Log.Logger;
196 Если OperatingSystem.IsMacOS()
198   Обновляет Console.CancelKeyPress операцией += с CancelKeyPressAsync
201 Объявляет — JsonTracer? Tracer = JsonTracer.TryRegisterAsGlobalTracer();
204 Объявляет — IScope ubtScope = GlobalTracer.Instance.BuildSpan("UnrealBuildTool").StartActive();
207 Объявляет — string? traceChannel = null;
208 Объявляет — string? traceName = null;
209 Объявляет — string? traceFile = null;
210 Если ArgumentsArray.FirstOrDefault(s => s.Contains("-Session=", StringComparison.Ordinal)) == null
212   Объявляет — FileReference traceFileRef;
214   Если Unreal.IsBuildMachine()
216     Записывает в traceFileRef значение FileReference.Combine(Unreal.EngineProgramSavedDirectory, "AutomationTool", "Saved", "Logs", "Trace.uba")
219   Иначе
220     Записывает в traceFileRef значение FileReference.Combine(Unreal.EngineProgramSavedDirectory, "UnrealBuildTool", "Trace.uba")
222   Вызывает DirectoryReference.CreateDirectory(traceFileRef.Directory)
223   Вызывает Log.BackupLogFile(traceFileRef)
225   Записывает в traceChannel значение "Default"
226   Записывает в traceName значение "UnrealBuildTool"
227   Записывает в traceFile значение traceFileRef.FullName
231 Объявляет — using EpicGames.UBA.ILogger ubaLogger = EpicGames.UBA.ILogger.CreateLogger(Logger, true);
232 Объявляет — using EpicGames.UBA.ITrace ubaTrace = EpicGames.UBA.ITrace.Create(traceName, traceFile, true, traceChannel);
233 Объявляет — using TimelineEventScope ubaTimelineEventScope = new((name) => ubaTrace.TaskBegin(name, ""), (id) => ubaTrace.TaskEnd(id));
235 Объявляет — bool bShowTimeline = false;
237 Защищённый блок — try
240   Вызывает Timeline.Start()
241   Объявляет — using ITimelineEvent MainScope = Timeline.ScopeEvent("Main");
243   Записывает в ArgumentsArray значение ArgumentsArray.Concat(GetExtraArgsFromEnvVar()).ToArray()
246   Объявляет — CommandLineArguments Arguments = new CommandLineArguments(ArgumentsArray);
249   Объявляет — GlobalOptions Options = new GlobalOptions(Arguments);
251   Если ArgumentsArray.Length == 0 // Print usage if the user asks for help || Options.GetHelp
259     Вызывает PrintUsage()
260     Возвращает Options.GetHelp ? (int)CompilationResult.Succeeded : (int)CompilationResult.Canceled
264   Записывает в Log.OutputLevel значение Options.LogOutputLevel
265   Записывает в Log.IncludeTimestamps значение Options.bLogTimestamps
266   Записывает в Log.IncludeProgramNameWithSeverityPrefix значение Options.LogFromMsBuild
269   Если Options.ShouldSuppressSDKWarnings
271     Записывает в UEBuildPlatformSDK.bSuppressSDKWarnings значение true
275   Вызывает Log.AddStartupTraceListener()
278   Вызывает Log.EnableThreaded()
280   Если Options.TraceWrites != null
282     Вызывает Logger.LogInformation("All attempts to write to \"{TraceWrites}\" via WriteFileIfChanged() will be logged", Options.TraceWrites)
283     Записывает в Utils.WriteFileIfChangedTrace значение Options.TraceWrites
287   Записывает в ProgressWriter.bWriteMarkup значение Options.WriteProgressMarkup
290   Вызывает DirectoryReference.AddDirectoryToPath(Unreal.UnrealBuildToolDllPath.Directory)
294   Вызывает DirectoryReference.CreateDirectory(Unreal.EngineSourceDirectory)
295   Вызывает DirectoryReference.SetCurrentDirectory(Unreal.EngineSourceDirectory)
298   Вызывает Encoding.RegisterProvider(CodePagesEncodingProvider.Instance)
301   Объявляет — ModeDescriptor? ModeDescriptor = new(typeof(BuildMode), BuildMode.Options);
302   Если Options.Mode != null
305     Объявляет — IReadOnlyDictionary<string, ModeDescriptor> ModeNameToDesciptor = GetModes();
306     Если !ModeNameToDesciptor.TryGetValue(Options.Mode, out ModeDescriptor)
308       Вызывает Logger.LogError("No mode named '{Name}'. Available modes are:\n  {ModeList}", Options.Mode, String.Join("\n  ", ModeNameToDesciptor.Keys.Order()))
309       Возвращает 1
312   Записывает в CurrentMode значение ModeDescriptor.ModeType.Name
315   Записывает в ModeOptions значение ModeDescriptor.Options
318   Если (ModeOptions & ToolModeOptions.UseStartupTraceListener) == 0
320     Вызывает Log.RemoveStartupTraceListener()
324   Если (ModeOptions & ToolModeOptions.XmlConfig) != 0
326     Область использования — using (Timeline.ScopeEvent("Apply XmlConfig"))
327       Область использования — using (GlobalTracer.Instance.BuildSpan("XmlConfig.ReadConfigFiles()").StartActive())
329         Объявляет — FileReference? XmlConfigCache = Arguments.GetFileReferenceOrDefault("-XmlConfigCache=", null);
330         Вызывает Utils.TryParseProjectFileArgument(Arguments, Logger, out FileReference? ProjectFile, false)
331         Вызывает XmlConfig.ReadConfigFiles(XmlConfigCache, ProjectFile?.Directory, Logger)
334     Вызывает XmlConfig.ApplyTo(Options)
337   Если !Options.UseIpv6
339     Записывает в HttpMessageHandlers.UseIpv6DnsResolving значение false
343   Если (ModeOptions & ToolModeOptions.StartPrefetchingEngine) != 0
345     Область использования — using (GlobalTracer.Instance.BuildSpan("FileMetadataPrefetch.QueueEngineDirectory()").StartActive())
347       Вызывает FileMetadataPrefetch.QueueEngineDirectory()
351   Записывает в Log.BackupLogFiles значение Options.BackupLogFiles
352   Записывает в Log.LogFileBackupCount значение Options.LogFileBackupCount
353   Записывает в bShowTimeline значение Options.ShowTimeline
356   Если Options.LogFileName != null
358     Вызывает Log.AddFileWriter("LogTraceListener", Options.LogFileName)
362   Если !String.IsNullOrEmpty(Options.TelemetrySession)
364     Записывает в IsRecursive значение true
365     Записывает в SessionIdentifier значение Options.TelemetrySession
368   Область использования — using (Timeline.ScopeEvent("AddTelemetry"))
370     Вызывает TelemetryService.Get().AddTelemetryConfigProviders(Options.TelemetryProviders.Concat(Options.CmdTelemetryProviders))
371     Вызывает TelemetryService.Get().AddEndpointsFromConfig(Logger)
375   Защищённый блок — try
377     Объявляет — DirectoryReference RunsDir = DirectoryReference.Combine(Unreal.EngineDirectory, "Intermediate", "UbtRuns");
378     Вызывает Directory.CreateDirectory(RunsDir.FullName)
379     Объявляет — string ModuleFileName = Process.GetCurrentProcess().MainModule?.FileName ?? "";
380     Если !String.IsNullOrEmpty(ModuleFileName)
382       Записывает в ModuleFileName значение Path.GetFullPath(ModuleFileName)
384     Объявляет — FileReference RunFileTemp = FileReference.Combine(RunsDir, $"{Environment.ProcessId}_{ContentHash.MD5(Encoding.UTF8.GetBytes(ModuleFileName.ToUpperInvariant()))}");
385     Вызывает File.WriteAllLines(RunFileTemp.FullName, new string[] { ModuleFileName })
386     Записывает в RunFile значение RunFileTemp
388     Обработчик исключения — catch
393   Если String.IsNullOrEmpty(Environment.GetEnvironmentVariable("UnrealBuildTool_SessionId"))
395     Вызывает Environment.SetEnvironmentVariable("UnrealBuildTool_SessionId", $"{SessionIdentifier}")
399   Защищённый блок — try
402     Если String.IsNullOrEmpty(Environment.GetEnvironmentVariable("UnrealBuildTool_TMP"))
404       Объявляет — DirectoryReference OverrideTempDirectory = new DirectoryReference(Path.Combine(Path.GetTempPath(), "UnrealBuildTool"));
405       Если Options.TempDirectory != null
407         Если Directory.Exists(Options.TempDirectory)
409           Записывает в OverrideTempDirectory значение new DirectoryReference(Options.TempDirectory)
410           Если OverrideTempDirectory.GetDirectoryName() != "UnrealBuildTool"
412             Записывает в OverrideTempDirectory значение DirectoryReference.Combine(OverrideTempDirectory, "UnrealBuildTool")
416         Иначе
417           Вызывает Logger.LogWarning("Warning: TempDirectory override '{Override}' does not exist, using '{Temp}'", Options.TempDirectory, OverrideTempDirectory.FullName)
421       Записывает в OverrideTempDirectory значение DirectoryReference.Combine(OverrideTempDirectory, ContentHash.MD5(Encoding.UTF8.GetBytes(Unreal.UnrealBuildToolDllPath.FullName)).ToString().Substring(0, 8))
422       Вызывает DirectoryReference.CreateDirectory(OverrideTempDirectory)
424       Вызывает Logger.LogDebug("Setting temp directory to '{Path}'", OverrideTempDirectory)
425       Вызывает Environment.SetEnvironmentVariable("UnrealBuildTool_TMP", OverrideTempDirectory.FullName)
426       Вызывает Environment.SetEnvironmentVariable("TMP", OverrideTempDirectory.FullName)
427       Вызывает Environment.SetEnvironmentVariable("TEMP", OverrideTempDirectory.FullName)
430       Если (ModeOptions & ToolModeOptions.SingleInstance) != 0 && !Options.NoMutex && Options.DeleteTempDirectory
432         Вызывает Logger.LogDebug("Temp directory '{Path}' will be deleted on exit", OverrideTempDirectory)
433         Записывает в TempDirectory значение OverrideTempDirectory
437     Обработчик исключения — catch
442   Если (ModeOptions & ToolModeOptions.SingleInstance) != 0 && !Options.NoMutex
444     Область использования — using (GlobalTracer.Instance.BuildSpan("SingleInstanceMutex.Acquire()").StartActive())
446       Объявляет — string MutexName = GlobalSingleInstanceMutex.GetUniqueMutexForPath("UnrealBuildTool_Mutex", FileReference.FromString(Assembly.GetExecutingAssembly().Location));
447       Записывает в Mutex значение Options.WaitMutex ? SingleInstanceMutex.Acquire(MutexName) : GlobalSingleInstanceMutex.AcquireNowOrThrow(MutexName)
451   Область использования — using (Timeline.ScopeEvent("RegisterPlatforms"))
454     Если (ModeOptions & ToolModeOptions.BuildPlatforms) != 0
456       Область использования — using (GlobalTracer.Instance.BuildSpan("UEBuildPlatform.RegisterPlatforms()").StartActive())
458         Вызывает UEBuildPlatform.RegisterPlatforms(false, false, ModeDescriptor.ModeType, ArgumentsArray, Logger)
461     Если (ModeOptions & ToolModeOptions.BuildPlatformsHostOnly) != 0
463       Область использования — using (GlobalTracer.Instance.BuildSpan("UEBuildPlatform.RegisterPlatforms()").StartActive())
465         Вызывает UEBuildPlatform.RegisterPlatforms(false, true, ModeDescriptor.ModeType, ArgumentsArray, Logger)
468     Если (ModeOptions & ToolModeOptions.BuildPlatformsForValidation) != 0
470       Область использования — using (GlobalTracer.Instance.BuildSpan("UEBuildPlatform.RegisterPlatforms()").StartActive())
472         Вызывает UEBuildPlatform.RegisterPlatforms(true, false, ModeDescriptor.ModeType, ArgumentsArray, Logger)
478   Объявляет — IToolMode Mode = (IToolMode)Activator.CreateInstance(ModeDescriptor.ModeType)!;
481   Вызывает MainScope.Finish()
483   Объявляет — int Result = Mode.ExecuteAsync(Arguments, Logger).GetAwaiter().GetResult();
484   Записывает в ApplicationResult значение (CompilationResult)Result
485   Возвращает Result
487   Обработчик исключения — catch (Exception Ex)
489     Вызывает Ex.LogException(Logger)
491     Записывает в ApplicationResult значение Ex.GetCompilationResult()
492     Возвращает (int)ApplicationResult
494 finally
497   Область использования — using (GlobalTracer.Instance.BuildSpan("FileMetadataPrefetch.Stop()").StartActive())
499     Защищённый блок — try
501       Вызывает FileMetadataPrefetch.Stop()
503       Обработчик исключения — catch
512   Область использования — using (Timeline.ScopeEvent("TelemetryService.FlushEvents"))
514     Если !IsRecursive
516       Вызывает TelemetryService.Get().RecordEvent(new TelemetryCompletedEvent(ArgumentsArray, StartTimeUtc, ApplicationResult, DateTime.UtcNow))
519     Вызывает TelemetryService.Get().FlushEvents()
522   Вызывает Utils.LogWriteFileIfChangedActivity(Logger)
525   Вызывает ubaTimelineEventScope.Dispose()
528   Вызывает Timeline.Stop()
529   Объявляет — bool bShowExecutionTime = ModeOptions.HasFlag(ToolModeOptions.ShowExecutionTime);
530   Объявляет — LogLevel ExecutionLogLevel = bShowExecutionTime ? LogLevel.Information : LogLevel.Debug;
531   Объявляет — LogLevel TimelineLogLevel = bShowExecutionTime && bShowTimeline && ApplicationResult == CompilationResult.Succeeded ? LogLevel.Information : LogLevel.Debug;
533   Вызывает Timeline.Print(TimeSpan.FromMilliseconds(100.0), TimeSpan.FromMilliseconds(200.0), /*MaxDepth*/ 4, TimelineLogLevel, Logger)
535   Вызывает Logger.Log(ExecutionLogLevel, "")
536   Если ApplicationResult == CompilationResult.Succeeded
538     Вызывает Logger.Log(ExecutionLogLevel, "Result: {ApplicationResult}", ApplicationResult)
541   Иначе
542     Вызывает Logger.Log(ExecutionLogLevel, "Result: Failed ({ApplicationResult})", ApplicationResult)
544   Вызывает Logger.Log(ExecutionLogLevel, "Total execution time: {Time:0.00} seconds", Timeline.Elapsed.TotalSeconds)
546   Вызывает Log.DisableThreaded()
549   Вызывает Trace.Close()
552   Вызывает ubtScope.Dispose()
553   Вызывает Tracer?.Flush()
556   Если RunFile != null
558     Защищённый блок — try
560       Вызывает File.Delete(RunFile.FullName)
562       Обработчик исключения — catch
568   Если TempDirectory != null
570     Защищённый блок — try
572       Вызывает DirectoryReference.Delete(TempDirectory, true)
574       Обработчик исключения — catch
580   Вызывает Mutex?.Dispose()
```

<a id="sym-23353"></a>

## ModeDescriptor

Source/Programs/UnrealBuildTool/UnrealBuildTool.cs, строка 584 · method

```
ModeDescriptor(Type ModeType, ToolModeOptions Options)
```

Явное объявление · строки 584–584

```
584 Первичный конструктор типа ModeDescriptor. При создании экземпляра передаются параметры (Type ModeType, ToolModeOptions Options). Вид объявления — record_declaration.
```

<a id="sym-23354"></a>

## AIModule

Source/Runtime/AIModule/AIModule.Build.cs, строка 9 · method

```
AIModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–55

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "GameplayTasks", "NavigationSystem", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutoRTFM", "InputCore", "RHI", "RenderCore", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
35   Вызывает PrivateDependencyModuleNames.Add("SlateCore")
37   Вызывает PrivateDependencyModuleNames.Add("AITestSuite")
38   Вызывает CircularlyReferencedDependentModules.Add("AITestSuite")
41 Если Target.bCompileRecast
43   Вызывает PrivateDependencyModuleNames.Add("Navmesh")
44   Вызывает PublicDefinitions.Add("WITH_RECAST=1")
47 Иначе
51   Вызывает PublicDefinitions.Add("WITH_RECAST=0")
54 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-23355"></a>

## AVEncoder

Source/Runtime/AVEncoder/AVEncoder.Build.cs, строка 11 · method

```
AVEncoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–55

```
14 Записывает в bLegacyPublicIncludePaths значение false
15 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "SignalProcessing" })
26 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "RHI", "CUDA" // ... add other public dependencies that you statically link with here ... })
34 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
36   Вызывает PublicIncludePathModuleNames.Add("VulkanRHI")
39 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
41   Вызывает PublicIncludePathModuleNames.AddRange([ "D3D11RHI", "D3D12RHI" ])
46   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
48   Вызывает PublicSystemLibraries.AddRange(new string[] { "mfplat.lib", "mfuuid.lib", })
53   Вызывает PublicDelayLoadDLLs.Add("Mfreadwrite.dll")
```

<a id="sym-23356"></a>

## AVIWriter

Source/Runtime/AVIWriter/AVIWriter.Build.cs, строка 7 · method

```
AVIWriter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
20   Если Target.bBuildDeveloperTools
22     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DirectShow")
25 Иначе
25   Если Target.Platform == UnrealTargetPlatform.Mac
27     Вызывает PublicFrameworks.AddRange(new string[] { "AVFoundation", "CoreVideo", "CoreMedia" })
```

<a id="sym-23357"></a>

## AdpcmAudioDecoder

Source/Runtime/AdpcmAudioDecoder/Module/AdpcmAudioDecoder.Build.cs, строка 7 · method

```
AdpcmAudioDecoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в ShortName значение "AdpcmAudioDecoder"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-23358"></a>

## AdvancedWidgets

Source/Runtime/AdvancedWidgets/AdvancedWidgets.Build.cs, строка 7 · method

```
AdvancedWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "UMG" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", "Slate", } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
30   Вызывает PrivateDependencyModuleNames.Add("PropertyEditor")
33 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23359"></a>

## Advertising

Source/Runtime/Advertising/Advertising/Advertising.Build.cs, строка 7 · method

```
Advertising( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
```

<a id="sym-23360"></a>

## AndroidAdvertising

Source/Runtime/Advertising/Android/AndroidAdvertising/AndroidAdvertising.Build.cs, строка 9 · method

```
AndroidAdvertising( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 9–33

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Advertising", // ... add private dependencies that you statically link with here ... } )
26 Вызывает PublicIncludePathModuleNames.Add("Advertising")
28 Если Target.Platform == UnrealTargetPlatform.Android
30   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
31   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "AndroidAdvertising_APL.xml"))
```

<a id="sym-23361"></a>

## IOSAdvertising

Source/Runtime/Advertising/IOS/IOSAdvertising/IOSAdvertising.Build.cs, строка 7 · method

```
IOSAdvertising( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–28

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Advertising", "ApplicationCore" // ... add private dependencies that you statically link with here ... } )
27 Вызывает PublicIncludePathModuleNames.Add("Advertising")
```

<a id="sym-23362"></a>

## Analytics

Source/Runtime/Analytics/Analytics/Analytics.Build.cs, строка 7 · method

```
Analytics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
16 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23363"></a>

## AnalyticsCSV

Source/Runtime/Analytics/AnalyticsCSV/AnalyticsCSV.Build.cs, строка 7 · method

```
AnalyticsCSV(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics" } )
```

<a id="sym-23364"></a>

## AnalyticsET

Source/Runtime/Analytics/AnalyticsET/AnalyticsET.Build.cs, строка 7 · method

```
AnalyticsET(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "HTTP", "Json", // ... add private dependencies that you statically link with here ... } )
26 Вызывает PublicIncludePathModuleNames.Add("Analytics")
27 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23365"></a>

## AnalyticsHorde

Source/Runtime/Analytics/AnalyticsHorde/AnalyticsHorde.Build.cs, строка 7 · method

```
AnalyticsHorde(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Analytics", "AnalyticsET" } )
```

<a id="sym-23366"></a>

## AnalyticsLog

Source/Runtime/Analytics/AnalyticsLog/AnalyticsLog.Build.cs, строка 7 · method

```
AnalyticsLog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics" } )
```

<a id="sym-23367"></a>

## AnalyticsSwrve

Source/Runtime/Analytics/AnalyticsSwrve/AnalyticsSwrve.Build.cs, строка 7 · method

```
AnalyticsSwrve(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "HTTP", "Json", } )
20 Если Target.Platform != UnrealTargetPlatform.Win64 && !Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Platform != UnrealTargetPlatform.Mac
22   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-23368"></a>

## AnalyticsVisualEditing

Source/Runtime/Analytics/AnalyticsVisualEditing/AnalyticsVisualEditing.Build.cs, строка 7 · method

```
AnalyticsVisualEditing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "Core", "CoreUObject", "DeveloperSettings", "Engine" } )
```

<a id="sym-23369"></a>

## TelemetryUtils

Source/Runtime/Analytics/TelemetryUtils/TelemetryUtils.Build.cs, строка 7 · method

```
TelemetryUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
16 Записывает в CppStandard значение CppStandardVersion.Cpp20
```

<a id="sym-23370"></a>

## AndroidLocalNotification

Source/Runtime/Android/AndroidLocalNotification/AndroidLocalNotification.Build.cs, строка 7 · method

```
AndroidLocalNotification(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в BinariesSubFolder значение "Android"
11 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { "AndroidLocalNotification", "Engine", })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Launch" })
```

<a id="sym-23371"></a>

## AndroidRuntimeSettings

Source/Runtime/Android/AndroidRuntimeSettings/AndroidRuntimeSettings.Build.cs, строка 7 · method

```
AndroidRuntimeSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в BinariesSubFolder значение "Android"
11 Вызывает PublicDependencyModuleNames.Add("AudioPlatformConfiguration")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
22 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform" } )
31   Вызывает PrivateIncludePathModuleNames.Add("AndroidTargetPlatform")
32   Вызывает PrivateIncludePathModuleNames.Add("AndroidTargetPlatformControls")
```

<a id="sym-23372"></a>

## AudioMixerAndroid

Source/Runtime/Android/AudioMixerAndroid/AudioMixerAndroid.Build.cs, строка 7 · method

```
AudioMixerAndroid(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
10 Вызывает PublicIncludePaths.Add("Runtime/AudioMixer/Public")
11 Вызывает PrivateIncludePaths.Add("Runtime/AudioMixer/Private")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "AudioMixerCore", } )
20 Если Target.bCompileAgainstEngine
22   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile" )
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
34   Вызывает PublicDefinitions.Add("WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG=0")
```

<a id="sym-23373"></a>

## AnimGraphRuntime

Source/Runtime/AnimGraphRuntime/AnimGraphRuntime.Build.cs, строка 8 · method

```
AnimGraphRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", } )
25 Вызывает SetupModulePhysicsSupport(Target)
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Eigen" )
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "GeometryCollectionEngine", } )
```

<a id="sym-23374"></a>

## AnimationCore

Source/Runtime/AnimationCore/AnimationCore.Build.cs, строка 7 · method

```
AnimationCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Engine" } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-23375"></a>

## AppFramework

Source/Runtime/AppFramework/AppFramework.Build.cs, строка 7 · method

```
AppFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в NumIncludedBytesPerUnityCPPOverride значение 196608
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Slate", "SlateCore", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", } )
27 Если Target.Configuration != UnrealTargetConfiguration.Shipping
29   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SlateReflector", } )
35   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SlateReflector", } )
42 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23376"></a>

## AudioMixerAudioUnit

Source/Runtime/Apple/AudioMixerAudioUnit/AudioMixerAudioUnit.Build.cs, строка 7 · method

```
AudioMixerAudioUnit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Вызывает PublicIncludePaths.Add("Runtime/AudioMixer/Public")
12 Вызывает PrivateIncludePaths.Add("Runtime/AudioMixer/Private")
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioMixerCore" } )
22 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
24 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
34   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile" )
41 Вызывает PublicFrameworks.AddRange(new string[] { "AudioToolbox", "CoreAudio" })
47 Если Target.Platform == UnrealTargetPlatform.IOS
49   Вызывает PublicFrameworks.Add("AVFoundation")
53 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
55 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
57   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-23377"></a>

## AudioMixerCoreAudio

Source/Runtime/Apple/AudioMixerCoreAudio/AudioMixerCoreAudio.Build.cs, строка 8 · method

```
AudioMixerCoreAudio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–57

```
10 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Вызывает PrivateIncludePathModuleNames.Add("AudioMixer")
12 Вызывает PrivateIncludePaths.Add(Path.Combine(GetModuleDirectory("AudioMixer"), "Private"))
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioMixerCore", } )
23 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
25 Если Target.bCompileAgainstEngine
28   Вызывает PrivateDependencyModuleNames.Add("Engine")
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile" )
37 Вызывает PublicFrameworks.AddRange(new string[] { "AudioToolbox", "CoreAudio" })
43 Если Target.Platform == UnrealTargetPlatform.Mac
45   Записывает в bRequiresPlatformSDK значение true
46   Вызывает PublicFrameworks.Add("AudioUnit")
49 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
51 Если Target.Platform == UnrealTargetPlatform.Mac
53   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
56 Вызывает PublicDefinitions.Add("WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG=0")
```

<a id="sym-23378"></a>

## BackgroundHttpIOS

Source/Runtime/Apple/BackgroundHttpIOS/BackgroundHttpIOS.build.cs, строка 8 · method

```
BackgroundHttpIOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "BackgroundHTTPFileHash" } )
20 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "BackgroundHTTP", } )
26 Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
```

<a id="sym-23379"></a>

## MacMenu

Source/Runtime/Apple/MacMenu/MacMenu.Build.cs, строка 9 · method

```
MacMenu(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateIncludePaths.Add(Path.Combine(ModuleDirectory, "../../Slate/Private"))
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "InputCore", "Slate", "SlateCore" } )
32 Если Target.bCompileAgainstApplicationCore
34   Вызывает PublicDependencyModuleNames.Add("ApplicationCore")
```

<a id="sym-23380"></a>

## MetalRHI

Source/Runtime/Apple/MetalRHI/MetalRHI.Build.cs, строка 8 · method

```
MetalRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Engine", "RHI", "RHICore", "RenderCore", "Projects", "TraceLog", "Slate", "SlateCore" } )
27 Вызывает PublicIncludePathModuleNames.Add("MetalCPP")
29 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP" )
33 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalShaderConverter" )
37 Вызывает PublicWeakFrameworks.Add("Metal")
39 Если Target.Platform == UnrealTargetPlatform.Mac
41   Вызывает PublicFrameworks.Add("QuartzCore")
```

<a id="sym-23381"></a>

## ApplicationCore

Source/Runtime/ApplicationCore/ApplicationCore.Build.cs, строка 7 · method

```
ApplicationCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–113

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "RHI" } )
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "InputDevice", "Analytics", "SynthBenchmark" } )
30 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
32   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "XInput" )
35   Если Target.bCompileWithAccessibilitySupport && !Target.bIsBuildingConsoleApplication
37     Вызывает PublicSystemLibraries.Add("uiautomationcore.lib")
38     Вызывает PublicDefinitions.Add("UE_WINDOWS_USING_UIA=1")
41   Иначе
42     Вызывает PublicDefinitions.Add("UE_WINDOWS_USING_UIA=0")
45   Вызывает PrivateDependencyModuleNames.Add("WindowsD3D")
47   Вызывает PublicSystemLibraries.Add("shcore.lib")
49 Иначе
49   Если Target.Platform == UnrealTargetPlatform.Mac
51     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenGL" )
54     Если Target.bBuildEditor == true
56       Объявляет — string XcodeRoot = Utils.RunLocalProcessAndReturnStdOut("/usr/bin/xcode-select", "--print-path");
57       Вызывает PublicAdditionalLibraries.Add(XcodeRoot + "/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/System/Library/PrivateFrameworks/MultitouchSupport.framework/Versions/Current/MultitouchSupport.tbd")
60     Вызывает PublicFrameworks.Add("GameController")
61     Вызывает PublicFrameworks.Add("CoreHaptics")
63   Иначе
63     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
65       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3" )
70       Если Target.bCompileAgainstEditor
72         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FreeType2")
73         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenGL")
74         Вызывает PrivateIncludePathModuleNames.Add("ImageWrapper")
77     Иначе
77       Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
79         Вызывает PublicIncludePaths.AddRange(new string[] {"Runtime/ApplicationCore/Public/IOS"})
80         Вызывает PublicIncludePaths.AddRange(new string[] {"Runtime/ApplicationCore/Private/Apple"})
81         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SoundSwitch")
83         Вызывает PublicFrameworks.Add("GameController")
84         Вызывает PublicFrameworks.Add("CoreHaptics")
87         Записывает в ModuleSymbolVisibility значение ModuleRules.SymbolVisibility.VisibileForDll
90         Вызывает PrivateDependencyModuleNames.Add("BackgroundHTTPFileHash")
91         Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
92         Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
93         Вызывает PrivateDependencyModuleNames.Add("BackgroundHttpIOS")
94         Вызывает PublicIncludePathModuleNames.Add("BackgroundHTTP")
96       Иначе
96         Если Target.Platform == UnrealTargetPlatform.Android
98           Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Launch", "Media", "VulkanRHI" } )
107 Если !Target.IsTestTarget && !Target.bCompileAgainstApplicationCore
109   Выбрасывает исключение — throw new System.Exception("ApplicationCore cannot be used when Target.bCompileAgainstApplicationCore = false.");
112 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23382"></a>

## AssetRegistry

Source/Runtime/AssetRegistry/AssetRegistry.Build.cs, строка 8 · method

```
AssetRegistry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TraceLog", "ApplicationCore", "Projects", "TelemetryUtils", "PakFile" } )
22 Если Target.bBuildEditor == true
24   Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DirectoryWatcher", "TargetPlatform" })
25   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "DirectoryWatcher", "TargetPlatform" })
28 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
29 Вызывает PublicDebugVisualizerPaths.Add(Path.Combine(ModuleDirectory, "AssetRegistry.natvis"))
```

<a id="sym-23383"></a>

## AudioAnalyzer

Source/Runtime/AudioAnalyzer/AudioAnalyzer.Build.cs, строка 7 · method

```
AudioAnalyzer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в bUseUnity значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "AudioMixer" } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SignalProcessing" } )
28 Если Target.Type == TargetType.Editor && Target.Platform == UnrealTargetPlatform.Win64
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UELibSampleRate")
```

<a id="sym-23384"></a>

## AudioCaptureCore

Source/Runtime/AudioCaptureCore/AudioCaptureCore.Build.cs, строка 7 · method

```
AudioCaptureCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SignalProcessing" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
```

<a id="sym-23385"></a>

## AudioCaptureAndroid

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/AudioCaptureAndroid.Build.cs, строка 7 · method

```
AudioCaptureAndroid(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
10 Вызывает PrivateDependencyModuleNames.Add("GoogleOboe")
11 Вызывает PublicIncludePathModuleNames.Add("GoogleOboe")
12 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "GoogleOboe")
13 Вызывает PrivateDependencyModuleNames.Add("AudioCaptureCore")
14 Вызывает PublicDefinitions.Add("WITH_AUDIOCAPTURE=1")
```

<a id="sym-23386"></a>

## AudioCaptureRtAudio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/AudioCaptureRtAudio.Build.cs, строка 9 · method

```
AudioCaptureRtAudio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
12 Записывает в bEnableExceptions значение true
14 Записывает в bDisableAutoRTFMInstrumentation значение true
16 Вызывает PrivateDependencyModuleNames.Add("Core")
17 Вызывает PrivateDependencyModuleNames.Add("AudioCaptureCore")
19 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
21   Вызывает PublicDefinitions.Add("WITH_RTAUDIO=1")
22   Вызывает PublicDefinitions.Add("WITH_AUDIOCAPTURE=1")
25   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DirectSound")
27 Иначе
27   Если Target.Platform == UnrealTargetPlatform.Mac
29     Записывает в bRequiresPlatformSDK значение true
30     Вызывает PublicFrameworks.AddRange(new string[] { "CoreAudio", "AudioUnit", "AudioToolbox" })
31     Вызывает PublicDefinitions.Add("WITH_RTAUDIO=1")
32     Вызывает PublicDefinitions.Add("WITH_AUDIOCAPTURE=1")
35   Иначе
36     Вызывает PublicDefinitions.Add($"WITH_RTAUDIO={(WithRtAudio?"1":"0")}")
```

<a id="sym-23387"></a>

## AudioCaptureAudioUnit

Source/Runtime/AudioCaptureImplementations/IOS/AudioCaptureAudioUnit/AudioCaptureAudioUnit.Build.cs, строка 7 · method

```
AudioCaptureAudioUnit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–14

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PublicFrameworks.AddRange(new string[] { "CoreAudio", "AVFoundation", "AudioToolbox" })
11 Вызывает PrivateDependencyModuleNames.Add("Core")
12 Вызывает PrivateDependencyModuleNames.Add("AudioCaptureCore")
13 Вызывает PublicDefinitions.Add("WITH_AUDIOCAPTURE=1")
```

<a id="sym-23388"></a>

## AudioCaptureWasapi

Source/Runtime/AudioCaptureImplementations/Windows/AudioCaputureWasapi/AudioCaptureWasapi.Build.cs, строка 7 · method

```
AudioCaptureWasapi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "AudioCaptureCore", "AudioPlatformSupportWasapi" } )
17 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
19   Вызывает PublicDefinitions.Add("WITH_AUDIOCAPTURE=1")
```

<a id="sym-23389"></a>

## AudioChannelAgnosticCore

Source/Runtime/AudioChannelAgnosticCore/AudioChannelAgnosticCore.Build.cs, строка 7 · method

```
AudioChannelAgnosticCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в bValidateExperimentalApi значение false
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
22 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioMixer" } )
31 Если Target.bCompileAgainstEngine
33   Вызывает PublicDependencyModuleNames.Add("CoreUObject")
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SignalProcessing", } )
```

<a id="sym-23390"></a>

## WindowsMMDeviceEnumeration

Source/Runtime/AudioDeviceEnumeration/Windows/WindowsMMDeviceEnumeration/WindowsMMDeviceEnumeration.Build.cs, строка 7 · method

```
WindowsMMDeviceEnumeration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Если Target.bCompileAgainstEngine
13   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
27 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
29 Если Target.Platform == UnrealTargetPlatform.Win64
31   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-23391"></a>

## AudioExtensions

Source/Runtime/AudioExtensions/AudioExtensions.Build.cs, строка 7 · method

```
AudioExtensions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SignalProcessing", "AudioMixerCore" } )
19 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioMixer", } )
```

<a id="sym-23392"></a>

## AudioLinkCore

Source/Runtime/AudioLink/AudioLinkCore/AudioLinkCore.Build.cs, строка 7 · method

```
AudioLinkCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-23393"></a>

## AudioLinkEngine

Source/Runtime/AudioLink/AudioLinkEngine/AudioLinkEngine.Build.cs, строка 7 · method

```
AudioLinkEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // We depend on USoundSubmix/AudioDevice which is in Engine. "Core", "CoreUObject", "Engine", "SignalProcessing", } )
```

<a id="sym-23394"></a>

## AudioMixerPlatformAudioLink

Source/Runtime/AudioLink/AudioMixerPlatformAudioLink/AudioMixerPlatformAudioLink.Build.cs, строка 7 · method

```
AudioMixerPlatformAudioLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
10 Вызывает PublicIncludePathModuleNames.Add("AudioMixer")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "AudioMixerCore", "AudioLinkEngine", "Core", "CoreUObject", "Engine", })
```

<a id="sym-23395"></a>

## AudioMixer

Source/Runtime/AudioMixer/AudioMixer.Build.cs, строка 7 · method

```
AudioMixer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
10 Вызывает PublicIncludePathModuleNames.Add("TargetPlatform")
12 Вызывает PublicIncludePathModuleNames.Add("Engine")
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioLinkEngine", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "NonRealtimeAudioRenderer", "AudioMixerCore", "SignalProcessing", "AudioPlatformConfiguration", "SoundFieldRendering", "AudioExtensions", "AudioLinkCore", "HeadMountedDisplay", "TraceLog" } )
39 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "libOpus", "UELibSampleRate" )
48 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "NonRealtimeAudioRenderer", "SoundFieldRendering" } )
```

<a id="sym-23396"></a>

## AudioMixerCore

Source/Runtime/AudioMixerCore/AudioMixerCore.Build.cs, строка 7 · method

```
AudioMixerCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicIncludePathModuleNames.Add("SignalProcessing")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SignalProcessing", "TraceLog" } )
```

<a id="sym-23397"></a>

## AudioPlatformConfiguration

Source/Runtime/AudioPlatformConfiguration/AudioPlatformConfiguration.Build.cs, строка 7 · method

```
AudioPlatformConfiguration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "CoreUObject" } )
24 Вызывает PrivateIncludePathModuleNames.Add("Engine")
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UELibSampleRate")
27 Вызывает PrivateDefinitions.Add("WITH_LIBSAMPLERATE=1")
```

<a id="sym-23398"></a>

## AudioPlatformSupportWasapi

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/AudioPlatformSupportWasapi.Build.cs, строка 7 · method

```
AudioPlatformSupportWasapi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-23399"></a>

## AugmentedReality

Source/Runtime/AugmentedReality/AugmentedReality.build.cs, строка 7 · method

```
AugmentedReality(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "RenderCore", "RHI" } )
21 Если Target.bBuildEditor
23   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MRMesh" } )
33 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "HeadMountedDisplay", } )
```

<a id="sym-23400"></a>

## AutoRTFM

Source/Runtime/AutoRTFM/AutoRTFM.Build.cs, строка 7 · method

```
AutoRTFM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–137

```
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Core" } )
17 Вызывает PrivateDefinitions.Add("SUPPRESS_PER_MODULE_INLINE_FILE")
19 Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/Internal.aem")
20 Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/StdLib.Common.aem")
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/StdLib.Windows.aem")
26   Если Target.WindowsPlatform.bEnableAddressSanitizer
28     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/ASAN.aem")
31   Если Target.WindowsPlatform.bEnableUndefinedBehaviorSanitizer
33     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/UBSAN.aem")
36   Если Target.StaticAllocator == StaticAllocatorType.Ansi
38     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/NewDelete.Windows.aem")
41 Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64
43   Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/StdLib.Linux.aem")
45   Если Target.LinuxPlatform.bEnableAddressSanitizer
47     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/ASAN.aem")
50   Если Target.LinuxPlatform.bEnableUndefinedBehaviorSanitizer
52     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/UBSAN.aem")
55   Если Target.LinuxPlatform.bEnableMemorySanitizer
57     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/MSAN.aem")
60   Если Target.StaticAllocator == StaticAllocatorType.Ansi
62     Вызывает AutoRTFMExternalMappingFiles.Add("Runtime/AutoRTFM/Public/NewDelete.Linux.aem")
67 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Error
68 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
69 Записывает в CppCompileWarningSettings.UndefinedIdentifierWarningLevel значение WarningLevel.Error
71 Записывает в CppCompileWarningSettings.EnumEnumConversionWarningLevel значение WarningLevel.Error
72 Записывает в CppCompileWarningSettings.EnumFloatConversionWarningLevel значение WarningLevel.Error
73 Записывает в CppCompileWarningSettings.AmbiguousReversedOperatorWarningLevel значение WarningLevel.Error
74 Записывает в CppCompileWarningSettings.DeprecatedAnonEnumEnumConversionWarningLevel значение WarningLevel.Error
75 Записывает в CppCompileWarningSettings.DeprecatedVolatileWarningLevel значение WarningLevel.Error
76 Записывает в CppCompileWarningSettings.OrderedCompareFunctionPointers значение WarningLevel.Error
77 Записывает в CppCompileWarningSettings.BitwiseInsteadOfLogicalWarningLevel значение WarningLevel.Error
78 Записывает в CppCompileWarningSettings.DeprecatedCopyWarningLevel значение WarningLevel.Error
79 Записывает в CppCompileWarningSettings.DeprecatedCopyWithUserProvidedCopyWarningLevel значение WarningLevel.Error
80 Записывает в CppCompileWarningSettings.InvalidUnevaluatedStringWarningLevel значение WarningLevel.Error
81 Записывает в CppCompileWarningSettings.NaNInfinityDisabledWarningLevel значение WarningLevel.Error
82 Записывает в CppCompileWarningSettings.LevelExtraQualificationWarningLevel значение WarningLevel.Error
83 Записывает в CppCompileWarningSettings.CastFunctionTypeMismatchWarningLevel значение WarningLevel.Error
84 Записывает в CppCompileWarningSettings.MissingTemplateArgListAfterTemplateWarningLevel значение WarningLevel.Error
85 Записывает в CppCompileWarningSettings.GNUStringLiteralOperatorTemplateWarningLevel значение WarningLevel.Error
86 Записывает в CppCompileWarningSettings.InconsistentMissingOverrideWarningLevel значение WarningLevel.Error
87 Записывает в CppCompileWarningSettings.InvalidOffsetWarningLevel значение WarningLevel.Error
88 Записывает в CppCompileWarningSettings.SwitchWarningLevel значение WarningLevel.Error
89 Записывает в CppCompileWarningSettings.TautologicalCompareWarningLevel значение WarningLevel.Error
90 Записывает в CppCompileWarningSettings.UnknownPragmasWarningLevel значение WarningLevel.Error
91 Записывает в CppCompileWarningSettings.UnusedWarningLevel значение WarningLevel.Error
92 Записывает в CppCompileWarningSettings.UndefinedVarTemplateWarningLevel значение WarningLevel.Error
93 Записывает в CppCompileWarningSettings.ProfileInstructWarningLevel значение WarningLevel.Error
95 Записывает в CppCompileWarningSettings.UnusedValueWarningLevel значение WarningLevel.Error
96 Записывает в CppCompileWarningSettings.Shorten64To32WarningLevel значение WarningLevel.Error
97 Записывает в CppCompileWarningSettings.DllExportExplicitInstantiationDeclWarningLevel значение WarningLevel.Error
98 Записывает в CppCompileWarningSettings.MicrosoftGroupWarningLevel значение WarningLevel.Error
99 Записывает в CppCompileWarningSettings.MSVCIncludeWarningLevel значение WarningLevel.Error
100 Записывает в CppCompileWarningSettings.PragmaPackWarningLevel значение WarningLevel.Error
101 Записывает в CppCompileWarningSettings.InlineNewDeleteWarningLevel значение WarningLevel.Error
102 Записывает в CppCompileWarningSettings.ImplicitExceptionSpecMismatchWarningLevel значение WarningLevel.Error
103 Записывает в CppCompileWarningSettings.UndefinedBoolConversionWarningLevel значение WarningLevel.Error
104 Записывает в CppCompileWarningSettings.DeprecatedWriteableStringsWarningLevel значение WarningLevel.Error
105 Записывает в CppCompileWarningSettings.DeprecatedRegisterWarningLevel значение WarningLevel.Error
106 Записывает в CppCompileWarningSettings.LogicalOpParenthesesWarningLevel значение WarningLevel.Error
107 Записывает в CppCompileWarningSettings.NullArithmeticWarningLevel значение WarningLevel.Error
108 Записывает в CppCompileWarningSettings.ReturnTypeCLinkageWarningLevel значение WarningLevel.Error
109 Записывает в CppCompileWarningSettings.IgnoredAttributesWarningLevel значение WarningLevel.Error
110 Записывает в CppCompileWarningSettings.UninitializedWarningLevel значение WarningLevel.Error
111 Записывает в CppCompileWarningSettings.ReturnTypeWarningLevel значение WarningLevel.Error
112 Записывает в CppCompileWarningSettings.UnusedParameterWarningLevel значение WarningLevel.Error
113 Записывает в CppCompileWarningSettings.IgnoredQualifiersWarningLevel значение WarningLevel.Error
114 Записывает в CppCompileWarningSettings.ExpansionToDefined значение WarningLevel.Error
115 Записывает в CppCompileWarningSettings.SignCompareWarningLevel значение WarningLevel.Error
116 Записывает в CppCompileWarningSettings.MissingFieldInitializersWarningLevel значение WarningLevel.Error
117 Записывает в CppCompileWarningSettings.NonPortableIncludePathWarningLevel значение WarningLevel.Error
118 Записывает в CppCompileWarningSettings.InvalidTokenPasteWarningLevel значение WarningLevel.Error
119 Записывает в CppCompileWarningSettings.NullPointerArithmeticWarningLevel значение WarningLevel.Error
120 Записывает в CppCompileWarningSettings.ConstantLogicalOperandWarningLevel значение WarningLevel.Error
121 Записывает в CppCompileWarningSettings.BitfieldEnumConversion значение WarningLevel.Error
122 Записывает в CppCompileWarningSettings.NullPointerSubtractionWarningLevel значение WarningLevel.Error
123 Записывает в CppCompileWarningSettings.DanglingWarningLevel значение WarningLevel.Error
124 Записывает в CppCompileWarningSettings.MSVCSwitchEnumWarningLevel значение WarningLevel.Error
125 Записывает в CppCompileWarningSettings.MSVCUnusedValueWarningLevel значение WarningLevel.Error
126 Записывает в CppCompileWarningSettings.MSVCDeprecationWarningLevel значение WarningLevel.Error
127 Записывает в CppCompileWarningSettings.DeprecationWarningLevel значение WarningLevel.Error
128 Записывает в CppCompileWarningSettings.DeterministicWarningLevel значение WarningLevel.Error
129 Записывает в CppCompileWarningSettings.PCHPerformanceIssueWarningLevel значение WarningLevel.Error
130 Записывает в CppCompileWarningSettings.ModuleUnsupportedWarningLevel значение WarningLevel.Error
131 Записывает в CppCompileWarningSettings.PluginModuleUnsupportedWarningLevel значение WarningLevel.Error
132 Записывает в CppCompileWarningSettings.ModuleIncludePathWarningLevel значение WarningLevel.Error
133 Записывает в CppCompileWarningSettings.ModuleIncludePrivateWarningLevel значение WarningLevel.Error
134 Записывает в CppCompileWarningSettings.ModuleIncludeSubdirectoryWarningLevel значение WarningLevel.Error
135 Записывает в CppCompileWarningSettings.DisablePluginsConflictWarningLevel значение WarningLevel.Error
136 Записывает в CppCompileWarningSettings.NonInlinedGenCppWarningLevel значение WarningLevel.Error
```

<a id="sym-23401"></a>

## AutomationMessages

Source/Runtime/AutomationMessages/AutomationMessages.Build.cs, строка 7 · method

```
AutomationMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "AutomationTest" })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" })
```

<a id="sym-23402"></a>

## AutomationTest

Source/Runtime/AutomationTest/AutomationTest.Build.cs, строка 7 · method

```
AutomationTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
21 Если Target.bBuildEditor
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SourceControl", })
```

<a id="sym-23403"></a>

## AutomationWorker

Source/Runtime/AutomationWorker/AutomationWorker.Build.cs, строка 7 · method

```
AutomationWorker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationMessages", "AutomationTest", "CoreUObject", "Analytics", "AnalyticsET", "Json", "JsonUtilities" } )
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon", } )
36 Если Target.bCompileAgainstEngine
38   Вызывает PrivateDependencyModuleNames.Add("Engine")
39   Вызывает PrivateDependencyModuleNames.Add("RHI")
```

<a id="sym-23404"></a>

## GetLibrary

Source/Runtime/BinkAudioDecoder/Module/BinkAudioDecoder.Build.cs, строка 11 · method

```
GetLibrary(ReadOnlyTargetRules Target)
```

AST · строки 11–43

```
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Если Target.Architecture == UnrealArch.Arm64
17     Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "binka_ue_decode_winarm64_static.lib")
19   Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "binka_ue_decode_win64_static.lib")
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Linux)
23   Если Target.Architecture == UnrealArch.Arm64
25     Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "libbinka_ue_decode_lnxarm64_static.a")
27   Если Target.Architecture == UnrealArch.X64
29     Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "libbinka_ue_decode_lnx64_static.a")
32 Если Target.Platform == UnrealTargetPlatform.Mac
34   Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "libbinka_ue_decode_osx_static.a")
36 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
38   Объявляет — string LibExt = (Target.Architecture == UnrealArch.IOSSimulator) ? "_sim.a" : ".a";
39   Объявляет — string PlatformName = Target.Platform.ToString().ToLower();
40   Возвращает Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", $"libbinka_ue_decode_{PlatformName}_static{LibExt}")
42 Возвращает null
```

<a id="sym-23405"></a>

## BinkAudioDecoder

Source/Runtime/BinkAudioDecoder/Module/BinkAudioDecoder.Build.cs, строка 45 · method

```
BinkAudioDecoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 45–82

```
47 Записывает в ShortName значение "BinkAudioDecoder"
49 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
58 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Include"))
60 Если Target.Platform == UnrealTargetPlatform.Android
63   Вызывает PublicDefinitions.Add("WITH_BINK_AUDIO=1")
64   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "Android", "ARM64", "libbinka_ue_decode_androidarm64_static.a"))
65   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "..", "SDK", "BinkAudio", "Lib", "Android", "x64", "libbinka_ue_decode_androidx64_static.a"))
68 Иначе
69   Объявляет — string Library = GetLibrary(Target);
70   Если Library != null
74     Вызывает PublicDefinitions.Add("WITH_BINK_AUDIO=1")
75     Вызывает PublicAdditionalLibraries.Add(Library)
78   Иначе
79     Вызывает PublicDefinitions.Add("WITH_BINK_AUDIO=0")
```

<a id="sym-23406"></a>

## BlueprintRuntime

Source/Runtime/BlueprintRuntime/BlueprintRuntime.Build.cs, строка 7 · method

```
BlueprintRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-23407"></a>

## BuildSettings

Source/Runtime/BuildSettings/BuildSettings.Build.cs, строка 12 · method

```
BuildSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–76

```
14 Записывает в CppCompileWarningSettings.DeterministicWarningLevel значение WarningLevel.Off
15 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
17 Вызывает PrivateIncludePathModuleNames.Add("Core")
19 Записывает в bRequiresImplementModule значение false
21 Если Target.bBuildEditor
23   Записывает в bDisableAutoRTFMInstrumentation значение true
26 Вызывает PrivateDefinitions.Add($"ENGINE_VERSION_MAJOR={Target.Version.MajorVersion}")
27 Вызывает PrivateDefinitions.Add($"ENGINE_VERSION_MINOR={Target.Version.MinorVersion}")
28 Вызывает PrivateDefinitions.Add($"ENGINE_VERSION_HOTFIX={Target.Version.PatchVersion}")
29 Вызывает PrivateDefinitions.Add($"ENGINE_VERSION_STRING=\"{Target.Version.MajorVersion}.{Target.Version.MinorVersion}.{Target.Version.PatchVersion}-{Target.BuildVersion}\"")
30 Вызывает PrivateDefinitions.Add($"ENGINE_IS_LICENSEE_VERSION={(Target.Version.IsLicenseeVersion ? "true" : "false")}")
31 Вызывает PrivateDefinitions.Add($"ENGINE_IS_PROMOTED_BUILD={(Target.Version.IsPromotedBuild ? "true" : "false")}")
33 Если !Target.GlobalDefinitions.Any(x => x.Contains("CURRENT_CHANGELIST", StringComparison.Ordinal))
35   Вызывает PrivateDefinitions.Add($"CURRENT_CHANGELIST={Target.Version.Changelist}")
38 Вызывает PrivateDefinitions.Add($"COMPATIBLE_CHANGELIST={Target.Version.EffectiveCompatibleChangelist}")
39 Вызывает PrivateDefinitions.Add($"BRANCH_NAME=\"{Target.Version.BranchName}\"")
40 Вызывает PrivateDefinitions.Add($"BUILD_VERSION=\"{Target.BuildVersion}\"")
41 Вызывает PrivateDefinitions.Add($"BUILD_SOURCE_URL=\"{Target.Version.BuildURL}\"")
43 Вызывает PrivateDefinitions.Add($"BUILD_USER=\"{(Target.bEnablePrivateBuildInformation ? Environment.UserName : String.Empty)}\"")
44 Вызывает PrivateDefinitions.Add($"BUILD_USERDOMAINNAME=\"{(Target.bEnablePrivateBuildInformation ? Environment.UserDomainName : String.Empty)}\"")
45 Вызывает PrivateDefinitions.Add($"BUILD_MACHINENAME=\"{(Target.bEnablePrivateBuildInformation ? Unreal.MachineName : String.Empty)}\"")
47 Вызывает PrivateDefinitions.Add("SUPPRESS_PER_MODULE_INLINE_FILE")
49 Если Target.bWithLiveCoding && Target.LinkType == TargetLinkType.Monolithic
51   Вызывает PrivateDefinitions.Add($"UE_LIVE_CODING_ENGINE_DIR=\"{Unreal.EngineDirectory.FullName.Replace("\\", "\\\\")}\"")
52   Если Target.ProjectFile != null
54     Вызывает PrivateDefinitions.Add($"UE_LIVE_CODING_PROJECT=\"{Target.ProjectFile.FullName.Replace("\\", "\\\\")}\"")
58 Вызывает PrivateDefinitions.Add($"UE_PERSISTENT_ALLOCATOR_RESERVE_SIZE={GetPersistentAllocatorReserveSize()}ULL")
60 Если !FilesToGenerate.ContainsKey("RHIStaticShaderPlatformNames.gen.h")
62   Вызывает FilesToGenerate.TryAdd("RHIStaticShaderPlatformNames.gen.h", [ "#pragma once", "#include \"HAL/Platform.h\"", "struct FStaticNameMapEntry { const TCHAR* Name; const TCHAR* Platform; const int Enum; };", "extern BUILDSETTINGS_API FStaticNameMapEntry GStaticShaderNames[];" ])
68   Вызывает FilesToGenerate.Add("RHIStaticShaderPlatformNames.gen.cpp", [ "#include \"RHIStaticShaderPlatformNames.gen.h\"", "BUILDSETTINGS_API FStaticNameMapEntry GStaticShaderNames[] = ", "{", "	{ nullptr, nullptr, 0 },", "};" ])
```

<a id="sym-23408"></a>

## GetPersistentAllocatorReserveSize

Source/Runtime/BuildSettings/BuildSettings.Build.cs, строка 78 · method

```
GetPersistentAllocatorReserveSize()
```

AST · строки 78–89

```
81 Объявляет — ConfigHierarchyType ConfigHierarchy = Target.Type == TargetType.Editor ? ConfigHierarchyType.Editor : ConfigHierarchyType.Engine;
82 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy(ConfigHierarchy, Target.BuildEnvironment == TargetBuildEnvironment.Unique ? DirectoryReference.FromFile(Target.ProjectFile) : null, Target.Platform);
83 Если Ini.GetInt32("/Script/Engine.GarbageCollectionSettings", "gc.SizeOfPermanentObjectPool", out int _)
85   Вызывает Target.Logger.LogWarning("/Script/Engine.GarbageCollectionSettings, gc.SizeOfPermanentObjectPool ini for Project {Project} setting was deprecated in a favor of MemoryPools, PersistentAllocatorReserveSizeMB", Target.ProjectFile)
87 Вызывает Ini.GetInt32("MemoryPools", "PersistentAllocatorReserveSizeMB", out int PersistentAllocatorReserveSizeMB)
88 Возвращает (ulong)PersistentAllocatorReserveSizeMB * 1024 * 1024
```

<a id="sym-23409"></a>

## CEF3Utils

Source/Runtime/CEF3Utils/CEF3Utils.Build.cs, строка 7 · method

```
CEF3Utils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
20   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "CEF3" )
```

<a id="sym-23410"></a>

## CUDA

Source/Runtime/CUDA/Source/CUDA.Build.cs, строка 10 · method

```
CUDA(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–36

```
12 Вызывает PrivateDependencyModuleNames.AddRange([ "Core", "RenderCore", "RHI", "Engine", ])
19 Вызывает PublicDependencyModuleNames.Add("CUDAHeader")
21 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
23   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_CUDA=1")
25   Вызывает PrivateIncludePathModuleNames.Add("VulkanRHI")
27   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
29     Вызывает PrivateIncludePathModuleNames.AddRange(["D3D11RHI", "D3D12RHI"])
33 Иначе
34   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_CUDA=0")
```

<a id="sym-23411"></a>

## Cbor

Source/Runtime/Cbor/Cbor.Build.cs, строка 7 · method

```
Cbor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23412"></a>

## CinematicCamera

Source/Runtime/CinematicCamera/CinematicCamera.Build.cs, строка 7 · method

```
CinematicCamera(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "MovieScene", "MovieSceneTracks", "Slate", "SlateCore" } )
```

<a id="sym-23413"></a>

## ClientPilot

Source/Runtime/ClientPilot/ClientPilot.Build.cs, строка 7 · method

```
ClientPilot(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { "AutomationController", "AutomationTest", })
21 Если Target.bCompileAgainstEngine && Target.Configuration != UnrealTargetConfiguration.Shipping
23   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AutomationController" })
```

<a id="sym-23414"></a>

## ClothingSystemRuntimeCommon

Source/Runtime/ClothingSystemRuntimeCommon/ClothingSystemRuntimeCommon.Build.cs, строка 7 · method

```
ClothingSystemRuntimeCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает SetupModulePhysicsSupport(Target)
11 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemRuntimeInterface")
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ClothingSystemRuntimeInterface" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate" } )
```

<a id="sym-23415"></a>

## ClothingSystemRuntimeInterface

Source/Runtime/ClothingSystemRuntimeInterface/ClothingSystemRuntimeInterface.Build.cs, строка 7 · method

```
ClothingSystemRuntimeInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в ShortName значение "ClothSysRuntimeIntrfc"
11 Вызывает SetupModulePhysicsSupport(Target)
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
20 Если Target.bBuildEditor || Target.bCompileAgainstEditor
22   Вызывает PrivateDependencyModuleNames.Add("Slate")
```

<a id="sym-23416"></a>

## ClothingSystemRuntimeNv

Source/Runtime/ClothingSystemRuntimeNv/ClothingSystemRuntimeNv.Build.cs, строка 7 · method

```
ClothingSystemRuntimeNv(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает SetupModulePhysicsSupport(Target)
11 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemRuntimeInterface")
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ClothingSystemRuntimeInterface", "ClothingSystemRuntimeCommon" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
```

<a id="sym-23417"></a>

## CookOnTheFly

Source/Runtime/CookOnTheFly/CookOnTheFly.Build.cs, строка 7 · method

```
CookOnTheFly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Sockets", "Networking" } )
```

<a id="sym-23418"></a>

## Core

Source/Runtime/Core/Core.Build.cs, строка 10 · method

```
Core(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–358

```
12 Записывает в bRequiresPlatformSDK значение true
14 Записывает в NumIncludedBytesPerUnityCPPOverride значение 491520
16 Записывает в PrivatePCHHeaderFile значение "Private/CorePrivatePCH.h"
18 Записывает в SharedPCHHeaderFile значение "Public/CoreSharedPCH.h"
20 Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
21 Если Target.Platform == UnrealTargetPlatform.Android
23   Вызывает PrivateDependencyModuleNames.Add("GoogleGameSDK")
24   Вызывает PrivateDependencyModuleNames.Add("VKQuality")
26   Вызывает PrivateIncludePathModuleNames.Add("VulkanRHI")
28   Если Target.Configuration != UnrealTargetConfiguration.Shipping
30     Вызывает PrivateDependencyModuleNames.Add("libGPUCounters")
31     Вызывает PrivateDependencyModuleNames.Add("heapprofd")
33   Объявляет — string ModulePath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
34   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(ModulePath, "Core_APL.xml"))
37 Вызывает PublicDefinitions.Add(string.Format("USE_ANDROID_JNI={0}", System.Convert.ToInt32(Target.bUseAndroidJni)))
39 Вызывает PrivateDependencyModuleNames.AddRange([ "AtomicQueue", "AutoRTFM", "BLAKE3", "OodleDataCompression", "xxhash", ])
47 Вызывает PublicDependencyModuleNames.Add("GuidelinesSupportLibrary")
48 Вызывает PublicDependencyModuleNames.Add("TraceLog")
49 Вызывает PublicDependencyModuleNames.Add("AtomicQueue")
51 Вызывает PrivateIncludePathModuleNames.AddRange([ "DerivedDataCache", "TargetPlatform", "Json", "RSA" ])
58 Вызывает PublicIncludePathModuleNames.AddRange([ "AutoRTFM", ])
62 Если Target.bBuildEditor == true
64   Вызывает PrivateIncludePathModuleNames.Add("DirectoryWatcher")
65   Вызывает DynamicallyLoadedModuleNames.Add("DirectoryWatcher")
68 Если Target.Platform == UnrealTargetPlatform.Win64
70   Вызывает PrivateDefinitions.Add("PLATFORM_BUILDS_LIBPAS=1")
71   Вызывает PrivateDependencyModuleNames.Add("libpas")
74 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
76   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "zlib" )
81   Если Target.WindowsPlatform.Architecture != UnrealArch.Arm64
83     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelVTune" )
89   Если Target.StaticAnalyzer == StaticAnalyzer.None
91     Вызывает PrivateDependencyModuleNames.Add("mimalloc")
92     Вызывает PrivateDefinitions.Add("PLATFORM_BUILDS_MIMALLOC=1")
95   Если Target.WindowsPlatform.bUseBundledDbgHelp
97     Объявляет — string ArchDir = (Target.Architecture == UnrealArch.Arm64) ? "arm64/" : "";
98     Вызывает PublicDelayLoadDLLs.Add("DBGHELP.DLL")
99     Вызывает PrivateDefinitions.Add("USE_BUNDLED_DBGHELP=1")
100     Вызывает RuntimeDependencies.Add($"$(EngineDir)/Binaries/ThirdParty/DbgHelp/{ArchDir}dbghelp.dll")
103   Иначе
104     Вызывает PrivateDefinitions.Add("USE_BUNDLED_DBGHELP=0")
106   Вызывает PrivateDefinitions.Add("YIELD_BETWEEN_TASKS=1")
108   Если Target.WindowsPlatform.bPixProfilingEnabled && Target.Configuration != UnrealTargetConfiguration.Shipping
110     Вызывает PrivateDependencyModuleNames.Add("WinPixEventRuntime")
113   Если Target.Configuration != UnrealTargetConfiguration.Shipping && Target.Type != TargetType.Program
115     Вызывает PublicDefinitions.Add("UE_MEMORY_TAGS_TRACE_ENABLED=1")
118   Если Target.bCompileAgainstApplicationCore
120     Вызывает PrivateIncludePathModuleNames.Add("ApplicationCore")
123 Иначе
123   Если Target.Platform == UnrealTargetPlatform.Mac
125     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "zlib", "PLCrashReporter" )
130     Вызывает PublicFrameworks.AddRange(new string[] { "Cocoa", "Carbon", "IOKit", "Security", "UniformTypeIdentifiers", "Network", "ScreenCaptureKit", "SystemConfiguration" })
132     Вызывает PrivateDependencyModuleNames.Add("mimalloc")
133     Вызывает PrivateDefinitions.Add("PLATFORM_BUILDS_MIMALLOC=1")
135     Если Target.bBuildEditor == true
137       Объявляет — string XcodeRoot = Utils.RunLocalProcessAndReturnStdOut("/usr/bin/xcode-select", "--print-path");
138       Вызывает PublicAdditionalLibraries.Add(XcodeRoot + "/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/System/Library/PrivateFrameworks/MultitouchSupport.framework/Versions/Current/MultitouchSupport.tbd")
141   Иначе
141     Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
143       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib" )
146       Вызывает PublicFrameworks.AddRange(new string[] { "UIKit", "Foundation", "AudioToolbox", "AVFoundation", "GameKit", "CoreVideo", "CoreMedia", "CoreGraphics", "GameController", "SystemConfiguration", "DeviceCheck", "UserNotifications", "Network" })
148       Если Target.Platform == UnrealTargetPlatform.IOS
150         Вызывает PublicFrameworks.AddRange(new string[] { "CoreMotion", "AdSupport", "WebKit" })
151         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "PLCrashReporter" )
155         Вызывает PrivateIncludePathModuleNames.Add("MarketplaceKit")
157       Если Target.Platform == UnrealTargetPlatform.VisionOS
159         Вызывает PublicFrameworks.Add("CoreMotion")
162       Если Target.bCompileAgainstApplicationCore
164         Вызывает PrivateIncludePathModuleNames.Add("ApplicationCore")
168       Записывает в ModuleSymbolVisibility значение ModuleRules.SymbolVisibility.VisibileForDll
170       Если Target.Platform == UnrealTargetPlatform.IOS
172         Если Target.Configuration != UnrealTargetConfiguration.Shipping && Target.Type != TargetType.Program
174           Вызывает PublicDefinitions.Add("UE_MEMORY_TRACE_AVAILABLE=1")
175           Вызывает PublicDefinitions.Add("UE_MEMORY_TAGS_TRACE_ENABLED=1")
176           Вызывает PublicDefinitions.Add("UE_CALLSTACK_TRACE_ENABLED=1")
177           Вызывает PublicDefinitions.Add("UE_CALLSTACK_TRACE_MAX_FRAMES=64")
181     Иначе
181       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
183         Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "cxademangle", "zlib", "libunwind" )
189         Если Target.Configuration != UnrealTargetConfiguration.Shipping && Target.Type != TargetType.Program
191           Вызывает PublicDefinitions.Add("UE_MEMORY_TRACE_AVAILABLE=1")
192           Вызывает PublicDefinitions.Add("UE_MEMORY_TAGS_TRACE_ENABLED=1")
193           Вызывает PublicDefinitions.Add("UE_CALLSTACK_TRACE_ENABLED=1")
194           Вызывает PublicDefinitions.Add("UE_CALLSTACK_TRACE_MAX_FRAMES=64")
195           Вызывает PrivateDefinitions.Add("UE_CALLSTACK_TRACE_ANDROID_USE_STACK_FRAMES_WALKING=1")
198           Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory, "Build", "Android", "Prebuilt", "ScudoMemoryTrace"))
199           Вызывает PrivateDefinitions.Add("UE_MEMORY_TRACE_ANDROID_ENABLE_SCUDO_TRACING_SUPPORT=1")
202       Иначе
202         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
204           Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib", "jemalloc" )
210           Вызывает PublicSystemLibraries.Add("dl")
214           Если !Target.LinuxPlatform.bEnableMemorySanitizer
216             Вызывает PrivateDependencyModuleNames.Add("mimalloc")
217             Вызывает PrivateDefinitions.Add("PLATFORM_BUILDS_MIMALLOC=1")
220           Если Target.Configuration != UnrealTargetConfiguration.Shipping && Target.Type != TargetType.Program
222             Вызывает PublicDefinitions.Add("UE_MEMORY_TRACE_AVAILABLE=1")
223             Вызывает PublicDefinitions.Add("UE_MEMORY_TAGS_TRACE_ENABLED=1")
224             Вызывает PublicDefinitions.Add("UE_CALLSTACK_TRACE_ENABLED=1")
225             Вызывает PrivateDefinitions.Add("UE_CALLSTACK_TRACE_UNIX_USE_STACK_FRAMES_WALKING=1")
229 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) || Target.IsInPlatformGroup(UnrealPlatformGroup.Android) || Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
233   Вызывает PrivateDefinitions.Add("UE_MB3_MAX_SMALL_POOL_SIZE=14336")
234   Вызывает PrivateDefinitions.Add("UE_MBC_MAX_LISTED_SMALL_POOL_SIZE=14336")
235   Вызывает PrivateDefinitions.Add("UE_MBC_NUM_LISTED_SMALL_POOLS=48")
238 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
241   Если Target.GlobalDefinitions.Contains("ENABLE_LINUX_UE_KERNEL_TOOLS=1")
243     Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory, "Source", "Programs", "LinuxUEKernelTools"))
247 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) || Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
249   Вызывает PrivateDependencyModuleNames.Add("mimalloc212")
250   Вызывает PrivateDefinitions.Add("PLATFORM_BUILDS_MIMALLOC=1")
253 Если Target.bCompileICU == true
255   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ICU")
257 Вызывает PublicDefinitions.Add("UE_ENABLE_ICU=" + (Target.bCompileICU ? "1" : "0"))
259 Вызывает PublicDefinitions.Add($"UE_ENABLE_CONFIG_SYSTEM={(Target.bEnableConfigSystem ? 1 : 0)}")
262 Если Target.bCompileAgainstEngine && !Target.bBuildRequiresCookedData
264   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "DerivedDataCache" })
265   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "Virtualization" })
268 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop)
271   Вызывает PublicDefinitions.Add("WITH_ADDITIONAL_CRASH_CONTEXTS=1")
274 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Configuration != UnrealTargetConfiguration.Shipping
277   Вызывает PrivateDependencyModuleNames.Add("ConcurrencyVisualizer")
280   Вызывает PrivateDependencyModuleNames.Add("SuperLuminal")
283   Вызывает PrivateDependencyModuleNames.Add("VSPerfExternalProfiler")
286 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple) || Target.Platform == UnrealTargetPlatform.Android
289   Вызывает PublicDefinitions.Add("IS_RUNNING_GAMETHREAD_ON_EXTERNAL_THREAD=1")
293 Если Target.Type == TargetRules.TargetType.Client
295   Вызывает PrivateDefinitions.Add("IS_CLIENT_TARGET=1")
298 Иначе
299   Вызывает PrivateDefinitions.Add("IS_CLIENT_TARGET=0")
304 Вызывает PublicDefinitions.Add("UE_WITH_IRIS=1")
306 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Configuration != UnrealTargetConfiguration.Shipping
309   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_PLATFORM_EVENTS=1")
310   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_TRACE_WIN32_VIRTUAL_MEMORY_HOOKS=1")
311   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_TRACE_WIN32_MODULE_DIAGNOSTICS=1")
312   Вызывает PublicDefinitions.Add("PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK=1")
313   Вызывает PublicDefinitions.Add("UE_MEMORY_TRACE_AVAILABLE=1")
317 Вызывает PrivateDefinitions.Add("PLATFORM_SUPPORTS_BINARYCONFIG=" + (SupportsBinaryConfig(Target) ? "1" : "0"))
319 Вызывает PublicDefinitions.Add("WITH_MALLOC_STOMP=" + (bWithMallocStomp ? "1" : "0"))
321 Вызывает PrivateDefinitions.Add("PLATFORM_COMPILER_OPTIMIZATION_LTCG=" + (Target.bAllowLTCG ? "1" : "0"))
322 Вызывает PrivateDefinitions.Add("PLATFORM_COMPILER_OPTIMIZATION_PG=" + (Target.bPGOOptimize ? "1" : "0"))
323 Вызывает PrivateDefinitions.Add("PLATFORM_COMPILER_OPTIMIZATION_PG_PROFILING=" + (Target.bPGOProfile ? "1" : "0"))
325 Вызывает PrivateDefinitions.Add("UE_DEFINE_LEGACY_MATH_CONSTANT_MACRO_NAMES=0")
327 Вызывает PrivateDependencyModuleNames.Add("AutoRTFM")
329 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
331 Записывает в IWYUSupport значение IWYUSupport.KeepAsIs
333 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
337   Если Target.Configuration != UnrealTargetConfiguration.Shipping || Target.WindowsPlatform.bEnableInstrumentation
339     Вызывает PrivateDependencyModuleNames.Add("Detours")
343 Вызывает PublicDefinitions.Add("UE_DELEGATE_CHECK_LIFETIME=" + (Target.bCheckDelegateLifetime ? "1" : "0"))
345 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple) && Target.Platform != UnrealTargetPlatform.TVOS
347   Объявляет — bool bEnableContactsManager = Target.Platform == UnrealTargetPlatform.Mac ? (Target.bBuildEditor || Target.MacPlatform.bEnableContactsManager) : Target.IOSPlatform.bEnableContactsManager;
351   Если bEnableContactsManager
353     Вызывает PublicFrameworks.Add("Contacts")
356   Вызывает PublicDefinitions.Add("WITH_APPLE_CONTACTS=" + (bEnableContactsManager ? "1" : "0"))
```

<a id="sym-23419"></a>

## SupportsBinaryConfig

Source/Runtime/Core/Core.Build.cs, строка 360 · method

```
SupportsBinaryConfig(ReadOnlyTargetRules Target)
```

AST · строки 360–363

```
362 Возвращает true
```

<a id="sym-23420"></a>

## CoreOnline

Source/Runtime/CoreOnline/CoreOnline.Build.cs, строка 8 · method

```
CoreOnline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json" } )
18 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "CoreUObject" } )
24 Вызывает PrivateDefinitions.Add("COREONLINE_PACKAGE=1")
25 Вызывает PublicDefinitions.Add("PLATFORM_MAX_LOCAL_PLAYERS=" + GetPlatformMaxLocalPlayers(Target))
```

<a id="sym-23421"></a>

## GetPlatformMaxLocalPlayers

Source/Runtime/CoreOnline/CoreOnline.Build.cs, строка 28 · method

```
GetPlatformMaxLocalPlayers(ReadOnlyTargetRules Target)
```

AST · строки 28–32

```
31 Возвращает 0
```

<a id="sym-23422"></a>

## CorePreciseFP

Source/Runtime/CorePreciseFP/CorePreciseFP.build.cs, строка 7 · method

```
CorePreciseFP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в FPSemantics значение FPSemanticsMode.Precise
10 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-23423"></a>

## CoreUObject

Source/Runtime/CoreUObject/CoreUObject.Build.cs, строка 8 · method

```
CoreUObject(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–74

```
11 Вызывает GenerateHeaderFuncs.Add(("VerseVMBytecode", VerseVMBytecodeGenerator.Generate))
13 Записывает в bMinimizeGeneratedIncludes значение true
15 Записывает в PrivatePCHHeaderFile значение "Private/CoreUObjectPrivatePCH.h"
17 Записывает в SharedPCHHeaderFile значение "Public/CoreUObjectSharedPCH.h"
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TraceLog", "CorePreciseFP", "Json", } )
36 Вызывает SetupVerse()
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutoRTFM", "Projects", } )
46 Если Target.GlobalDefinitions.Contains("UE_WITH_REMOTE_OBJECT_HANDLE=1")
49   Вызывает PrivateDependencyModuleNames.Add("libpas")
52 Если Target.bBuildWithEditorOnlyData || Target.Type == TargetType.Server
54   Вызывает PublicDefinitions.Add("WITH_VERSE_COMPILER=1")
57 Иначе
58   Вызывает PublicDefinitions.Add("WITH_VERSE_COMPILER=0")
61 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
63 Если Target.bBuildWithEditorOnlyData && Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop)
65   Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
68 Если Target.bCompileAgainstApplicationCore
70   Вызывает PrivateIncludePathModuleNames.Add("ApplicationCore")
73 Вызывает PrivateDefinitions.Add("UE_DEFINE_LEGACY_MATH_CONSTANT_MACRO_NAMES=0")
```

<a id="sym-23424"></a>

## CrashReportCore

Source/Runtime/CrashReportCore/CrashReportCore.Build.cs, строка 7 · method

```
CrashReportCore( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–36

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "XmlParser", "Analytics", "AnalyticsET", "HTTP", "Json", } )
22 Если Target.Type != TargetType.Editor
24   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
27 Если Target.Type == TargetType.Game || Target.Type == TargetType.Client || Target.Type == TargetType.Program
29   Вызывает PublicDependencyModuleNames.Add("CrashDebugHelper")
30   Вызывает PublicDefinitions.Add("WITH_CRASHREPORTER=1")
33 Иначе
34   Вызывает PublicDefinitions.Add("WITH_CRASHREPORTER=0")
```

<a id="sym-23425"></a>

## D3D12RHI

Source/Runtime/D3D12RHI/D3D12RHI.Build.cs, строка 9 · method

```
D3D12RHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–60

```
11 Вызывает PrivateIncludePathModuleNames.AddAll( "Shaders" )
15 Вызывает PrivateDependencyModuleNames.AddAll( "CoreUObject", "RHICore", "RenderCore", "TraceLog" )
22 Если Target.bCompileAgainstEngine
24   Вызывает PrivateDependencyModuleNames.Add("Engine")
27 Вызывает PublicIncludePathModuleNames.AddAll( "DX12" )
31 Вызывает PublicDependencyModuleNames.AddAll( "Core", "RHI" )
36 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "AMD_AGS")
37 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
38 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelExtensionsFramework")
39 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAftermath")
40 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAPI")
42 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
44   Вызывает PublicDependencyModuleNames.Add("WindowsD3D")
45   Если Target.bCompileAgainstEngine
47     Вызывает PrivateDependencyModuleNames.Add("HeadMountedDisplay")
50   Вызывает PublicDefinitions.Add("D3D12RHI_PLATFORM_HAS_CUSTOM_INTERFACE=0")
52   Если Target.WindowsPlatform.bPixProfilingEnabled && (Target.Configuration != UnrealTargetConfiguration.Shipping || Target.bAllowProfileGPUInShipping) && (Target.Configuration != UnrealTargetConfiguration.Test || Target.bAllowProfileGPUInTest)
56     Вызывает PublicDefinitions.Add("PROFILE")
57     Вызывает PublicDependencyModuleNames.Add("WinPixEventRuntime")
```

<a id="sym-23426"></a>

## DataflowCore

Source/Runtime/Dataflow/Core/DataflowCore.Build.cs, строка 7 · method

```
DataflowCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Chaos", "DeveloperSettings", "InputCore", "ImageCore", "SlateCore", "ApplicationCore" } )
```

<a id="sym-23427"></a>

## DataflowEngine

Source/Runtime/Dataflow/Engine/DataflowEngine.Build.cs, строка 7 · method

```
DataflowEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в bTreatAsEngineModule значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Engine", "DataflowCore", "Chaos", "ImageCore", "GeometryCore" } )
```

<a id="sym-23428"></a>

## DataflowSimulation

Source/Runtime/Dataflow/Simulation/DataflowSimulation.Build.cs, строка 7 · method

```
DataflowSimulation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в bTreatAsEngineModule значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataflowCore", "DataflowEngine", "RigidPhysics", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // NOTE: UVEditorTools is a separate module so that it doesn't rely on the editor. // So, do not add editor dependencies here. "Engine", "RenderCore", "RHI", "DataflowCore", "DataflowEngine", "Chaos", } )
34 Если Target.bBuildEditor
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-23429"></a>

## CADKernel

Source/Runtime/Datasmith/CADKernel/Base/CADKernel.Build.cs, строка 8 · method

```
CADKernel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
12 Записывает в CppCompileWarningSettings.DeterministicWarningLevel значение WarningLevel.Off
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Private"))
15 Вызывает PublicDefinitions.Add("CADKERNEL_THINZONE=0")
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore", } )
25 Вызывает PublicDefinitions.Add(Target.Type == TargetType.Program ? "CADKERNEL_DO_ENSURE=0" : "CADKERNEL_DO_ENSURE=1")
```

<a id="sym-23430"></a>

## CADKernelEditor

Source/Runtime/Datasmith/CADKernel/Editor/CADKernelEditor.Build.cs, строка 8 · method

```
CADKernelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–46

```
11 Записывает в bEnableExceptions значение true
12 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADKernel", "CADKernelEngine", "Engine", } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "EditorFramework", "Slate", "SlateCore", "StaticMeshEditor", "ToolMenus", } )
```

<a id="sym-23431"></a>

## CADKernelEngine

Source/Runtime/Datasmith/CADKernel/Engine/CADKernelEngine.Build.cs, строка 8 · method

```
CADKernelEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
11 Записывает в bEnableExceptions значение true
12 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADKernel", "GeometryCore", "Json", "MeshConversion", "MeshDescription", "StaticMeshDescription", } )
36 Объявляет — bool bHasTechSoft = System.Type.GetType("TechSoft") != null;
38 Если (Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux) && bHasTechSoft
41   Вызывает PublicDependencyModuleNames.Add("TechSoft")
```

<a id="sym-23432"></a>

## DatasmithCore

Source/Runtime/Datasmith/DatasmithCore/DatasmithCore.Build.cs, строка 8 · method

```
DatasmithCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DirectLink", "MeshDescription", "RawMesh", "StaticMeshDescription", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "XmlParser", } )
31 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23433"></a>

## DirectLink

Source/Runtime/Datasmith/DirectLink/DirectLink.Build.cs, строка 7 · method

```
DirectLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[]{ "Core", "CoreUObject", "Messaging", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[]{ "MessagingCommon", })
```

<a id="sym-23434"></a>

## DeveloperSettings

Source/Runtime/DeveloperSettings/DeveloperSettings.Build.cs, строка 7 · method

```
DeveloperSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Projects" } )
```

<a id="sym-23435"></a>

## Engine

Source/Runtime/Engine/Engine.Build.cs, строка 8 · method

```
Engine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–520

```
10 Записывает в NumIncludedBytesPerUnityCPPOverride значение 589824
12 Записывает в PrivatePCHHeaderFile значение "Private/EnginePrivatePCH.h"
14 Записывает в SharedPCHHeaderFile значение "Public/EngineSharedPCH.h"
16 Вызывает StaticAnalyzerDisabledCheckers.Add("core.uninitialized.ArraySubscript")
18 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AnimationCore", "AudioExtensions", "AudioMixer", "AudioMixerCore", "InputCore", "MovieSceneCapture", "PacketHandler", "Renderer", "RHI", "Shaders" } )
33 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("NetCore"), "Private"), } )
39 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "DesktopPlatform", "DistributedBuildInterface", "TargetPlatform", "ImageWrapper", "ImageWriteQueue", "HeadMountedDisplay", "EyeTracker", "MRMesh", "Advertising", "AutomationWorker", } )
55 Если Target.Configuration != UnrealTargetConfiguration.Shipping || Target.bCompileAgainstEditor
57   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SlateReflector", "TranslationEditor", } )
64   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SlateReflector", "TranslationEditor", } )
71   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorAnalyticsSession" } )
79 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "FieldNotification", "NetCore", "ImageCore", "Json", "JsonUtilities", "SlateCore", "Slate", "InputCore", "Messaging", "MessagingCommon", "RenderCore", "AnalyticsET", "RHI", "Sockets", "AssetRegistry", // Here until we update all modules using AssetRegistry to add a dependency on it "EngineMessages", "EngineSettings", "SynthBenchmark", "GameplayTags", "PacketHandler", "AudioPlatformConfiguration", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "PakFile", "NetworkReplayStreaming", "PhysicsCore", "SignalProcessing", "StateStream", "AudioExtensions", "DeveloperSettings", "AudioLinkCore", "CookOnTheFly", "IoStoreOnDemandCore" } )
121 Если Target.bCompileAgainstApplicationCore
123   Вызывает PublicDependencyModuleNames.Add("ApplicationCore")
126 Если Target.bCompileIoStoreOnDemand
128   Вызывает PrivateDependencyModuleNames.Add("IoStoreOnDemand")
129   Вызывает PublicDefinitions.Add("UE_WITH_IOSTOREONDEMAND=1")
132 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TypedElementFramework", "TypedElementRuntime", "NetCore", "RenderCore", "CoreUObject", "CoreOnline", "PhysicsCore", "ChaosCore", "DeveloperSettings", "NetCommon", "Slate", "Sockets", "MeshDescription" } )
150 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AutoRTFM", "AppFramework", "BandwidthMeasurementTool", "BuildSettings", "Networking", "Landscape", "UMG", "Projects", "TypedElementFramework", "TypedElementRuntime", "MaterialShaderQualitySettings", "MoviePlayerProxy", "CinematicCamera", "Analytics", "AudioMixer", "AudioMixerCore", "IntelISPC", "TraceLog", "Icmp", "UniversalObjectLocator", "XmlParser", "IoStoreOnDemand", "HTTP", "GeometryCore", "DownlinkBandwidthManager", } )
181 Если Target.bBuildWithEditorOnlyData && Target.bBuildEditor
184   Вызывает DynamicallyLoadedModuleNames.Add("SparseVolumeTexture")
185   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEWavComp" )
191 Вызывает DynamicallyLoadedModuleNames.Add("RadAudioDecoder")
192 Вызывает DynamicallyLoadedModuleNames.Add("BinkAudioDecoder")
193 Вызывает DynamicallyLoadedModuleNames.Add("VorbisAudioDecoder")
194 Вызывает DynamicallyLoadedModuleNames.Add("OpusAudioDecoder")
195 Вызывает DynamicallyLoadedModuleNames.Add("AdpcmAudioDecoder")
197 Вызывает DynamicallyLoadedModuleNames.Add("EyeTracker")
199 Если Target.Configuration != UnrealTargetConfiguration.Shipping
201   Вызывает PrivateIncludePathModuleNames.Add("Localization")
202   Вызывает DynamicallyLoadedModuleNames.Add("Localization")
206 Если Target.bCompileAgainstEditor
209   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TextureBuildUtilities", "Horde" } )
217   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RawMesh", "Zen" } )
225   Вызывает PrivateDependencyModuleNames.Add("EditorToolEvents")
228 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingRpc", "PortalRpc", "PortalServices", } )
236 Если Target.bCompileAgainstEditor
239   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessagingRpc", "PortalRpc", "PortalServices", } )
248 Вызывает CircularlyReferencedDependentModules.AddRange( [ "GameplayTags", "Landscape", "UMG", "MaterialShaderQualitySettings", "CinematicCamera", "AudioMixer", "MaterialUtilities", ])
260 Если Target.bCompileAgainstEditor
262   Вызывает PrivateIncludePathModuleNames.Add("Foliage")
267 Вызывает DynamicallyLoadedModuleNames.Add("AnimGraphRuntime")
269 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MovieScene", "MovieSceneCapture", "MovieSceneTracks", "LevelSequence", "HeadMountedDisplay", "MRMesh", "StreamingPauseRendering", } )
282 Если Target.Type != TargetType.Server
284   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "SlateNullRenderer", "SlateRHIRenderer" } )
292   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Media", "SlateNullRenderer", "SlateRHIRenderer" } )
301 Если Target.Type == TargetType.Server || Target.Type == TargetType.Editor
303   Вызывает PrivateDependencyModuleNames.Add("PerfCounters")
306 Если Target.bCompileAgainstEditor
308   Вызывает PrivateIncludePathModuleNames.Add("MaterialUtilities")
309   Вызывает PrivateDependencyModuleNames.Add("MaterialUtilities")
311   Вызывает PrivateIncludePathModuleNames.Add("MeshUtilities")
312   Вызывает DynamicallyLoadedModuleNames.Add("MeshUtilities")
314   Вызывает PrivateIncludePathModuleNames.Add("MeshUtilitiesCommon")
316   Вызывает PublicIncludePathModuleNames.Add("AnimationDataController")
317   Вызывает DynamicallyLoadedModuleNames.Add("AnimationDataController")
319   Вызывает PublicIncludePathModuleNames.Add("AnimationBlueprintEditor")
320   Вызывает DynamicallyLoadedModuleNames.Add("AnimationBlueprintEditor")
322   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RawMesh" } )
328   Вызывает PrivateDependencyModuleNames.Add("CollisionAnalyzer")
329   Вызывает CircularlyReferencedDependentModules.Add("CollisionAnalyzer")
331   Вызывает PrivateDependencyModuleNames.Add("LogVisualizer")
332   Вызывает CircularlyReferencedDependentModules.Add("LogVisualizer")
334   Вызывает PrivateIncludePathModuleNames.Add("GraphEditor")
335   Вызывает PrivateDependencyModuleNames.Add("GraphEditor")
337   Вызывает PrivateDependencyModuleNames.Add("MaterialEditor")
339   Если Target.Platform == UnrealTargetPlatform.Win64
341     Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "WindowsTargetPlatform", "WindowsPlatformEditor", } )
348   Иначе
348     Если Target.Platform == UnrealTargetPlatform.Mac
350       Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MacTargetPlatform", "MacPlatformEditor", } )
357     Иначе
357       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
359         Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "LinuxTargetPlatform", "LinuxPlatformEditor", } )
368 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "NullNetworkReplayStreaming", "LocalFileNetworkReplayStreaming", "HttpNetworkReplayStreaming", "Advertising" } )
377 Если Target.bWithLiveCoding
379   Вызывает DynamicallyLoadedModuleNames.Add("LiveCoding")
382 Если Target.Type != TargetType.Server
384   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ImageWrapper" } )
391 Вызывает AllowedRestrictedFolders.Add("Private/NotForLicensees")
393 Если !Target.bBuildRequiresCookedData && Target.bCompileAgainstEngine
395   Вызывает PrivateDependencyModuleNames.Add("DeveloperToolSettings")
400 Вызывает DynamicallyLoadedModuleNames.Add("MassCore")
401 Вызывает DynamicallyLoadedModuleNames.Add("MassEntity")
402 Вызывает DynamicallyLoadedModuleNames.Add("MassSignals")
404 Если Target.bBuildEditor == true
406   Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "InterchangeCore", "Kismet", "ToolMenus", "UnrealEd", } )
415   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "AssetDefinition", "Documentation", "HierarchicalLODUtilities", "MeshBuilder", "NaniteBuilder", } )
426   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", "Kismet", "TextureCompressor", "UnrealEd" } )
435   Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd", "Kismet" } )
443   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AnimationModifiers", "AssetTools", "HierarchicalLODUtilities", "LevelInstanceEditor", "NaniteBuilder", "MassEntityEditor", "SVGDistanceField" } )
456 Вызывает SetupModulePhysicsSupport(Target)
459 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemRuntimeInterface")
460 Вызывает PublicDependencyModuleNames.Add("ClothingSystemRuntimeInterface")
462 Если Target.bBuildEditor
464   Вызывает PrivateDependencyModuleNames.Add("ClothingSystemEditorInterface")
465   Вызывает PrivateIncludePathModuleNames.Add("ClothingSystemEditorInterface")
466   Вызывает PrivateDependencyModuleNames.Add("DesktopPlatform")
469 Если Target.Platform == UnrealTargetPlatform.Win64
476 Если Target.Platform == UnrealTargetPlatform.Mac
479   Вызывает PublicDefinitions.Add("ALLOW_UPDATE_TEXTURE=1")
481   Вызывает PublicFrameworks.AddRange(new string[] { "AVFoundation", "CoreVideo", "CoreMedia" })
484 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
486   Вызывает PrivateIncludePathModuleNames.Add("AndroidRuntimeSettings")
487   Вызывает PrivateDefinitions.Add("ENABLE_PLATFORM_COMPRESSION_OVERRIDES=1")
490 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
492   Вызывает PublicIncludePathModuleNames.Add("IOSPlatformFeatures")
493   Вызывает PrivateIncludePathModuleNames.Add("IOSRuntimeSettings")
494   Вызывает PrivateDefinitions.Add("ENABLE_PLATFORM_COMPRESSION_OVERRIDES=1")
497 Вызывает PublicDefinitions.Add("GPUPARTICLE_LOCAL_VF_ONLY=0")
500 Если Target.bBuildEditor || Target.Configuration != UnrealTargetConfiguration.Shipping
502   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Stats/...", StagedFileType.UFS)
505 Если Target.bBuildEditor == false && Target.Configuration != UnrealTargetConfiguration.Shipping
507   Вызывает PublicDefinitions.Add("WITH_ODSC=1")
510 Иначе
511   Вызывает PublicDefinitions.Add("WITH_ODSC=0")
514 Объявляет — const bool bIrisAddAsPublicDependency = true;
515 Вызывает SetupIrisSupport(Target, bIrisAddAsPublicDependency)
517 Вызывает PrivateDefinitions.Add("UE_DEPRECATE_LEGACY_MATH_CONSTANT_MACRO_NAMES=1")
519 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-23436"></a>

## EngineMessages

Source/Runtime/EngineMessages/EngineMessages.Build.cs, строка 7 · method

```
EngineMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-23437"></a>

## EngineSettings

Source/Runtime/EngineSettings/EngineSettings.Build.cs, строка 7 · method

```
EngineSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-23438"></a>

## Constraints

Source/Runtime/Experimental/Animation/Constraints/Constraints.Build.cs, строка 7 · method

```
Constraints(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "MovieScene", "Slate", "SlateCore" } )
```

<a id="sym-23439"></a>

## Chaos

Source/Runtime/Experimental/Chaos/Chaos.Build.cs, строка 10 · method

```
Chaos(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–56

```
12 Записывает в NumIncludedBytesPerUnityCPPOverride значение 192 * 1024
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AutoRTFM", "Core", "CoreUObject", "ChaosCore", "IntelISPC", "TraceLog", "Voronoi", "GeometryCore", "ChaosVDRuntime", "TraceBasedDebuggers", "NNE", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Eigen", "MeshDescription" } )
36 Вызывает PublicDefinitions.Add("COMPILE_WITHOUT_UNREAL_SUPPORT=0")
37 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
39 Вызывает PrivateIncludePathModuleNames.Add("PhysicsCore")
41 Если Target.bUseChaosMemoryTracking == true
43   Вызывает PublicDefinitions.Add("CHAOS_MEMORY_TRACKING=1")
46 Иначе
47   Вызывает PublicDefinitions.Add("CHAOS_MEMORY_TRACKING=0")
50 Вызывает SetupModuleChaosVisualDebuggerSupport(Target)
52 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
54 Вызывает StaticAnalyzerDisabledCheckers.Add("cplusplus.NewDeleteLeaks")
55 Вызывает StaticAnalyzerDisabledCheckers.Add("core.UndefinedBinaryOperatorResult")
```

<a id="sym-23440"></a>

## ChaosCore

Source/Runtime/Experimental/ChaosCore/ChaosCore.Build.cs, строка 7 · method

```
ChaosCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "IntelISPC" } )
16 Вызывает PublicDefinitions.Add("COMPILE_WITHOUT_UNREAL_SUPPORT=0")
18 Если Target.bUseChaosChecked == true
20   Вызывает PublicDefinitions.Add("CHAOS_CHECKED=1")
23 Иначе
24   Вызывает PublicDefinitions.Add("CHAOS_CHECKED=0")
27 Если Target.Configuration != UnrealTargetConfiguration.Shipping && Target.Configuration != UnrealTargetConfiguration.Test
29   Вызывает PublicDefinitions.Add("CHAOS_DEBUG_NAME=1")
32 Иначе
33   Вызывает PublicDefinitions.Add("CHAOS_DEBUG_NAME=0")
35 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23441"></a>

## ChaosSolverEngine

Source/Runtime/Experimental/ChaosSolverEngine/ChaosSolverEngine.Build.cs, строка 7 · method

```
ChaosSolverEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "DeveloperSettings", "DataflowCore", "DataflowEngine", "DataflowSimulation", "ChaosVDRuntime", // If CVD is compiled out, this only provides access to its structs data types "TraceBasedDebuggers" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Messaging", "RigidPhysics", } )
34 Вызывает SetupModulePhysicsSupport(Target)
35 Вызывает SetupModuleChaosVisualDebuggerSupport(Target)
36 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
38 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-23442"></a>

## ChaosSpatialPartitions

Source/Runtime/Experimental/ChaosSpatialPartitions/ChaosSpatialPartitions.Build.cs, строка 10 · method

```
ChaosSpatialPartitions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–37

```
12 Записывает в BinariesSubFolder значение "NoRedist"
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ChaosCore", } )
22 Вызывает PrivateIncludePaths.Add(TestsDirectory)
24 Вызывает PublicDefinitions.Add("COMPILE_WITHOUT_UNREAL_SUPPORT=0")
25 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
27 Если Target.bUseChaosMemoryTracking == true
29   Вызывает PublicDefinitions.Add("CHAOS_MEMORY_TRACKING=1")
32 Иначе
33   Вызывает PublicDefinitions.Add("CHAOS_MEMORY_TRACKING=0")
36 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23443"></a>

## ChaosVDData

Source/Runtime/Experimental/ChaosVDData/ChaosVDData.build.cs, строка 10 · method

```
ChaosVDData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–20

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "ChaosVDRuntime" } )
```

<a id="sym-23444"></a>

## ChaosVehiclesCore

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/ChaosVehiclesCore.Build.cs, строка 7 · method

```
ChaosVehiclesCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos" } )
17 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-23445"></a>

## ChaosVehiclesEngine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/ChaosVehiclesEngine.Build.cs, строка 7 · method

```
ChaosVehiclesEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "Chaos", "ChaosVehiclesCore" } )
21 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-23446"></a>

## ChaosVDRuntime

Source/Runtime/Experimental/ChaosVisualDebugger/ChaosVDRuntime.Build.cs, строка 10 · method

```
ChaosVDRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–30

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TraceLog", "TraceBasedDebuggers", } )
21 Если IsChaosVisualDebuggerSupported(Target)
23   Вызывает PublicDefinitions.Add("WITH_CHAOS_VISUAL_DEBUGGER=1")
26 Иначе
27   Вызывает PublicDefinitions.Add("WITH_CHAOS_VISUAL_DEBUGGER=0")
```

<a id="sym-23447"></a>

## DumpPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/DumpPackageToJson.Build.cs, строка 7 · method

```
DumpPackageToJson(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "StorageServerClient", })
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "JsonObjectGraph", "StorageServerClient", } )
22 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
23 Записывает в bEnableExceptions значение true
```

<a id="sym-23448"></a>

## FieldSystemEngine

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/FieldSystemEngine.Build.cs, строка 7 · method

```
FieldSystemEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "Chaos", "ChaosSolverEngine", "PhysicsCore", } )
23 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-23449"></a>

## GeometryCollectionEngine

Source/Runtime/Experimental/GeometryCollectionEngine/GeometryCollectionEngine.Build.cs, строка 9 · method

```
GeometryCollectionEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–58

```
11 Вызывает SetupModulePhysicsSupport(Target)
12 Вызывает SetupIrisSupport(Target)
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ChaosSolverEngine", "Core", "CoreUObject", "DataflowCore", "DataflowEngine", "Engine", "FieldSystemEngine", "IntelISPC", "ISMPool", "MeshDescription", "NetCore", "Renderer", "RenderCore", "RHI", "SkeletalMeshDescription", "StaticMeshDescription", } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshConversion", "GeometryCore", "PhysicsCore", } )
44 Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
46 Если Target.bBuildEditor
48   Вызывает DynamicallyLoadedModuleNames.Add("NaniteBuilder")
49   Вызывает PrivateIncludePathModuleNames.Add("NaniteBuilder")
51   Вызывает PublicDependencyModuleNames.Add("EditorFramework")
52   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
54   Вызывает PrivateDependencyModuleNames.Add("SkeletalMeshUtilitiesCommon")
57 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-23450"></a>

## ISMPool

Source/Runtime/Experimental/ISMPool/ISMPool.Build.cs, строка 7 · method

```
ISMPool(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает SetupModulePhysicsSupport(Target)
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Если Target.bBuildEditor
22   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
25 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23451"></a>

## IndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/IndexedCacheStorage.Build.cs, строка 7 · method

```
IndexedCacheStorage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–12

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23452"></a>

## IoStoreHttpClient

Source/Runtime/Experimental/IoStore/HttpClient/IoStoreHttpClient.Build.cs, строка 7 · method

```
IoStoreHttpClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
10 Вызывает PublicDependencyModuleNames.Add("TraceLog")
12 Вызывает PrivateDependencyModuleNames.Add("OpenSSL")
13 Вызывает PrivateDefinitions.Add("IAS_HTTP_HAS_OPENSSL=1")
15 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
17 Вызывает PrivateDependencyModuleNames.Add("nghttp2")
```

<a id="sym-23453"></a>

## IoStoreOnDemand

Source/Runtime/Experimental/IoStore/OnDemand/IoStoreOnDemand.Build.cs, строка 7 · method

```
IoStoreOnDemand(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
10 Вызывает PublicDependencyModuleNames.Add("IoStoreOnDemandCore")
11 Вызывает PublicDependencyModuleNames.Add("TraceLog")
12 Вызывает PublicDependencyModuleNames.Add("DownlinkBandwidthManager")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "CoreUObject", "IndexedCacheStorage", "IoStoreHttpClient", "Json", } )
23 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
25 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) && (Target.Type == TargetType.Editor || Target.Type == TargetType.Program)
28   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "S3Client", "RSA" })
```

<a id="sym-23454"></a>

## IoStoreOnDemandCore

Source/Runtime/Experimental/IoStore/OnDemandCore/IoStoreOnDemandCore.Build.cs, строка 7 · method

```
IoStoreOnDemandCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Json" } )
17 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23455"></a>

## IoStoreOnDemandTests

Source/Runtime/Experimental/IoStore/Tests/IoStoreOnDemandTests.Build.cs, строка 6 · method

```
IoStoreOnDemandTests()
```

Границы Ctags · строки 6–11

```
8 Записывает в TestMetadata значение new Metadata()
9 Записывает в TestMetadata.TestName значение "IoStoreOnDemand"
10 Записывает в TestMetadata.TestShortName значение "IoStoreOnDemand"
```

<a id="sym-23456"></a>

## IoStoreOnDemandTests

Source/Runtime/Experimental/IoStore/Tests/IoStoreOnDemandTests.Build.cs, строка 13 · method

```
IoStoreOnDemandTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–22

```
15 Записывает в OptimizeCode значение CodeOptimization.Never
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "IoStoreOnDemand", })
```

<a id="sym-23457"></a>

## IoStoreOnDemandTestsTarget

Source/Runtime/Experimental/IoStore/Tests/IoStoreOnDemandTests.Target.cs, строка 8 · method

```
IoStoreOnDemandTestsTarget(TargetInfo Target)
```

Границы Ctags · строки 8–16

```
10 Записывает в bCompileAgainstCoreUObject значение true
11 Записывает в bCompileAgainstApplicationCore значение true
12 Записывает в bAdaptiveUnityDisablesOptimizations значение true
14 Вызывает GlobalDefinitions.Add("CATCH_CONFIG_ENABLE_BENCHMARKING=1")
15 Вызывает GlobalDefinitions.Add("WITH_IOSTORE_ONDEMAND_TESTS=1")
```

<a id="sym-23458"></a>

## JsonObjectGraph

Source/Runtime/Experimental/JsonObjectGraph/JsonObjectGraph.Build.cs, строка 7 · method

```
JsonObjectGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Json" } )
```

<a id="sym-23459"></a>

## RigidPhysics

Source/Runtime/Experimental/RigidPhysics/RigidPhysics.Build.cs, строка 10 · method

```
RigidPhysics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–26

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
23 Вызывает SetupModulePhysicsSupport(Target)
25 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23460"></a>

## TraceBasedDebuggers

Source/Runtime/Experimental/TraceBasedDebuggers/TraceBasedDebuggers.Build.cs, строка 7 · method

```
TraceBasedDebuggers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Messaging", "MessagingCommon", "TraceLog" } )
20 Записывает в bAllowUETypesInNamespaces значение true
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
23 Если AreTraceBasedDebuggersSupported(Target)
25   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=1")
28 Иначе
29   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=0")
```

<a id="sym-23461"></a>

## TraceBasedDebuggersAnalysis

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/TraceBasedDebuggersAnalysis.Build.cs, строка 11 · method

```
TraceBasedDebuggersAnalysis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–68

```
13 Записывает в bAllowUETypesInNamespaces значение true
14 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TraceBasedDebuggers" } )
26 Если Target.bBuildEditor || Target.bCompileAgainstEditor
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "EditorWidgets", "Slate", "SlateCore", "StatusBar", "Sockets", "ToolMenus", "UnrealEd" } )
44 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) && Target.bBuildDeveloperTools
46   Вызывает PublicDefinitions.Add("UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS=1")
47   Вызывает PublicDependencyModuleNames.AddRange( new[] { "TraceServices", "TraceAnalysis" } )
56 Иначе
57   Вызывает PublicDefinitions.Add("UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS=0")
60 Если AreTraceBasedDebuggersSupported(Target)
62   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=1")
65 Иначе
66   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=0")
```

<a id="sym-23462"></a>

## Voronoi

Source/Runtime/Experimental/Voronoi/Voronoi.Build.cs, строка 7 · method

```
Voronoi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
20 Записывает в bDisableStaticAnalysis значение true
```

<a id="sym-23463"></a>

## ExternalRpcRegistry

Source/Runtime/ExternalRPCRegistry/ExternalRpcRegistry.Build.cs, строка 7 · method

```
ExternalRpcRegistry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "HTTP", "HTTPServer" } )
18 Вызывает PublicDefinitions.Add("USE_RPC_REGISTRY_IN_SHIPPING=0")
```

<a id="sym-23464"></a>

## EyeTracker

Source/Runtime/EyeTracker/EyeTracker.Build.cs, строка 7 · method

```
EyeTracker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore" //, // "Slate", // "SlateCore", // "RHI", // "Renderer", // "RenderCore", // "Analytics" } )
```

<a id="sym-23465"></a>

## FieldNotification

Source/Runtime/FieldNotification/FieldNotification.Build.cs, строка 7 · method

```
FieldNotification(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-23466"></a>

## Foliage

Source/Runtime/Foliage/Foliage.Build.cs, строка 7 · method

```
Foliage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", } )
```

<a id="sym-23467"></a>

## FriendsAndChat

Source/Runtime/FriendsAndChat/FriendsAndChat.Build.cs, строка 7 · method

```
FriendsAndChat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", } )
```

<a id="sym-23468"></a>

## GameMenuBuilder

Source/Runtime/GameMenuBuilder/GameMenuBuilder.Build.cs, строка 7 · method

```
GameMenuBuilder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", } )
```

<a id="sym-23469"></a>

## GameplayDebugger

Source/Runtime/GameplayDebugger/GameplayDebugger.Build.cs, строка 7 · method

```
GameplayDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "RenderCore", "Slate", "DeveloperSettings", })
24 Если Target.Configuration != UnrealTargetConfiguration.Shipping
26   Вызывает PrivateDependencyModuleNames.Add("DrawPrimitiveDebugger")
29 Вызывает PrivateIncludePathModuleNames.Add("Settings")
31 Если Target.bBuildEditor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelEditor", "UnrealEd", })
40 Вызывает SetupIrisSupport(Target)
42 Если Target.bUseGameplayDebuggerCore
44   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
47 Если Target.bUseGameplayDebugger || Target.bUseGameplayDebuggerCore
49   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_CORE=1")
50   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER=" + (Target.bUseGameplayDebugger ? 1 : 0))
51   Если Target.bUseGameplayDebugger || (Target.bUseGameplayDebuggerCore && Target.Configuration != UnrealTargetConfiguration.Shipping)
53     Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=1")
56   Иначе
57     Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=0")
61 Иначе
62   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_CORE=0")
63   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER=0")
64   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=0")
```

<a id="sym-23470"></a>

## GameplayMediaEncoder

Source/Runtime/GameplayMediaEncoder/GameplayMediaEncoder.Build.cs, строка 9 · method

```
GameplayMediaEncoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
13 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(Directory.GetCurrentDirectory(), "./Runtime/AudioMixer/Private"))
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "CoreUObject", "ApplicationCore", "RenderCore", "RHI", "SlateCore", "Slate", "HTTP", "Json", "AVEncoder" })
30 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
32   Вызывает PrivateIncludePathModuleNames.AddRange(["D3D11RHI", "D3D12RHI", "VulkanRHI"])
34   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
35   Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
36   Вызывает PublicDelayLoadDLLs.Add("Mfreadwrite.dll")
```

<a id="sym-23471"></a>

## GameplayTags

Source/Runtime/GameplayTags/GameplayTags.Build.cs, строка 7 · method

```
GameplayTags(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "NetCore", "Json", "JsonUtilities" } )
29 Если Target.bCompileAgainstEditor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate" } )
40 Вызывает SetupIrisSupport(Target)
```

<a id="sym-23472"></a>

## GameplayTasks

Source/Runtime/GameplayTasks/GameplayTasks.Build.cs, строка 7 · method

```
GameplayTasks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore" //"GameplayTags", // ... add other public dependencies that you statically link with here ... } )
21 Если Target.bBuildEditor == true
23   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
24   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
25   Вызывает CircularlyReferencedDependentModules.Add("UnrealEd")
29 Вызывает SetupIrisSupport(Target)
```

<a id="sym-23473"></a>

## GeometryCore

Source/Runtime/GeometryCore/GeometryCore.Build.cs, строка 7 · method

```
GeometryCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePathModuleNames.AddRange( [ "AnimationCore", // For the BoneWeights.h include "Engine", // For GPUSkinPublicDefs.h ] )
18 Вызывает PublicDependencyModuleNames.AddRange( [ "Core" ] )
24 Вызывает PrivateDependencyModuleNames.AddRange( [ "AutoRTFM", ] )
30 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23474"></a>

## GeometryFramework

Source/Runtime/GeometryFramework/GeometryFramework.Build.cs, строка 7 · method

```
GeometryFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
11 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Shaders" // this is required for raytracing suppport? } )
18 Если Target.bCompileAgainstEditor
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorWidgets", "Slate" } )
28   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "LevelEditor", } )
36 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "PhysicsCore", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore", "MeshConversion" } )
```

<a id="sym-23475"></a>

## HardwareSurvey

Source/Runtime/HardwareSurvey/HardwareSurvey.Build.cs, строка 7 · method

```
HardwareSurvey(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore" } )
17 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Analytics", } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Analytics", } )
29 Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-23476"></a>

## HeadMountedDisplay

Source/Runtime/HeadMountedDisplay/HeadMountedDisplay.Build.cs, строка 8 · method

```
HeadMountedDisplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RHI", "Renderer", "RenderCore", "EngineSettings", } )
```

<a id="sym-23477"></a>

## IESFile

Source/Runtime/IESFile/IESFile.Build.cs, строка 7 · method

```
IESFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-23478"></a>

## IOSAudio

Source/Runtime/IOS/IOSAudio/IOSAudio.Build.cs, строка 7 · method

```
IOSAudio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в BinariesSubFolder значение "IOS"
13 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
15 Вызывает PublicIncludePaths.AddRange(new string[] { })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "AudioMixer" })
27 Вызывает PublicFrameworks.AddRange(new string[] { "AudioToolbox", "CoreAudio", "AVFoundation" })
```

<a id="sym-23479"></a>

## IOSLocalNotification

Source/Runtime/IOS/IOSLocalNotification/IOSLocalNotification.Build.cs, строка 7 · method

```
IOSLocalNotification(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в BinariesSubFolder значение "IOS"
13 Вызывает PublicIncludePaths.AddRange(new string[] { "Runtime/IOS/IOSLocalNotification/Public", "Runtime/Engine/Public", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
```

<a id="sym-23480"></a>

## IOSPlatformFeatures

Source/Runtime/IOS/IOSPlatformFeatures/IOSPlatformFeatures.Build.cs, строка 7 · method

```
IOSPlatformFeatures(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine" })
```

<a id="sym-23481"></a>

## IOSRuntimeSettings

Source/Runtime/IOS/IOSRuntimeSettings/IOSRuntimeSettings.Build.cs, строка 7 · method

```
IOSRuntimeSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в BinariesSubFolder значение "IOS"
11 Вызывает PublicDependencyModuleNames.Add("AudioPlatformConfiguration")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-23482"></a>

## LaunchDaemonMessages

Source/Runtime/IOS/LaunchDaemonMessages/LaunchDaemonMessages.Build.cs, строка 7 · method

```
LaunchDaemonMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-23483"></a>

## MarketplaceKit

Source/Runtime/IOS/MarketplaceKit/MarketplaceKit.Build.cs, строка 9 · method

```
MarketplaceKit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–27

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", })
20 Вызывает PublicAdditionalFrameworks.Add(new Framework( "MarketplaceKitWrapper", Path.Combine(ModuleDirectory, "MarketplaceKitWrapper.embeddedframework.zip"), Framework.FrameworkMode.Copy))
26 Вызывает PublicWeakFrameworks.Add("MarketplaceKitWrapper")
```

<a id="sym-23484"></a>

## IPC

Source/Runtime/IPC/IPC.Build.cs, строка 7 · method

```
IPC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-23485"></a>

## ImageCore

Source/Runtime/ImageCore/ImageCore.Build.cs, строка 7 · method

```
ImageCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
14 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Engine", })
19 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
20 Вызывает PrivateDependencyModuleNames.Add("stb_image_resize2")
22 Вызывает PublicDependencyModuleNames.Add("Core")
```

<a id="sym-23486"></a>

## ImageWrapper

Source/Runtime/ImageWrapper/ImageWrapper.Build.cs, строка 9 · method

```
ImageWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–91

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { "ImageCore" } )
20 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Engine", })
25 Вызывает PublicDefinitions.Add("WITH_UNREALPNG=1")
26 Вызывает PublicDefinitions.Add("WITH_UNREALJPEG=1")
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
34 Вызывает PublicDependencyModuleNames.Add("LibTiff")
35 Вызывает PublicDependencyModuleNames.Add("ImageCore")
37 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib", "UElibPNG", "LibTiff", "OodleDataCompression", "UEJpegComp" )
50 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
54   Вызывает PublicDefinitions.Add("WITH_LIBJPEGTURBO=1")
55   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "LibJpegTurbo")
58 Иначе
59   Вызывает PublicDefinitions.Add("WITH_LIBJPEGTURBO=0")
60   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UElibJPG")
63 Объявляет — bool bEnableEXR = false;
64 Объявляет — bool bUseMinimalEXR = bEnableMinimalEXR;
66 Если Target.Type != TargetType.Server
69   Если (Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)) || (Target.Platform == UnrealTargetPlatform.Mac) || (Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture == UnrealArch.X64)
73     Записывает в bEnableEXR значение true
74     Записывает в bUseMinimalEXR значение false
78 Если bEnableEXR
80   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Imath")
81   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOpenExr")
84 Вызывает PublicDefinitions.Add("WITH_UNREALEXR=" + (bEnableEXR ? "1" : "0"))
85 Вызывает PublicDefinitions.Add("WITH_UNREALEXR_MINIMAL=" + (bUseMinimalEXR ? "1" : "0"))
88 Записывает в bEnableExceptions значение true
90 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23487"></a>

## ImageWriteQueue

Source/Runtime/ImageWriteQueue/ImageWriteQueue.Build.cs, строка 9 · method

```
ImageWriteQueue(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–29

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ImageCore", "ImageWrapper", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RenderCore", "RHI", } )
28 Вызывает PrivateDefinitions.Add("UE_IWQ_USE_GIOTHREADPOOL=" + (bUseGIOThreadPool ? "1" : "0"))
```

<a id="sym-23488"></a>

## InputCore

Source/Runtime/InputCore/InputCore.Build.cs, строка 7 · method

```
InputCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject" })
13 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
15   Вызывает PrivateIncludePathModuleNames.Add("ApplicationCore")
17 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
19   Вызывает PrivateIncludePathModuleNames.Add("SDL3")
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23489"></a>

## InputDevice

Source/Runtime/InputDevice/InputDevice.Build.cs, строка 7 · method

```
InputDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
```

<a id="sym-23490"></a>

## InstallBundleManager

Source/Runtime/InstallBundleManager/InstallBundleManager.Build.cs, строка 7 · method

```
InstallBundleManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "IoStoreOnDemandCore", "Json" } )
18 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Json" } )
```

<a id="sym-23491"></a>

## Instrumentation

Source/Runtime/Instrumentation/Instrumentation.Build.cs, строка 9 · method

```
Instrumentation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–21

```
11 Записывает в bRequiresImplementModule значение false
12 Вызывает PrivateIncludePathModuleNames.Add("Core")
14 Вызывает PrivateDefinitions.Add("SUPPRESS_PER_MODULE_INLINE_FILE")
16 Записывает в bDisableAutoRTFMInstrumentation значение true
20 Записывает в ModuleSymbolVisibility значение SymbolVisibility.VisibileForDll
```

<a id="sym-23492"></a>

## InteractiveToolsFramework

Source/Runtime/InteractiveToolsFramework/InteractiveToolsFramework.Build.cs, строка 7 · method

```
InteractiveToolsFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GeometryCore", "InputCore", "ApplicationCore", "MeshDescription" // ... add other public dependencies that you statically link with here ... } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RHI", "RenderCore", // for gizmo components "Slate", //"SlateCore", // ... add private dependencies that you statically link with here ... } )
36 Если Target.bBuildEditor == true
38   Вызывает PrivateDependencyModuleNames.Add("EditorToolEvents")
```

<a id="sym-23493"></a>

## InterchangeCore

Source/Runtime/Interchange/Core/InterchangeCore.Build.cs, строка 7 · method

```
InterchangeCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Analytics" } )
```

<a id="sym-23494"></a>

## InterchangeEngine

Source/Runtime/Interchange/Engine/InterchangeEngine.Build.cs, строка 7 · method

```
InterchangeEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в bTreatAsEngineModule значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InterchangeCore" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "SlateCore", "Slate", "DeveloperSettings", "Json", "JsonUtilities", "MeshDescription", "SkeletalMeshDescription", } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SkeletalMeshUtilitiesCommon", } )
```

<a id="sym-23495"></a>

## Json

Source/Runtime/Json/Json.Build.cs, строка 7 · method

```
Json(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RapidJSON", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", } )
24 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23496"></a>

## JsonUtilities

Source/Runtime/JsonUtilities/JsonUtilities.Build.cs, строка 7 · method

```
JsonUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", } )
```

<a id="sym-23497"></a>

## Landscape

Source/Runtime/Landscape/Landscape.Build.cs, строка 8 · method

```
Landscape(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–81

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", "DerivedDataCache", "Shaders" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "RenderCore", "ImageCore", "MathCore", "RHI", "Renderer", "Foliage", "GeometryCore", "TraceLog", "DeveloperSettings" } )
36 Вызывает SetupModulePhysicsSupport(Target)
38 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshDescription", "StaticMeshDescription", "MeshUtilitiesCommon" } )
49 Если Target.bBuildEditor == true
52   Вызывает PrivateIncludePathModuleNames.Add("LandscapeEditor")
54   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "MaterialUtilities", "SlateCore", "Slate", "GeometryCore", "MeshUtilities", "MeshUtilitiesCommon", "MeshBuilderCommon", "MeshBuilder", "ActionableMessage" } )
70   Вызывает DynamicallyLoadedModuleNames.Add("NaniteBuilder")
71   Вызывает PrivateIncludePathModuleNames.Add("NaniteBuilder")
73   Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd", "MaterialUtilities", "MeshUtilities", } )
```

<a id="sym-23498"></a>

## Launch

Source/Runtime/Launch/Launch.Build.cs, строка 25 · method

```
Launch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 25–276

```
27 Записывает в bRequiresPlatformSDK значение true
29 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "AutomationController", "AutomationTest", "ProfileVisualizer", })
35 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "MoviePlayer", "MoviePlayerProxy", "Networking", "PakFile", "Projects", "RenderCore", "RHI", "SandboxFile", "Serialization", "ApplicationCore", "Slate", "SlateCore", "Sockets", "TraceLog", "Overlay", "PreLoadScreen", "InstallBundleManager", })
60 Если Target.Configuration == UnrealTargetConfiguration.DebugGame
62   Вызывает PrivateDefinitions.Add("UE_BUILD_DEVELOPMENT_WITH_DEBUGGAME=1")
65 Иначе
66   Вызывает PrivateDefinitions.Add("UE_BUILD_DEVELOPMENT_WITH_DEBUGGAME=0")
71 Если Target.bUseLauncherChecks && ((Target.Platform == UnrealTargetPlatform.Win64) || (Target.Platform == UnrealTargetPlatform.Mac))
75   Вызывает PrivateDependencyModuleNames.Add("LauncherCheck")
76   Вызывает PublicDefinitions.Add("WITH_LAUNCHERCHECK=1")
79 Иначе
80   Вызывает PublicDefinitions.Add("WITH_LAUNCHERCHECK=0")
83 Вызывает PublicDefinitions.Add("UE_ENABLE_IOS_CRASHDUMP=" + (EnableIOSCrashDump ? "1" : "0"))
85 Если Target.Type != TargetType.Server
87   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "HeadMountedDisplay", "MediaUtils", "MRMesh", })
93   Если Target.Platform == UnrealTargetPlatform.Win64
95     Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "WindowsPlatformFeatures", })
100   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AudioMixerPlatformAudioLink", })
104   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
106     Вызывает PrivateDependencyModuleNames.Add("AgilitySDK")
107     Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AudioMixerXAudio2", "AudioMixerWasapi", })
112   Иначе
112     Если Target.Platform == UnrealTargetPlatform.Mac
114       Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AudioMixerCoreAudio", })
118     Иначе
118       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
120         Вызывает DynamicallyLoadedModuleNames.Add("AudioMixerSDL")
121         Вызывает PrivateDependencyModuleNames.Add("Json")
124   Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Media", "SlateNullRenderer", "SlateRHIRenderer", })
130   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "Media", "SlateNullRenderer", "SlateRHIRenderer", })
138 Если Target.Configuration != UnrealTargetConfiguration.Shipping
140   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "NetworkFile", "StreamingFile", "AutomationWorker" })
147 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "Renderer", })
151 Если Target.bCompileAgainstEngine
153   Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "MessagingCommon", })
157   Вызывает PublicDependencyModuleNames.Add("SessionServices")
159   Если Target.bBuildWithEditorOnlyData
161     Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
164   Иначе
165     Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
171   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "HTTP", "MediaAssets", })
176   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ClothingSystemRuntimeNv", "ClothingSystemRuntimeInterface" })
181   Если Target.Configuration != UnrealTargetConfiguration.Shipping
183     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "FunctionalTesting" })
189 Если Target.Configuration != UnrealTargetConfiguration.Shipping
191   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "ProfileVisualizer", })
198 Если Target.bCompileAgainstEngine && Target.Configuration != UnrealTargetConfiguration.Shipping
200   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AutomationController" })
203 Если Target.bBuildEditor == true
205   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SourceControl", "EditorFramework", "UnrealEd", "DesktopPlatform", })
213   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "AutomationWindow", "OutputLog", "TextureCompressor", "MeshUtilities", "SourceCodeAccess", "EditorStyle" })
222   Если Target.Platform == UnrealTargetPlatform.Mac
224     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MainFrame", "Settings", })
230   Иначе
231     Вызывает DynamicallyLoadedModuleNames.Add("MainFrame")
235 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
237   Вызывает PrivateDependencyModuleNames.Add("OpenGLDrv")
238   Вызывает PrivateDependencyModuleNames.Add("AudioMixerAndroid")
241   Если Target.Platform == UnrealTargetPlatform.Android
243     Вызывает DynamicallyLoadedModuleNames.Add("AndroidRuntimeSettings")
244     Вызывает DynamicallyLoadedModuleNames.Add("AndroidLocalNotification")
248 Если bAllowSwiftMain
250   Записывает в SwiftInteropHeader значение Path.Combine(ModuleDirectory, "Private/Apple/LaunchCPPToSwift.h")
253 Если (Target.Platform == UnrealTargetPlatform.Win64) || (Target.IsInPlatformGroup(UnrealPlatformGroup.Linux) && Target.Type != TargetType.Server)
257   Вызывает DynamicallyLoadedModuleNames.Add("OpenGLDrv")
260 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
262   Вызывает PrivateDependencyModuleNames.Add("UnixCommonStartup")
265 Если Target.Configuration != UnrealTargetConfiguration.Shipping
267   Вызывает PrivateDependencyModuleNames.Add("StorageServerClient")
268   Вызывает PrivateDependencyModuleNames.Add("StorageServerClientDebug")
270   Если Target.Type != TargetType.Program
272     Вызывает PublicDependencyModuleNames.Add("CookOnTheFly")
```

<a id="sym-23499"></a>

## LevelSequence

Source/Runtime/LevelSequence/LevelSequence.Build.cs, строка 7 · method

```
LevelSequence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "TimeManagement", "UMG", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "MediaAssets", "UniversalObjectLocator", } )
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorPickerMode", "EditorFramework", "PropertyEditor", "UnrealEd" } )
40   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SceneOutliner" } )
```

<a id="sym-23500"></a>

## AudioMixerSDL

Source/Runtime/Linux/AudioMixerSDL/AudioMixerSDL.Build.cs, строка 7 · method

```
AudioMixerSDL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
10 Вызывает PrivateIncludePathModuleNames.Add("AudioMixer")
12 Объявляет — string PlatformName = Target.Platform.ToString();
13 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
15   Записывает в PlatformName значение "Linux"
18 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
20   Вызывает PrivateIncludePaths.Add("Runtime/Linux/AudioMixerSDL/Private/" + PlatformName)
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixer", "AudioMixerCore" } )
33 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "SDL3" )
```

<a id="sym-23501"></a>

## LiveLinkAnimationCore

Source/Runtime/LiveLinkAnimationCore/LiveLinkAnimationCore.Build.cs, строка 7 · method

```
LiveLinkAnimationCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface" } )
```

<a id="sym-23502"></a>

## LiveLinkInterface

Source/Runtime/LiveLinkInterface/LiveLinkInterface.Build.cs, строка 7 · method

```
LiveLinkInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-23503"></a>

## LiveLinkMessageBusFramework

Source/Runtime/LiveLinkMessageBusFramework/LiveLinkMessageBusFramework.Build.cs, строка 7 · method

```
LiveLinkMessageBusFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateIncludePathModuleNames.Add("Messaging")
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Serialization", "LiveLinkInterface", "MessagingCommon" } )
```

<a id="sym-23504"></a>

## MRMesh

Source/Runtime/MRMesh/MRMesh.build.cs, строка 9 · method

```
MRMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–29

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", } )
22 Если Target.bBuildEditor == true
24   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
25   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
28 Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
```

<a id="sym-23505"></a>

## MassCore

Source/Runtime/Mass/MassCore/MassCore.Build.cs, строка 9 · method

```
MassCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
17 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TraceLog", } )
```

<a id="sym-23506"></a>

## IsMassTraceAnalysisEnabled

Source/Runtime/Mass/MassDeveloper/MassDeveloper.Build.cs, строка 7 · method

```
IsMassTraceAnalysisEnabled(ReadOnlyTargetRules Target)
```

AST · строки 7–11

```
9 Возвращает Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) && (Target.Type == TargetType.Editor || Target.Type == TargetType.Program)
```

<a id="sym-23507"></a>

## MassDeveloper

Source/Runtime/Mass/MassDeveloper/MassDeveloper.Build.cs, строка 13 · method

```
MassDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–38

```
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
21 Если IsMassTraceAnalysisEnabled(Target)
23   Вызывает PublicDependencyModuleNames.Add("TraceServices")
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", "TraceAnalysis", })
32   Вызывает PublicDefinitions.Add("UE_MASS_TRACE_ANALYSIS_ENABLED=1")
35 Иначе
36   Вызывает PublicDefinitions.Add("UE_MASS_TRACE_ANALYSIS_ENABLED=0")
```

<a id="sym-23508"></a>

## MassEngine

Source/Runtime/Mass/MassEngine/MassEngine.Build.cs, строка 7 · method

```
MassEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bAllowUETypesInNamespaces значение true
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Chaos", "Core", "CoreUObject", "Engine", "MassCore", "MassEntity", "MassSignals", "RenderCore", "RHI", } )
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange( new [] { "UnrealEd", } )
```

<a id="sym-23509"></a>

## MassSignals

Source/Runtime/Mass/MassSignals/MassSignals.Build.cs, строка 7 · method

```
MassSignals(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MassCore", "MassEntity", } )
23 Если Target.bBuildEditor == true
25   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
26   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-23510"></a>

## MassEntity

Source/Runtime/MassEntity/MassEntity.Build.cs, строка 7 · method

```
MassEntity(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "MassCore", "TraceLog", } )
24 Если Target.bBuildEditor || Target.bCompileAgainstEditor
26   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
27   Вызывает PrivateDependencyModuleNames.Add("EditorSubsystem")
30 Если Target.bBuildDeveloperTools
32   Вызывает DynamicallyLoadedModuleNames.Add("MassEntityTestSuite")
```

<a id="sym-23511"></a>

## MaterialShaderQualitySettings

Source/Runtime/MaterialShaderQualitySettings/MaterialShaderQualitySettings.Build.cs, строка 7 · method

```
MaterialShaderQualitySettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
10 Записывает в ShortName значение "MSQS"
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RHI", } )
20 Вызывает PrivateIncludePathModuleNames.Add("Engine")
22 Если Target.bBuildEditor == true
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "PropertyEditor", "TargetPlatform", "InputCore", } )
```

<a id="sym-23512"></a>

## MathCore

Source/Runtime/MathCore/MathCore.Build.cs, строка 7 · method

```
MathCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
17 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23513"></a>

## Media

Source/Runtime/Media/Media.Build.cs, строка 7 · method

```
Media(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", })
18 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "RenderCore", })
```

<a id="sym-23514"></a>

## MediaAssets

Source/Runtime/MediaAssets/MediaAssets.Build.cs, строка 7 · method

```
MediaAssets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SignalProcessing", "AudioMixer", "AudioExtensions", "Core", "CoreUObject", "Engine", "Media", "MediaUtils", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "RHI", "Renderer", })
28 Если Target.bBuildEditor
30   Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-23515"></a>

## MediaUtils

Source/Runtime/MediaUtils/MediaUtils.Build.cs, строка 7 · method

```
MediaUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ImageWrapper", "Media", "SignalProcessing" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageWriteQueue", })
```

<a id="sym-23516"></a>

## MeshConversion

Source/Runtime/MeshConversion/MeshConversion.Build.cs, строка 7 · method

```
MeshConversion(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore" } )
```

<a id="sym-23517"></a>

## MeshConversionEngineTypes

Source/Runtime/MeshConversionEngineTypes/MeshConversionEngineTypes.Build.cs, строка 7 · method

```
MeshConversionEngineTypes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Chaos", // for geometry collection "Engine", "MeshDescription", "MeshConversion", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore" } )
```

<a id="sym-23518"></a>

## MeshDescription

Source/Runtime/MeshDescription/MeshDescription.Build.cs, строка 7 · method

```
MeshDescription(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Если Target.bBuildWithEditorOnlyData && Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop)
19   Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
```

<a id="sym-23519"></a>

## MeshUtilitiesCommon

Source/Runtime/MeshUtilitiesCommon/MeshUtilitiesCommon.Build.cs, строка 11 · method

```
MeshUtilitiesCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–19

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-23520"></a>

## Messaging

Source/Runtime/Messaging/Messaging.Build.cs, строка 7 · method

```
Messaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TraceLog", })
17 Вызывает PrivateIncludePaths.AddRange( new string[] { "Runtime/Messaging/Private/Bus", "Runtime/Messaging/Private/Bridge", })
```

<a id="sym-23521"></a>

## MessagingCommon

Source/Runtime/MessagingCommon/MessagingCommon.Build.cs, строка 7 · method

```
MessagingCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Messaging", })
```

<a id="sym-23522"></a>

## MessagingRpc

Source/Runtime/MessagingRpc/MessagingRpc.Build.cs, строка 7 · method

```
MessagingRpc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Messaging", })
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MessagingCommon", })
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", })
```

<a id="sym-23523"></a>

## GDKPackageManifest

Source/Runtime/Microsoft/GDKPackageManifest/GDKPackageManifest.Build.cs, строка 7 · method

```
GDKPackageManifest( ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Json", "GRDK", } )
```

<a id="sym-23524"></a>

## GDKRuntime

Source/Runtime/Microsoft/GDKRuntime/GDKRuntime.Build.cs, строка 7 · method

```
GDKRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
10 Вызывает PrivateDependencyModuleNames.Add("GRDK")
```

<a id="sym-23525"></a>

## GDKSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/GDKSaveGameSystem.Build.cs, строка 7 · method

```
GDKSaveGameSystem( ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "ApplicationCore", "GRDK", "GDKRuntime", })
```

<a id="sym-23526"></a>

## MoviePlayer

Source/Runtime/MoviePlayer/MoviePlayer.Build.cs, строка 7 · method

```
MoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "ApplicationCore", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "RenderCore", "CoreUObject", "HTTP", "MoviePlayerProxy", "RHI", "Slate", "SlateCore", "HeadMountedDisplay" } )
```

<a id="sym-23527"></a>

## MoviePlayerProxy

Source/Runtime/MoviePlayerProxy/MoviePlayerProxy.Build.cs, строка 7 · method

```
MoviePlayerProxy(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-23528"></a>

## MovieScene

Source/Runtime/MovieScene/MovieScene.Build.cs, строка 7 · method

```
MovieScene(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AutoRTFM", "MovieSceneTracks", "TargetPlatform", "UniversalObjectLocator" } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "SlateCore", "TimeManagement", "UniversalObjectLocator" } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutoRTFM", } )
37 Вызывает SetupIrisSupport(Target)
```

<a id="sym-23529"></a>

## MovieSceneCapture

Source/Runtime/MovieSceneCapture/MovieSceneCapture.Build.cs, строка 7 · method

```
MovieSceneCapture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
11   Вызывает PublicIncludePathModuleNames.Add("ImageWrapper")
12   Вызывает DynamicallyLoadedModuleNames.Add("ImageWrapper")
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AVIWriter", "Core", "CoreUObject", "Engine", "ImageWriteQueue", "Json", "JsonUtilities", "RenderCore", "RHI", "Slate", "SlateCore", "AudioMixer" } )
```

<a id="sym-23530"></a>

## MovieSceneTracks

Source/Runtime/MovieSceneTracks/MovieSceneTracks.Build.cs, строка 7 · method

```
MovieSceneTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "TimeManagement", "AnimationCore", "Constraints", "AudioMixer", "SlateCore" })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AnimGraphRuntime", "PropertyPath" })
28 Если Target.bBuildWithEditorOnlyData && Target.bBuildEditor
30   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "BlueprintGraph" })
34   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AnimationBlueprintLibrary", "DataLayerEditor", "EditorFramework", "UnrealEd" })
```

<a id="sym-23531"></a>

## NNE

Source/Runtime/NNE/NNE.Build.cs, строка 7 · method

```
NNE(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Если Target.Type == TargetType.Editor
19   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache" } )
26   Вызывает DynamicallyLoadedModuleNames.Add("NNEEditor")
```

<a id="sym-23532"></a>

## NavigationSystem

Source/Runtime/NavigationSystem/NavigationSystem.Build.cs, строка 9 · method

```
NavigationSystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–80

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Chaos", "Core", "CoreUObject", "Engine", "GeometryCollectionEngine", } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "TargetPlatform", } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RHI", "RenderCore", } )
38 Вызывает SetupModulePhysicsSupport(Target)
40 Если Target.bCompileRecast
42   Вызывает PrivateDependencyModuleNames.Add("Navmesh")
43   Вызывает PublicDefinitions.Add("WITH_RECAST=1")
44   Если Target.bCompileNavmeshSegmentLinks
46     Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=1")
49   Иначе
50     Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=0")
53   Если Target.bCompileNavmeshClusterLinks
55     Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=1")
58   Иначе
59     Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=0")
63 Иначе
67   Вызывает PublicDefinitions.Add("WITH_RECAST=0")
68   Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=0")
69   Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=0")
72 Если Target.bBuildEditor == true
75   Вызывает PublicDependencyModuleNames.Add("EditorFramework")
76   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
77   Вызывает PrivateDependencyModuleNames.Add("SourceControl")
78   Вызывает CircularlyReferencedDependentModules.Add("UnrealEd")
```

<a id="sym-23533"></a>

## Navmesh

Source/Runtime/Navmesh/Navmesh.Build.cs, строка 7 · method

```
Navmesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core" })
12 Если Target.bCompileNavmeshSegmentLinks
14   Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=1")
17 Иначе
18   Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=0")
21 Если Target.bCompileNavmeshClusterLinks
23   Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=1")
26 Иначе
27   Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=0")
```

<a id="sym-23534"></a>

## NetCommon

Source/Runtime/Net/Common/NetCommon.Build.cs, строка 8 · method

```
NetCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–19

```
10 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core" } )
18 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23535"></a>

## NetCore

Source/Runtime/Net/Core/NetCore.Build.cs, строка 8 · method

```
NetCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "TraceLog", "NetCommon" } )
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
25 Если !Target.bExcludeParallelIrisSupport && !(Target.Type == TargetType.Client || Target.Type == TargetType.Program)
27   Вызывает PublicDefinitions.Add("NET_ANALYTICS_MULTITHREADING=1")
```

<a id="sym-23536"></a>

## IrisCore

Source/Runtime/Net/Iris/IrisCore.Build.cs, строка 7 · method

```
IrisCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "TraceLog" } )
20 Вызывает PublicDefinitions.Add("UE_WITH_IRIS=1")
23 Если !Target.bExcludeParallelIrisSupport && !(Target.Type == TargetType.Client || Target.Type == TargetType.Program)
25   Вызывает PublicDefinitions.Add("UE_SUPPORT_PARALLEL_IRIS=1")
28 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
29 Записывает в CppCompileWarningSettings.ReturnTypeWarningLevel значение WarningLevel.Error
```

<a id="sym-23537"></a>

## NetworkFile

Source/Runtime/NetworkFile/NetworkFile.Build.cs, строка 7 · method

```
NetworkFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Sockets", "CookOnTheFly" })
19 Вызывает PublicDefinitions.Add("ENABLE_HTTP_FOR_NETWORK_FILE=0")
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23538"></a>

## NetworkFileSystem

Source/Runtime/NetworkFileSystem/NetworkFileSystem.Build.cs, строка 7 · method

```
NetworkFileSystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Projects", "SandboxFile", "TargetPlatform", "DesktopPlatform", "CookOnTheFly", "CookOnTheFlyNetServer" })
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Sockets", })
28 Записывает в PrecompileForTargets значение PrecompileTargetsType.Editor
30 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23539"></a>

## HttpNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/HttpNetworkReplayStreaming.Build.cs, строка 7 · method

```
HttpNetworkReplayStreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в ShortName значение "HttpReplayStreaming"
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreOnline", "CoreUObject", "Engine", "HTTP", "NetworkReplayStreaming", "Json", } )
23 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
25   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target,"libWebSockets")
26   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target,"zlib")
29 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23540"></a>

## InMemoryNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/InMemoryNetworkReplayStreaming.build.cs, строка 7 · method

```
InMemoryNetworkReplayStreaming( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicIncludePathModuleNames.Add("Engine")
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "NetworkReplayStreaming", "Json" } )
27 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23541"></a>

## LocalFileNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/LocalFileNetworkReplayStreaming.Build.cs, строка 7 · method

```
LocalFileNetworkReplayStreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в ShortName значение "LFNRS"
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetworkReplayStreaming", "Json" } )
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23542"></a>

## NetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/NetworkReplayStreaming.Build.cs, строка 7 · method

```
NetworkReplayStreaming( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Json", "Analytics", "NetCore", } )
19 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23543"></a>

## NullNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/NullNetworkReplayStreaming.build.cs, строка 7 · method

```
NullNetworkReplayStreaming( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–22

```
9 Записывает в ShortName значение "NullReplayStreaming"
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "NetworkReplayStreaming", "Json", } )
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23544"></a>

## SaveGameNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/SaveGameNetworkReplayStreaming.Build.cs, строка 7 · method

```
SaveGameNetworkReplayStreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NetworkReplayStreaming", "LocalFileNetworkReplayStreaming" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json" } )
25 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23545"></a>

## Networking

Source/Runtime/Networking/Networking.Build.cs, строка 7 · method

```
Networking(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Sockets" })
16 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23546"></a>

## NonRealtimeAudioRenderer

Source/Runtime/NonRealtimeAudioRenderer/NonRealtimeAudioRenderer.Build.cs, строка 7 · method

```
NonRealtimeAudioRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Вызывает PublicIncludePathModuleNames.Add("AudioMixer")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixerCore", "SignalProcessing", "AudioMixer", } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "libOpus", "UELibSampleRate" )
```

<a id="sym-23547"></a>

## NullDrv

Source/Runtime/NullDrv/NullDrv.Build.cs, строка 7 · method

```
NullDrv(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–12

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
10 Вызывает PrivateDependencyModuleNames.Add("RHI")
11 Вызывает PrivateDependencyModuleNames.Add("RenderCore")
```

<a id="sym-23548"></a>

## NullInstallBundleManager

Source/Runtime/NullInstallBundleManager/NullInstallBundleManager.build.cs, строка 7 · method

```
NullInstallBundleManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InstallBundleManager" } )
```

<a id="sym-23549"></a>

## BackgroundHTTP

Source/Runtime/Online/BackgroundHTTP/BackgroundHTTP.Build.cs, строка 7 · method

```
BackgroundHTTP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "HTTP", } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "HTTP", "BackgroundHTTPFileHash" } )
30 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
32   Вызывает PublicDependencyModuleNames.Add("BackgroundHttpIOS")
```

<a id="sym-23550"></a>

## BackgroundHTTPFileHash

Source/Runtime/Online/BackgroundHTTPFileHash/BackgroundHTTPFileHash.Build.cs, строка 7 · method

```
BackgroundHTTPFileHash(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BuildSettings", } )
22 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23551"></a>

## BuildPatchServices

Source/Runtime/Online/BuildPatchServices/BuildPatchServices.Build.cs, строка 11 · method

```
BuildPatchServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–86

```
13 Вызывает StaticAnalyzerDisabledCheckers.Add("core.uninitialized.ArraySubscript")
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "AnalyticsET", "HTTP", "Json", } )
37 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "HTTP" } )
42 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "HTTP" } )
49 Объявляет — bool bWithOpenSsl = false;
50 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
54   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
55   Записывает в bWithOpenSsl значение true
59 Если bWithOpenSsl
61   Вызывает PublicDefinitions.Add("BPS_WITH_OPENSSL=1")
64 Иначе
65   Вызывает PublicDefinitions.Add("BPS_WITH_OPENSSL=0")
68 Если EnableDiskOverflowStore
70   Вызывает PublicDefinitions.Add("ENABLE_PATCH_DISK_OVERFLOW_STORE=1")
73 Иначе
74   Вызывает PublicDefinitions.Add("ENABLE_PATCH_DISK_OVERFLOW_STORE=0")
77 Если EnableDiskOverflowStore
79   Вызывает PublicDefinitions.Add("ENABLE_PATCH_DISK_OVERFLOW_STORE=1")
82 Иначе
83   Вызывает PublicDefinitions.Add("ENABLE_PATCH_DISK_OVERFLOW_STORE=0")
```

<a id="sym-23552"></a>

## EventLoop

Source/Runtime/Online/EventLoop/EventLoop.Build.cs, строка 7 · method

```
EventLoop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "NetCommon" })
20 Вызывает PublicDefinitions.Add(string.Format("HAS_EVENTLOOP_PLATFORM_SOCKET_IMPLEMENTATION={0}", bHasPlatformSocketImplementation ? 1 : 0))
21 Вызывает PublicDefinitions.Add(string.Format("HAS_EVENTLOOP_PLATFORM_BSD_SOCKET_HEADER={0}", bHasPlatformBSDSocketHeader ? 1 : 0))
22 Вызывает PublicDefinitions.Add(string.Format("HAS_PLATFORM_EVENTLOOP_NOTIFIER_EVENTFD={0}", bHasPlatformEventLoopNotifierEventFd ? 1 : 0))
23 Вызывает PublicDefinitions.Add(string.Format("HAS_EVENTLOOP_NOTIFIER_EVENTFD={0}", bHasEventLoopNotifierEventFd ? 1 : 0))
```

<a id="sym-23553"></a>

## EventLoopUnitTests

Source/Runtime/Online/EventLoopTests/EventLoopUnitTests.Build.cs, строка 6 · method

```
EventLoopUnitTests()
```

Границы Ctags · строки 6–11

```
8 Записывает в TestMetadata значение new Metadata()
9 Записывает в TestMetadata.TestName значение "EventLoop"
10 Записывает в TestMetadata.TestShortName значение "EventLoop"
```

<a id="sym-23554"></a>

## EventLoopUnitTests

Source/Runtime/Online/EventLoopTests/EventLoopUnitTests.Build.cs, строка 13 · method

```
EventLoopUnitTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–23

```
15 Записывает в OptimizeCode значение CodeOptimization.Never
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "EventLoop", "Sockets" })
```

<a id="sym-23555"></a>

## EventLoopUnitTestsTarget

Source/Runtime/Online/EventLoopTests/EventLoopUnitTests.Target.cs, строка 7 · method

```
EventLoopUnitTestsTarget(TargetInfo Target)
```

Границы Ctags · строки 7–14

```
9 Записывает в bCompileAgainstCoreUObject значение true
10 Записывает в bCompileAgainstApplicationCore значение true
13 Вызывает GlobalDefinitions.Add("CATCH_CONFIG_ENABLE_BENCHMARKING=1")
```

<a id="sym-23556"></a>

## BandwidthDebugDelegates

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/BandwidthDebugDelegates.Build.cs, строка 7 · method

```
BandwidthDebugDelegates(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", })
```

<a id="sym-23557"></a>

## BandwidthMeasurementTool

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/BandwidthMeasurementTool.Build.cs, строка 7 · method

```
BandwidthMeasurementTool(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange(new string[]{ "Core", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[]{ "CoreUObject", "HTTP", "BandwidthDebugDelegates", })
```

<a id="sym-23558"></a>

## ClientBandwidthDebugVisualizer

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/ClientBandwidthDebugVisualizer.Build.cs, строка 7 · method

```
ClientBandwidthDebugVisualizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "BandwidthDebugDelegates", "EngineSettings", })
```

<a id="sym-23559"></a>

## DownlinkBandwidthManager

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/DownlinkBandwidthManager.Build.cs, строка 7 · method

```
DownlinkBandwidthManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "BandwidthMeasurementTool", "BandwidthDebugDelegates", })
```

<a id="sym-23560"></a>

## HTTP

Source/Runtime/Online/HTTP/HTTP.Build.cs, строка 107 · method

```
HTTP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 107–217

```
109 Записывает в bRequiresPlatformSDK значение true
111 Вызывает PublicDefinitions.Add("HTTP_PACKAGE=1")
113 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
119 Если Target.bCompileAgainstApplicationCore && Target.Platform.IsInGroup(UnrealPlatformGroup.IOS)
121   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BackgroundHttpIOS", "BackgroundHTTPFileHash", } )
129 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EventLoop", } )
135 Если bPlatformSupportsCurl
137   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Sockets", } )
143   Если bPlatformSupportsXCurl
145     Вызывает PublicDependencyModuleNames.Add("XCurl")
147   Иначе
147     Если bPlatformSupportsLibCurl
149       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
151       Вызывает PublicDefinitions.Add("CURL_ENABLE_DEBUG_CALLBACK=1")
152       Если Target.Configuration != UnrealTargetConfiguration.Shipping
154         Вызывает PublicDefinitions.Add("CURL_ENABLE_NO_TIMEOUTS_OPTION=1")
159 Вызывает PrivateDefinitions.Add("UE_HTTP_PLATFORM_SUPPORTS_OS_PROXY_ADDRESS=" + (bPlatformSupportsOSProxyAddress ? "1" : "0"))
160 Вызывает PrivateDefinitions.Add("UE_HTTP_EVENT_LOOP_ENABLE_CHANCE_BY_DEFAULT=" + (bPlatformEventLoopEnabledByDefault ? "100" : "0"))
161 Вызывает PrivateDefinitions.Add("UE_HTTP_CURL_REUSE_CONNECTION_ENABLED_BY_DEFAULT=" + (bPlatformCurlReuseConnectionEnabledByDefault ? "1" : "0"))
162 Вызывает PrivateDefinitions.Add("UE_HTTP_SUPPORT_TO_INCREASE_MAX_REQUESTS_AT_RUNTIME=" + (bPlatformSupportToIncreaseMaxRequestsAtRuntime ? "1" : "0"))
163 Вызывает PrivateDefinitions.Add("UE_HTTP_SOCKET_TEST_COMMAND_ENABLED=" + (bPlatformSupportsSocketTestCommand ? "1" : "0"))
164 Вызывает PrivateDefinitions.Add("WITH_CURL_LIBCURL =" + (bPlatformSupportsLibCurl ? "1" : "0"))
165 Вызывает PrivateDefinitions.Add("WITH_CURL_XCURL=" + (bPlatformSupportsXCurl ? "1" : "0"))
166 Вызывает PrivateDefinitions.Add("WITH_CURL_MULTIPOLL=" + (bPlatformSupportsCurlMultiPoll ? "1" : "0"))
167 Вызывает PrivateDefinitions.Add("WITH_CURL_MULTIWAIT=" + (bPlatformSupportsCurlMultiWait ? "1" : "0"))
168 Вызывает PrivateDefinitions.Add("WITH_CURL_MULTISOCKET=" + (bPlatformSupportsCurlMultiSocket ? "1" : "0"))
169 Вызывает PrivateDefinitions.Add("WITH_CURL_QUICKEXIT=" + (bPlatformSupportsCurlQuickExit ? "1" : "0"))
170 Вызывает PrivateDefinitions.Add("WITH_CURL= " + ((bPlatformSupportsLibCurl || bPlatformSupportsXCurl) ? "1" : "0"))
173 Если bPlatformSupportsWinHttp
175   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "WinHttp")
176   Вызывает PublicDefinitions.Add("WITH_WINHTTP=1")
179 Иначе
180   Вызывает PublicDefinitions.Add("WITH_WINHTTP=0")
183 Если bPlatformRequiresOpenSSL
185   Вызывает PrivateDependencyModuleNames.Add("SSL")
186   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
189 Иначе
190   Вызывает PrivateDefinitions.Add("WITH_SSL=0")
193 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Apple)
195   Вызывает PublicFrameworks.Add("Security")
198 Вызывает PrivateDefinitions.Add("UE_HTTP_DEFAULT_MAX_CONCURRENT_REQUESTS=" + DefaultMaxConcurrentRequests)
199 Вызывает PrivateDefinitions.Add("UE_HTTP_CURL_DEFAULT_MAX_TOTAL_CONNECTIONS=" + CurlDefaultMaxTotalConnections)
200 Вызывает PrivateDefinitions.Add("UE_HTTP_CURL_DEFAULT_MAX_IDLE_CONNECTIONS=" + CurlDefaultMaxIdleConnections)
202 Объявляет — float PlatformConnectionTimeoutMaxDeviation = 0.5f;
203 Если bPlatformSupportsXCurl
205   Записывает в PlatformConnectionTimeoutMaxDeviation значение 4.5f
207 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
209   Записывает в PlatformConnectionTimeoutMaxDeviation значение 1.5f
211 Вызывает PublicDefinitions.Add("UE_HTTP_CONNECTION_TIMEOUT_MAX_DEVIATION=" + PlatformConnectionTimeoutMaxDeviation)
212 Вызывает PublicDefinitions.Add("UE_HTTP_ACTIVITY_TIMER_START_AFTER_RECEIVED_DATA=" + ((bPlatformSupportsXCurl || Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)) ? "1" : "0"))
213 Вызывает PublicDefinitions.Add("UE_HTTP_SUPPORT_LOCAL_SERVER=" + (bPlatformSupportsLocalHttpServer ? "1" : "0"))
214 Вызывает PublicDefinitions.Add("UE_HTTP_SUPPORT_UNIX_SOCKET=" + (bPlatformSupportsUnixSockets ? "1" : "0"))
215 Вызывает PublicDefinitions.Add("UE_HTTP_SUPPORT_VERB_CONNECT=" + (bPlatformSupportsVerbConnect ? "1" : "0"))
216 Вызывает PublicDefinitions.Add("UE_HTTP_SUPPORT_OPTION_REUSE_CONNECTION=" + (bPlatformSupportsLibCurl ? "1" : "0"))
```

<a id="sym-23561"></a>

## HTTPServer

Source/Runtime/Online/HTTPServer/HttpServer.Build.cs, строка 7 · method

```
HTTPServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "HTTP", "Sockets", } )
```

<a id="sym-23562"></a>

## Icmp

Source/Runtime/Online/ICMP/Icmp.Build.cs, строка 7 · method

```
Icmp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDefinitions.Add("ICMP_PACKAGE=1")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Sockets", } )
```

<a id="sym-23563"></a>

## ImageDownload

Source/Runtime/Online/ImageDownload/ImageDownload.Build.cs, строка 7 · method

```
ImageDownload(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDefinitions.Add("IMAGEDOWNLOAD_PACKAGE=1")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "HTTP", "SlateCore", "ImageCore", "ImageWrapper", } )
```

<a id="sym-23564"></a>

## SSL

Source/Runtime/Online/SSL/SSL.Build.cs, строка 30 · method

```
SSL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 30–58

```
32 Вызывает PublicDefinitions.Add("SSL_PACKAGE=1")
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
40 Если bPlatformSupportsSSL
42   Вызывает PublicDefinitions.Add("WITH_SSL=1")
43   Вызывает PrivateDefinitions.Add("USE_DEFAULT_SSLCERT=" + (bUseDefaultSSLCert ? "1" : "0"))
45   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
47   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
49     Вызывает PublicSystemLibraries.Add("crypt32.lib")
53 Иначе
54   Вызывает PublicDefinitions.Add("WITH_SSL=0")
57 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23565"></a>

## Stomp

Source/Runtime/Online/Stomp/Stomp.Build.cs, строка 16 · method

```
Stomp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 16–40

```
18 Объявляет — bool bShouldUseModule = bPlatformSupportsStomp;
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
26 Если bShouldUseModule
28   Вызывает PublicDefinitions.Add("WITH_STOMP=1")
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WebSockets" } )
37 Иначе
38   Вызывает PublicDefinitions.Add("WITH_STOMP=0")
```

<a id="sym-23566"></a>

## Voice

Source/Runtime/Online/Voice/Voice.Build.cs, строка 8 · method

```
Voice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–73

```
10 Вызывает PublicDefinitions.Add("VOICE_PACKAGE=1")
12 Объявляет — bool bDontNeedCapture = (Target.Type == TargetType.Server);
14 Если bDontNeedCapture
16   Вызывает PublicDefinitions.Add("VOICE_MODULE_WITH_CAPTURE=0")
19 Иначе
20   Вызывает PublicDefinitions.Add("VOICE_MODULE_WITH_CAPTURE=1")
23 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "HeadMountedDisplay" } )
29 Если Target.Platform == UnrealTargetPlatform.Android
31   Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AndroidPermission" } )
38 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", } )
44 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "AudioMixer", "SignalProcessing" } )
52 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
54   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DirectSound")
56 Иначе
56   Если Target.Platform == UnrealTargetPlatform.Mac
58     Записывает в bRequiresPlatformSDK значение true
59     Вызывает PublicFrameworks.AddRange(new string[] { "CoreAudio", "AudioUnit", "AudioToolbox" })
61   Иначе
61     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux) && !bDontNeedCapture
63       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
66 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libOpus")
68 Если Target.Platform == UnrealTargetPlatform.Android
70   Объявляет — string ModulePath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
71   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(ModulePath, "AndroidVoiceImpl_UPL.xml"))
```

<a id="sym-23567"></a>

## WebSocketServer

Source/Runtime/Online/WebSocketServer/WebSocketServer.Build.cs, строка 18 · method

```
WebSocketServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 18–33

```
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", })
25 Если bPlatformSupportsWebSocketServer
27   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL", "libWebSockets", "zlib")
28   Вызывает PrivateDependencyModuleNames.Add("SSL")
31 Вызывает PublicDefinitions.Add("WEBSOCKETSERVER_PACKAGE=1")
32 Вызывает PublicDefinitions.Add("WITH_WEBSOCKETSERVER=" + (bPlatformSupportsWebSocketServer ? "1" : "0"))
```

<a id="sym-23568"></a>

## WebSockets

Source/Runtime/Online/WebSockets/WebSockets.Build.cs, строка 90 · method

```
WebSockets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 90–143

```
92 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "HTTP" } )
99 Объявляет — bool bWithWebSockets = false;
100 Объявляет — bool bWithLibWebSockets = false;
101 Объявляет — bool bWithWinHttpWebSockets = false;
103 Если ShouldUseModule
105   Записывает в bWithWebSockets значение true
107   Если PlatformSupportsLibWebsockets
109     Записывает в bWithLibWebSockets значение true
111     Если UsePlatformSSL
113       Вызывает PrivateDefinitions.Add("WITH_SSL=0")
114       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libWebSockets")
117     Иначе
118       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL", "libWebSockets", "zlib")
119       Вызывает PrivateDependencyModuleNames.Add("SSL")
122   Иначе
122     Если bPlatformSupportsWinHttpWebSockets
125       Записывает в bWithWinHttpWebSockets значение true
127       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "WinHttp")
131 Вызывает PrivateDefinitions.Add("UE_WEBSOCKETS_PLATFORM_SUPPORT_EVENT_LOOP=" + (bPlatformSupportEventLoop ? "1" : "0"))
133 Вызывает PublicDefinitions.Add("WEBSOCKETS_PACKAGE=1")
134 Вызывает PublicDefinitions.Add("WITH_WEBSOCKETS=" + (bWithWebSockets ? "1" : "0"))
135 Вызывает PublicDefinitions.Add("WITH_LIBWEBSOCKETS=" + (bWithLibWebSockets ? "1" : "0"))
136 Вызывает PublicDefinitions.Add("WITH_WINHTTPWEBSOCKETS=" + (bWithWinHttpWebSockets ? "1" : "0"))
137 Объявляет — string PlatformInclude = WebSocketsManagerPlatformInclude;
138 Если PlatformInclude.Length > 0
140   Вызывает PublicDefinitions.Add("WEBSOCKETS_MANAGER_PLATFORM_INCLUDE=\"" + WebSocketsManagerPlatformInclude + "\"")
141   Вызывает PublicDefinitions.Add("WEBSOCKETS_MANAGER_PLATFORM_CLASS=" + WebSocketsManagerPlatformClass)
```

<a id="sym-23569"></a>

## XMPP

Source/Runtime/Online/XMPP/XMPP.Build.cs, строка 19 · method

```
XMPP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 19–52

```
21 Вызывает PublicDefinitions.Add("XMPP_PACKAGE=1")
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Json" } )
31 Если bTargetPlatformSupportsStrophe
33   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libstrophe")
34   Вызывает PrivateDependencyModuleNames.Add("WebSockets")
35   Вызывает PrivateDefinitions.Add("WITH_XMPP_STROPHE=1")
38 Иначе
39   Вызывает PrivateDefinitions.Add("WITH_XMPP_STROPHE=0")
42 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || bRequireOpenSSL
46   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
48 Иначе
48   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
50     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
```

<a id="sym-23570"></a>

## OodleDataCompression

Source/Runtime/OodleDataCompression/OodleDataCompression.Build.cs, строка 25 · method

```
OodleDataCompression(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 25–106

```
27 Записывает в Type значение ModuleType.External
29 Записывает в ShortName значение "OodleDataCompression"
31 Вызывает PublicSystemIncludePaths.Add(IncludeDirectory)
33 Объявляет — string ReleaseLib = null;
34 Объявляет — string DebugLib = null;
35 Объявляет — string PlatformDir = Target.Platform.ToString();
38 Объявляет — bool bAllowDebugLibrary = false;
39 Объявляет — bool bUseDebugLibrary = bAllowDebugLibrary && Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT;
41 Объявляет — bool bSkipLibrarySetup = false;
43 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
45   Записывает в ReleaseLib значение Target.Architecture != UnrealArch.Arm64 ? "oo2core_win64.lib" : "oo2core_winuwparm64.lib"
46   Записывает в DebugLib значение Target.Architecture != UnrealArch.Arm64 ? "oo2core_win64_debug.lib" : "oo2core_winuwparm64_debug.lib"
47   Записывает в PlatformDir значение Target.Architecture != UnrealArch.Arm64 ? "Win64" : "WinArm64"
49 Иначе
49   Если Target.Platform == UnrealTargetPlatform.Mac
51     Записывает в ReleaseLib значение "liboo2coremac64.a"
52     Записывает в DebugLib значение "liboo2coremac64_dbg.a"
54   Иначе
54     Если Target.Platform == UnrealTargetPlatform.Linux
56       Записывает в ReleaseLib значение "liboo2corelinux64.a"
57       Записывает в DebugLib значение "liboo2corelinux64_dbg.a"
59     Иначе
59       Если Target.Platform == UnrealTargetPlatform.LinuxArm64
61         Записывает в ReleaseLib значение "liboo2corelinuxarm64.a"
62         Записывает в DebugLib значение "liboo2corelinuxarm64_dbg.a"
64       Иначе
64         Если Target.Platform == UnrealTargetPlatform.Android
67           Записывает в bSkipLibrarySetup значение true
68           Объявляет — string dbg = bUseDebugLibrary ? "_dbg" : "";
70           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "arm64-v8a/liboo2coreandroid" + dbg + ".a"))
71           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "armeabi-v7a/liboo2coreandroid" + dbg + ".a"))
72           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "x86/liboo2coreandroid" + dbg + ".a"))
73           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "x86_64/liboo2coreandroid" + dbg + ".a"))
75         Иначе
75           Если Target.Platform == UnrealTargetPlatform.IOS
77             Объявляет — string libEnding = (Target.Architecture == UnrealArch.IOSSimulator) ? ".sim.a" : ".a";
78             Записывает в ReleaseLib значение "liboo2coreios" + libEnding
79             Записывает в DebugLib значение "liboo2coreios_dbg" + libEnding
81           Иначе
81             Если Target.Platform == UnrealTargetPlatform.TVOS
83               Записывает в ReleaseLib значение "liboo2coretvos.a"
84               Записывает в DebugLib значение "liboo2coretvos_dbg.a"
87             Иначе
89               Записывает в ReleaseLib значение ReleaseLibraryName
90               Записывает в DebugLib значение DebugLibraryName
92               Записывает в PlatformDir значение ""
95 Если !bSkipLibrarySetup
98   Объявляет — string LibraryToLink = bUseDebugLibrary ? DebugLib : ReleaseLib;
99   Если LibraryToLink == null
101     Выбрасывает исключение — throw new BuildException("Platform {0} doesn't have OodleData libraries properly set up.", Target.Platform);
104   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, LibraryToLink))
```

<a id="sym-23571"></a>

## OpenColorIOWrapper

Source/Runtime/OpenColorIOWrapper/OpenColorIOWrapper.Build.cs, строка 7 · method

```
OpenColorIOWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Engine", // for TextureDefines.h })
16 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
21 Объявляет — bool bIsSupported = false;
24 Если Target.Type != TargetType.Server
27   Если Target.Platform == UnrealTargetPlatform.Win64 || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) || Target.Platform == UnrealTargetPlatform.Mac
31     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ImageCore", })
36     Вызывает PrivateDefinitions.Add("OpenColorIO_SKIP_IMPORTS")
37     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenColorIOLib")
39     Записывает в bIsSupported значение true
43 Вызывает PublicDefinitions.Add("WITH_OCIO=" + (bIsSupported ? "1" : "0"))
```

<a id="sym-23572"></a>

## OpenGLDrv

Source/Runtime/OpenGLDrv/OpenGLDrv.Build.cs, строка 9 · method

```
OpenGLDrv(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–61

```
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "RHI", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "ApplicationCore", "Engine", "RHICore", "RenderCore", "PreLoadScreen", "TraceLog", })
26 Вызывает PrivateIncludePathModuleNames.Add("ImageWrapper")
27 Вызывает DynamicallyLoadedModuleNames.Add("ImageWrapper")
29 Вызывает PublicIncludePathModuleNames.Add("OpenGL")
30 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenGL")
32 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
34   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
37 Если Target.Platform == UnrealTargetPlatform.Android
39   Вызывает PrivateDependencyModuleNames.Add("detex")
40   Вызывает PrivateDependencyModuleNames.Add("ArmlibGPUInfo")
43 Если Target.Platform == UnrealTargetPlatform.Android
46   Вызывает PrivateDefinitions.Add("USE_ANDROID_OPENGL_SWAPPY=1")
48   Вызывает PrivateDependencyModuleNames.Add("GoogleGameSDK")
49   Вызывает PrivateIncludePathModuleNames.Add("Launch")
52 Если !Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && !Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) && Target.Platform != UnrealTargetPlatform.Android && !Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
57   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
60 Вызывает PrivateDefinitions.Add(Target.Platform == UnrealTargetPlatform.Android ? "USE_ANDROID_OPENGL=1" : "USE_ANDROID_OPENGL=0")
```

<a id="sym-23573"></a>

## OpusAudioDecoder

Source/Runtime/OpusAudioDecoder/Module/OpusAudioDecoder.Build.cs, строка 7 · method

```
OpusAudioDecoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в ShortName значение "OpusAudioDecoder"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "libOpus" )
25 Вызывает PublicDefinitions.Add("WITH_OPUS=1")
```

<a id="sym-23574"></a>

## Overlay

Source/Runtime/Overlay/Overlay.Build.cs, строка 7 · method

```
Overlay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "UMG", } )
```

<a id="sym-23575"></a>

## PacketHandler

Source/Runtime/PacketHandlers/PacketHandler/PacketHandler.Build.cs, строка 8 · method

```
PacketHandler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "NetCore", "ReliabilityHandlerComponent", "Sockets", } )
22 Вызывает CircularlyReferencedDependentModules.Add("ReliabilityHandlerComponent")
24 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23576"></a>

## ReliabilityHandlerComponent

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/ReliabilityHandlerComponent.Build.cs, строка 8 · method

```
ReliabilityHandlerComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–18

```
10 Записывает в ShortName значение "ReliableHComp"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NetCore", "PacketHandler" } )
```

<a id="sym-23577"></a>

## PakFile

Source/Runtime/PakFile/PakFile.Build.cs, строка 7 · method

```
PakFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–14

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
12 Вызывает PrivateDependencyModuleNames.Add("TraceLog")
13 Вызывает PublicDependencyModuleNames.Add("RSA")
```

<a id="sym-23578"></a>

## PerfCounters

Source/Runtime/PerfCounters/PerfCounters.Build.cs, строка 7 · method

```
PerfCounters(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Json", "HTTPServer" } )
```

<a id="sym-23579"></a>

## PhysicsCore

Source/Runtime/PhysicsCore/PhysicsCore.Build.cs, строка 7 · method

```
PhysicsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DeveloperSettings" } )
22 Вызывает SetupModulePhysicsSupport(Target)
26 Вызывает PublicIncludePathModuleNames.Remove("PhysicsCore")
27 Вызывает PublicDependencyModuleNames.Remove("PhysicsCore")
29 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-23580"></a>

## PosixShim

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/PosixShim.Build.cs, строка 9 · method

```
PosixShim(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–16

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-23581"></a>

## LauncherCheck

Source/Runtime/Portal/LauncherCheck/LauncherCheck.Build.cs, строка 7 · method

```
LauncherCheck(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "HTTP", } )
17 Если Target.bUseLauncherChecks
19   Вызывает PublicDefinitions.Add("WITH_LAUNCHERCHECK=1")
20   Вызывает PublicDependencyModuleNames.Add("LauncherPlatform")
23 Иначе
24   Вызывает PublicDefinitions.Add("WITH_LAUNCHERCHECK=0")
```

<a id="sym-23582"></a>

## LauncherPlatform

Source/Runtime/Portal/LauncherPlatform/LauncherPlatform.Build.cs, строка 7 · method

```
LauncherPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "HTTP" } )
18 Если Target.Platform != UnrealTargetPlatform.Linux && Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Mac
20   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-23583"></a>

## PortalMessages

Source/Runtime/Portal/Messages/PortalMessages.Build.cs, строка 7 · method

```
PortalMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MessagingRpc", "PortalServices", })
```

<a id="sym-23584"></a>

## PortalProxies

Source/Runtime/Portal/Proxies/PortalProxies.Build.cs, строка 7 · method

```
PortalProxies(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Messaging", "MessagingRpc", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "PortalMessages", } )
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingRpc", "PortalServices", } )
38 Вызывает PrivateIncludePaths.AddRange( new string[] { "Runtime/Portal/Proxies/Private/Account", "Runtime/Portal/Proxies/Private/Application", "Runtime/Portal/Proxies/Private/Package", } )
```

<a id="sym-23585"></a>

## PortalRpc

Source/Runtime/Portal/Rpc/PortalRpc.Build.cs, строка 7 · method

```
PortalRpc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MessagingRpc", } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", } )
```

<a id="sym-23586"></a>

## PortalServices

Source/Runtime/Portal/Services/PortalServices.Build.cs, строка 7 · method

```
PortalServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PublicDefinitions.Add("WITH_PORTAL_SERVICES=1")
```

<a id="sym-23587"></a>

## PreLoadScreen

Source/Runtime/PreLoadScreen/PreLoadScreen.Build.cs, строка 7 · method

```
PreLoadScreen(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "ApplicationCore", "Analytics", "AnalyticsET", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "RenderCore", "CoreUObject", "RHI", "Slate", "SlateCore", "BuildPatchServices", "Projects", } )
36 Если Target.Platform == UnrealTargetPlatform.Android
38   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Launch" } )
46 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23588"></a>

## Projects

Source/Runtime/Projects/Projects.Build.cs, строка 10 · method

```
Projects(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–64

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Json", } )
21 Если (Target.Type == TargetType.Editor) && (Target.BuildEnvironment == TargetBuildEnvironment.Shared) && (Target.LinkType != TargetLinkType.Monolithic)
23   Вызывает PublicDefinitions.Add("READ_TARGET_ENABLED_PLUGINS_FROM_RECEIPT=1")
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform" } )
34 Иначе
35   Вызывает PublicDefinitions.Add("READ_TARGET_ENABLED_PLUGINS_FROM_RECEIPT=0")
37   Объявляет — List<string> EnabledPluginStrings = new List<string>();
38   Перебор — foreach(string EnablePlugin in Target.EnablePlugins)
40     Вызывает EnabledPluginStrings.Add($"TEXT(\"{EnablePlugin}\")")
42   Вызывает EnabledPluginStrings.Sort()
43   Вызывает PrivateDefinitions.Add(String.Format("UBT_TARGET_ENABLED_PLUGINS={0}", String.Join(", ", EnabledPluginStrings)))
45   Объявляет — List<string> DisabledPluginStrings = new List<string>();
46   Перебор — foreach(string DisablePlugin in Target.DisablePlugins)
48     Вызывает DisabledPluginStrings.Add($"TEXT(\"{DisablePlugin}\")")
50   Вызывает DisabledPluginStrings.Sort()
51   Вызывает PrivateDefinitions.Add(String.Format("UBT_TARGET_DISABLED_PLUGINS={0}", String.Join(", ", DisabledPluginStrings)))
54 Если Target.bIncludePluginsForTargetPlatforms
56   Вызывает PublicDefinitions.Add("LOAD_PLUGINS_FOR_TARGET_PLATFORMS=1")
59 Иначе
60   Вызывает PublicDefinitions.Add("LOAD_PLUGINS_FOR_TARGET_PLATFORMS=0")
63 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23589"></a>

## PropertyPath

Source/Runtime/PropertyPath/PropertyPath.Build.cs, строка 7 · method

```
PropertyPath(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–14

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject" })
```

<a id="sym-23590"></a>

## RHI

Source/Runtime/RHI/RHI.Build.cs, строка 9 · method

```
RHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–67

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.Add("Core")
14 Вызывает PrivateDependencyModuleNames.Add("TraceLog")
15 Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
16 Вызывает PrivateDependencyModuleNames.Add("Cbor")
17 Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
18 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
20   Вызывает PrivateDependencyModuleNames.Add("WindowsD3D")
23 Вызывает PublicDefinitions.AddDefinition("WITH_MGPU", Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop))
25 Если Target.bCompileAgainstEngine
27   Вызывает DynamicallyLoadedModuleNames.Add("NullDrv")
29   Если Target.Type != TargetRules.TargetType.Server
32     Если Target.Configuration != UnrealTargetConfiguration.Shipping && (Target.Configuration != UnrealTargetConfiguration.Test || Target.bTrackRHIResourceInfoForTest)
34       Вызывает PublicDefinitions.Add("RHI_WANT_RESOURCE_INFO=1")
37     Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
39       Вызывает DynamicallyLoadedModuleNames.Add("D3D11RHI")
40       Вызывает DynamicallyLoadedModuleNames.Add("D3D12RHI")
44     Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
46       Вызывает DynamicallyLoadedModuleNames.Add("VulkanRHI")
49     Если (Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)) || (Target.IsInPlatformGroup(UnrealPlatformGroup.Linux) && Target.Type != TargetRules.TargetType.Server)
52       Вызывает DynamicallyLoadedModuleNames.Add("OpenGLDrv")
57 Если Target.Configuration != UnrealTargetConfiguration.Shipping
59   Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "ProfileVisualizer" })
62 Если Target.bBuildEditor == true
64   Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
65   Вызывает DynamicallyLoadedModuleNames.Add("TargetPlatform")
```

<a id="sym-23591"></a>

## RHICore

Source/Runtime/RHICore/RHICore.Build.cs, строка 8 · method

```
RHICore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–20

```
10 Вызывает PublicDependencyModuleNames.AddAll("RHI", "RenderCore")
11 Вызывает PrivateDependencyModuleNames.Add("Core")
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Вызывает PublicDefinitions.Add("RHICORE_PLATFORM_DXGI_H=<dxgi1_4.h>")
18 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAftermath")
19 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelExtensionsFramework")
```

<a id="sym-23592"></a>

## RSA

Source/Runtime/RSA/RSA.Build.cs, строка 7 · method

```
RSA(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
15   Вызывает PrivateDependencyModuleNames.Add("OpenSSL")
16   Вызывает PrivateDefinitions.Add("RSA_USE_OPENSSL=1")
19 Иначе
20   Вызывает PrivateDefinitions.Add("RSA_USE_OPENSSL=0")
```

<a id="sym-23593"></a>

## GetRadAudioPlatformString

Source/Runtime/RadAudioCodec/Module/RadAudioDecoder.Build.cs, строка 15 · method

```
GetRadAudioPlatformString(ReadOnlyTargetRules Target, out bool bIsWindowsLib)
```

AST · строки 15–89

```
17 Записывает в bIsWindowsLib значение false
18 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
20   Записывает в bIsWindowsLib значение true
21   Если Target.Architecture == UnrealArch.Arm64
23     Возвращает new string[] { "winarm64" }
25   Если Target.Architecture == UnrealArch.X64
27     Возвращает new string[] { "win64" }
29   Если Target.Architecture == UnrealArch.Arm64ec
31     Возвращает new string[] { "win64" }
33   Вызывает System.Console.WriteLine("Unknown windows architecture ({0} in RadAudioDecoder.Build.cs", Target.Architecture)
34   Возвращает null
36 Если Target.Platform == UnrealTargetPlatform.Linux
38   Если Target.Architecture == UnrealArch.Arm64
40     Возвращает new string[] { "linuxarm64" }
42   Если Target.Architecture == UnrealArch.X64
44     Возвращает new string[] { "linux64" }
47   Вызывает System.Console.WriteLine("Unknown linux architecture ({0} in RadAudioDecoder.Build.cs", Target.Architecture)
48   Возвращает null
50 Если Target.Platform == UnrealTargetPlatform.LinuxArm64
52   Возвращает new string[] { "linuxarm64" }
54 Если Target.Platform == UnrealTargetPlatform.Mac
56   Возвращает new string[] { "osx" }
58 Если Target.Platform == UnrealTargetPlatform.IOS
61   Если Target.Architecture == UnrealArch.IOSSimulator
63     Возвращает new string[] { "iossim" }
65   Возвращает new string[] { "ios" }
67 Если Target.Platform == UnrealTargetPlatform.TVOS
69   Если Target.Architecture == UnrealArch.TVOSSimulator
71     Возвращает new string[] { "tvossim" }
73   Возвращает new string[] { "tvos" }
75 Если Target.Platform == UnrealTargetPlatform.VisionOS
77   Если Target.Architecture == UnrealArch.IOSSimulator
79     Возвращает new string[] { "visionossim" }
81   Возвращает new string[] { "visionos" }
83 Если Target.Platform == UnrealTargetPlatform.Android
85   Возвращает new string[] { "androidx64", "androidarm64" }
88 Возвращает null
```

<a id="sym-23594"></a>

## RadAudioDecoder

Source/Runtime/RadAudioCodec/Module/RadAudioDecoder.Build.cs, строка 91 · method

```
RadAudioDecoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 91–140

```
93 Записывает в ShortName значение "RadAudioDecoder"
95 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
104 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "..", "SDK", "Include"))
107 Вызывает PublicDefinitions.Add("RADA_WRAP=UERA")
109 Объявляет — bool bIsWindowsLib = false;
110 Объявляет — string[] ArchitectureStrings = GetRadAudioPlatformString(Target, out bIsWindowsLib);
112 Если ArchitectureStrings == null
114   Вызывает System.Console.WriteLine("Disabling RadAudio for platform {0} - does that sound right? Should be on for everything.", Target.Platform)
115   Вызывает PublicDefinitions.Add("WITH_RAD_AUDIO=0")
118 Иначе
119   Вызывает PublicDefinitions.Add("WITH_RAD_AUDIO=1")
121   Объявляет — string BasePath = Path.Combine(GetModuleDirectoryForSubClass(GetType()).FullName, "..", "SDK", "Lib");
122   Перебор — foreach (string Architecture in ArchitectureStrings)
126     Если bIsWindowsLib
132       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "radaudio_decoder_" + Architecture + ".lib"))
135     Иначе
136       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "libradaudio_decoder_" + Architecture + ".a"))
```

<a id="sym-23595"></a>

## RawMesh

Source/Runtime/RawMesh/RawMesh.Build.cs, строка 7 · method

```
RawMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject" })
```

<a id="sym-23596"></a>

## RenderCore

Source/Runtime/RenderCore/RenderCore.Build.cs, строка 10 · method

```
RenderCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–71

```
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RHI", "CoreUObject" })
14 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Shaders", "TargetPlatform" })
17 Вызывает PrivateDependencyModuleNames.Add("Json")
19 Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
21 Если Target.bBuildEditor == true
23   Вызывает DynamicallyLoadedModuleNames.Add("TargetPlatform")
24   Вызывает PrivateIncludePathModuleNames.Add("IoStoreUtilities")
28 Иначе
28   Если Target.Type != TargetType.Program && (Target.Configuration == UnrealTargetConfiguration.Development || Target.Configuration == UnrealTargetConfiguration.DebugGame) && Array.IndexOf(Utils.GetPlatformsInClass(UnrealPlatformClass.Desktop), Target.Platform) >= 0
30     Вызывает PrivateDependencyModuleNames.Add("ImageWrapper")
34 Если Target.Configuration != UnrealTargetConfiguration.Shipping
36   Вызывает RuntimeDependencies.Add(Path.Combine(Unreal.EngineDirectory.ToString(), "Extras/GPUDumpViewer/..."), StagedFileType.DebugNonUFS)
39 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Projects", "ApplicationCore", "TraceLog", "StateStream", })
48 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { "RHI" })
50 Если Target.bBuildEditor == true
52   Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
55 Иначе
56   Вызывает PrivateIncludePathModuleNames.Add("DerivedDataCache")
59 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Android) || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
64   Вызывает PublicIncludePathModuleNames.Add("OpenGLDrv")
67 Если Target.Configuration != UnrealTargetConfiguration.Shipping
69   Вызывает PrivateDefinitions.Add("ALLOW_SHADERMAP_TRACKING=1")
```

<a id="sym-23597"></a>

## Renderer

Source/Runtime/Renderer/Renderer.Build.cs, строка 7 · method

```
Renderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PrivateIncludePaths.AddRange( new string[] { EngineDirectory + "/Shaders/Private", // For HaltonUtilities.ush } )
15 Вызывает PrivateIncludePathModuleNames.Add("Shaders")
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", } )
24 Если Target.bBuildEditor == true
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform", "GeometryCore", "NaniteUtilities", } )
40 Записывает в MinFilesUsingPrecompiledHeaderOverride значение 4
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "RenderCore", "ImageWriteQueue", "RHI", "MaterialShaderQualitySettings", "StateStream", "TraceLog", } )
55 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "HeadMountedDisplay" })
56 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "HeadMountedDisplay" })
57 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "EyeTracker" })
58 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "EyeTracker" })
60 Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Renderer/TessellationTable.bin")
```

<a id="sym-23598"></a>

## RewindDebuggerRuntimeInterface

Source/Runtime/RewindDebuggerRuntimeInterface/RewindDebuggerRuntimeInterface.Build.cs, строка 7 · method

```
RewindDebuggerRuntimeInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
```

<a id="sym-23599"></a>

## RuntimeAssetCache

Source/Runtime/RuntimeAssetCache/RuntimeAssetCache.Build.cs, строка 8 · method

```
RuntimeAssetCache(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–16

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
```

<a id="sym-23600"></a>

## SandboxFile

Source/Runtime/SandboxFile/SandboxFile.Build.cs, строка 7 · method

```
SandboxFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-23601"></a>

## SequenceRuntimeRecorder

Source/Runtime/SequenceRuntimeRecorder/SequenceRuntimeRecorder.Build.cs, строка 7 · method

```
SequenceRuntimeRecorder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TimeManagement", "SerializedRecorderInterface", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "Engine", } )
```

<a id="sym-23602"></a>

## Serialization

Source/Runtime/Serialization/Serialization.Build.cs, строка 7 · method

```
Serialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Json", "Cbor", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23603"></a>

## SerializedRecorderInterface

Source/Runtime/SerializedRecorderInterface/SerializedRecorderInterface.Build.cs, строка 7 · method

```
SerializedRecorderInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LiveLinkInterface", } )
```

<a id="sym-23604"></a>

## SessionMessages

Source/Runtime/SessionMessages/SessionMessages.Build.cs, строка 7 · method

```
SessionMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-23605"></a>

## SessionServices

Source/Runtime/SessionServices/SessionServices.Build.cs, строка 7 · method

```
SessionServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "EngineMessages", "SessionMessages", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", })
```

<a id="sym-23606"></a>

## SignalProcessing

Source/Runtime/SignalProcessing/SignalProcessing.Build.cs, строка 7 · method

```
SignalProcessing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "MathCore", } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "IntelISPC" } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "libOpus", "UELibSampleRate" )
33 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
36 Вызывает PrivateIncludePathModuleNames.Add("AudioMixerCore")
39 Вызывает PrivateIncludePathModuleNames.Add("Engine")
```

<a id="sym-23607"></a>

## SkeletalMeshDescription

Source/Runtime/SkeletalMeshDescription/SkeletalMeshDescription.Build.cs, строка 7 · method

```
SkeletalMeshDescription(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AnimationCore", // For BoneWeights "Engine", // For GPUSkinPublicDefs.h } )
17 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GeometryCore", "MeshConversion" } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MeshDescription", "StaticMeshDescription" } )
35 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-23608"></a>

## Slate

Source/Runtime/Slate/Slate.Build.cs, строка 7 · method

```
Slate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–78

```
10 Если Target.Platform.IsInGroup(UnrealPlatformGroup.IOS)
12   Записывает в bRequiresPlatformSDK значение true
15 Вызывает PrivateDefinitions.Add("SLATE_MODULE=1")
16 Записывает в SharedPCHHeaderFile значение "Public/SlateSharedPCH.h"
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Json", "SlateCore", "ImageWrapper" })
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", })
32 Если Target.bCompileAgainstApplicationCore
34   Вызывает PublicDependencyModuleNames.Add("ApplicationCore")
37 Если Target.Platform == UnrealTargetPlatform.Win64
39   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "XInput")
41 Иначе
41   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
43     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
46 Если Target.Platform == UnrealTargetPlatform.Mac
48   Вызывает DynamicallyLoadedModuleNames.Add("MacMenu")
52 Если Target.bUsesSlate
54   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Slate/...*.ttf", StagedFileType.UFS)
55   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Slate/...*.png", StagedFileType.UFS)
56   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Slate/...*.svg", StagedFileType.UFS)
57   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Slate/...*.tps", StagedFileType.UFS)
58   Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/SlateDebug/...", StagedFileType.DebugNonUFS)
60   Если Target.Platform == UnrealTargetPlatform.Win64
62     Вызывает RuntimeDependencies.Add("$(EngineDir)/Content/Slate/...*.cur", StagedFileType.NonUFS)
65   Если Target.ProjectFile != null
67     Вызывает RuntimeDependencies.Add("$(ProjectDir)/Content/Slate/...", StagedFileType.UFS)
68     Вызывает RuntimeDependencies.Add("$(ProjectDir)/Content/SlateDebug/...", StagedFileType.DebugNonUFS)
72 Если Target.bBuildDeveloperTools
74   Вызывает DynamicallyLoadedModuleNames.Add("Settings")
77 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(EngineDirectory,"Source/ThirdParty/AHEasing/AHEasing-1.3.2"))
```

<a id="sym-23609"></a>

## SlateBaseRenderer

Source/Runtime/SlateBaseRenderer/SlateBaseRenderer.Build.cs, строка 7 · method

```
SlateBaseRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore" } )
18 Если Target.bCompileAgainstEngine
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" })
```

<a id="sym-23610"></a>

## SlateCore

Source/Runtime/SlateCore/SlateCore.Build.cs, строка 7 · method

```
SlateCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Вызывает StaticAnalyzerDisabledCheckers.Add("core.uninitialized.ArraySubscript")
11 Вызывает PrivateDefinitions.Add("UE_REPORT_SLATE_VECTOR_DEPRECATION=1")
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "InputCore", "Json", "TraceLog", })
23 Вызывает PrivateDependencyModuleNames.AddRange([ "ImageCore", ])
27 Если Target.bCompileAgainstApplicationCore
29   Вызывает PublicDependencyModuleNames.Add("ApplicationCore")
32 Если Target.Type != TargetType.Server
34   Если Target.bCompileFreeType
36     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FreeType2")
37     Вызывает PublicDefinitions.Add("WITH_FREETYPE=1")
40   Иначе
41     Вызывает PublicDefinitions.Add("WITH_FREETYPE=0")
44   Если Target.bCompileICU
46     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ICU")
49   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "HarfBuzz")
50   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Nanosvg")
53 Иначе
54   Вызывает PublicDefinitions.Add("WITH_FREETYPE=0")
55   Вызывает PublicDefinitions.Add("WITH_HARFBUZZ=0")
58 Если Target.Platform == UnrealTargetPlatform.Win64
60   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "XInput")
```

<a id="sym-23611"></a>

## SlateNullRenderer

Source/Runtime/SlateNullRenderer/SlateNullRenderer.Build.cs, строка 7 · method

```
SlateNullRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore" } )
17 Если Target.bCompileAgainstEngine
19   Вызывает PrivateDefinitions.Add("UE_SLATE_NULL_RENDERER_WITH_ENGINE=1")
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RenderCore", "SlateBaseRenderer", "RHI" })
29 Иначе
30   Вызывает PrivateDefinitions.Add("UE_SLATE_NULL_RENDERER_WITH_ENGINE=0")
```

<a id="sym-23612"></a>

## SlateRHIRenderer

Source/Runtime/SlateRHIRenderer/SlateRHIRenderer.Build.cs, строка 7 · method

```
SlateRHIRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateBaseRenderer" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Slate", "SlateCore", "Engine", "RHI", "RenderCore", "Renderer", "ImageCore", "HeadMountedDisplay" } )
```

<a id="sym-23613"></a>

## Sockets

Source/Runtime/Sockets/Sockets.Build.cs, строка 7 · method

```
Sockets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicIncludePathModuleNames.Add("NetCommon")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "NetCommon" })
17 Вызывает PublicDefinitions.Add("SOCKETS_PACKAGE=1")
19 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23614"></a>

## uLangCore

Source/Runtime/Solaris/uLangCore/uLangCore.Build.cs, строка 12 · method

```
uLangCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–89

```
14 Записывает в FPSemantics значение FPSemanticsMode.Precise
15 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
16 Записывает в bRequiresImplementModule значение false
17 Записывает в BinariesSubFolder значение "NotForLicensees"
19 Объявляет — string uLangPlatformName = uLangDefaultPlatformName;
21 Если Target.Platform == UnrealTargetPlatform.Win64
23   Вызывает PublicDefinitions.Add("ULANG_PLATFORM_WINDOWS=1")
24   Записывает в uLangPlatformName значение "Windows"
26 Иначе
26   Если Target.Platform == UnrealTargetPlatform.Mac
28     Вызывает PublicDefinitions.Add("ULANG_PLATFORM_MAC=1")
29     Записывает в uLangPlatformName значение "Mac"
31   Иначе
31     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
33       Вызывает PublicDefinitions.Add("ULANG_PLATFORM_LINUX=1")
34       Записывает в uLangPlatformName значение "Linux"
36     Иначе
36       Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
38         Если Target.Architecture == UnrealArch.IOSSimulator || Target.Architecture == UnrealArch.TVOSSimulator
40           Вызывает PublicDefinitions.Add("ULANG_PLATFORM_IOS_WITH_SIMULATOR=1")
43         Иначе
44           Вызывает PublicDefinitions.Add("ULANG_PLATFORM_IOS_WITH_SIMULATOR=0")
48 Вызывает PublicDefinitions.Add("ULANG_PLATFORM=" + uLangPlatformName)
50 Вызывает PublicDefinitions.Add("ULANG_DO_CHECK=1")
52 Если Target.Configuration == UnrealTargetConfiguration.Shipping
54   Вызывает PublicDefinitions.Add("ULANG_BUILD_SHIPPING=1")
57 Иначе
58   Вызывает PublicDefinitions.Add("ULANG_BUILD_SHIPPING=0")
62 Если Target.LinkType == TargetLinkType.Monolithic
64   Вызывает PublicDefinitions.Add("ULANG_IS_MONOLITHIC=1")
67 Иначе
68   Вызывает PublicDefinitions.Add("ULANG_IS_MONOLITHIC=0")
71 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AutoRTFM", "Core", } )
78 Вызывает PrivateDefinitions.Add("UE_AUTORTFM_DO_NOT_INCLUDE_PLATFORM_H=1")
81 Объявляет — string EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
82 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
84   Вызывает PublicRuntimeLibraryPaths.Add(Path.Combine(EngineDir, "Binaries", Target.Platform.ToString(), "NotForLicensees"))
87 Записывает в CppCompileWarningSettings.SwitchUnhandledEnumeratorWarningLevel значение WarningLevel.Error
88 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23615"></a>

## uLangJSON

Source/Runtime/Solaris/uLangJSON/uLangJSON.Build.cs, строка 8 · method

```
uLangJSON(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в IWYUSupport значение IWYUSupport.None
12 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
13 Записывает в bRequiresImplementModule значение false
14 Записывает в BinariesSubFolder значение "NotForLicensees"
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RapidJSON", "uLangCore", } )
24 Записывает в bDisableAutoRTFMInstrumentation значение true
26 Записывает в CppCompileWarningSettings.SwitchUnhandledEnumeratorWarningLevel значение WarningLevel.Error
27 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23616"></a>

## uLangUE

Source/Runtime/Solaris/uLangUE/uLangUE.Build.cs, строка 7 · method

```
uLangUE( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–21

```
9 Записывает в BinariesSubFolder значение "NotForLicensees"
11 Вызывает PublicDependencyModuleNames.AddRange(new string[]{ "uLangCore", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[]{ "Core", })
19 Записывает в CppCompileWarningSettings.SwitchUnhandledEnumeratorWarningLevel значение WarningLevel.Error
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23617"></a>

## SoundFieldRendering

Source/Runtime/SoundFieldRendering/SoundFieldRendering.Build.cs, строка 7 · method

```
SoundFieldRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "SignalProcessing", "AudioMixer", "AudioExtensions" } )
21 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
24 Вызывает PrivateIncludePathModuleNames.Add("AudioMixerCore")
```

<a id="sym-23618"></a>

## StateStream

Source/Runtime/StateStream/StateStream.Build.cs, строка 7 · method

```
StateStream(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-23619"></a>

## StaticMeshDescription

Source/Runtime/StaticMeshDescription/StaticMeshDescription.Build.cs, строка 7 · method

```
StaticMeshDescription(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MeshDescription" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshUtilitiesCommon", "RawMesh", } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GeometryProcessingInterfaces" } )
35   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GeometryProcessingInterfaces" } )
43 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-23620"></a>

## StorageServerClient

Source/Runtime/StorageServerClient/StorageServerClient.Build.cs, строка 7 · method

```
StorageServerClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Sockets", "CookOnTheFly", "Json", } )
```

<a id="sym-23621"></a>

## StorageServerClientDebug

Source/Runtime/StorageServerClientDebug/StorageServerClientDebug.Build.cs, строка 7 · method

```
StorageServerClientDebug(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // For on-screen debug messages "Sockets", "StorageServerClient", "Json" } )
```

<a id="sym-23622"></a>

## StreamingFile

Source/Runtime/StreamingFile/StreamingFile.Build.cs, строка 7 · method

```
StreamingFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NetworkFile", "Sockets", } )
```

<a id="sym-23623"></a>

## StreamingPauseRendering

Source/Runtime/StreamingPauseRendering/StreamingPauseRendering.Build.cs, строка 7 · method

```
StreamingPauseRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "MoviePlayer", "Slate", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "RenderCore", "CoreUObject", "RHI", "SlateCore", } )
```

<a id="sym-23624"></a>

## StudioTelemetry

Source/Runtime/StudioTelemetry/StudioTelemetry.build.cs, строка 8 · method

```
StudioTelemetry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "HTTP", "BuildSettings", "Analytics", "AnalyticsCSV", "AnalyticsET", "AnalyticsHorde", "AnalyticsLog", "TelemetryUtils" } )
```

<a id="sym-23625"></a>

## SymsLib

Source/Runtime/SymsLib/SymsLib.Build.cs, строка 8 · method

```
SymsLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string LibPathBase = ModuleDirectory + "/lib";
14 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
15 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory + "/syms")
17 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
19   Объявляет — bool bUseDebug = Target.Configuration == UnrealTargetConfiguration.Debug;
20   Объявляет — string Arch = Target.Architecture == UnrealArch.Arm64 ? "ARM64" : "x64";
21   Объявляет — string LibPath = Path.Combine(LibPathBase, Arch, (bUseDebug ? "Debug" : "Release"), "SymsLib.lib");
22   Вызывает PublicAdditionalLibraries.Add(LibPath)
24 Иначе
24   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Unix)
26     Объявляет — bool bUseDebug = Target.Configuration == UnrealTargetConfiguration.Debug;
27     Объявляет — string LibName = bUseDebug ? "libsymsd_fPIC.a" : "libsyms_fPIC.a";
28     Объявляет — string LibPath = Path.Combine(LibPathBase, "Unix", Target.Architecture.LinuxName);
30     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, LibName))
32   Иначе
32     Если Target.Platform == UnrealTargetPlatform.Mac
34       Объявляет — bool bUseDebug = Target.Configuration == UnrealTargetConfiguration.Debug;
35       Объявляет — string LibName = bUseDebug ? "libsymsd.a" : "libsyms.a";
36       Объявляет — string LibPath = Path.Combine(LibPathBase, "Mac");
38       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, LibName))
41 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
```

<a id="sym-23626"></a>

## SynthBenchmark

Source/Runtime/SynthBenchmark/SynthBenchmark.Build.cs, строка 7 · method

```
SynthBenchmark(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "RHI", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore" // ... add private dependencies that you statically link with here ... } )
29 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-23627"></a>

## TextureUtilitiesCommon

Source/Runtime/TextureUtilitiesCommon/TextureUtilitiesCommon.build.cs, строка 7 · method

```
TextureUtilitiesCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", "Engine", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ImageCore", "Slate", "SlateCore", })
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.Add("TextureBuildUtilities")
```

<a id="sym-23628"></a>

## TimeManagement

Source/Runtime/TimeManagement/TimeManagement.Build.cs, строка 7 · method

```
TimeManagement(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "Engine", } )
```

<a id="sym-23629"></a>

## TraceLog

Source/Runtime/TraceLog/TraceLog.Build.cs, строка 9 · method

```
TraceLog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
13 Записывает в bRequiresImplementModule значение false
15 Вызывает PublicIncludePathModuleNames.Add("Core")
17 Если Target.bBuildEditor
19   Записывает в bDisableAutoRTFMInstrumentation значение true
22 Вызывает PrivateDefinitions.Add("SUPPRESS_PER_MODULE_INLINE_FILE")
23 Вызывает PrivateDefinitions.Add("UE_TRACE_SUPPRESS_ASSERT")
25 Если Target.bEnableTraceSecureConnection
27   Вызывает PublicDefinitions.Add("UE_TRACE_ALLOW_SECURE_TRACING=1")
28   Вызывает PrivateDependencyModuleNames.Add("OpenSSL")
31 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
33   Вызывает PrivateDefinitions.Add("_CRT_SECURE_NO_WARNINGS")
```

<a id="sym-23630"></a>

## TypedElementFramework

Source/Runtime/TypedElementFramework/TypedElementFramework.Build.cs, строка 9 · method

```
TypedElementFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Tests"))
16 Вызывает PrivateDependencyModuleNames.AddAll( "SlateCore" )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-23631"></a>

## TypedElementRuntime

Source/Runtime/TypedElementRuntime/TypedElementRuntime.Build.cs, строка 8 · method

```
TypedElementRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TypedElementFramework", } )
```

<a id="sym-23632"></a>

## UEJpegComp

Source/Runtime/UEJpegComp/UEJpegComp.Build.cs, строка 7 · method

```
UEJpegComp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — bool bWithLib = false;
12 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
14   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
15   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uejpeg_w64.lib"))
16   Записывает в bWithLib значение true
18 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.WindowsPlatform.Architecture == UnrealArch.Arm64
20   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
21   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uejpeg_warm64.lib"))
22   Записывает в bWithLib значение true
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Mac
26     Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uejpeg_mac.a"))
28     Записывает в bWithLib значение true
30   Иначе
30     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32       Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib/Unix", Target.Architecture.LinuxName);
33       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uejpeg_linux.a"))
34       Записывает в bWithLib значение true
37 Если bWithLib
39   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Source"))
42 Вызывает PublicDefinitions.Add("WITH_UEJPEG=" + (bWithLib ? '1' : '0'))
```

<a id="sym-23633"></a>

## UELibrary

Source/Runtime/UELibrary/UELibrary.Build.cs, строка 7 · method

```
UELibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "InputCore" })
```

<a id="sym-23634"></a>

## UEWavComp

Source/Runtime/UEWavComp/UEWavComp.Build.cs, строка 7 · method

```
UEWavComp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — bool bWithLib = false;
12 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.WindowsPlatform.Architecture != UnrealArch.Arm64
14   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
15   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uewav_w64.lib"))
16   Записывает в bWithLib значение true
18 Иначе
18   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.WindowsPlatform.Architecture == UnrealArch.Arm64
20     Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
21     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uewav_warm64.lib"))
22     Записывает в bWithLib значение true
24   Иначе
24     Если Target.Platform == UnrealTargetPlatform.Mac
26       Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib");
27       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uewav_mac.a"))
28       Записывает в bWithLib значение true
30     Иначе
30       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32         Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib/Unix", Target.Architecture.LinuxName);
33         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "uewav_linux.a"))
34         Записывает в bWithLib значение true
37 Если bWithLib
39   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Source"))
42 Вызывает PublicDefinitions.Add("WITH_OOWAV=" + (bWithLib ? '1' : '0'))
```

<a id="sym-23635"></a>

## UMG

Source/Runtime/UMG/UMG.Build.cs, строка 7 · method

```
UMG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TraceLog", "CoreUObject", "DeveloperSettings", "Engine", "InputCore", "Slate", "SlateCore", "RenderCore", "Renderer", "RHI", "ApplicationCore" } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "FieldNotification", "HTTP", "MovieScene", "MovieSceneTracks", "PropertyPath", "TimeManagement" } )
37 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SlateRHIRenderer", "ImageWrapper", "TargetPlatform", } )
45 Если Target.Type != TargetType.Server
47   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ImageWrapper", } )
55   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateRHIRenderer", } )
```

<a id="sym-23636"></a>

## UniversalObjectLocator

Source/Runtime/UniversalObjectLocator/UniversalObjectLocator.Build.cs, строка 7 · method

```
UniversalObjectLocator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "HTTP", } )
```

<a id="sym-23637"></a>

## UnixCommonStartup

Source/Runtime/Unix/UnixCommonStartup/UnixCommonStartup.Build.cs, строка 8 · method

```
UnixCommonStartup(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
12 Вызывает PrivateDependencyModuleNames.Add("Projects")
14 Вызывает PrivateDependencyModuleNames.Add("Slate")
17 Если Target.bCompileAgainstEngine
19   Вызывает PublicDependencyModuleNames.Add("Engine")
22 Если Target.Type == TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SourceControl", } )
```

<a id="sym-23638"></a>

## UnrealGame

Source/Runtime/UnrealGame/UnrealGame.Build.cs, строка 7 · method

```
UnrealGame(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.Add("Core")
14 Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
16   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" })
18   Если Target.Platform == UnrealTargetPlatform.IOS
21     Вызывает DynamicallyLoadedModuleNames.Add("IOSAdvertising")
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Android
26     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" })
27     Вызывает DynamicallyLoadedModuleNames.Add("AndroidAdvertising")
```

<a id="sym-23639"></a>

## VectorVM

Source/Runtime/VectorVM/VectorVM.Build.cs, строка 7 · method

```
VectorVM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-23640"></a>

## VerseCompiler

Source/Runtime/VerseCompiler/VerseCompiler.Build.cs, строка 8 · method

```
VerseCompiler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
11 Записывает в bRequiresImplementModule значение false
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "uLangCore", "uLangJSON" } )
33 Записывает в bDisableAutoRTFMInstrumentation значение true
35 Записывает в CppCompileWarningSettings.SwitchUnhandledEnumeratorWarningLevel значение WarningLevel.Error
36 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-23641"></a>

## StageDataCore

Source/Runtime/VirtualProduction/StageDataCore/StageDataCore.build.cs, строка 7 · method

```
StageDataCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-23642"></a>

## VirtualProduction

Source/Runtime/VirtualProduction/VirtualProduction/VirtualProduction.build.cs, строка 7 · method

```
VirtualProduction(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
```

<a id="sym-23643"></a>

## VorbisAudioDecoder

Source/Runtime/VorbisAudioDecoder/Module/VorbisAudioDecoder.Build.cs, строка 7 · method

```
VorbisAudioDecoder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в ShortName значение "VorbisAudioDecoder"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает AddEngineThirdPartyPrivateStaticDependencies( Target, "UEOgg", "Vorbis", "VorbisFile" )
27 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
```

<a id="sym-23644"></a>

## VulkanRHI

Source/Runtime/VulkanRHI/VulkanRHI.Build.cs, строка 10 · method

```
VulkanRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–93

```
12 Записывает в IWYUSupport значение IWYUSupport.None
13 Записывает в bLegalToDistributeObjectCode значение true
14 Записывает в bBuildLocallyWithSNDBS значение false
16 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
18   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "AMD_AGS")
21 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
23   Вызывает PublicDefinitions.Add("VK_USE_PLATFORM_WIN32_KHR=1")
24   Вызывает PublicDefinitions.Add("VK_USE_PLATFORM_WIN32_KHX=1")
26 Иначе
26   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Android)
28     Вызывает PublicDefinitions.Add("VK_USE_PLATFORM_ANDROID_KHR=1")
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "RHI", "RHICore", "RenderCore", "HeadMountedDisplay", "PreLoadScreen", "BuildSettings", "TraceLog", } )
49 Если Target.Platform == UnrealTargetPlatform.Android
51   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Launch" } )
59   Вызывает PublicDefinitions.Add("USE_ANDROID_VULKAN_SWAPPY=1")
60   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Launch", "GoogleGameSDK" } )
69 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
71   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAftermath")
74 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Android || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) || Target.Platform == UnrealTargetPlatform.Mac
77   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
78   Вызывает PublicIncludePathModuleNames.Add("Vulkan")
81 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
83   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
84   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
87   Вызывает RuntimeDependencies.Add(Path.Combine(Unreal.EngineDirectory.ToString(), "Binaries/ThirdParty/Vulkan/Linux/libvulkan.so"), StagedFileType.NonUFS)
90 Иначе
91   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-23645"></a>

## WebBrowser

Source/Runtime/WebBrowser/WebBrowser.Build.cs, строка 8 · method

```
WebBrowser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–119

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "RHI", "InputCore", "Serialization", "HTTP" } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore" } )
33 Если Target.Platform == UnrealTargetPlatform.Android || Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) || Target.Platform == UnrealTargetPlatform.Mac
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "JsonUtilities", "WebBrowserTexture", "Json" } )
47   Если Target.Platform != UnrealTargetPlatform.Mac
49     Вызывает PrivateDependencyModuleNames.Add("Launch")
52   Иначе
53     Вызывает PrivateDependencyModuleNames.Add("RenderCore")
55     Вызывает PublicFrameworks.Add("WebKit")
59   Вызывает PrivateDependencyModuleNames.Add("HTTP")
61   Вызывает CircularlyReferencedDependentModules.Add("WebBrowserTexture")
64 Если Target.bCompileAgainstEngine
66   Если Target.Platform == UnrealTargetPlatform.Win64
68     Вызывает PrivateDependencyModuleNames.Add("RenderCore")
71   Вызывает PrivateDependencyModuleNames.Add("Engine")
74 Если Target.Platform == UnrealTargetPlatform.Android
76   Вызывает PublicSystemLibraries.Add("libjnigraphics")
78   Объявляет — string ModulePath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
79   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(ModulePath, "WebBrowser_UPL.xml"))
82 Если Target.Platform == UnrealTargetPlatform.Win64
84   Вызывает PrivateIncludePathModuleNames.AddRange([ "D3D11RHI", "D3D12RHI" ])
89   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
92 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
96   Вызывает PrivateDependencyModuleNames.Add("CEF3Utils")
97   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "CEF3")
99   Если Target.Type != TargetType.Server
101     Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
103       Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/" + Target.Platform.ToString() + "/EpicWebHelper")
106     Иначе
107       Если Target.Architecture == UnrealArch.Arm64
109         Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/" + Target.Platform.ToString() + "/EpicWebHelperarm64.exe")
112       Иначе
113         Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/" + Target.Platform.ToString() + "/EpicWebHelper.exe")
118 Вызывает PrivateDefinitions.Add("PLATFORM_SPECIFIC_WEB_BROWSER=" + (bPlatformSpecificWebBrowser ? "1" : "0"))
```

<a id="sym-23646"></a>

## WebBrowserTexture

Source/Runtime/WebBrowserTexture/WebBrowserTexture.Build.cs, строка 8 · method

```
WebBrowserTexture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–46

```
12 Если Target.Platform == UnrealTargetPlatform.Android || Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) || Target.Platform == UnrealTargetPlatform.Mac || Target.bBuildEditor == true
18   Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "MediaUtils", } )
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "RHI", "InputCore", "Slate", "SlateCore", "Serialization", "MediaUtils", "RenderCore", "Engine", "WebBrowser" } )
43 Иначе
44   Записывает в PrecompileForTargets значение ModuleRules.PrecompileTargetsType.None
```

<a id="sym-23647"></a>

## WidgetCarousel

Source/Runtime/WidgetCarousel/WidgetCarousel.Build.cs, строка 7 · method

```
WidgetCarousel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Slate", "SlateCore", "CoreUObject" } )
```

<a id="sym-23648"></a>

## AudioMixerWasapi

Source/Runtime/Windows/AudioMixerWasapi/AudioMixerWasapi.Build.cs, строка 7 · method

```
AudioMixerWasapi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Если Target.bCompileAgainstEngine
13   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "AudioPlatformSupportWasapi", "SignalProcessing", "WindowsMMDeviceEnumeration" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioMixer", "AudioMixerCore" } )
33 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
35 Если Target.Platform == UnrealTargetPlatform.Win64
37   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-23649"></a>

## AudioMixerXAudio2

Source/Runtime/Windows/AudioMixerXAudio2/AudioMixerXAudio2.Build.cs, строка 7 · method

```
AudioMixerXAudio2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
11 Если Target.bCompileAgainstEngine
13   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "WindowsMMDeviceEnumeration" } )
21   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile" )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioMixer", "AudioMixerCore" } )
36 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
38 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "XAudio2_9" )
42 Если Target.Platform == UnrealTargetPlatform.Win64
44   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-23650"></a>

## D3D11RHI

Source/Runtime/Windows/D3D11RHI/D3D11RHI.Build.cs, строка 9 · method

```
D3D11RHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–43

```
11 Вызывает PrivateIncludePathModuleNames.AddAll( "Shaders" )
15 Вызывает PrivateDependencyModuleNames.AddAll( "CoreUObject", "Engine", "RHICore", "RenderCore", "TraceLog" )
23 Вызывает PublicIncludePathModuleNames.AddAll( "DX11" )
27 Вызывает PublicDependencyModuleNames.AddAll( "Core", "RHI" )
32 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
34   Вызывает PublicDependencyModuleNames.Add("WindowsD3D")
35   Вызывает PrivateDependencyModuleNames.Add("HeadMountedDisplay")
38 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "AMD_AGS")
39 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
40 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelExtensionsFramework")
41 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAftermath")
42 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAPI")
```

<a id="sym-23651"></a>

## MSGameStorePlatformFeatures

Source/Runtime/Windows/MSGaming/MSGameStorePlatformFeatures/MSGameStorePlatformFeatures.Build.cs, строка 8 · method

```
MSGameStorePlatformFeatures( ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "GRDK", })
17 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "WindowsPlatformFeatures", })
```

<a id="sym-23652"></a>

## WindowsD3D

Source/Runtime/Windows/WindowsD3D/WindowsD3D.Build.cs, строка 7 · method

```
WindowsD3D(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
15 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12", "IntelExtensionsFramework")
```

<a id="sym-23653"></a>

## WindowsPlatformFeatures

Source/Runtime/Windows/WindowsPlatformFeatures/WindowsPlatformFeatures.Build.cs, строка 9 · method

```
WindowsPlatformFeatures(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
13 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(Directory.GetCurrentDirectory(), "./Runtime/AudioMixer/Private"))
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Engine", "AudioMixer", "AVEncoder", "GameplayMediaEncoder", } )
28 Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
29 Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
30 Вызывает PublicDelayLoadDLLs.Add("Mfreadwrite.dll")
```

<a id="sym-23654"></a>

## XmlParser

Source/Runtime/XmlParser/XmlParser.Build.cs, строка 7 · method

```
XmlParser( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
14 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
18 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
19 Вызывает PrivateDefinitions.Add("UE_DEFINE_LEGACY_MATH_CONSTANT_MACRO_NAMES=0")
```

<a id="sym-23655"></a>

## AMD_AGS

Source/ThirdParty/AMD/AMD_AGS/AMD_AGS.Build.cs, строка 9 · method

```
AMD_AGS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Записывает в Type значение ModuleType.External
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64
15   Объявляет — string ThirdPartyDir = Path.Combine(Target.UEThirdPartySourceDirectory, "AMD", "AMD_AGS");
16   Объявляет — string IncludeDir = Path.Combine(ThirdPartyDir, "inc");
17   Объявляет — string LibrariesDir = Path.Combine(ThirdPartyDir, "lib", "VS2017");
19   Объявляет — string LibraryName = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "amd_ags_x64_2017_MDd.lib" : "amd_ags_x64_2017_MD.lib";
23   Вызывает PublicDefinitions.Add("WITH_AMD_AGS=1")
25   Вызывает PublicSystemIncludePaths.Add(IncludeDir)
26   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesDir, LibraryName))
29 Иначе
30   Вызывает PublicDefinitions.Add("WITH_AMD_AGS=0")
```

<a id="sym-23656"></a>

## Amf

Source/ThirdParty/AMD/Amf/Amf.Build.cs, строка 6 · method

```
Amf(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–12

```
8 Записывает в Type значение ModuleType.External
10 Объявляет — string AmfPath = Target.UEThirdPartySourceDirectory + "AMD/Amf/";
11 Вызывает PublicSystemIncludePaths.Add(AmfPath)
```

<a id="sym-23657"></a>

## ArmlibGPUInfo

Source/ThirdParty/ARM/ArmlibGPUInfo/ArmlibGPUInfo.Build.cs, строка 9 · method

```
ArmlibGPUInfo(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-23658"></a>

## AlembicLib

Source/ThirdParty/Alembic/AlembicLib.Build.cs, строка 10 · method

```
AlembicLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–62

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicDependencyModuleNames.Add("Imath")
16 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
18 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "alembic-1.8.9");
20 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
22 Объявляет — string LibPostfix = bDebug ? "_d" : "";
24 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
26   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
32   Объявляет — string StaticLibName = "Alembic" + LibPostfix + ".lib";
34   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
37 Иначе
37   Если Target.Platform == UnrealTargetPlatform.Mac
39     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
44     Объявляет — string StaticLibName = "libAlembic" + LibPostfix + ".a";
46     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
49   Иначе
49     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
51       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
57       Объявляет — string StaticLibName = "libAlembic" + LibPostfix + ".a";
59       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
```

<a id="sym-23659"></a>

## ShouldIncludeMetalShaderConverterForIOS

Source/ThirdParty/Apple/MetalShaderConverter/MetalShaderConverter.build.cs, строка 13 · method

```
ShouldIncludeMetalShaderConverterForIOS(ReadOnlyTargetRules Target)
```

AST · строки 13–58

```
16 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy( ConfigHierarchyType.Engine, DirectoryReference.FromFile(Target.ProjectFile), UnrealTargetPlatform.IOS);
22 Вызывает Ini.GetBool("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "bSupportsMetal", out bool bSupportsMetal)
23 Вызывает Ini.GetBool("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "bSupportsMetalMobileSM5", out bool bSupportsMetalMobileSM5)
24 Вызывает Ini.GetBool("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "bSupportsMetalMobileSM6", out bool bSupportsMetalMobileSM6)
28 Если bSupportsMetal
30   Если Ini.TryGetValue("ShaderPlatformConfig METAL_ES3_1_IOS", "BindlessConfiguration", out string ES31Config) && !string.IsNullOrEmpty(ES31Config) && !ES31Config.Equals("Disabled", StringComparison.OrdinalIgnoreCase)
33     Возвращает true
38 Если bSupportsMetalMobileSM5
40   Если Ini.TryGetValue("ShaderPlatformConfig METAL_SM5_IOS", "BindlessConfiguration", out string SM5Config) && !string.IsNullOrEmpty(SM5Config) && !SM5Config.Equals("Disabled", StringComparison.OrdinalIgnoreCase)
43     Возвращает true
48 Если bSupportsMetalMobileSM6
50   Если Ini.TryGetValue("ShaderPlatformConfig METAL_SM6_IOS", "BindlessConfiguration", out string SM6Config) && !string.IsNullOrEmpty(SM6Config) && !SM6Config.Equals("Disabled", StringComparison.OrdinalIgnoreCase)
53     Возвращает true
57 Возвращает false
```

<a id="sym-23660"></a>

## MetalShaderConverter

Source/ThirdParty/Apple/MetalShaderConverter/MetalShaderConverter.build.cs, строка 60 · method

```
MetalShaderConverter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 60–134

```
62 Записывает в bRequiresPlatformSDK значение true
64 Объявляет — string SourcePath = Path.Combine(Target.UEThirdPartySourceDirectory,"Apple", "MetalShaderConverter");
65 Объявляет — string IncludePath = Path.Combine(SourcePath, "include");
66 Объявляет — string BinariesPath = Path.Combine(Target.UEThirdPartyBinariesDirectory, "Apple", "MetalShaderConverter");
68 Записывает в Type значение ModuleType.External
69 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
71 Вызывает PublicDependencyModuleNames.Add("Core")
73 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.IOS || Target.Platform == UnrealTargetPlatform.TVOS || Target.Platform == UnrealTargetPlatform.VisionOS
78   Записывает в Type значение ModuleType.CPlusPlus
80   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter"))
81   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter_runtime"))
83   Вызывает PublicDependencyModuleNames.Add("MetalCPP")
85   Вызывает PublicWeakFrameworks.Add("Metal")
87   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter_ext"))
88   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "mac"))
90   Вызывает PublicFrameworks.Add("QuartzCore")
92   Если Target.Platform == UnrealTargetPlatform.Mac
94     Объявляет — string DylibPath = Path.Combine(BinariesPath, "Mac", "libmetalirconverter.dylib");
95     Вызывает PublicAdditionalLibraries.Add(DylibPath)
96     Вызывает RuntimeDependencies.Add(DylibPath)
98     Вызывает PublicDefinitions.Add("METAL_USE_METAL_SHADER_CONVERTER=1")
100   Иначе
100     Если Target.Platform == UnrealTargetPlatform.IOS
103       Если ShouldIncludeMetalShaderConverterForIOS(Target)
105         Объявляет — string FrameworkPath = Path.Combine(ModuleDirectory, "../../../../Binaries/ThirdParty/Apple/MetalShaderConverter/IOS/libmetalirconverter.embeddedframework.zip");
108         Вызывает PublicAdditionalFrameworks.Add(new Framework( "libmetalirconverter", FrameworkPath, Framework.FrameworkMode.Copy))
114         Вызывает PublicWeakFrameworks.Add("libmetalirconverter")
116         Вызывает PublicDefinitions.Add("METAL_USE_METAL_SHADER_CONVERTER=1")
122 Если Target.Platform == UnrealTargetPlatform.Win64
124   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter"))
125   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter_runtime"))
126   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "metal_irconverter_ext"))
127   Вызывает PublicAdditionalLibraries.Add(Path.Combine(SourcePath, "lib", "metalirconverter.lib"))
129   Объявляет — string DynamicLibName = "metalirconverter.dll";
130   Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", DynamicLibName), Path.Combine(BinariesPath, "Windows", DynamicLibName))
132   Вызывает PublicDefinitions.Add("METAL_USE_METAL_SHADER_CONVERTER=1")
```

<a id="sym-23661"></a>

## ProResLib

Source/ThirdParty/Apple/ProResLib/ProResLib.Build.cs, строка 8 · method

```
ProResLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–20

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
13 Вызывает PublicSystemIncludePaths.Add(IncPath)
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", "windows");
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "ProRes64_VS2017.lib"))
```

<a id="sym-23662"></a>

## Swift

Source/ThirdParty/Apple/Swift/Swift.Build.cs, строка 8 · method

```
Swift(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string PlatformPath = null;
14 Если Target.Platform == UnrealTargetPlatform.IOS
16   Записывает в PlatformPath значение "iphoneos"
18 Иначе
18   Если Target.Platform == UnrealTargetPlatform.Mac
20     Записывает в PlatformPath значение "macosx"
22   Иначе
22     Если Target.Platform == UnrealTargetPlatform.TVOS
24       Записывает в PlatformPath значение "appletvos"
26     Иначе
26       Если Target.Platform == UnrealTargetPlatform.VisionOS
28         Записывает в PlatformPath значение "xros"
31 Если PlatformPath != null
33   Вызывает PublicSystemLibraryPaths.AddRange( new string[] { GetSwiftStandardLibraryLinkPath(PlatformPath), "/usr/lib/swift" } )
```

<a id="sym-23663"></a>

## GetSwiftStandardLibraryLinkPath

Source/ThirdParty/Apple/Swift/Swift.Build.cs, строка 42 · method

```
GetSwiftStandardLibraryLinkPath(string PlatformPath)
```

AST · строки 42–46

```
44 Объявляет — string XcodeRoot = Utils.RunLocalProcessAndReturnStdOut("/usr/bin/xcode-select", "--print-path");
45 Возвращает $"{XcodeRoot}/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/{PlatformPath}"
```

<a id="sym-23664"></a>

## AtomicQueue

Source/ThirdParty/AtomicQueue/AtomicQueue.Build.cs, строка 8 · method

```
AtomicQueue(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–13

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
```

<a id="sym-23665"></a>

## DNxHR

Source/ThirdParty/AvidDNxHD/DNxHR/DNxHR.Build.cs, строка 8 · method

```
DNxHR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib64");
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "DNxHR.lib"))
20   Объявляет — string DllFileName = "DNxHR.dll";
21   Вызывает PublicDelayLoadDLLs.Add(DllFileName)
22   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/" + DllFileName, Path.Combine(LibPath, DllFileName))
```

<a id="sym-23666"></a>

## DNxMXF

Source/ThirdParty/AvidDNxHD/DNxMXF/DNxMXF.Build.cs, строка 8 · method

```
DNxMXF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib64");
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "DNxMXF-dynamic.lib"))
20   Объявляет — string DllFileName = "DNxMXF-dynamic.dll";
21   Вызывает PublicDelayLoadDLLs.Add(DllFileName)
22   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/" + DllFileName, Path.Combine(LibPath, DllFileName))
```

<a id="sym-23667"></a>

## DNxUncompressed

Source/ThirdParty/AvidDNxHD/DNxUncompressed/DNxUncompressed.Build.cs, строка 8 · method

```
DNxUncompressed(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib64");
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "DNxUncompressedSDK.lib"))
20   Объявляет — string DllFileName = "DNxUncompressedSDK.dll";
21   Вызывает PublicDelayLoadDLLs.Add(DllFileName)
22   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/" + DllFileName, Path.Combine(LibPath, DllFileName))
```

<a id="sym-23668"></a>

## BLAKE3

Source/ThirdParty/BLAKE3/BLAKE3.Build.cs, строка 12 · method

```
BLAKE3(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–44

```
14 Записывает в Type значение ModuleType.External
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "c"))
19 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
21   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture == UnrealArch.Arm64 ? "arm64" : string.Empty, "Release", "BLAKE3.lib"))
23 Иначе
23   Если Target.Platform == UnrealTargetPlatform.Mac
25     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libBLAKE3.a"))
27   Иначе
27     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
29       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libBLAKE3.a"))
31     Иначе
31       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
33         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Android", "ARM64", "Release", "libBLAKE3.a"))
34         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Android", "x64", "Release", "libBLAKE3.a"))
36       Иначе
36         Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
38           Объявляет — string LibDir = (Target.Architecture == UnrealArch.IOSSimulator) ? "Simulator" : "Release";
42           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, PlatformSubdirectoryName, LibDir, "libBLAKE3.a"))
```

<a id="sym-23669"></a>

## Blosc

Source/ThirdParty/Blosc/Blosc.Build.cs, строка 8 · method

```
Blosc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "c-blosc-1.21.0");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
18 Объявляет — string LibPostfix = bDebug ? "_d" : "";
20 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
22   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
28   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libblosc" + LibPostfix + ".lib"))
30 Иначе
30   Если Target.Platform == UnrealTargetPlatform.Mac
32     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
37     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libblosc" + LibPostfix + ".a"))
39   Иначе
39     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
41       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
47       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libblosc" + LibPostfix + ".a"))
```

<a id="sym-23670"></a>

## Boost

Source/ThirdParty/Boost/Boost.Build.cs, строка 9 · method

```
Boost(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–114

```
11 Записывает в Type значение ModuleType.External
13 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "boost-1.88.0");
15 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
17 Объявляет — List<string> BoostLibraries = new List<string> { "atomic", "container", "chrono", "filesystem", "graph", "iostreams", "program_options", "random", "regex", "system", "thread" };
31 Если Target.Platform == UnrealTargetPlatform.Mac || (!Target.Architectures.bIsMultiArch && Target.Architecture.bIsX64)
36   Вызывает BoostLibraries.Add("python311")
39 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
41   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
47   Объявляет — string LibArchPostfix = "x64";
48   Если Target.Architecture == UnrealArch.Arm64
50     Записывает в LibArchPostfix значение "a64"
53   Перебор — foreach (string BoostLibrary in BoostLibraries)
55     Объявляет — string BoostLibName = "boost_" + BoostLibrary + "-mt-" + LibArchPostfix;
56     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, BoostLibName + ".lib"))
58     Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", BoostLibName + ".dll"), Path.Combine(LibDirectory, BoostLibName + ".dll"))
63   Вызывает PublicDefinitions.Add("BOOST_ALL_NO_LIB")
65 Иначе
65   Если Target.Platform == UnrealTargetPlatform.Mac
67     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
72     Перебор — foreach (string BoostLibrary in BoostLibraries)
76       Объявляет — string BoostLibName = "libboost_" + BoostLibrary + "-mt-a64";
77       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, BoostLibName + ".a"))
79       Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", BoostLibName + ".dylib"), Path.Combine(LibDirectory, BoostLibName + ".dylib"))
84   Иначе
84     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
86       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
92       Объявляет — string LibArchPostfix = "x64";
93       Если !Target.Architecture.bIsX64
95         Записывает в LibArchPostfix значение "a64"
98       Перебор — foreach (string BoostLibrary in BoostLibraries)
100         Объявляет — string BoostLibName = "libboost_" + BoostLibrary + "-mt-" + LibArchPostfix;
101         Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, BoostLibName + ".a"))
106         Перебор — foreach (string BoostSharedLibPath in Directory.EnumerateFiles(LibDirectory, BoostLibName + ".so*"))
108           Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", Path.GetFileName(BoostSharedLibPath)), BoostSharedLibPath)
```

<a id="sym-23671"></a>

## CEF3

Source/ThirdParty/CEF3/CEF3.build.cs, строка 11 · method

```
CEF3(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–196

```
14 Объявляет — string CEFVersion = "";
15 Объявляет — string CEFPlatform = "";
16 Объявляет — bool bUseExperimentalVersion = false;
18 Объявляет — string RuntimePlatform = Target.Platform.ToString();
20 Записывает в Type значение ModuleType.External
21 Записывает в IWYUSupport значение IWYUSupport.None
23 Если Target.Platform == UnrealTargetPlatform.Win64
25   Если Target.Architecture == UnrealArch.Arm64
27     Записывает в CEFVersion значение bUseExperimentalVersion ? "147.1.5+g68529a5+chromium-147.0.7727.49" : "128.4.13+ge76af7e+chromium-128.0.6613.138"
28     Записывает в CEFPlatform значение "windowsarm64"
29     Записывает в RuntimePlatform значение "WinArm64"
32   Иначе
33     Записывает в CEFVersion значение bUseExperimentalVersion ? "147.1.5+g68529a5+chromium-147.0.7727.49" : "128.4.13+ge76af7e+chromium-128.0.6613.138+v2"
34     Записывает в CEFPlatform значение "windows64"
37 Иначе
37   Если Target.Platform == UnrealTargetPlatform.Mac
39     Записывает в CEFVersion значение "128.4.13+ge76af7e+chromium-128.0.6613.138"
41     Записывает в CEFPlatform значение "macos_universal"
43   Иначе
43     Если Target.Platform == UnrealTargetPlatform.Linux
45       Записывает в CEFVersion значение bUseExperimentalVersion ? "147.1.5+g68529a5+chromium-147.0.7727.49" : "128.4.13+ge76af7e+chromium-128.0.6613.138"
46       Записывает в CEFPlatform значение "linux64"
49 Если CEFPlatform.Length > 0 && CEFVersion.Length > 0 && Target.bCompileCEF3
51   Объявляет — string PlatformPath = Path.Combine(Target.UEThirdPartySourceDirectory, "CEF3", "cef_binary_" + CEFVersion + "_" + CEFPlatform);
53   Вызывает PublicSystemIncludePaths.Add(PlatformPath)
55   Объявляет — string LibraryPath = Path.Combine(PlatformPath, "Release");
56   Объявляет — string RuntimePath = Path.Combine(Target.UEThirdPartyBinariesDirectory, "CEF3", RuntimePlatform, CEFVersion);
58   Вызывает PublicDefinitions.Add(System.String.Format("CEF3_USE_EXPERIMENTAL_VERSION={0}", bUseExperimentalVersion ? "1" : "0"))
60   Если Target.Platform == UnrealTargetPlatform.Win64
62     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libcef.lib"))
65     Объявляет — string VSVersionFolderName = "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
66     Если Target.WindowsPlatform.Compiler.IsClang()
68       Обновляет VSVersionFolderName операцией += с "_ClangCL"
70     Объявляет — string WrapperLibraryPath = Path.Combine(PlatformPath, VSVersionFolderName, "libcef_dll_wrapper");
72     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
74       Обновляет WrapperLibraryPath операцией += с "/Debug"
77     Иначе
78       Обновляет WrapperLibraryPath операцией += с "/Release"
81     Вызывает PublicAdditionalLibraries.Add(Path.Combine(WrapperLibraryPath, "libcef_dll_wrapper.lib"))
83     Объявляет — List<string> Dlls = new List<string>();
84     Вызывает Dlls.Add("chrome_elf.dll")
85     Вызывает Dlls.Add("d3dcompiler_47.dll")
86     Вызывает Dlls.Add("libcef.dll")
87     Вызывает Dlls.Add("libEGL.dll")
88     Вызывает Dlls.Add("libGLESv2.dll")
89     Вызывает Dlls.Add("dxcompiler.dll")
90     Вызывает Dlls.Add("dxil.dll")
91     Вызывает Dlls.Add("vk_swiftshader.dll")
92     Вызывает Dlls.Add("vulkan-1.dll")
94     Вызывает PublicDelayLoadDLLs.AddRange(Dlls)
97     Перебор — foreach (string Dll in Dlls)
99       Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, Dll))
103     Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "icudtl.dat"))
106     Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "chrome_100_percent.pak"))
107     Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "chrome_200_percent.pak"))
108     Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "resources.pak"))
111     Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "v8_context_snapshot.bin"))
112     Если !bUseExperimentalVersion
114       Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "snapshot_blob.bin"))
118     Перебор — foreach (string FilePath in Directory.EnumerateFiles(Path.Combine(RuntimePath, "Resources"), "*", SearchOption.AllDirectories))
120       Вызывает RuntimeDependencies.Add(FilePath)
123   Иначе
123     Если Target.Platform == UnrealTargetPlatform.Mac
125       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libcef_dll_wrapper.a"))
127       Объявляет — DirectoryReference FrameworkLocation = DirectoryReference.Combine(new DirectoryReference(RuntimePath), "Chromium Embedded Framework.framework");
130       Если Target.LinkType == TargetLinkType.Modular || AppleExports.CreatingAppOnWindows(Target.ProjectFile)
133         Перебор — foreach (string FilePath in Directory.EnumerateFiles(FrameworkLocation.FullName, "*", SearchOption.AllDirectories))
135           Вызывает RuntimeDependencies.Add(FilePath)
140       Иначе
141         Объявляет — FileReference ZipFile = new FileReference(FrameworkLocation.FullName + ".zip");
143         Объявляет — string FrameworkPath = ZipFile.MakeRelativeTo(new DirectoryReference(ModuleDirectory));
145         Вызывает PublicAdditionalFrameworks.Add( new Framework("Chromium Embedded Framework", FrameworkPath, Framework.FrameworkMode.Copy, null) )
151     Иначе
151       Если Target.Platform == UnrealTargetPlatform.Linux
154         Вызывает PublicAdditionalLibraries.Add(Path.Combine(RuntimePath, "libcef.so"))
155         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libcef_dll_wrapper.a"))
157         Вызывает PrivateRuntimeLibraryPaths.Add(RuntimePath)
159         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "libcef.so"))
160         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "libEGL.so"))
161         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "libGLESv2.so"))
162         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "chrome-sandbox"))
163         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "libvk_swiftshader.so"))
168         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "icudtl.dat"))
171         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "chrome_100_percent.pak"))
172         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "chrome_200_percent.pak"))
173         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "resources.pak"))
174         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "vk_swiftshader_icd.json"))
177         Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "v8_context_snapshot.bin"))
178         Если !bUseExperimentalVersion
180           Вызывает RuntimeDependencies.Add(Path.Combine(RuntimePath, "snapshot_blob.bin"))
184         Объявляет — List<string> AdditionalDirs = new List<string>();
185         Вызывает AdditionalDirs.Add("Resources")
187         Перебор — foreach (string DirName in AdditionalDirs)
189           Перебор — foreach (string FilePath in Directory.EnumerateFiles(Path.Combine(RuntimePath, DirName), "*", SearchOption.AllDirectories))
191             Вызывает RuntimeDependencies.Add(FilePath)
```

<a id="sym-23672"></a>

## WITH_CATCH2

Source/ThirdParty/Catch2/Catch2.build.cs, строка 3 · macro

```
WITH_CATCH2
```

Реализация для этой записи пока не установлена.

<a id="sym-23673"></a>

## OverrideCatch2Version

Source/ThirdParty/Catch2/Catch2.build.cs, строка 34 · method

```
OverrideCatch2Version(string WithVersion)
```

AST · строки 34–37

```
36 Записывает в Version значение WithVersion
```

<a id="sym-23674"></a>

## IsPlatformExtension

Source/ThirdParty/Catch2/Catch2.build.cs, строка 55 · method

```
IsPlatformExtension()
```

AST · строки 55–60

```
57 Возвращает !(Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) || Target.Platform == UnrealTargetPlatform.Android || Target.Platform == UnrealTargetPlatform.IOS)
```

<a id="sym-23675"></a>

## Catch2

Source/ThirdParty/Catch2/Catch2.build.cs, строка 137 · method

```
Catch2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 137–145

```
139 Записывает в Type значение ModuleType.External
141 Объявляет — string RelativeLibPath = Path.Combine(RelativeBaseLibPath, IsDebugConfig ? "debug" : "release", LibName);
143 Вызывает PublicAdditionalLibraries.Add(Path.Combine(Catch2Root, Version, "lib", RelativeLibPath))
144 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Unreal.EngineDirectory.FullName, "Source", "ThirdParty", "Catch2", Version, "src"))
```

<a id="sym-23676"></a>

## Catch2Extras

Source/ThirdParty/Catch2/Catch2Extras.Build.cs, строка 9 · method

```
Catch2Extras(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–21

```
11 Записывает в Type значение ModuleType.External
13 Ветка препроцессора — #if WITH_CATCH2
14   Объявляет — string Catch2Version = Catch2.Catch2Version;
15   Ветка препроцессора — #else
16     Объявляет — string Catch2Version = "v3.11.0";
20 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Unreal.EngineDirectory.FullName, "Source", "ThirdParty", "Catch2", Catch2Version, "extras"))
```

<a id="sym-23677"></a>

## ConcurrencyVisualizer

Source/ThirdParty/ConcurrencyVisualizer/ConcurrencyVisualizer.Build.cs, строка 9 · method

```
ConcurrencyVisualizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
11 Записывает в Type значение ModuleType.External
15 Объявляет — bool UseDebug = Target.bDebugBuildsActuallyUseDebugCRT == true && Target.Configuration == UnrealTargetConfiguration.Debug;
18 Объявляет — string LibName = UseDebug ? "ConcurrencyVisualizerNullDebug.lib" : "ConcurrencyVisualizerNull.lib";
20 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Configuration != UnrealTargetConfiguration.Shipping
22   Объявляет — string VisualStudioInstallation = Target.WindowsPlatform.IDEDir;
23   Если !string.IsNullOrEmpty(VisualStudioInstallation) && Directory.Exists(VisualStudioInstallation)
25     Объявляет — string SubFolderName = @"Common7\IDE\Extensions\rf2nfg00.o0t\SDK\Native\Inc";
26     Объявляет — string IncludeDirectory = Path.Combine(VisualStudioInstallation, SubFolderName);
28     Если File.Exists(Path.Combine(IncludeDirectory, "cvmarkers.h"))
31       Записывает в LibName значение UseDebug ? "ConcurrencyVisualizerDebug.lib" : "ConcurrencyVisualizer.lib"
36 Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", Target.Architecture.WindowsLibDir, LibName))
```

<a id="sym-23678"></a>

## Detours

Source/ThirdParty/Detours/Detours.Build.cs, строка 9 · method

```
Detours(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Записывает в Type значение ModuleType.External
14 Объявляет — UnrealArch DetoursArch = Target.Architecture;
15 Если DetoursArch == UnrealArch.Arm64ec
17   Записывает в DetoursArch значение UnrealArch.X64
20 Объявляет — string VcRootDir = $"{DetoursArch}-windows-static{(Target.bUseStaticCRT ? string.Empty : "-md")}";
21 Объявляет — string PkgDir = $"detours_{DetoursArch}-windows-static{(Target.bUseStaticCRT ? string.Empty : "-md")}";
23 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Windows", VcRootDir, PkgDir, "include"))
25 Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Windows", VcRootDir, PkgDir, "lib", "detours.lib"))
```

<a id="sym-23679"></a>

## DiaSdk

Source/ThirdParty/DiaSdk/DiaSdk.Build.cs, строка 9 · method

```
DiaSdk(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–31

```
11 Записывает в Type значение ModuleType.External
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Microsoft)
15   Объявляет — string DiaSdkDir = Target.WindowsPlatform.DiaSdkDir ?? throw new System.Exception("Unable to find DIA SDK directory");
16   Объявляет — string Arch = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "amd64";
17   Объявляет — string RuntimeArchDir = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : String.Empty;
18   Вызывает PublicDefinitions.Add("WITH_DIASDK=1")
19   Вызывает PublicSystemIncludePaths.Add(Path.Combine(DiaSdkDir, "include"))
20   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DiaSdkDir, "lib", Arch, "diaguids.lib"))
21   Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", RuntimeArchDir, "msdia140.dll"), Path.Combine(DiaSdkDir, "bin", Arch, "msdia140.dll"))
23   Ветка препроцессора — #if UE_5_5_OR_LATER // retain compatibility with separate test/dev projects
24     Записывает в ExtraRootPath значение ("DiaSdk", DiaSdkDir)
28 Иначе
29   Вызывает PublicDefinitions.Add("WITH_DIASDK=0")
```

<a id="sym-23680"></a>

## DirectML

Source/ThirdParty/DirectML/DirectML.Build.cs, строка 9 · method

```
DirectML(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–44

```
11 Записывает в Type значение ModuleType.External
14 Если Target.Platform != UnrealTargetPlatform.Win64
16   Завершает вызов без значения
19 Объявляет — string PlatformDir = Target.Platform.ToString();
20 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
22   Записывает в PlatformDir значение "WinArm64"
24 Объявляет — string BinDirPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "bin", PlatformDir));
26 Объявляет — string LibFileName = "DirectML";
27 Объявляет — string LibSubDir = "DML" + $"/{Target.Architecture.WindowsLibDir}/";
28 Объявляет — string DllFileName = LibFileName + ".dll";
29 Объявляет — string DbgDllFileName = LibFileName + ".Debug.dll";
31 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "include"))
32 Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", PlatformDir, LibFileName + ".lib"))
34 Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", LibSubDir, DllFileName), Path.Combine(BinDirPath, DllFileName))
35 Вызывает PublicDelayLoadDLLs.Add(DllFileName)
37 Вызывает PublicDefinitions.Add("DIRECTML_PATH=" + LibSubDir)
39 Если Target.Type == TargetType.Editor
41   Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", LibSubDir, DbgDllFileName), Path.Combine(BinDirPath, DbgDllFileName))
42   Вызывает PublicDelayLoadDLLs.Add(DbgDllFileName)
```

<a id="sym-23681"></a>

## DirectShow

Source/ThirdParty/DirectShow/DirectShow.Build.cs, строка 8 · method

```
DirectShow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Объявляет — string DirectShowLibPath = Target.UEThirdPartySourceDirectory + "DirectShow/DirectShow-1.0.0/Lib/Win64/vs" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
18   Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
20     Записывает в DirectShowLibPath значение Path.Combine(DirectShowLibPath, Target.Architecture.WindowsLibDir)
23   Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "DirectShow/DirectShow-1.0.0/src/Public")
25   Объявляет — string LibraryName = "DirectShow";
26   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
28     Обновляет LibraryName операцией += с "d"
30   Обновляет LibraryName операцией += с "_64.lib"
31   Вызывает PublicAdditionalLibraries.Add(DirectShowLibPath + "/" + LibraryName)
```

<a id="sym-23682"></a>

## FindPlatformSubDir

Source/ThirdParty/EOSSDK/EOSSDK.Build.cs, строка 67 · method

```
FindPlatformSubDir(string ParentDir)
```

AST · строки 67–104

```
69 Объявляет — string PlatformDir = Path.Combine(ParentDir, EOSSDKPlatformName);
71 Если bHasMultiplePlatformSDKBuilds
73   Объявляет — List<string> AvailableBuilds = Directory.GetDirectories(PlatformDir).ToList();
74   Записывает в AvailableBuilds значение AvailableBuilds.Where(x => Directory.EnumerateFiles(x, "*").Any()).ToList()
75   Объявляет — string IdealBuildDir = AvailableBuilds.FirstOrDefault(Elem => Elem.Split("\\").Last().StartsWith(EOSSDKIdealPlatformSDKVersion));
76   Если Directory.Exists(IdealBuildDir)
78     Вызывает Log.TraceVerboseOnce("Found EOSSDK for platform SDK \"{0}\" at \"{1}\".", EOSSDKIdealPlatformSDKVersion, IdealBuildDir)
79     Возвращает IdealBuildDir
82   Иначе
84     Объявляет — Comparison<string> AscendingOrder = (x, y) => int.Parse(x.Split("\\").Last().Split(".").First()).CompareTo(int.Parse(y.Split("\\").Last().Split(".").First()));
85     Вызывает AvailableBuilds.Sort(AscendingOrder)
88     Объявляет — string LatestBuildDir = AvailableBuilds.Last();
89     Объявляет — string LatestBuildSDKVersion = LatestBuildDir.Split("\\").Last();
90     Вызывает Log.TraceWarningOnce("Unable to find EOSSDK for platform SDK \"{0}\" in directory \"{1}\" (available builds: [{2}]), falling back on EOSSDK for platform SDK \"{3}\".", EOSSDKIdealPlatformSDKVersion, ParentDir, string.Join(", ", AvailableBuilds.Select(elem => elem.Split("\\").Last())), LatestBuildSDKVersion)
96     Возвращает LatestBuildDir
99 Иначе
99   Если Directory.Exists(PlatformDir)
101     Возвращает PlatformDir
103 Возвращает ParentDir
```

<a id="sym-23683"></a>

## KittModuleName

Source/ThirdParty/EOSSDK/EOSSDK.Build.cs, строка 216 · method

```
KittModuleName(string BaseName, string ConfigName)
```

AST · строки 216–219

```
218 Возвращает String.Format("{0}-{1}-{2}", BaseName, EOSSDKPlatformName, KittTargetConfiguration)
```

<a id="sym-23684"></a>

## KittModuleExtension

Source/ThirdParty/EOSSDK/EOSSDK.Build.cs, строка 221 · method

```
KittModuleExtension()
```

AST · строки 221–224

```
223 Выбрасывает исключение — throw new Exception("KITT is not supported on this platform: " + Target.Platform.ToString());
```

<a id="sym-23685"></a>

## AddKITTRuntimeDependency

Source/ThirdParty/EOSSDK/EOSSDK.Build.cs, строка 226 · method

```
AddKITTRuntimeDependency(string BaseName, string ConfigName)
```

AST · строки 226–234

```
230 Объявляет — string KittModule = KittModuleName(BaseName, ConfigName) + KittModuleExtension();
231 Объявляет — string KittModuleSource = Path.Combine(SDKBinariesDir, KittModule);
232 Объявляет — string KittModuleTarget = Path.Combine(EngineBinariesDir, KittModule);
233 Вызывает RuntimeDependencies.Add(KittModuleTarget, KittModuleSource, StagedFileType.NonUFS)
```

<a id="sym-23686"></a>

## EOSSDK

Source/ThirdParty/EOSSDK/EOSSDK.Build.cs, строка 236 · method

```
EOSSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 236–326

```
238 Записывает в Type значение ModuleType.External
240 Объявляет — bool bIsMonolithic = Target.LinkType == TargetLinkType.Monolithic;
241 Объявляет — bool bIsMergedModulesClient = Target.bMergeModules && Target.Type == TargetType.Client;
242 Объявляет — bool bIsUniqueBuildEnv = Target.BuildEnvironment == TargetBuildEnvironment.Unique;
245 Записывает в bEnableLink значение !((bIsMonolithic || bIsMergedModulesClient) && HasProjectBinary)
248 Объявляет — bool bEnableStage = bEnableLink && !(bIsUniqueBuildEnv && HasProjectBinary);
250 Вызывает PublicDefinitions.Add("WITH_EOS_SDK=1")
251 Вызывает PublicSystemIncludePaths.Add(SDKIncludesDir)
253 Вызывает PublicDefinitions.Add(String.Format("EOSSDK_RUNTIME_LOAD_REQUIRED={0}", bRequiresRuntimeLoad ? 1 : 0))
254 Вызывает PublicDefinitions.Add(String.Format("EOSSDK_RUNTIME_LIBRARY_NAME=\"{0}\"", RuntimeLibraryFileName))
256 Если bHasPlatformBaseFile
258   Вызывает PublicSystemIncludePaths.Add(Path.Combine(SDKIncludesDir, EOSSDKPlatformName))
259   Вызывает PublicDefinitions.Add(string.Format("EOS_PLATFORM_BASE_FILE_NAME=\"eos_{0}_base.h\"", EOSSDKPlatformName))
262 Если Target.Platform == UnrealTargetPlatform.Android
264   Вызывает PublicSystemIncludePaths.Add(Path.Combine(SDKIncludesDir, "Android"))
266   Если bEnableLink
268     Вызывает PublicAdditionalLibraries.Add(Path.Combine(SDKBinariesDir, "static-stdc++", "libs", "arm64-v8a", RuntimeLibraryFileName))
269     Вызывает PublicAdditionalLibraries.Add(Path.Combine(SDKBinariesDir, "static-stdc++", "libs", "x86_64", RuntimeLibraryFileName))
271     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
272     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "EOSSDK_UPL.xml"))
275 Иначе
275   Если Target.Platform == UnrealTargetPlatform.IOS
277     Если bEnableLink
279       Вызывает PublicAdditionalFrameworks.Add(new Framework("EOSSDK", SDKBinariesDir, "", true))
282   Иначе
282     Если Target.Platform == UnrealTargetPlatform.Mac
284       Если bEnableLink
286         Объявляет — string DylibPath = Path.Combine(Target.UEThirdPartyBinariesDirectory, "EOSSDK", "Mac", RuntimeLibraryFileName);
287         Вызывает PublicDelayLoadDLLs.Add(DylibPath)
288         Вызывает RuntimeDependencies.Add(DylibPath)
292     Иначе
293       Если bEnableLink
295         Вызывает PublicAdditionalLibraries.Add(Path.Combine(SDKBinariesDir, LibraryLinkName))
297         Если Target.Platform == UnrealTargetPlatform.Linux && bIsMonolithic
302           Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", RuntimeLibraryFileName), Path.Combine(SDKBinariesDir, RuntimeLibraryFileName))
305         Иначе
306           Вызывает RuntimeDependencies.Add(Path.Combine(EngineBinariesDir, RuntimeLibraryFileName), Path.Combine(SDKBinariesDir, RuntimeLibraryFileName))
309           Вызывает PublicRuntimeLibraryPaths.Add(EngineBinariesDir)
312         Если bRequiresRuntimeLoad
314           Вызывает PublicDelayLoadDLLs.Add(RuntimeLibraryFileName)
319 Если bIncludeKITT && bEnableStage
321   Вызывает AddKITTRuntimeDependency("kitt", KittTargetConfiguration)
322   Вызывает AddKITTRuntimeDependency("kitt_support", KittTargetConfiguration)
323   Вызывает AddKITTRuntimeDependency("kitt_webkit", KittTargetConfiguration)
324   Вызывает AddKITTRuntimeDependency("kitt_data_eos", KittTargetConfiguration)
```

<a id="sym-23687"></a>

## Eigen

Source/ThirdParty/Eigen/Eigen.Build.cs, строка 8 · method

```
Eigen(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
13 Вызывает PublicSystemIncludePaths.Add(Path.Join(ModuleDirectory, "Eigen"))
14 Вызывает PublicDefinitions.Add("EIGEN_MPL2_ONLY")
15 Вызывает PublicDefinitions.Add("EIGEN_USE_THREADS")
16 Вызывает PublicDefinitions.Add("EIGEN_HAS_C99_MATH")
17 Вызывает PublicDefinitions.Add("EIGEN_HAS_CONSTEXPR")
18 Вызывает PublicDefinitions.Add("EIGEN_HAS_VARIADIC_TEMPLATES")
19 Вызывает PublicDefinitions.Add("EIGEN_HAS_CXX11_MATH")
20 Вызывает PublicDefinitions.Add("EIGEN_HAS_CXX11_ATOMIC")
21 Вызывает PublicDefinitions.Add("EIGEN_STRONG_INLINE=inline")
22 Вызывает PublicDefinitions.Add("EIGEN_UE_OVERRIDE_ALLOCATORS=1")
24 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Off
25 Записывает в bDisableStaticAnalysis значение true
```

<a id="sym-23688"></a>

## Expat

Source/ThirdParty/Expat/Expat.Build.cs, строка 19 · method

```
Expat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 19–63

```
21 Записывает в Type значение ModuleType.External
23 Вызывает PublicSystemIncludePaths.Add(ExpatIncludePath)
25 Если Target.Platform == UnrealTargetPlatform.Android
27   Объявляет — string LibraryPath = Path.Combine(ExpatPackagePath, "Android", ConfigName);
28   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "arm64", "libexpat.a"))
29   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "x64", "libexpat.a"))
31 Иначе
31   Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
33     Вызывает PublicAdditionalLibraries.Add(Path.Combine(PlatformModuleDirectory, ExpatVersion, PlatformSubdirectoryName, ConfigName, "libexpat.a"))
35   Иначе
35     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
37       Объявляет — string LibraryPath = Path.Combine(ExpatPackagePath, "Win64", "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName());
39       Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
41         Записывает в LibraryPath значение Path.Combine(LibraryPath, Target.Architecture.WindowsLibDir)
44       Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
46         Записывает в LibraryPath значение Path.Combine(LibraryPath, "Debug")
47         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libexpatdMD.lib"))
50       Иначе
51         Записывает в LibraryPath значение Path.Combine(LibraryPath, "Release")
52         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libexpatMD.lib"))
55     Иначе
55       Если Target.Platform == UnrealTargetPlatform.Mac
57         Вызывает PublicAdditionalLibraries.Add(Path.Combine(ExpatPackagePath, Target.Platform.ToString(), ConfigName, "libexpat.a"))
59       Иначе
59         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
61           Вызывает PublicAdditionalLibraries.Add(Path.Combine(ExpatPackagePath, "Unix/" + Target.Architecture.LinuxName, ConfigName, "libexpat.a"))
```

<a id="sym-23689"></a>

## FAISS

Source/ThirdParty/FAISS/FAISS.Build.cs, строка 8 · method

```
FAISS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–63

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "faiss-1.13.2");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
21 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "omp_stub"))
23 Объявляет — string LibPostfix = bDebug ? "_d" : "";
25 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
27   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
33   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "faiss" + LibPostfix + ".lib"))
36   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenBLAS")
38 Иначе
38   Если Target.Platform == UnrealTargetPlatform.Mac
40     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
45     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libfaiss" + LibPostfix + ".a"))
48     Вызывает PublicFrameworks.Add("Accelerate")
50   Иначе
50     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
52       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
58       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libfaiss" + LibPostfix + ".a"))
61       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenBLAS")
```

<a id="sym-23690"></a>

## FBX

Source/ThirdParty/FBX/FBX.Build.cs, строка 8 · method

```
FBX(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–102

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string FBXSDKDir = Target.UEThirdPartySourceDirectory + "FBX/2020.2/";
13 Вызывает PublicSystemIncludePaths.AddRange( new string[] { FBXSDKDir + "include", FBXSDKDir + "include/fbxsdk", } )
20 Объявляет — string FBXDLLDir = Target.UEThirdPartyBinariesDirectory + "FBX/2020.2/";
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Объявляет — string FBxLibPath, FBxDllPath, FBxDllDependencyPath;
25   Если Target.Architecture == UnrealArch.Arm64
27     Записывает в FBxLibPath значение FBXSDKDir + "lib/vs2019/"
28     Записывает в FBxDllPath значение FBXDLLDir + "Win64/arm64/libfbxsdk.dll"
29     Обновляет FBxLibPath операцией += с "arm64/release/"
30     Записывает в FBxDllDependencyPath значение "$(TargetOutputDir)/arm64/libfbxsdk.dll"
33   Иначе
34     Записывает в FBxLibPath значение FBXSDKDir + "lib/vs2017/"
35     Записывает в FBxDllPath значение FBXDLLDir + "Win64/libfbxsdk.dll"
36     Обновляет FBxLibPath операцией += с "x64/release/"
37     Записывает в FBxDllDependencyPath значение "$(TargetOutputDir)/libfbxsdk.dll"
42   Если Target.LinkType != TargetLinkType.Monolithic || (Target.WindowsPlatform.Compiler.IsClang() && Target.bIsBuildingConsoleApplication)
44     Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "libfbxsdk.lib")
47     Вызывает PublicDefinitions.Add("FBXSDK_SHARED")
49     Вызывает RuntimeDependencies.Add(FBxDllDependencyPath, FBxDllPath)
52   Иначе
53     Если Target.bUseStaticCRT
55       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "libfbxsdk-mt.lib")
56       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "libxml2-mt.lib")
57       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "zlib-mt.lib")
60     Иначе
61       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "libfbxsdk-md.lib")
62       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "libxml2-md.lib")
63       Вызывает PublicAdditionalLibraries.Add(FBxLibPath + "zlib-md.lib")
67 Иначе
67   Если Target.Platform == UnrealTargetPlatform.Mac
69     Объявляет — string FBxDllPath = FBXDLLDir + "Mac/libfbxsdk.dylib";
70     Вызывает PublicAdditionalLibraries.Add(FBxDllPath)
71     Вызывает RuntimeDependencies.Add(FBxDllPath)
73   Иначе
73     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
75       Объявляет — string FBxDllPath = FBXDLLDir + "Linux/" + Target.Architecture.LinuxName + "/";
76       Если !Target.bIsEngineInstalled && !Directory.Exists(FBxDllPath)
78         Объявляет — string Err = string.Format("FBX SDK not found in {0}", FBxDllPath);
79         Вызывает System.Console.WriteLine(Err)
80         Выбрасывает исключение — throw new BuildException(Err);
83       Вызывает PublicDefinitions.Add("FBXSDK_SHARED")
85       Вызывает PublicRuntimeLibraryPaths.Add(FBxDllPath)
86       Вызывает PublicAdditionalLibraries.Add(FBxDllPath + "libfbxsdk.so")
87       Вызывает RuntimeDependencies.Add(FBxDllPath + "libfbxsdk.so")
91       Вызывает PublicDefinitions.Add("FBXSDK_COMPILER_CLANG")
94       Вызывает PublicSystemLibraries.Add("stdc++")
96       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "libxml2", "zlib" })
```

<a id="sym-23691"></a>

## Facebook

Source/ThirdParty/Facebook/Facebook.Build.cs, строка 8 · method

```
Facebook(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–67

```
10 Записывает в Type значение ModuleType.External
13 Если Target.Platform == UnrealTargetPlatform.IOS
15   Записывает в bEnableObjCAutomaticReferenceCounting значение true
17   Вызывает PrivateDependencyModuleNames.Add("Swift")
19   Вызывает PublicWeakFrameworks.Add("AuthenticationServices")
20   Вызывает PublicWeakFrameworks.Add("SafariServices")
21   Вызывает PublicWeakFrameworks.Add("Accelerate")
24   Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBAEMKit", $"IOS/FacebookSDK/FBAEMKit.xcframework.zip", Framework.FrameworkMode.LinkAndCopy ) )
32   Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBSDKCoreKit_Basics", $"IOS/FacebookSDK/FBSDKCoreKit_Basics.xcframework.zip", Framework.FrameworkMode.LinkAndCopy ) )
41   Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBSDKCoreKit", $"IOS/FacebookSDK/FBSDKCoreKit.xcframework.zip", Framework.FrameworkMode.LinkAndCopy ) )
50   Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBSDKLoginKit", "IOS/FacebookSDK/FBSDKLoginKit.xcframework.zip", Framework.FrameworkMode.LinkAndCopy ) )
59   Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBSDKShareKit", "IOS/FacebookSDK/FBSDKShareKit.xcframework.zip", Framework.FrameworkMode.LinkAndCopy ) )
```

<a id="sym-23692"></a>

## ForsythTriOptimizer

Source/ThirdParty/ForsythTriOO/ForsythTriOptimizer.Build.cs, строка 7 · method

```
ForsythTriOptimizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string ForsythTriOptimizerPath = Target.UEThirdPartySourceDirectory + "ForsythTriOO/";
12 Вызывает PublicSystemIncludePaths.Add(ForsythTriOptimizerPath + "Src")
14 Объявляет — string ForsythTriOptimizerLibPath = ForsythTriOptimizerPath + "Lib/";
16 Если Target.Platform == UnrealTargetPlatform.Win64
18   Обновляет ForsythTriOptimizerLibPath операцией += с "Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName()
19   Если Target.Architecture == UnrealArch.Arm64
21     Обновляет ForsythTriOptimizerLibPath операцией += с "/arm64"
24   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
26     Вызывает PublicAdditionalLibraries.Add(ForsythTriOptimizerLibPath + "/ForsythTriOptimizerD_64.lib")
29   Иначе
30     Вызывает PublicAdditionalLibraries.Add(ForsythTriOptimizerLibPath + "/ForsythTriOptimizer_64.lib")
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Mac
35     Объявляет — string Postfix = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "d" : "";
36     Вызывает PublicAdditionalLibraries.Add(ForsythTriOptimizerLibPath + "Mac/libForsythTriOptimizer" + Postfix + ".a")
38   Иначе
38     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
40       Объявляет — string Postfix = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "d" : "";
41       Вызывает PublicAdditionalLibraries.Add(ForsythTriOptimizerLibPath + "Linux/" + Target.Architecture.LinuxName + "/libForsythTriOptimizer" + Postfix + ".a")
```

<a id="sym-23693"></a>

## FreeImage

Source/ThirdParty/FreeImage/FreeImage.Build.cs, строка 7 · method

```
FreeImage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–68

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "FreeImage-3.18.0", "Dist"))
13 Объявляет — string BinaryLibraryFolder = Path.Combine(Target.UEThirdPartyBinariesDirectory, "FreeImage", Target.Platform.ToString());
14 Объявляет — string LibraryFileName = "";
15 Объявляет — bool bWithFreeImage = false;
16 Если Target.Platform == UnrealTargetPlatform.Win64
18   Записывает в LibraryFileName значение "FreeImage.dll"
19   Если Target.Architecture == UnrealArch.Arm64
21     Записывает в BinaryLibraryFolder значение Path.Combine(BinaryLibraryFolder, "arm64")
23   Объявляет — string DynLibPath = Path.Combine(BinaryLibraryFolder, LibraryFileName);
25   Объявляет — string LibArchPath = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64";
26   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", LibArchPath);
27   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "FreeImage.lib"))
29   Вызывает PublicDelayLoadDLLs.Add(LibraryFileName)
30   Вызывает RuntimeDependencies.Add(DynLibPath)
31   Записывает в bWithFreeImage значение true
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Linux
35     Записывает в LibraryFileName значение "libfreeimage-3.18.0.so"
36     Объявляет — string DynLibPath = Path.Combine(BinaryLibraryFolder, LibraryFileName);
38     Вызывает PublicRuntimeLibraryPaths.Add(BinaryLibraryFolder)
39     Вызывает PublicAdditionalLibraries.Add(DynLibPath)
41     Вызывает PublicDelayLoadDLLs.Add(LibraryFileName)
42     Вызывает RuntimeDependencies.Add(DynLibPath)
44     Если Target.LinkType != TargetLinkType.Monolithic
46       Вызывает PublicSystemLibraries.Add("stdc++")
49     Записывает в bWithFreeImage значение true
51   Иначе
51     Если Target.Platform == UnrealTargetPlatform.Mac
53       Записывает в LibraryFileName значение "libfreeimage-3.18.0.dylib"
54       Объявляет — string DynLibPath = Path.Combine(BinaryLibraryFolder, LibraryFileName);
56       Вызывает PublicDelayLoadDLLs.Add(DynLibPath)
57       Вызывает RuntimeDependencies.Add(DynLibPath)
59       Вызывает PublicSystemLibraries.Add("stdc++")
60       Записывает в bWithFreeImage значение true
63 Вызывает PublicDefinitions.Add("WITH_FREEIMAGE_LIB=" + (bWithFreeImage ? '1' : '0'))
64 Если LibraryFileName != ""
66   Вызывает PublicDefinitions.Add("FREEIMAGE_LIB_FILENAME=\"" + LibraryFileName + "\"")
```

<a id="sym-23694"></a>

## FreeType2

Source/ThirdParty/FreeType2/FreeType2.Build.cs, строка 56 · method

```
FreeType2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 56–130

```
58 Записывает в Type значение ModuleType.External
60 Вызывает PublicDefinitions.Add("WITH_FREETYPE=1")
62 Вызывает PublicSystemIncludePaths.Add(FreeType2IncPath)
64 Объявляет — string LibPath;
67 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
68 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UElibPNG")
70 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
72   Записывает в LibPath значение Path.Combine(FreeType2LibPath, "Win64")
74   Записывает в LibPath значение Path.Combine(LibPath, Target.Architecture.WindowsLibDir)
75   Записывает в LibPath значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine(LibPath, "Debug", "freetyped.lib") : Path.Combine(LibPath, "Release", "freetype.lib")
80   Вызывает PublicAdditionalLibraries.Add(LibPath)
82 Иначе
82   Если Target.Platform == UnrealTargetPlatform.Mac
84     Записывает в LibPath значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine("Debug", "libfreetyped.a") : Path.Combine("Release", "libfreetype.a")
88     Вызывает PublicAdditionalLibraries.Add(Path.Combine(FreeType2LibPath, "Mac", LibPath))
90   Иначе
90     Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
92       Объявляет — bool bUseDebug = Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT;
93       Объявляет — string LibName = bUseDebug ? "libfreetyped.a" : "libfreetype.a";
94       Объявляет — string LibDir = bUseDebug ? "Debug" : "Release";
95       Если Target.Architecture == UnrealArch.IOSSimulator || Target.Architecture == UnrealArch.TVOSSimulator
97         Записывает в LibDir значение Path.Combine("Simulator", LibDir)
100       Записывает в LibPath значение Path.Combine(LibDir, LibName)
102       Вызывает PublicAdditionalLibraries.Add(Path.Combine(FreeType2LibPath, PlatformSubdirectoryName, LibPath))
104     Иначе
104       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
106         Записывает в LibPath значение Path.Combine(FreeType2LibPath, "Android")
107         Объявляет — string LibName = Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine("Debug", "libfreetyped.a") : Path.Combine("Release", "libfreetype.a");
112         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "ARM64", LibName))
113         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "x64", LibName))
115       Иначе
115         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
117           Если Target.Type == TargetType.Server
119             Объявляет — string Err = string.Format("{0} dedicated server is made to depend on {1}. We want to avoid this, please correct module dependencies.", Target.Platform.ToString(), this.ToString());
120             Вызывает System.Console.WriteLine(Err)
121             Выбрасывает исключение — throw new BuildException(Err);
124           Записывает в LibPath значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine("Debug", "libfreetyped.a") : Path.Combine("Release", "libfreetype.a")
128           Вызывает PublicAdditionalLibraries.Add(Path.Combine(FreeType2LibPath, "Unix", Target.Architecture.LinuxName, LibPath))
```

<a id="sym-23695"></a>

## GKlib

Source/ThirdParty/GKlib/GKlib.Build.cs, строка 13 · method

```
GKlib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–31

```
15 Записывает в Type значение ModuleType.External
17 Вызывает PublicSystemIncludePaths.Add(VersionPath)
19 Если Target.Platform == UnrealTargetPlatform.Win64
21   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, BuildConfig, "GKlib.lib"))
23 Иначе
23   Если Target.Platform == UnrealTargetPlatform.Mac
25     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", BuildConfig, "libGKlib.a"))
27   Иначе
27     Если Target.Platform == UnrealTargetPlatform.Linux
29       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Linux", Target.Architecture.LinuxName, BuildConfig, "libGKlib.a"))
```

<a id="sym-23696"></a>

## GoogleARCoreSDK

Source/ThirdParty/GoogleARCore/GoogleARCoreSDK.build.cs, строка 8 · method

```
GoogleARCoreSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string ARCoreSDKDir = Target.UEThirdPartySourceDirectory + "GoogleARCore/";
13 Вызывает PublicSystemIncludePaths.AddRange( new string[] { ARCoreSDKDir + "include/", } )
19 Объявляет — string ARCoreSDKBaseLibPath = ARCoreSDKDir + "lib/";
20 Если Target.Platform == UnrealTargetPlatform.Android
22   Вызывает PublicAdditionalLibraries.Add(ARCoreSDKBaseLibPath + "arm64-v8a/libarcore_sdk_c.so")
23   Вызывает PublicAdditionalLibraries.Add(ARCoreSDKBaseLibPath + "x86_64/libarcore_sdk_c.so")
25 Иначе
25   Если Target.Platform == UnrealTargetPlatform.IOS
27     Объявляет — string ARCoreSDKiOSLibPath = ARCoreSDKBaseLibPath + "ios/";
28     Вызывает PublicAdditionalLibraries.Add(ARCoreSDKiOSLibPath + "libGTMSessionFetcher.a")
29     Вызывает PublicAdditionalLibraries.Add(ARCoreSDKiOSLibPath + "libGoogleToolboxForMac.a")
30     Вызывает PublicAdditionalLibraries.Add(ARCoreSDKiOSLibPath + "libProtobuf.a")
32     Вызывает PublicSystemLibraries.Add("c++")
33     Вызывает PublicSystemLibraries.Add("sqlite3")
34     Вызывает PublicSystemLibraries.Add("z")
36     Вызывает PublicFrameworks.Add("ARKit")
37     Вызывает PublicFrameworks.Add("AVFoundation")
38     Вызывает PublicFrameworks.Add("CoreGraphics")
39     Вызывает PublicFrameworks.Add("CoreImage")
40     Вызывает PublicFrameworks.Add("CoreMotion")
41     Вызывает PublicFrameworks.Add("CoreMedia")
42     Вызывает PublicFrameworks.Add("CoreVideo")
43     Вызывает PublicFrameworks.Add("Foundation")
44     Вызывает PublicFrameworks.Add("ImageIO")
45     Вызывает PublicFrameworks.Add("QuartzCore")
46     Вызывает PublicFrameworks.Add("Security")
47     Вызывает PublicFrameworks.Add("UIKit")
48     Вызывает PublicFrameworks.Add("VideoToolbox")
50     Вызывает PublicAdditionalFrameworks.Add(new Framework("ARCoreCloudAnchors", "lib/ios/ARCoreCloudAnchors.embeddedframework.zip", "ARCoreCloudAnchors.framework/Resources/ARCoreResources.bundle"))
```

<a id="sym-23697"></a>

## GoogleGameSDK

Source/ThirdParty/GoogleGameSDK/GoogleGameSDK.Build.cs, строка 9 · method

```
GoogleGameSDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–39

```
11 Записывает в Type значение ModuleType.External
12 Объявляет — string GoogleGameSDKBasePath = Target.UEThirdPartySourceDirectory + "GoogleGameSDK/gamesdk";
14 Если Target.Platform == UnrealTargetPlatform.Android
16   Объявляет — string GoogleGameSDKLibPath = GoogleGameSDKBasePath + "/libs";
17   Если Target.Configuration == UnrealTargetConfiguration.Debug
19     Записывает в GoogleGameSDKLibPath значение GoogleGameSDKLibPath + "/debug"
22   Иначе
23     Записывает в GoogleGameSDKLibPath значение GoogleGameSDKLibPath + "/release"
25   Объявляет — string Arm64GameSDKPath = GoogleGameSDKLibPath + "/arm64-v8a/";
26   Объявляет — string x86_64GameSDKPath = GoogleGameSDKLibPath + "/x86_64/";
28   Объявляет — string StaticLibName = "libswappy_static.a";
30   Объявляет — bool UseStaticLib = false;
31   Если UseStaticLib
33     Вызывает PublicAdditionalLibraries.Add(Arm64GameSDKPath + StaticLibName)
34     Вызывает PublicAdditionalLibraries.Add(x86_64GameSDKPath + StaticLibName)
37   Вызывает PublicSystemIncludePaths.Add(GoogleGameSDKBasePath + "/include")
```

<a id="sym-23698"></a>

## GoogleOboe

Source/ThirdParty/GoogleOboe/GoogleOboe.Build.cs, строка 8 · method

```
GoogleOboe(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
17 Записывает в Type значение ModuleType.CPlusPlus
21 Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "GoogleOboe/Public")
22 Вызывает PublicDefinitions.Add("WITH_GOOGLEOBOE=1")
```

<a id="sym-23699"></a>

## GoogleTest

Source/ThirdParty/GoogleTest/GoogleTest.Build.cs, строка 8 · method

```
GoogleTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–118

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string RootPath = Target.UEThirdPartySourceDirectory + "GoogleTest/";
13 Объявляет — string DefaultConfiguration = "MinSizeRel";
16 Вызывает PublicSystemIncludePaths.Add(RootPath + "include/")
19 Объявляет — string PartialLibraryPath = "lib/" + Target.Platform.ToString() + "/";
20 Объявляет — string LibraryPath = RootPath;
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Обновляет PartialLibraryPath операцией += с "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName()
26   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
28     Обновляет PartialLibraryPath операцией += с "/Debug"
31   Иначе
32     Обновляет PartialLibraryPath операцией += с "/" + DefaultConfiguration
35   Если Target.Architecture == UnrealArch.Arm64
37     Обновляет PartialLibraryPath операцией += с "/ARM64"
45   Обновляет PartialLibraryPath операцией += с "/"
46   Обновляет LibraryPath операцией += с PartialLibraryPath
64   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "gtest.lib")
65   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "gmock.lib")
66   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "gmock_main.lib")
69 Иначе
69   Если Target.Platform == UnrealTargetPlatform.Mac
71     Если Target.LinkType == TargetLinkType.Monolithic
73       Обновляет PartialLibraryPath операцией += с DefaultConfiguration + "/"
74       Обновляет LibraryPath операцией += с PartialLibraryPath
76       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgtest.a")
77       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgmock.a")
78       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgmock_main.a")
81     Иначе
82       Обновляет PartialLibraryPath операцией += с DefaultConfiguration + "_Shared/"
83       Обновляет LibraryPath операцией += с PartialLibraryPath
85       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgmock_main.dylib")
88   Иначе
88     Если Target.Platform == UnrealTargetPlatform.Linux
90       Если Target.LinkType == TargetLinkType.Monolithic
92         Обновляет PartialLibraryPath операцией += с DefaultConfiguration + "/"
93         Обновляет LibraryPath операцией += с PartialLibraryPath
94         Обновляет LibraryPath операцией += с Target.Architecture.LinuxName + "/"
97       Иначе
98         Обновляет PartialLibraryPath операцией += с DefaultConfiguration + "_fPIC/"
99         Обновляет LibraryPath операцией += с PartialLibraryPath
100         Обновляет LibraryPath операцией += с Target.Architecture.LinuxName + "/"
103       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgtest.a")
104       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgmock.a")
105       Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libgmock_main.a")
109 Вызывает PublicDefinitions.Add("WITH_GOOGLE_MOCK=1")
110 Вызывает PublicDefinitions.Add("WITH_GOOGLE_TEST=1")
112 Вызывает PublicDefinitions.Add("GTEST_HAS_POSIX_RE=0")
114 Если Target.LinkType != TargetLinkType.Monolithic
```

<a id="sym-23700"></a>

## GuidelinesSupportLibrary

Source/ThirdParty/GuidelinesSupportLibrary/GuidelinesSupportLibrary.Build.cs, строка 8 · method

```
GuidelinesSupportLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Записывает в Type значение ModuleType.External
15 Объявляет — string GuidelinesSupportLibraryVersionDir = "GSL-1144";
17 Объявляет — string GuidelinesSupportLibraryPath = Path.Combine(Target.UEThirdPartySourceDirectory, "GuidelinesSupportLibrary", GuidelinesSupportLibraryVersionDir);
18 Объявляет — string GuidelinesSupportLibraryIncludePath = Path.Combine(GuidelinesSupportLibraryPath, "include");
20 Вызывает PublicSystemIncludePaths.Add(GuidelinesSupportLibraryIncludePath)
21 Вызывает PublicDefinitions.Add("GSL_NO_IOSTREAMS")
```

<a id="sym-23701"></a>

## HAPLib

Source/ThirdParty/HAPMedia/HAPLib/HAPLib.Build.cs, строка 8 · method

```
HAPLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64";
18   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", ArchPath);
19   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "HAP.lib"))
21 Иначе
21   Если Target.Platform == UnrealTargetPlatform.Mac
23     Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
24     Вызывает PublicSystemIncludePaths.Add(IncPath)
26     Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib/Mac");
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libHAP.a"))
```

<a id="sym-23702"></a>

## SnappyLib

Source/ThirdParty/HAPMedia/SnappyLib/SnappyLib.Build.cs, строка 8 · method

```
SnappyLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64";
18   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", ArchPath);
19   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "snappy.lib"))
21 Иначе
21   Если Target.Platform == UnrealTargetPlatform.Mac
23     Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
24     Вызывает PublicSystemIncludePaths.Add(IncPath)
26     Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib/Mac");
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libsnappy.a"))
```

<a id="sym-23703"></a>

## HarfBuzz

Source/ThirdParty/HarfBuzz/HarfBuzz.Build.cs, строка 85 · method

```
HarfBuzz(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 85–178

```
87 Записывает в Type значение ModuleType.External
90 Если !Target.bCompileFreeType || !Target.bCompileICU
92   Вызывает PublicDefinitions.Add("WITH_HARFBUZZ=0")
93   Завершает вызов без значения
96 Если HarfBuzzVersion == "harfbuzz-2.4.0"
98   Вызывает PublicDefinitions.Add("WITH_HARFBUZZ_V24=1")
99   Вызывает PublicDefinitions.Add("WITH_HARFBUZZ=1")
102 Иначе
103   Вызывает PublicDefinitions.Add("WITH_HARFBUZZ=0")
105 Объявляет — string HarfBuzzPlatform = Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) ? "Win64" : Target.Platform.ToString();
106 Объявляет — string HarfBuzzLibPath = Path.Combine(LibHarfBuzzRootPath, HarfBuzzPlatform);
107 Объявляет — string BuildTypeFolderName = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release" /*"RelWithDebInfo"*/;
110 Объявляет — string LibPath;
113 Вызывает PublicSystemIncludePaths.Add(IncHarfBuzzRootPath)
116 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
118   Если UseICU78Libs
121     Записывает в LibPath значение Path.Combine(HarfBuzzLibPath, Target.Architecture.WindowsLibDir)
124   Иначе
126     Записывает в LibPath значение Path.Combine(HarfBuzzLibPath, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName())
128     Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
130       Записывает в LibPath значение Path.Combine(LibPath, Target.Architecture.WindowsLibDir)
134   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, BuildTypeFolderName, "harfbuzz.lib"))
136 Иначе
136   Если Target.Platform == UnrealTargetPlatform.Mac
138     Записывает в LibPath значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? "libharfbuzzd.a" : "libharfbuzz.a"
141     Вызывает PublicAdditionalLibraries.Add(Path.Combine(HarfBuzzLibPath, LibPath))
143   Иначе
143     Если Target.Platform == UnrealTargetPlatform.IOS
145       Если Target.Architecture == UnrealArch.IOSSimulator
147         Записывает в BuildTypeFolderName значение "Simulator"
149       Вызывает PublicAdditionalLibraries.Add(Path.Combine(HarfBuzzLibPath, BuildTypeFolderName, "libharfbuzz.a"))
151     Иначе
151       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
154         Записывает в LibPath значение Path.Combine(BuildTypeFolderName, "libharfbuzz.a")
155         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibHarfBuzzRootPath, "Android", "ARM64", LibPath))
156         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibHarfBuzzRootPath, "Android", "x64", LibPath))
158       Иначе
158         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
160           Если Target.Type == TargetType.Server
162             Объявляет — string Err = string.Format("{0} dedicated server is made to depend on {1}. We want to avoid this, please correct module dependencies.", Target.Platform.ToString(), this.ToString());
163             Вызывает System.Console.WriteLine(Err)
164             Выбрасывает исключение — throw new BuildException(Err);
167           Если UseICU78Libs
170             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibHarfBuzzRootPath, "Unix", Target.Architecture.LinuxName, BuildTypeFolderName, "libharfbuzz.a"))
173           Иначе
174             Записывает в LibPath значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? "libharfbuzzd_fPIC.a" : "libharfbuzz_fPIC.a"
175             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibHarfBuzzRootPath, "Unix", Target.Architecture.LinuxName, LibPath))
```

<a id="sym-23704"></a>

## ICU

Source/ThirdParty/ICU/ICU.Build.cs, строка 103 · method

```
ICU(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 103–208

```
105 Записывает в Type значение ModuleType.External
109 Объявляет — bool bNeedsDlls = false;
112 Если ICUVersion == ICU64VersionString
114   Вызывает PublicDefinitions.Add("WITH_ICU_V64=1")
116 Иначе
116   Если ICUVersion == ICU78VersionString
118     Вызывает PublicDefinitions.Add("WITH_ICU_V78=1")
122 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ICUIncRootPath, ICUVersion, "include"))
125 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
127   Объявляет — string LibraryPath;
128   Если ICUVersion == ICU78VersionString
130     Если Target.WindowsPlatform.Compiler.IsClang()
132       Записывает в LibraryPath значение Path.Combine(ICULibPath, "Clang")
135     Иначе
136       Записывает в LibraryPath значение Path.Combine(ICULibPath, Target.Architecture.WindowsLibDir)
140   Иначе
141     Записывает в LibraryPath значение Path.Combine(ICULibPath, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName())
143     Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
145       Записывает в LibraryPath значение Path.Combine(LibraryPath, Target.Architecture.WindowsLibDir)
147     Иначе
147       Если Target.WindowsPlatform.Compiler.IsClang()
149         Записывает в LibraryPath значение Path.Combine(ICULibPath, "Clang")
152   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, UseDebugLibs ? "Debug" : "Release", "icu.lib"))
154 Иначе
154   Если Target.Platform == UnrealTargetPlatform.Mac
156     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, UseDebugLibs ? "libicud.a" : "libicu.a"))
158   Иначе
158     Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
160       Если Target.Architecture != UnrealArch.IOSSimulator
162         Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, UseDebugLibs ? "Debug" : "Release", "libicu.a"))
165       Иначе
166         Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, "Simulator", "libicu.a"))
169     Иначе
169       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
171         Объявляет — string ICULibName = "libicu.a";
172         Объявляет — string ICULibFolder = UseDebugLibs ? "Debug" : "Release";
175         Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, "ARM64", ICULibFolder, ICULibName))
176         Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, "x64", ICULibFolder, ICULibName))
178       Иначе
178         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
180           Если ICUVersion == ICU78VersionString
183             Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, Target.Architecture.LinuxName, UseDebugLibs ? "Debug" : "Release", "libicu.a"))
186           Иначе
187             Объявляет — string ICULibName = UseDebugLibs ? "libicud_fPIC.a" : "libicu_fPIC.a";
188             Вызывает PublicAdditionalLibraries.Add(Path.Combine(ICULibPath, Target.Architecture.LinuxName, ICULibName))
193 Если bNeedsDlls
195   Вызывает PublicDefinitions.Add("NEEDS_ICU_DLLS=1")
198 Иначе
199   Вызывает PublicDefinitions.Add("NEEDS_ICU_DLLS=0")
200   Вызывает PublicDefinitions.Add("U_STATIC_IMPLEMENTATION")
204 Вызывает PublicDefinitions.Add("U_USING_ICU_NAMESPACE=0")
205 Вызывает PublicDefinitions.Add("UNISTR_FROM_CHAR_EXPLICIT=explicit")
206 Вызывает PublicDefinitions.Add("UNISTR_FROM_STRING_EXPLICIT=explicit")
207 Вызывает PublicDefinitions.Add("UCONFIG_NO_TRANSLITERATION=1")
```

<a id="sym-23705"></a>

## Imath

Source/ThirdParty/Imath/Imath.Build.cs, строка 8 · method

```
Imath(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–62

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "Imath-3.2.2");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
20 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include", "Imath"))
22 Объявляет — string LibPostfix = bDebug ? "_d" : "";
24 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
26   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
32   Объявляет — string StaticLibName = "Imath-3_2" + LibPostfix + ".lib";
34   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
37 Иначе
37   Если Target.Platform == UnrealTargetPlatform.Mac
39     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
44     Объявляет — string StaticLibName = "libImath-3_2" + LibPostfix + ".a";
46     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
49   Иначе
49     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
51       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
57       Объявляет — string StaticLibName = "libImath-3_2" + LibPostfix + ".a";
59       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
```

<a id="sym-23706"></a>

## Embree

Source/ThirdParty/Intel/Embree/Embree.Build.cs, строка 9 · method

```
Embree(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–120

```
11 Записывает в Type значение ModuleType.External
13 Вызывает PublicDependencyModuleNames.Add("IntelTBB")
15 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
17 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "embree-4.3.3");
19 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
21 Объявляет — string LibPostfix = bDebug ? "_d" : "";
23 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
25   Объявляет — string PlatformDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir);
30   Объявляет — string ArchDirectory = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
31   Объявляет — string BinDirectory = Path.Combine(PlatformDirectory, "bin");
32   Объявляет — string LibDirectory = Path.Combine(PlatformDirectory, "lib");
34   Вызывает PublicSystemLibraryPaths.Add(LibDirectory)
36   Объявляет — string EmbreeDllName = "embree4" + LibPostfix + ".dll";
37   Объявляет — string EmbreeLibName = "embree4" + LibPostfix + ".lib";
39   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, EmbreeLibName))
42   Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", ArchDirectory, EmbreeDllName), Path.Combine(BinDirectory, EmbreeDllName))
46   Вызывает PublicDelayLoadDLLs.Add(EmbreeDllName)
48   Вызывает PublicDefinitions.Add("USE_EMBREE=1")
49   Вызывает PublicDefinitions.Add("USE_EMBREE_MAJOR_VERSION=4")
51 Иначе
51   Если Target.Platform == UnrealTargetPlatform.Mac
53     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
58     Объявляет — List<string> EmbreeLibraries = new List<string> { "embree4" + LibPostfix, "embree4" + LibPostfix + ".4", "embree4" + LibPostfix + ".4.3.3" };
64     Перебор — foreach (string EmbreeLibrary in EmbreeLibraries)
66       Объявляет — string EmbreeLibName = "lib" + EmbreeLibrary + ".dylib";
68       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, EmbreeLibName))
71       Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", EmbreeLibName), Path.Combine(LibDirectory, EmbreeLibName))
76     Вызывает PublicDefinitions.Add("USE_EMBREE=1")
77     Вызывает PublicDefinitions.Add("USE_EMBREE_MAJOR_VERSION=4")
79   Иначе
79     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
81       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
87       Объявляет — List<string> EmbreeLibraries = new List<string> { "embree4" + LibPostfix + ".so", "embree4" + LibPostfix + ".so.4", "embree4" + LibPostfix + ".so.4.3.3" };
93       Перебор — foreach (string EmbreeLibrary in EmbreeLibraries)
95         Объявляет — string EmbreeLibName = "lib" + EmbreeLibrary;
102         Если EmbreeLibName.EndsWith(".so")
104           Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, EmbreeLibName))
108         Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", EmbreeLibName), Path.Combine(LibDirectory, EmbreeLibName))
113       Вызывает PublicDefinitions.Add("USE_EMBREE=1")
114       Вызывает PublicDefinitions.Add("USE_EMBREE_MAJOR_VERSION=4")
117     Иначе
118       Вызывает PublicDefinitions.Add("USE_EMBREE=0")
```

<a id="sym-23707"></a>

## IntelExtensionsFramework

Source/ThirdParty/Intel/ExtensionsFramework/IntelExtensionsFramework.Build.cs, строка 9 · method

```
IntelExtensionsFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Записывает в Type значение ModuleType.External
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64
15   Объявляет — string ThirdPartyDir = Path.Combine(Target.UEThirdPartySourceDirectory, "Intel", "ExtensionsFramework");
16   Объявляет — string IncludeDir = ThirdPartyDir;
17   Объявляет — string LibrariesDir = ThirdPartyDir;
20   Вызывает PublicDefinitions.Add("INTEL_EXTENSIONS=1")
21   Вызывает PublicDefinitions.Add("INTEL_GPU_CRASH_DUMPS=1")
22   Вызывает PublicDefinitions.Add("INTEL_BREADCRUMBS_USE_BREADCRUMB_PTRS=1")
24   Вызывает PublicSystemIncludePaths.Add(IncludeDir)
25   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesDir, "igdext64.lib"))
28 Иначе
29   Вызывает PublicDefinitions.Add("INTEL_EXTENSIONS=0")
30   Вызывает PublicDefinitions.Add("INTEL_GPU_CRASH_DUMPS=0")
31   Вызывает PublicDefinitions.Add("INTEL_BREADCRUMBS_USE_BREADCRUMB_PTRS=0")
```

<a id="sym-23708"></a>

## IntelISPC

Source/ThirdParty/Intel/ISPC/IntelISPC.Build.cs, строка 7 · method

```
IntelISPC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–12

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicDefinitions.Add($"INTEL_ISPC={(Target.bCompileISPC ? 1 : 0)}")
```

<a id="sym-23709"></a>

## IntelISPCTexComp

Source/ThirdParty/Intel/ISPCTexComp/IntelISPCTexComp.Build.cs, строка 7 · method

```
IntelISPCTexComp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string SourcePath = Target.UEThirdPartySourceDirectory + "Intel/ISPCTexComp/ISPCTextureCompressor-14d998c/";
12 Объявляет — string IncludesPath = SourcePath + "ispc_texcomp/";
13 Объявляет — string BinaryFolder = Target.UEThirdPartyBinariesDirectory + "Intel/ISPCTexComp/";
14 Вызывает PublicSystemIncludePaths.Add(IncludesPath)
17 Объявляет — bool bUseDebugBuild = false;
19 Если Target.Platform == UnrealTargetPlatform.Win64
21   Объявляет — string LibArchPath = (Target.Architecture == UnrealArch.Arm64) ? "arm64/" : "x64/";
22   Объявляет — string DLLArchPrefix = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64-" : "Win64-";
24   Объявляет — string configName = bUseDebugBuild ? "Debug" : "Release";
25   Объявляет — string LibraryPath = SourcePath + "ISPC Texture Compressor/" + LibArchPath + configName + "/";
26   Объявляет — string DLLFolder = BinaryFolder + DLLArchPrefix + configName;
27   Объявляет — string DLLFilePath = DLLFolder + "/ispc_texcomp.dll";
28   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "ispc_texcomp.lib")
29   Вызывает PublicDelayLoadDLLs.Add("ispc_texcomp.dll")
30   Вызывает RuntimeDependencies.Add(DLLFilePath)
32 Иначе
32   Если Target.Platform == UnrealTargetPlatform.Mac
34     Объявляет — string BinaryLibraryFolder = BinaryFolder + "Mac64-Release";
35     Объявляет — string LibraryFilePath = BinaryLibraryFolder + "/libispc_texcomp.dylib";
36     Вызывает PublicAdditionalLibraries.Add(LibraryFilePath)
37     Вызывает PublicDelayLoadDLLs.Add(LibraryFilePath)
38     Вызывает RuntimeDependencies.Add(LibraryFilePath)
40   Иначе
40     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture == UnrealArch.X64
42       Объявляет — string BinaryLibraryFolder = BinaryFolder + "Linux64-Release";
43       Вызывает PrivateRuntimeLibraryPaths.Add(BinaryLibraryFolder)
44       Объявляет — string LibraryFilePath = BinaryLibraryFolder + "/libispc_texcomp.so";
45       Вызывает PublicAdditionalLibraries.Add(LibraryFilePath)
46       Вызывает PublicDelayLoadDLLs.Add("libispc_texcomp.so")
47       Вызывает RuntimeDependencies.Add(LibraryFilePath)
```

<a id="sym-23710"></a>

## IntelOIDN

Source/ThirdParty/Intel/OIDN/IntelOIDN.Build.cs, строка 7 · method

```
IntelOIDN(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в Type значение ModuleType.External
11 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64
13   Вызывает PublicDependencyModuleNames.Add("IntelTBB")
15   Объявляет — string SDKDir = Target.UEThirdPartySourceDirectory + "Intel/OIDN/";
17   Вызывает PublicSystemIncludePaths.Add(SDKDir + "include/")
18   Вызывает PublicSystemLibraryPaths.Add(SDKDir + "lib/")
19   Вызывает PublicAdditionalLibraries.Add(SDKDir + "lib/OpenImageDenoise.lib")
20   Вызывает PublicAdditionalLibraries.Add(SDKDir + "lib/OpenImageDenoise_core.lib")
21   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/OpenImageDenoise.dll" , SDKDir + "bin/OpenImageDenoise.dll")
22   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/OpenImageDenoise_core.dll" , SDKDir + "bin/OpenImageDenoise_core.dll")
23   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/OpenImageDenoise_device_cpu.dll", SDKDir + "bin/OpenImageDenoise_device_cpu.dll")
25   Вызывает PublicDelayLoadDLLs.Add("OpenImageDenoise.dll")
26   Вызывает PublicDelayLoadDLLs.Add("OpenImageDenoise_core.dll")
27   Вызывает PublicDelayLoadDLLs.Add("OpenImageDenoise_device_cpu.dll")
28   Вызывает PublicDefinitions.Add("WITH_INTELOIDN=1")
31 Иначе
32   Вызывает PublicDefinitions.Add("WITH_INTELOIDN=0")
```

<a id="sym-23711"></a>

## IntelTBB

Source/ThirdParty/Intel/TBB/IntelTBB.Build.cs, строка 9 · method

```
IntelTBB(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–141

```
11 Записывает в Type значение ModuleType.External
13 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
15 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "oneTBB-2022.3.0");
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
19 Объявляет — string LibPostfix = bDebug ? "_debug" : "";
21 Если bDebug
23   Вызывает PublicDefinitions.Add("TBB_USE_DEBUG=1")
26 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
28   Объявляет — string PlatformDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir);
33   Объявляет — string BinDirectory = Path.Combine(PlatformDirectory, "bin");
34   Объявляет — string LibDirectory = Path.Combine(PlatformDirectory, "lib");
35   Объявляет — string ArchDirectory = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
37   Вызывает PublicSystemLibraryPaths.Add(LibDirectory)
39   Объявляет — List<string> TBBLibraries = new List<string> { "tbb12", "tbbmalloc" };
44   Перебор — foreach (string TBBLibrary in TBBLibraries)
46     Объявляет — string TBBDllName = TBBLibrary + LibPostfix + ".dll";
47     Объявляет — string TBBLibName = TBBLibrary + LibPostfix + ".lib";
49     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, TBBLibName))
52     Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", ArchDirectory, TBBDllName), Path.Combine(BinDirectory, TBBDllName))
56     Если bDebug
58       Объявляет — string TBBPdbName = TBBLibrary + LibPostfix + ".pdb";
60       Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", ArchDirectory, TBBPdbName), Path.Combine(BinDirectory, TBBPdbName), StagedFileType.DebugNonUFS)
69   Вызывает PublicDefinitions.Add("__TBB_NO_IMPLICIT_LINKAGE=1")
70   Вызывает PublicDefinitions.Add("__TBBMALLOC_NO_IMPLICIT_LINKAGE=1")
72 Иначе
72   Если Target.Platform == UnrealTargetPlatform.Mac
74     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
79     Объявляет — List<string> TBBLibraries = new List<string> { "tbb" + LibPostfix, "tbb" + LibPostfix + ".12", "tbb" + LibPostfix + ".12.17", "tbbmalloc" + LibPostfix, "tbbmalloc" + LibPostfix + ".2", "tbbmalloc" + LibPostfix + ".2.17" };
88     Перебор — foreach (string TBBLibrary in TBBLibraries)
90       Объявляет — string TBBLibName = "lib" + TBBLibrary + ".dylib";
92       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, TBBLibName))
95       Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", TBBLibName), Path.Combine(LibDirectory, TBBLibName))
100   Иначе
100     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
102       Записывает в bUseRTTI значение false
103       Записывает в bEnableExceptions значение false
104       Вызывает PublicDefinitions.Add("TBB_USE_EXCEPTIONS=0")
106       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
112       Объявляет — List<string> TBBLibraries = new List<string> { "tbb" + LibPostfix + ".so", "tbb" + LibPostfix + ".so.12", "tbb" + LibPostfix + ".so.12.17", "tbbmalloc" + LibPostfix + ".so", "tbbmalloc" + LibPostfix + ".so.2", "tbbmalloc" + LibPostfix + ".so.2.17" };
121       Перебор — foreach (string TBBLibrary in TBBLibraries)
123         Объявляет — string TBBLibName = "lib" + TBBLibrary;
130         Если TBBLibName.EndsWith(".so")
132           Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, TBBLibName))
136         Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", TBBLibName), Path.Combine(LibDirectory, TBBLibName))
```

<a id="sym-23712"></a>

## IntelVTune

Source/ThirdParty/Intel/VTune/IntelVTune.Build.cs, строка 7 · method

```
IntelVTune(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string IntelVTunePath = Target.UEThirdPartySourceDirectory + "Intel/VTune/VTune-2023/";
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Объявляет — string PlatformName = "Win64";
17   Вызывает PublicSystemIncludePaths.Add(IntelVTunePath + "include/")
19   Объявляет — string LibDir = IntelVTunePath + "lib/" + PlatformName + "/";
21   Вызывает PublicAdditionalLibraries.Add(LibDir + "libittnotify.lib")
```

<a id="sym-23713"></a>

## oneAPILevelZero

Source/ThirdParty/Intel/oneAPILevelZero/oneAPILevelZero.Build.cs, строка 40 · method

```
oneAPILevelZero(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 40–126

```
42 Записывает в Type значение ModuleType.External
43 Вызывает PublicSystemIncludePaths.Add(oneAPILevelZeroIncPath)
45 Объявляет — string DllRoot = "";
47 Объявляет — string[] DllNames = [oneAPILibName, "ze_null", "ze_tracing_layer", "ze_validation_layer"];
48 Объявляет — List<string> PlatformDllNames = new List<string>();
51 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64
53   Объявляет — string LibRoot = Path.Combine(oneAPILevelZeroLibPath, "Win64");
54   Записывает в LibRoot значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine(LibRoot, "Debug") : Path.Combine(LibRoot, "Release")
59   Перебор — foreach(string DllName in DllNames)
61     Объявляет — string PlatformLibName = $"{DllName}.lib";
62     Объявляет — string PlatformLibPath = Path.Combine(LibRoot, PlatformLibName);
63     Если File.Exists(PlatformLibPath)
65       Вызывает PublicAdditionalLibraries.Add(PlatformLibPath)
70   Записывает в DllRoot значение Path.Combine(oneAPILevelZeroDllPath, "Win64")
71   Записывает в DllRoot значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine(DllRoot, "Debug") : Path.Combine(DllRoot, "Release")
76   Перебор — foreach(string DllName in DllNames)
78     Объявляет — string PlatformDllName = $"{DllName}.dll";
79     Объявляет — string BaseDllPath = Path.Combine(DllRoot, PlatformDllName);
80     Если File.Exists(BaseDllPath)
82       Вызывает PlatformDllNames.Add(PlatformDllName)
87 Иначе
87   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
89     Если Target.Type == TargetType.Server
91       Объявляет — string Err = string.Format("{0} dedicated server is made to depend on {1}. We want to avoid this, please correct module dependencies.", Target.Platform.ToString(), this.ToString());
92       Вызывает System.Console.WriteLine(Err)
93       Выбрасывает исключение — throw new BuildException(Err);
96     Записывает в DllRoot значение Path.Combine(oneAPILevelZeroDllPath, "Unix", Target.Architecture.LinuxName)
97     Записывает в DllRoot значение Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT ? Path.Combine(DllRoot, "Debug") : Path.Combine(DllRoot, "Release")
101     Перебор — foreach(string DllName in DllNames)
103       Объявляет — string PlatformDllName = $"lib{DllName}.so";
104       Объявляет — string BaseDllPath = Path.Combine(DllRoot, PlatformDllName);
105       Если File.Exists(BaseDllPath)
107         Вызывает PlatformDllNames.Add(PlatformDllName)
108         Вызывает PublicAdditionalLibraries.Add(BaseDllPath)
113 Если PlatformDllNames.Count > 0
115   Перебор — foreach(string PlatformDllName in PlatformDllNames)
117     Объявляет — string BaseDllPath = Path.Combine(DllRoot, PlatformDllName);
118     Объявляет — string TargetDllPath = Path.Combine(ProjectBinariesDir, PlatformDllName);
119     Вызывает RuntimeDependencies.Add( TargetDllPath, BaseDllPath, StagedFileType.NonUFS)
124   Вызывает PublicRuntimeLibraryPaths.Add(ProjectBinariesDir)
```

<a id="sym-23714"></a>

## Kiss_FFT

Source/ThirdParty/Kiss_FFT/Kiss_FFT.Build.cs, строка 7 · method

```
Kiss_FFT(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicDefinitions.Add("WITH_KISSFFT=1")
14 Объявляет — string Kiss_FFTPath = Target.UEThirdPartySourceDirectory + "Kiss_FFT/kiss_fft129";
16 Вызывает PublicSystemIncludePaths.Add(Kiss_FFTPath)
18 Если Target.Platform == UnrealTargetPlatform.Win64
20   Объявляет — string LibDir;
21   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
23     Записывает в LibDir значение Kiss_FFTPath + "/lib/" + Target.Architecture.WindowsLibDir + "/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/Debug/"
26   Иначе
27     Записывает в LibDir значение Kiss_FFTPath + "/lib/" + Target.Architecture.WindowsLibDir + "/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/Release/"
30   Вызывает PublicAdditionalLibraries.Add(LibDir + "KissFFT.lib")
32 Иначе
32   Если Target.Platform == UnrealTargetPlatform.Mac
34     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
36       Вызывает PublicAdditionalLibraries.Add(Kiss_FFTPath + "/Lib/Mac/Debug/libKissFFT.a")
39     Иначе
40       Вызывает PublicAdditionalLibraries.Add(Kiss_FFTPath + "/Lib/Mac/Release/libKissFFT.a")
43   Иначе
43     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
45       Если Target.LinkType == TargetLinkType.Monolithic
47         Вызывает PublicAdditionalLibraries.Add(Kiss_FFTPath + "/Lib/Linux/Release/" + Target.Architecture.LinuxName + "/libKissFFT.a")
50       Иначе
51         Вызывает PublicAdditionalLibraries.Add(Kiss_FFTPath + "/Lib/Linux/Release/" + Target.Architecture.LinuxName + "/libKissFFT_fPIC.a")
54       Если Target.Platform == UnrealTargetPlatform.LinuxArm64
56         Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-23715"></a>

## LibTiff

Source/ThirdParty/LibTiff/LibTiff.Build.cs, строка 7 · method

```
LibTiff(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — bool bWithLibTiff = false;
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
15   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib", Target.Platform.ToString(), ArchPath);
16   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "tiff.lib"))
17   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Source", Target.Platform.ToString()))
18   Записывает в bWithLibTiff значение true
20 Иначе
20   Если Target.Platform == UnrealTargetPlatform.Mac
22     Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib", Target.Platform.ToString());
23     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libtiff.a"))
24     Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Source", Target.Platform.ToString()))
25     Записывает в bWithLibTiff значение true
27   Иначе
27     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
29       Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Lib/Unix", Target.Architecture.LinuxName);
30       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libtiff.a"))
31       Объявляет — string IncludePath = Path.Combine(ModuleDirectory, "Source/Unix", Target.Architecture.LinuxName);
32       Вызывает PublicSystemIncludePaths.Add(IncludePath)
33       Записывает в bWithLibTiff значение true
36 Если bWithLibTiff
38   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Source"))
39   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
40   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "LibJpegTurbo")
43 Вызывает PublicDefinitions.Add("WITH_LIBTIFF=" + (bWithLibTiff ? '1' : '0'))
```

<a id="sym-23716"></a>

## MaterialX

Source/ThirdParty/MaterialX/MaterialX.Build.cs, строка 9 · method

```
MaterialX(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–102

```
11 Записывает в Type значение ModuleType.External
13 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
15 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "MaterialX-1.39.4");
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
19 Объявляет — List<string> MaterialXLibraries = new List<string> { "MaterialXCore", "MaterialXFormat", "MaterialXGenGlsl", "MaterialXGenMdl", "MaterialXGenMsl", "MaterialXGenOsl", "MaterialXGenShader", "MaterialXRender", "MaterialXRenderGlsl", "MaterialXRenderHw", "MaterialXRenderOsl" };
33 Объявляет — string LibPostfix = bDebug ? "_d" : "";
35 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
37   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
43   Перебор — foreach (string MaterialXLibrary in MaterialXLibraries)
45     Объявляет — string StaticLibName = MaterialXLibrary + LibPostfix + ".lib";
46     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
50 Иначе
50   Если Target.Platform == UnrealTargetPlatform.Mac
53     Вызывает MaterialXLibraries.Add("MaterialXRenderMsl")
55     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
60     Перебор — foreach (string MaterialXLibrary in MaterialXLibraries)
62       Объявляет — string StaticLibName = "lib" + MaterialXLibrary + LibPostfix + ".a";
63       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
67   Иначе
67     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
74       Записывает в MaterialXLibraries значение new List<string> { "MaterialXCore", "MaterialXFormat", "MaterialXGenGlsl", "MaterialXGenMdl", "MaterialXGenMsl", "MaterialXGenOsl", "MaterialXGenShader" }
84       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
90       Перебор — foreach (string MaterialXLibrary in MaterialXLibraries)
92         Объявляет — string StaticLibName = "lib" + MaterialXLibrary + LibPostfix + ".a";
93         Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
99 Вызывает RuntimeDependencies.Add( Path.Combine(Target.UEThirdPartyBinariesDirectory, "MaterialX", "libraries", "..."), StagedFileType.NonUFS)
```

<a id="sym-23717"></a>

## MetalCPP

Source/ThirdParty/MetalCPP/MetalCPP.Build.cs, строка 6 · method

```
MetalCPP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–24

```
8 Записывает в bRequiresPlatformSDK значение true
10 Объявляет — string MTLCPPPath = Target.UEThirdPartySourceDirectory + "MetalCPP/";
12 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.IOS || Target.Platform == UnrealTargetPlatform.TVOS || Target.Platform == UnrealTargetPlatform.VisionOS
15   Записывает в Type значение ModuleType.CPlusPlus
17   Если Target.Platform == UnrealTargetPlatform.Mac
19     Вызывает PublicFrameworks.Add("QuartzCore")
21   Вызывает PublicWeakFrameworks.Add("Metal")
22   Вызывает PublicSystemIncludePaths.Add(MTLCPPPath)
```

<a id="sym-23718"></a>

## GRDK

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 10 · method

```
GRDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–49

```
12 Записывает в Type значение ModuleType.External
14 Объявляет — bool bHasGRDK = false;
16 Записывает в (string sdkDir, string sdkRoot) значение GetSDKDirAndRoot(Logger, Target)
18 Если sdkDir != null
20   Записывает в ExtraRootPath значение ("GSDK", sdkRoot)
21   Если IsLegacyFolderStructure()
23     Вызывает PublicSystemIncludePaths.Add(Path.Combine(sdkDir, @"GRDK\GameKit\Include"))
24     Вызывает PublicAdditionalLibraries.Add(Path.Combine(sdkDir, @"GRDK\GameKit\Lib\amd64\xgameruntime.lib"))
27   Иначе
28     Вызывает PublicSystemIncludePaths.Add(GetPlatformIncludeDirectory(Target))
29     Вызывает PublicAdditionalLibraries.Add(Path.Combine(GetPlatformLibDirectory(Target), "xgameruntime.lib"))
32   Записывает в bHasGRDK значение true
34 Иначе
34   Если !IsTargetArchitectureValid(Target)
37     Если GetGDKEdition() >= 260400 && IsLegacyFolderStructure()
39       Вызывает Logger.LogInformation("NOTE: The new cross-platform GDK folder layout is required to use the GDK with ARM64. The legacy layout doesn't include ARM64 support.")
42     Иначе
43       Вызывает Logger.LogInformation("NOTE: April 2026 GDK or higher is required to use the GDK runtime with ARM64. Current GDK is {0}", GetGDKEdition())
47 Вызывает PublicDefinitions.Add($"WITH_GRDK={(bHasGRDK ? "1" : "0")}")
48 Вызывает PublicDefinitions.Add($"WITH_LEGACY_GDK_FOLDER_STRUCTURE={(bHasGRDK && IsLegacyFolderStructure() ? "1" : "0")}" )
```

<a id="sym-23719"></a>

## IsTargetArchitectureValid

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 51 · method

```
IsTargetArchitectureValid(ReadOnlyTargetRules Target)
```

AST · строки 51–59

```
53 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
55   Возвращает GDKExports.IsArchitectureSupported(Target.Architecture)
58 Возвращает true
```

<a id="sym-23720"></a>

## GetSDKDirAndRoot

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 61 · method

```
GetSDKDirAndRoot(ILogger Logger, ReadOnlyTargetRules Target)
```

AST · строки 61–96

```
63 Если IsTargetArchitectureValid(Target)
65   Если IsGDKEditionValid()
67     Объявляет — string CurrentGDKDir = GetCurrentGDKDir();
69     Объявляет — bool bHasGRDKFile = IsLegacyFolderStructure() ? File.Exists(Path.Combine(CurrentGDKDir, @"GRDK\grdk.ini")) : File.Exists(Path.Combine(GetPlatformIncludeDirectory(Target), "grdk.h"));
72     Если !bHasGRDKFile
74       Вызывает Logger.LogTrace("GDK not installed or not found - GRDK will not be available")
76     Иначе
76       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && (!Version.TryParse(Target.WindowsPlatform.WindowsSdkVersion, out Version WindowsSdkVersion) || WindowsSdkVersion.Build < 19041)
79         Вызывает Logger.LogTrace("WindowsPlatform.WindowsSdkVersion should be at least 10.0.19041.0 - GRDK will not be available")
82       Иначе
83         Возвращает (CurrentGDKDir, GetGDKRoot())
87   Иначе
88     Вызывает Logger.LogTrace("A valid GDK edition is not available - GRDK will not be available")
92 Иначе
93   Вызывает Logger.LogTrace("The GDK does not support this architecture/platform - GRDK will not be available")
95 Возвращает (null, null)
```

<a id="sym-23721"></a>

## IsValid

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 98 · method

```
IsValid(ReadOnlyTargetRules Target)
```

AST · строки 98–101

```
100 Возвращает IsGDKEditionValid() && IsTargetArchitectureValid(Target)
```

<a id="sym-23722"></a>

## IsGDKEditionValid

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 102 · method

```
IsGDKEditionValid()
```

AST · строки 102–105

```
104 Возвращает GDKExports.IsGRDKEditionValid()
```

<a id="sym-23723"></a>

## GetGDKEdition

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 107 · method

```
GetGDKEdition()
```

AST · строки 107–110

```
109 Возвращает GDKExports.GetGDKVersionNumber() ?? 0
```

<a id="sym-23724"></a>

## GetGDKRoot

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 112 · method

```
GetGDKRoot()
```

AST · строки 112–115

```
114 Возвращает GDKExports.GetGSDKRoot()
```

<a id="sym-23725"></a>

## GetCurrentGDKDir

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 117 · method

```
GetCurrentGDKDir()
```

AST · строки 117–120

```
119 Возвращает GDKExports.GetCurrentGSDKDir()
```

<a id="sym-23726"></a>

## GetPlatformIncludeDirectory

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 122 · method

```
GetPlatformIncludeDirectory(ReadOnlyTargetRules Target)
```

AST · строки 122–137

```
124 Если IsLegacyFolderStructure()
126   Выбрасывает исключение — throw new BuildException("This function is for modern GDK folder structure only - calling code needs to check via IsLegacyFolderStructure");
129 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
131   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "windows", "include")
134 Иначе
135   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "xbox", "include")
```

<a id="sym-23727"></a>

## GetPlatformLibDirectory

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 139 · method

```
GetPlatformLibDirectory(ReadOnlyTargetRules Target)
```

AST · строки 139–154

```
141 Если IsLegacyFolderStructure()
143   Выбрасывает исключение — throw new BuildException("This function is for modern GDK folder structure only - calling code needs to check via IsLegacyFolderStructure");
146 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
148   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "windows", "lib", Target.Architecture.WindowsLibDir)
151 Иначе
152   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "xbox", "lib", "x64")
```

<a id="sym-23728"></a>

## GetPlatformBinDirectory

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 156 · method

```
GetPlatformBinDirectory(ReadOnlyTargetRules Target)
```

AST · строки 156–171

```
158 Если IsLegacyFolderStructure()
160   Выбрасывает исключение — throw new BuildException("This function is for modern GDK folder structure only - calling code needs to check via IsLegacyFolderStructure");
163 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
165   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "windows", "bin", Target.Architecture.WindowsLibDir)
168 Иначе
169   Возвращает Path.Combine(GDKExports.GetCurrentGSDKDir(), "xbox", "bin", "x64")
```

<a id="sym-23729"></a>

## IsLegacyFolderStructure

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 172 · method

```
IsLegacyFolderStructure()
```

AST · строки 172–175

```
174 Возвращает GDKExports.IsLegacyFolderStructure()
```

<a id="sym-23730"></a>

## GetLegacyExtensionDirectory

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 178 · method

```
GetLegacyExtensionDirectory( string ExtensionName, bool bIsForRedist = false )
```

AST · строки 178–181

```
180 Возвращает GDKExports.GetExtensionDirectory( ExtensionName, bIsForRedist )
```

<a id="sym-23731"></a>

## AddLegacyExtensionDependency

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 183 · method

```
AddLegacyExtensionDependency( ReadOnlyTargetRules Target, ModuleRules Module, string ExtensionDirectoryName, string ExtensionFileName, bool bWithLib = true, bool bWithDLL = true, string ExtraLibSubPath = null)
```

AST · строки 183–210

```
185 Если !IsLegacyFolderStructure()
187   Выбрасывает исключение — throw new BuildException("Modern GDK folder structure does not use Extensions - calling code needs to check via IsLegacyFolderStructure");
190 Объявляет — string ExtensionDir = GetLegacyExtensionDirectory(ExtensionDirectoryName, false);
191 Если !Directory.Exists(ExtensionDir)
193   Выбрасывает исключение — throw new BuildException($"Cannot find {ExtensionDirectoryName} extension");
196 Объявляет — string LibDir;
197 Если GetGDKEdition() >= 241000
199   Записывает в LibDir значение Path.Combine(ExtensionDir, "Lib", "x64", ExtraLibSubPath ?? "")
202 Иначе
203   Записывает в LibDir значение Path.Combine(ExtensionDir, "Lib", ExtraLibSubPath ?? "")
206 Объявляет — string RedistDir = GetLegacyExtensionDirectory(ExtensionDirectoryName, true);
207 Вызывает AddDependency( Target, Module, ExtensionFileName, bWithLib, bWithDLL, BinOverrideDir:RedistDir, LibOverrideDir:LibDir )
209 Вызывает Module.PublicSystemIncludePaths.Add(Path.Combine(ExtensionDir, "Include"))
```

<a id="sym-23732"></a>

## AddDependency

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 212 · method

```
AddDependency( ReadOnlyTargetRules Target, ModuleRules Module, string Name, bool bWithLib = true, bool bWithDLL = true, string BinOverrideDir = null, string LibOverrideDir = null, string IncludeSubPath = null )
```

AST · строки 212–242

```
214 Объявляет — string LibDirectory = (LibOverrideDir ?? GetPlatformLibDirectory(Target));
215 Если bWithLib
217   Объявляет — string LibName = Name + ".lib";
218   Вызывает Module.PublicSystemLibraries.Add(Path.Combine(LibDirectory, LibName))
221 Объявляет — string BinDirectory = BinOverrideDir ?? GetPlatformBinDirectory(Target);
222 Если bWithDLL && Directory.Exists(BinDirectory)
224   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "arm64/" : "";
226   Объявляет — string DLLName = Name + ".dll";
227   Вызывает Module.RuntimeDependencies.Add("$(TargetOutputDir)/" + ArchPath + DLLName, Path.Combine(BinDirectory, DLLName), StagedFileType.SystemNonUFS)
229   Если Target.Type != TargetType.Editor
231     Объявляет — string PDBName = Name + ".pdb";
232     Вызывает Module.RuntimeDependencies.Add("$(TargetOutputDir)/" + ArchPath + PDBName, Path.Combine(BinDirectory, PDBName), StagedFileType.DebugNonUFS)
235   Вызывает Module.PublicDelayLoadDLLs.Add(DLLName)
238 Если IncludeSubPath != null
240   Вызывает Module.PublicSystemIncludePaths.Add(Path.Combine( GetPlatformIncludeDirectory(Target), IncludeSubPath))
```

<a id="sym-23733"></a>

## AddLegacyRedistDLL

Source/ThirdParty/Microsoft/GRDK/GRDK.Build.cs, строка 244 · method

```
AddLegacyRedistDLL( ReadOnlyTargetRules Target, ModuleRules Module, string ExtensionDirectoryName, string Name, bool bRequired = false )
```

AST · строки 244–276

```
246 Если IsLegacyFolderStructure()
248   Выбрасывает исключение — throw new BuildException("Legacy GDK folder structure should use AddLegacyExtensionDependency - calling code needs to check via IsLegacyFolderStructure");
253 Объявляет — string RedistDir = Path.Combine(GetCurrentGDKDir(), "GRDK", "ExtensionLibraries", ExtensionDirectoryName, "Redist", "x64");
254 Объявляет — string DLLName = Name + ".dll";
255 Если !File.Exists(Path.Combine(RedistDir, DLLName))
257   Если bRequired
259     Выбрасывает исключение — throw new BuildException($"Cannot find legacy {DLLName} redist DLL at {RedistDir} - it is required by a third party binary in this target");
262   Вызывает Module.Logger.LogWarning("Legacy {0} redist DLL not found at {1} - it will not be staged", DLLName, RedistDir)
263   Завершает вызов без значения
266 Вызывает Module.RuntimeDependencies.Add("$(TargetOutputDir)/" + DLLName, Path.Combine(RedistDir, DLLName), StagedFileType.SystemNonUFS)
268 Если Target.Type != TargetType.Editor
270   Объявляет — string PDBName = Name + ".pdb";
271   Если File.Exists(Path.Combine(RedistDir, PDBName))
273     Вызывает Module.RuntimeDependencies.Add("$(TargetOutputDir)/" + PDBName, Path.Combine(RedistDir, PDBName), StagedFileType.DebugNonUFS)
```

<a id="sym-23734"></a>

## XCurl

Source/ThirdParty/Microsoft/XCurl/XCurl.build.cs, строка 9 · method

```
XCurl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–39

```
11 Записывает в Type значение ModuleType.External
13 Объявляет — bool bHasXCurl = false;
16 Если bPlatformUsesXCurlLibraries && GRDK.IsValid(Target)
18   Если GRDK.IsLegacyFolderStructure()
20     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "Xbox.XCurl.API", "XCurl")
23   Иначе
24     Вызывает GRDK.AddDependency(Target, this, "XCurl")
28   Вызывает PublicDefinitions.Add("PLATFORM_CURL_INCLUDE=\"XCurl.h\"")
32   Вызывает PublicDefinitions.Add("CURL_NO_OLDIES")
34   Записывает в bHasXCurl значение true
38 Вызывает PublicDefinitions.Add("WITH_XCURL=" + (bHasXCurl ? "1" : "0"))
```

<a id="sym-23735"></a>

## XSAPI

Source/ThirdParty/Microsoft/XSAPI/XSAPI.build.cs, строка 8 · method

```
XSAPI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bHasXSAPI = false;
13 Если GRDK.IsValid(Target)
15   Если GRDK.IsLegacyFolderStructure()
17     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "Xbox.Services.API.C", "Microsoft.Xbox.Services.142.GDK.C", bWithDLL:false, ExtraLibSubPath:"Release/v142")
18     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "Xbox.LibHttpClient", "libHttpClient.GDK")
19     Вызывает GRDK.AddLegacyExtensionDependency(Target, this, "Xbox.XCurl.API", "XCurl", bWithLib:false)
22   Иначе
23     Объявляет — int VCToolset = (GRDK.GetGDKEdition() >= 260400) ? 143 : 142;
24     Вызывает GRDK.AddDependency(Target, this, $"Microsoft.Xbox.Services.{VCToolset}.C", bWithDLL:false )
25     Вызывает GRDK.AddDependency(Target, this, "libHttpClient")
26     Вызывает GRDK.AddDependency(Target, this, "XCurl", bWithLib:false)
30   Записывает в bHasXSAPI значение true
33 Вызывает PublicSystemLibraries.Add("appnotify.lib")
35 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
37   Вызывает PublicDefinitions.Add("_GAMING_DESKTOP")
41 Вызывает PrivateDependencyModuleNames.Add("WinHttp")
43 Вызывает PublicDefinitions.Add("WITH_XSAPI_C=" + (bHasXSAPI ? "1" :"0"))
```

<a id="sym-23736"></a>

## MikkTSpace

Source/ThirdParty/MikkTSpace/MikkTSpace.build.cs, строка 6 · method

```
MikkTSpace(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–34

```
8 Записывает в Type значение ModuleType.External
9 Объявляет — bool bWithMikkTSpace = true;
11 Объявляет — string MikkTSpacePath = Target.UEThirdPartySourceDirectory + "MikkTSpace/";
13 Вызывает PublicSystemIncludePaths.Add(MikkTSpacePath + "inc/")
15 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
17   Объявляет — string PlatformSubdir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64/VS2017";
18   Вызывает PublicAdditionalLibraries.Add(System.IO.Path.Combine(MikkTSpacePath, "lib", PlatformSubdir, "MikkTSpace.lib"))
20 Иначе
20   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
22     Вызывает PublicAdditionalLibraries.Add(MikkTSpacePath + "/lib/Unix/" + Target.Architecture.LinuxName + "/libMikkTSpace.a")
24   Иначе
24     Если Target.Platform == UnrealTargetPlatform.Mac
26       Вызывает PublicAdditionalLibraries.Add(MikkTSpacePath + "/lib/Mac/libMikkTSpace.a")
29     Иначе
30       Записывает в bWithMikkTSpace значение false
33 Вызывает PublicDefinitions.Add(bWithMikkTSpace ? "WITH_MIKKTSPACE=1" : "WITH_MIKKTSPACE=0")
```

<a id="sym-23737"></a>

## GetModulePath

Source/ThirdParty/MsQuic/MsQuic.Build.cs, строка 11 · method

```
GetModulePath()
```

AST · строки 11–14

```
13 Возвращает Path.GetFullPath(ModuleDirectory)
```

<a id="sym-23738"></a>

## MsQuic

Source/ThirdParty/MsQuic/MsQuic.Build.cs, строка 16 · method

```
MsQuic(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 16–94

```
18 Записывает в Type значение ModuleType.External
20 Объявляет — bool bShouldUseMsQuic = false;
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Записывает в bShouldUseMsQuic значение true
26 Иначе
26   Если Target.Platform == UnrealTargetPlatform.Mac
28     Записывает в bShouldUseMsQuic значение false
30   Иначе
30     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture == UnrealArch.X64
32       Записывает в bShouldUseMsQuic значение true
35 Объявляет — string EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
36 Объявляет — string BinariesDir = Path.Combine(EngineDir, "Binaries", "ThirdParty");
38 Если bShouldUseMsQuic
41   Объявляет — string MsQuicSdkPath = Path.Combine(GetModulePath(), "v220");
42   Объявляет — string MsQuicBinariesPath = Path.Combine(BinariesDir, "MsQuic", "v220");
44   Если Target.Platform == UnrealTargetPlatform.Win64
46     Вызывает PublicDefinitions.Add("MSQUIC_WIN=1")
48     Объявляет — string IncludePath = Path.Combine(MsQuicSdkPath, "win64", "include");
49     Вызывает PublicSystemIncludePaths.Add(IncludePath)
51     Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? Path.Combine("win64", "arm64") : "win64";
53     Объявляет — string LibPath = Path.Combine(MsQuicSdkPath, ArchPath, "lib");
54     Объявляет — string MsQuicLib = Path.Combine(LibPath, "msquic.lib");
56     Объявляет — string DllPath = Path.Combine(MsQuicBinariesPath, ArchPath);
57     Объявляет — string MsQuicDll = Path.Combine(DllPath, "msquic.dll");
59     Вызывает PublicAdditionalLibraries.Add(MsQuicLib)
60     Вызывает PublicDelayLoadDLLs.Add("msquic.dll")
61     Вызывает RuntimeDependencies.Add(MsQuicDll)
63   Иначе
63     Если Target.Platform == UnrealTargetPlatform.Linux
65       Вызывает PublicDefinitions.Add("MSQUIC_LINUX=1")
66       Вызывает PublicDefinitions.Add("MSQUIC_POSIX=1")
68       Объявляет — string IncludePath = Path.Combine(MsQuicSdkPath, "linux", "include");
69       Вызывает PublicSystemIncludePaths.Add(IncludePath)
71       Объявляет — string LibraryPath = Path.Combine(MsQuicBinariesPath, "linux");
72       Объявляет — string MsQuicLibrary = Path.Combine(LibraryPath, "libmsquic.so");
74       Вызывает PublicAdditionalLibraries.Add(MsQuicLibrary)
75       Вызывает PublicDelayLoadDLLs.Add(MsQuicLibrary)
76       Вызывает RuntimeDependencies.Add(MsQuicLibrary)
77       Вызывает RuntimeDependencies.Add(Path.Combine(LibraryPath, "libmsquic.so.2"))
79     Иначе
79       Если Target.Platform == UnrealTargetPlatform.Mac
81         Вызывает PublicDefinitions.Add("MSQUIC_POSIX=1")
83         Объявляет — string IncludePath = Path.Combine(MsQuicSdkPath, "macos", "include");
84         Вызывает PublicSystemIncludePaths.Add(IncludePath)
86         Объявляет — string LibraryPath = Path.Combine(MsQuicBinariesPath, "macos");
87         Объявляет — string MsQuicLibrary = Path.Combine(LibraryPath, "libmsquic.dylib");
89         Вызывает PublicAdditionalLibraries.Add(BinariesDir)
90         Вызывает PublicDelayLoadDLLs.Add(MsQuicLibrary)
91         Вызывает RuntimeDependencies.Add(MsQuicLibrary)
```

<a id="sym-23739"></a>

## CUDAHeader

Source/ThirdParty/NVIDIA/CUDA/CUDAHeader.Build.cs, строка 6 · method

```
CUDAHeader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–12

```
8 Записывает в Type значение ModuleType.External
10 Объявляет — string cudaPath = Target.UEThirdPartySourceDirectory + "NVIDIA/CUDA";
11 Вызывает PublicSystemIncludePaths.Add(cudaPath)
```

<a id="sym-23740"></a>

## GPUDirect

Source/ThirdParty/NVIDIA/GPUDirect/GPUDirect.Build.cs, строка 7 · method

```
GPUDirect(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
14   Объявляет — String DVPPath = Target.UEThirdPartySourceDirectory + "NVIDIA/GPUDirect/";
15   Вызывает PublicSystemIncludePaths.Add(DVPPath + "include")
17   Объявляет — String DVPLibPath = DVPPath + "lib/Windows/x64/";
18   Вызывает PublicAdditionalLibraries.Add(DVPLibPath + "dvp.lib")
21   Объявляет — String DVPDLLFullName = "dvp.dll";
22   Объявляет — String DVPDLLPath = "$(EngineDir)/Binaries/ThirdParty/NVIDIA/GPUDirect/Win64/" + DVPDLLFullName;
24   Вызывает PrivateRuntimeLibraryPaths.Add("$(EngineDir)/Binaries/ThirdParty/NVIDIA/GPUDirect/Win64")
25   Вызывает PublicDelayLoadDLLs.Add(DVPDLLFullName)
26   Вызывает RuntimeDependencies.Add(DVPDLLPath)
```

<a id="sym-23741"></a>

## GeForceNOW

Source/ThirdParty/NVIDIA/GeForceNOW/GeForceNOW.Build.cs, строка 7 · method

```
GeForceNOW(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Type != TargetRules.TargetType.Server && Target.Configuration != UnrealTargetConfiguration.Unknown && Target.Configuration != UnrealTargetConfiguration.Debug && Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — String GFNPath = Target.UEThirdPartySourceDirectory + "NVIDIA/GeForceNOW/";
18   Вызывает PublicSystemIncludePaths.Add(GFNPath + "include")
20   Объявляет — String GFNDllName = "GfnRuntimeSdk.dll";
21   Объявляет — String PlatformFolder = (Target.Platform == UnrealTargetPlatform.Win64 ? "Win64/" : "Win32/");
22   Объявляет — String GFNDLLPath = "$(EngineDir)/Binaries/ThirdParty/NVIDIA/GeForceNOW/" + PlatformFolder + GFNDllName;
23   Вызывает PublicDelayLoadDLLs.Add(GFNDllName)
24   Вызывает RuntimeDependencies.Add(GFNDLLPath)
```

<a id="sym-23742"></a>

## NVML

Source/ThirdParty/NVIDIA/NVML/NVML.build.cs, строка 17 · method

```
NVML(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 17–64

```
19 Записывает в Type значение ModuleType.External
21 Объявляет — string PublicPath = Path.Combine(ModuleDirectory, "Public");
23 Вызывает PublicSystemIncludePaths.Add(PublicPath)
25 Объявляет — string DllName = "";
26 Объявляет — string DllPath = "";
27 Объявляет — string AdditionalLibraryPath = "";
29 Объявляет — string ConfigFolder = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release";
30 Объявляет — string Platform = Target.Platform.ToString();
31 Если Target.Platform == UnrealTargetPlatform.Linux && Target.Architectures.Contains(UnrealArch.X64)
33   Объявляет — string Architecture = UnrealArch.X64.LinuxName;
34   Записывает в DllPath значение $"{ModuleDirectory}/Binaries/{Platform}/{Architecture}/{ConfigFolder}/"
35   Записывает в DllName значение "libNvmlWrapper.so"
36   Записывает в AdditionalLibraryPath значение Path.Combine(DllPath, DllName)
38 Иначе
38   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
40     Записывает в DllPath значение $"{ModuleDirectory}/Binaries/{Platform}/{ConfigFolder}/"
41     Записывает в DllName значение "NvmlWrapper.dll"
42     Записывает в AdditionalLibraryPath значение Path.Combine(DllPath, "NvmlWrapper.lib")
46 Если AdditionalLibraryPath != "" && File.Exists(AdditionalLibraryPath)
48   Вызывает PublicDependencyModuleNames.Add("IntelTBB")
50   Вызывает PublicAdditionalLibraries.Add(AdditionalLibraryPath)
54 Если DllName != "" && File.Exists(Path.Combine(DllPath, DllName))
56   Вызывает RuntimeDependencies.Add( Path.Combine(ProjectBinariesDir, DllName), Path.Combine(DllPath, DllName), StagedFileType.NonUFS)
61   Вызывает PublicRuntimeLibraryPaths.Add(ProjectBinariesDir)
62   Вызывает PublicDelayLoadDLLs.Add(DllName)
```

<a id="sym-23743"></a>

## NVAftermath

Source/ThirdParty/NVIDIA/NVaftermath/NVaftermath.Build.cs, строка 8 · method

```
NVAftermath(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
11 Записывает в Type значение ModuleType.External
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Объявляет — string Arch = Target.Architecture.WindowsLibDir;
17   Объявляет — string ThirdPartyDir = Path.Combine(Target.UEThirdPartySourceDirectory, "NVIDIA", "NVaftermath");
18   Объявляет — string IncludeDir = Path.Combine(ThirdPartyDir, "include");
19   Объявляет — string LibrariesDir = Path.Combine(ThirdPartyDir, "lib", Arch);
20   Объявляет — string BinariesDir = Path.Combine("$(EngineDir)", "Binaries", "ThirdParty", "NVIDIA", "NVaftermath", "Win64");
22   Объявляет — string LibName = $"GFSDK_Aftermath_Lib.{Arch}.lib";
23   Объявляет — string DllName = $"GFSDK_Aftermath_Lib.{Arch}.dll";
25   Если Target.Architecture == UnrealArch.Arm64 && (!File.Exists(Path.Combine(LibrariesDir, LibName)) || !File.Exists(Path.Combine(BinariesDir, DllName)))
28     Вызывает PublicDefinitions.Add("NV_AFTERMATH=0")
31   Иначе
32     Вызывает PublicDefinitions.Add("NV_AFTERMATH=1")
34     Вызывает PublicSystemIncludePaths.Add(IncludeDir)
35     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesDir, LibName))
36     Вызывает RuntimeDependencies.Add(Path.Combine(BinariesDir, DllName))
37     Вызывает PublicDelayLoadDLLs.Add(DllName)
41 Иначе
42   Вызывает PublicDefinitions.Add("NV_AFTERMATH=0")
```

<a id="sym-23744"></a>

## RivermaxLib

Source/ThirdParty/NVIDIA/Rivermax/RivermaxLib.build.cs, строка 8 · method

```
RivermaxLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "include"))
14 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
16   Объявляет — string RivermaxDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "Mellanox", "Rivermax");
17   Объявляет — string DefaultRivermaxLibDir = Path.Combine(RivermaxDir, "Lib");
21   Вызывает PublicDelayLoadDLLs.Add("rivermax.dll")
24   Вызывает PublicDefinitions.Add("RIVERMAX_LIBRARY_PLATFORM_PATH=" + DefaultRivermaxLibDir.Replace(@"\", "/"))
25   Вызывает PublicDefinitions.Add("RIVERMAX_LIBRARY_NAME=" + "rivermax.dll")
27   Объявляет — string SDKThirdPartyPath = Path.Combine(Target.UEThirdPartySourceDirectory, "NVIDIA/Rivermax");
28   Вызывает PublicSystemIncludePaths.Add(Path.Combine(SDKThirdPartyPath,"include"))
30 Иначе
30   Если Target.Platform == UnrealTargetPlatform.Linux
34     Объявляет — const string RivermaxLibDir = "/usr/lib/x86_64-linux-gnu";
35     Вызывает PublicDefinitions.Add("RIVERMAX_LIBRARY_PLATFORM_PATH=" + RivermaxLibDir)
36     Вызывает PublicDefinitions.Add("RIVERMAX_LIBRARY_NAME=librivermax.so")
```

<a id="sym-23745"></a>

## nvDecode

Source/ThirdParty/NVIDIA/nvDecode/nvDecode.Build.cs, строка 6 · method

```
nvDecode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–12

```
8 Записывает в Type значение ModuleType.External
10 Объявляет — string nvDecodePath = Target.UEThirdPartySourceDirectory + "NVIDIA/nvDecode/";
11 Вызывает PublicSystemIncludePaths.Add(nvDecodePath)
```

<a id="sym-23746"></a>

## nvEncode

Source/ThirdParty/NVIDIA/nvEncode/nvEncode.Build.cs, строка 6 · method

```
nvEncode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–12

```
8 Записывает в Type значение ModuleType.External
10 Объявляет — string nvEncodePath = Target.UEThirdPartySourceDirectory + "NVIDIA/nvEncode/";
11 Вызывает PublicSystemIncludePaths.Add(nvEncodePath)
```

<a id="sym-23747"></a>

## NVAPI

Source/ThirdParty/NVIDIA/nvapi/NVAPI.Build.cs, строка 9 · method

```
NVAPI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–51

```
11 Записывает в Type значение ModuleType.External
19 Объявляет — bool bUseNoRedistnvApi = false;
21 Объявляет — string nvApiPath = Path.Combine(Target.UEThirdPartySourceDirectory, "NVIDIA", "nvapi");
23 Если bUseNoRedistnvApi
25   Записывает в nvApiPath значение Path.Combine(EngineDirectory, "Restricted", "NoRedist", "Source", "ThirdParty", "NVIDIA", "nvapi")
28 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
30   Вызывает PublicSystemIncludePaths.Add(nvApiPath)
32   Если Target.Architecture == UnrealArch.Arm64
34     Вызывает PublicAdditionalLibraries.Add(Path.Combine(nvApiPath, "aarch64", "nvapia64.lib"))
36   Иначе
36     Если Target.Architecture == UnrealArch.Arm64ec
38       Вызывает PublicAdditionalLibraries.Add(Path.Combine(nvApiPath, "arm64ec", "nvapia64ec.lib"))
41     Иначе
42       Вызывает PublicAdditionalLibraries.Add(Path.Combine(nvApiPath, "amd64", "nvapi64.lib"))
45   Вызывает PublicDefinitions.Add("WITH_NVAPI=1")
48 Иначе
49   Вызывает PublicDefinitions.Add("WITH_NVAPI=0")
```

<a id="sym-23748"></a>

## UEOgg

Source/ThirdParty/Ogg/UEOgg.Build.cs, строка 17 · method

```
UEOgg(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 17–80

```
19 Записывает в Type значение ModuleType.External
21 Вызывает PublicSystemIncludePaths.Add(OggIncPath)
23 Объявляет — string LibDir;
25 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
27   Объявляет — string BinDir = "$(EngineDir)/Binaries/ThirdParty/Ogg/Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
28   Записывает в LibDir значение Path.Combine(OggLibPath, "Win64", "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName())
30   Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
32     Записывает в LibDir значение Path.Combine(LibDir, Target.Architecture.WindowsLibDir)
33     Записывает в BinDir значение BinDir + "/" + Target.Architecture.WindowsLibDir
36   Вызывает PublicDelayLoadDLLs.Add("libogg_64.dll")
37   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDir, "libogg_64.lib"))
38   Вызывает RuntimeDependencies.Add(BinDir + "/libogg_64.dll")
40 Иначе
40   Если Target.Platform == UnrealTargetPlatform.Mac
42     Объявляет — string DylibPath = Path.Combine(Target.UEThirdPartyBinariesDirectory, "Ogg", "Mac", "libogg.dylib");
43     Вызывает PublicDelayLoadDLLs.Add(DylibPath)
44     Вызывает RuntimeDependencies.Add(DylibPath)
46   Иначе
46     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
48       Вызывает PublicAdditionalLibraries.Add(Path.Combine(OggLibPath, "Android", "ARM64", "libogg.a"))
49       Вызывает PublicAdditionalLibraries.Add(Path.Combine(OggLibPath, "Android", "x64", "libogg.a"))
51     Иначе
51       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
53         Объявляет — string fPIC = (Target.LinkType == TargetLinkType.Monolithic) ? "" : "_fPIC";
56         Вызывает PublicAdditionalLibraries.Add(Path.Combine(OggLibPath, "Unix", Target.Architecture.LinuxName, "libogg" + fPIC + ".a"))
58       Иначе
58         Если Target.Platform == UnrealTargetPlatform.VisionOS
60           Объявляет — string LibName = (Target.Architecture == UnrealArch.IOSSimulator) ? "libogg.sim.a" : "libogg.a";
61           Вызывает PublicAdditionalLibraries.Add(Path.Combine(OggLibPath, PlatformSubdirectoryName, LibName))
63         Иначе
63           Если Target.Platform == UnrealTargetPlatform.TVOS
65             Вызывает PublicAdditionalLibraries.Add(Path.Combine(OggLibPath, "tvos", "libogg.a"))
67           Иначе
67             Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
69               Объявляет — string LibName = (Target.Architecture == UnrealArch.IOSSimulator) ? "libogg.sim.a" : "libogg.a";
70               Объявляет — string LibPath = Path.Combine(OggLibPath, PlatformSubdirectoryName);
74               Объявляет — DirectoryReference LibPathRef = new DirectoryReference(LibPath);
75               Объявляет — DirectoryReference FixedLibDirRef = DirectoryReference.FindCorrectCase(LibPathRef);
77               Объявляет — string LibFilePath = Path.Combine(FixedLibDirRef.FullName, LibName);
78               Вызывает PublicAdditionalLibraries.Add(LibFilePath)
```

<a id="sym-23749"></a>

## UEOpenAPV

Source/ThirdParty/OpenAPV/UEOpenAPV.Build.cs, строка 8 · method

```
UEOpenAPV(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "Deploy/include");
15   Вызывает PublicSystemIncludePaths.Add(IncPath)
17   Объявляет — string ArchPath = "Win64";
18   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "Deploy", ArchPath, "lib");
19   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "oapv", "oapv.lib"))
```

<a id="sym-23750"></a>

## OpenBLAS

Source/ThirdParty/OpenBLAS/OpenBLAS.Build.cs, строка 8 · method

```
OpenBLAS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "OpenBLAS-0.3.31");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
18 Объявляет — string LibPostfix = bDebug ? "_d" : "";
20 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
22   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
28   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "openblas" + LibPostfix + ".lib"))
30 Иначе
30   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
38     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, "libopenblas" + LibPostfix + ".a"))
```

<a id="sym-23751"></a>

## OpenColorIOLib

Source/ThirdParty/OpenColorIO/OpenColorIOLib.Build.cs, строка 16 · method

```
OpenColorIOLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 16–66

```
18 Записывает в Type значение ModuleType.External
20 Объявляет — bool bIsPlatformAdded = false;
22 Объявляет — string PlatformDir = Target.Platform.ToString();
23 Объявляет — string DeployDir = Path.Combine(ModuleDirectory, "Deploy", "OpenColorIO");
25 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeployDir, "include"))
27 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Imath")
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
30 Если Target.Platform == UnrealTargetPlatform.Win64
32   Объявляет — string Arch = Target.Architecture.WindowsLibDir;
34   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, Arch, "libexpatMD.lib"))
35   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, Arch, "minizip-ng.lib"))
36   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, Arch, "pystring.lib"))
37   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, Arch, "yaml-cpp.lib"))
38   Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, Arch, "OpenColorIO.lib"))
40   Записывает в bIsPlatformAdded значение true
42 Иначе
42   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
44     Объявляет — string Arch = Target.Architecture.LinuxName;
45     Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", "Unix", Arch, "libexpat.a"))
46     Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", "Unix", Arch, "libminizip-ng.a"))
47     Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", "Unix", Arch, "libpystring.a"))
48     Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", "Unix", Arch, "libyaml-cpp.a"))
49     Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", "Unix", Arch, "libOpenColorIO.a"))
51     Записывает в bIsPlatformAdded значение true
53   Иначе
53     Если Target.Platform == UnrealTargetPlatform.Mac
55       Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, "libexpat.a"))
56       Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, "libminizip-ng.a"))
57       Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, "libpystring.a"))
58       Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, "libyaml-cpp.a"))
59       Вызывает PublicAdditionalLibraries.Add(Path.Combine(DeployDir, "lib", PlatformDir, "libOpenColorIO.a"))
61       Записывает в bIsPlatformAdded значение true
65 Вызывает PublicDefinitions.Add("WITH_OCIO_LIB=" + (bIsPlatformAdded ? "1" : "0"))
```

<a id="sym-23752"></a>

## OpenGL

Source/ThirdParty/OpenGL/OpenGL.Build.cs, строка 6 · method

```
OpenGL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–25

```
8 Записывает в Type значение ModuleType.External
10 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
12 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
14   Вызывает PublicSystemLibraries.Add("opengl32.lib")
16 Иначе
16   Если Target.Platform == UnrealTargetPlatform.Mac
18     Вызывает PublicFrameworks.Add("OpenGL")
19     Вызывает PublicFrameworks.Add("QuartzCore")
21   Иначе
21     Если Target.Platform == UnrealTargetPlatform.IOS
23       Вызывает PublicFrameworks.Add("OpenGLES")
```

<a id="sym-23753"></a>

## OpenSSL

Source/ThirdParty/OpenSSL/OpenSSL.Build.cs, строка 8 · method

```
OpenSSL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–83

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string OpenSSLVersion = "1.1.1t";
13 Объявляет — string IncOpenSSLPath = Path.Combine(ModuleDirectory, OpenSSLVersion, "include");
14 Объявляет — string LibOpenSSLPath = Path.Combine(PlatformModuleDirectory, OpenSSLVersion, "lib");
15 Объявляет — string PlatformSubdir = PlatformSubdirectoryName;
17 Объявляет — string ConfigFolder = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release";
19 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
22   Объявляет — string IncPlatformName = Target.IsInPlatformGroup(UnrealPlatformGroup.IOS) ? "IOS" : PlatformSubdir;
23   Вызывает PublicSystemIncludePaths.Add(Path.Combine(IncOpenSSLPath, IncPlatformName))
25   Объявляет — string LibPath = Path.Combine(LibOpenSSLPath, PlatformSubdir);
27   Объявляет — bool bIsSimulator = (Target.Platform != UnrealTargetPlatform.Mac) && (Target.Architecture == UnrealArch.IOSSimulator || Target.Architecture == UnrealArch.TVOSSimulator);
29   Объявляет — string LibExt = bIsSimulator ? ".sim.a" : ".a";
30   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libssl" + LibExt))
31   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libcrypto" + LibExt))
33 Иначе
33   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
35     Если Target.Architecture == UnrealArch.Arm64
37       Записывает в PlatformSubdir значение "WinArm64"
40     Иначе
41       Объявляет — string VSVersion = "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
42       Записывает в PlatformSubdir значение Path.Combine("Win64", VSVersion)
46     Вызывает PublicSystemIncludePaths.Add(Path.Combine(IncOpenSSLPath, PlatformSubdir))
49     Объявляет — string LibPath = Path.Combine(LibOpenSSLPath, PlatformSubdir, ConfigFolder);
51     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libssl.lib"))
52     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libcrypto.lib"))
53     Вызывает PublicSystemLibraries.Add("crypt32.lib")
55   Иначе
55     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
57       Объявляет — string IncludePath = Path.Combine(IncOpenSSLPath, "Unix");
58       Объявляет — string LibraryPath = Path.Combine(LibOpenSSLPath, "Unix", Target.Architecture.LinuxName);
60       Вызывает PublicSystemIncludePaths.Add(IncludePath)
61       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libssl.a"))
62       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libcrypto.a"))
64     Иначе
64       Если Target.Platform == UnrealTargetPlatform.Android
66         Объявляет — string IncludePath = Path.Combine(IncOpenSSLPath, "Android");
67         Объявляет — string LibraryPath = Path.Combine(LibOpenSSLPath, "Android");
69         Объявляет — string[] Architectures = new string[] { "ARM64", "x86", "x64", };
75         Вызывает PublicSystemIncludePaths.Add(IncludePath)
77         Перебор — foreach(var Architecture in Architectures)
79           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, Architecture, "libcrypto.a"))
80           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, Architecture, "libssl.a"))
```

<a id="sym-23754"></a>

## OpenSubdiv

Source/ThirdParty/OpenSubdiv/OpenSubdiv.Build.cs, строка 8 · method

```
OpenSubdiv(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–58

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "OpenSubdiv-3.7.0");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
18 Объявляет — string LibPostfix = bDebug ? "_d" : "";
20 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
22   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
28   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "osdCPU" + LibPostfix + ".lib"))
30   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "osdGPU" + LibPostfix + ".lib"))
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Mac
35     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
40     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "libosdCPU" + LibPostfix + ".a"))
42     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "libosdGPU" + LibPostfix + ".a"))
45   Иначе
45     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
47       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
55       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "libosdCPU" + LibPostfix + ".a"))
```

<a id="sym-23755"></a>

## OpenVDB

Source/ThirdParty/OpenVDB/OpenVDB.Build.cs, строка 10 · method

```
OpenVDB(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–85

```
13 Записывает в Type значение ModuleType.External
15 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
19 Записывает в bUseRTTI значение false
20 Записывает в bEnableExceptions значение false
22 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "openvdb-13.0.0");
24 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
26 Вызывает PublicDefinitions.Add("OPENVDB_STATICLIB")
28 Объявляет — string LibPostfix = bDebug ? "_d" : "";
30 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
32   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
38   Объявляет — string StaticLibName = "libopenvdb" + LibPostfix + ".lib";
40   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
43 Иначе
43   Если Target.Platform == UnrealTargetPlatform.Mac
45     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
50     Объявляет — string StaticLibName = "libopenvdb" + LibPostfix + ".a";
52     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
55   Иначе
55     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
57       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
63       Объявляет — string StaticLibName = "libopenvdb" + LibPostfix + ".a";
65       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
69 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Boost" } )
76 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "IntelTBB" } )
83 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Blosc")
84 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
```

<a id="sym-23756"></a>

## OpenXR

Source/ThirdParty/OpenXR/OpenXR.Build.cs, строка 12 · method

```
OpenXR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–61

```
14 Записывает в Type значение ModuleType.External
16 Вызывает PublicSystemIncludePaths.Add(RootPath + "/include")
17 Вызывает PublicDefinitions.Add("XR_NO_PROTOTYPES")
19 Если Target.Platform == UnrealTargetPlatform.Win64
21   Объявляет — string PlatformDir = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "win64";
22   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LoaderPath, PlatformDir, "openxr_loader.lib"))
24   Вызывает PublicDelayLoadDLLs.Add("openxr_loader.dll")
25   Вызывает RuntimeDependencies.Add(Path.Combine("$(EngineDir)/Binaries/ThirdParty/OpenXR", PlatformDir, "openxr_loader.dll"))
27 Иначе
27   Если Target.Platform == UnrealTargetPlatform.Linux
29     Объявляет — string OpenXRPath = "$(EngineDir)/Binaries/ThirdParty/OpenXR/linux/x86_64-unknown-linux-gnu/libopenxr_loader.so";
31     Вызывает PublicAdditionalLibraries.Add(OpenXRPath)
32     Вызывает RuntimeDependencies.Add(OpenXRPath)
34   Иначе
34     Если Target.Platform == UnrealTargetPlatform.LinuxArm64
36       Объявляет — string OpenXRPath = "$(EngineDir)/Binaries/ThirdParty/OpenXR/LinuxArm64/aarch64-unknown-linux-gnueabi/libopenxr_loader.so";
38       Вызывает PublicAdditionalLibraries.Add(OpenXRPath)
39       Вызывает RuntimeDependencies.Add(OpenXRPath)
41     Иначе
41       Если Target.Platform == UnrealTargetPlatform.Android
44         Объявляет — string[] Architectures = new string[] { "arm64-v8a", "armeabi-v7a", "x86", "x86_64", };
51         Объявляет — string BasePath = "$(EngineDir)/Binaries/ThirdParty/OpenXR/";
52         Перебор — foreach (string Architecture in Architectures)
54           Объявляет — string OpenXRPath = Path.Combine(BasePath, "Android", Architecture, "libopenxr_loader.so");
55           Вызывает PublicAdditionalLibraries.Add(OpenXRPath)
56           Вызывает RuntimeDependencies.Add(OpenXRPath)
59         Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", "Source/ThirdParty/OpenXR/OpenXR_APL.xml")
```

<a id="sym-23757"></a>

## PLCrashReporter

Source/ThirdParty/PLCrashReporter/PLCrashReporter.Build.cs, строка 8 · method

```
PLCrashReporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–55

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string PLGitRepoRoot = "PLCrashReporter-1.12.0";
14 Объявляет — string[] PLDefines = new string[] {};
16 Объявляет — string PLCrashReporterPath = Path.Combine(Target.UEThirdPartySourceDirectory,"PLCrashReporter");
17 Объявляет — string PLSourcePath = Path.Combine(PLCrashReporterPath,PLGitRepoRoot,"Source");
18 Объявляет — string LibConfig = "Release";
19 Объявляет — string DefaultLibFolder = "lib-Xcode-16.2";
20 Объявляет — string PLLibPath = Path.Combine(PLCrashReporterPath, "lib", DefaultLibFolder);
22 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.IOS
24   Вызывает PublicSystemIncludePaths.Add(PLSourcePath)
26   Если Target.Platform == UnrealTargetPlatform.IOS && Target.Architecture == UnrealArch.IOSSimulator
28     Записывает в LibConfig значение "Simulator"
30   Иначе
30     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
32       Записывает в LibConfig значение "Debug"
35     Иначе
36       Записывает в LibConfig значение "Release"
39   Объявляет — string LibDir = Path.Combine(PLLibPath, Target.Platform.ToString(), LibConfig);
41   Если Target.Platform == UnrealTargetPlatform.IOS
45     Объявляет — DirectoryReference LibDirRef = new DirectoryReference(LibDir);
46     Объявляет — DirectoryReference FixedLibDirRef = DirectoryReference.FindCorrectCase(LibDirRef);
48     Записывает в LibDir значение FixedLibDirRef.FullName
51   Объявляет — string Lib = Path.Combine(LibDir, "libCrashReporter.a");
52   Вызывает PublicAdditionalLibraries.Add(Lib)
53   Вызывает PublicDefinitions.AddRange(PLDefines)
```

<a id="sym-23758"></a>

## Perforce

Source/ThirdParty/Perforce/Perforce.Build.cs, строка 8 · method

```
Perforce(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–101

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
15   Объявляет — string Windows_P4APIPath = Target.UEThirdPartySourceDirectory + "Perforce/p4api-2021.2/";
17   Объявляет — string PlatformSubdir = Target.Platform.ToString();
18   Объявляет — string VisualStudioVersionFolder = "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
20   Объявляет — string IncludeFolder = Path.Combine(Windows_P4APIPath, "Include", PlatformSubdir, VisualStudioVersionFolder);
21   Вызывает PublicSystemIncludePaths.Add(IncludeFolder)
23   Объявляет — string ConfigPath = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release";
24   Объявляет — string LibFolder = Path.Combine(Windows_P4APIPath, "Lib", PlatformSubdir, VisualStudioVersionFolder, ConfigPath);
25   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libclient.lib"))
26   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "librpc.lib"))
27   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libsupp.lib"))
29   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4api.lib"))
30   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script.lib"))
31   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_c.lib"))
32   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_curl.lib"))
33   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_sqlite.lib"))
35 Иначе
35   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
37     Объявляет — string Windows_P4APIPath = Target.UEThirdPartySourceDirectory + "Perforce/p4api-2025.1/";
39     Объявляет — string PlatformSubdir = Target.Platform.ToString();
41     Объявляет — string IncludeFolder = Path.Combine(Windows_P4APIPath, PlatformSubdir, "Include");
42     Вызывает PublicSystemIncludePaths.Add(IncludeFolder)
44     Объявляет — string LibFolder = Path.Combine(Windows_P4APIPath, PlatformSubdir, "Lib", Target.Architecture.WindowsLibDir);
45     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libclient.lib"))
46     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "librpc.lib"))
47     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libsupp.lib"))
49     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4api.lib"))
50     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script.lib"))
51     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_c.lib"))
52     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_curl.lib"))
53     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibFolder, "libp4script_sqlite.lib"))
56   Иначе
57     Объявляет — string LibFolder = "Lib/";
58     Объявляет — string IncludeName = "Include";
59     Объявляет — string IncludeSuffix = "";
60     Объявляет — string LibPrefix = "";
61     Объявляет — string LibPostfixAndExt = ".";
62     Объявляет — string P4APIPath = Target.UEThirdPartySourceDirectory + "Perforce/p4api-2015.2/";
64     Если Target.Platform == UnrealTargetPlatform.Mac
67       Записывает в P4APIPath значение Target.UEThirdPartySourceDirectory + "Perforce/p4api-2022.1/"
68       Обновляет LibFolder операцией += с "Mac"
69       Обновляет IncludeSuffix операцией += с "/Mac"
71     Иначе
71       Если Target.Platform == UnrealTargetPlatform.Linux
73         Записывает в P4APIPath значение Target.UEThirdPartySourceDirectory + "Perforce/p4api-2018.1/"
74         Обновляет LibFolder операцией += с "Linux"
75         Обновляет IncludeSuffix операцией += с "/Linux"
78     Записывает в LibPrefix значение P4APIPath + LibFolder + "/"
79     Записывает в LibPostfixAndExt значение ".a"
81     Вызывает PublicSystemIncludePaths.Add(P4APIPath + IncludeName + IncludeSuffix)
82     Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libclient" + LibPostfixAndExt)
84     Если Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Mac
86       Вызывает PrivateDependencyModuleNames.Add("SSL")
89     Если Target.Platform == UnrealTargetPlatform.Mac
91       Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libp4api" + LibPostfixAndExt)
92       Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libp4script" + LibPostfixAndExt)
93       Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libp4script_c" + LibPostfixAndExt)
94       Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libp4script_curl" + LibPostfixAndExt)
95       Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libp4script_sqlite" + LibPostfixAndExt)
98     Вызывает PublicAdditionalLibraries.Add(LibPrefix + "librpc" + LibPostfixAndExt)
99     Вызывает PublicAdditionalLibraries.Add(LibPrefix + "libsupp" + LibPostfixAndExt)
```

<a id="sym-23759"></a>

## Protobuf

Source/ThirdParty/Protobuf/Protobuf.Build.cs, строка 10 · method

```
Protobuf(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–50

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicDependencyModuleNames.Add("zlib")
15 Вызывает PublicDependencyModuleNames.Add("abseil")
17 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
18 Объявляет — string LibraryPath = Path.Combine(VersionPath, "lib");
20 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
22 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
24   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libprotobuf.a"))
25   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libutf8_range.a"))
26   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libutf8_validity.a"))
27   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libupb.a"))
29 Иначе
29   Если Target.Platform == UnrealTargetPlatform.Mac
31     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libprotobuf.a"))
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libutf8_range.a"))
33     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libutf8_validity.a"))
34     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libupb.a"))
36   Иначе
36     Если Target.Platform == UnrealTargetPlatform.Win64
38       Объявляет — string ArchLibDir = Target.Architecture.WindowsLibDir;
39       Если Target.WindowsPlatform.Compiler.IsClang()
41         Записывает в ArchLibDir значение $"{ArchLibDir}-clang"
43       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", ArchLibDir, "Release", "libprotobuf.lib"))
44       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", ArchLibDir, "Release", "libutf8_range.lib"))
45       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", ArchLibDir, "Release", "libutf8_validity.lib"))
46       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", ArchLibDir, "Release", "libupb.lib"))
49 Вызывает PublicDefinitions.Add("WITH_PROTOBUF")
```

<a id="sym-23760"></a>

## Python3

Source/ThirdParty/Python3/Python3.Build.cs, строка 10 · method

```
Python3(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–95

```
12 Записывает в Type значение ModuleType.External
17 Если !Target.bCompilePython
19   Вызывает PublicDefinitions.Add("WITH_PYTHON=0")
20   Завершает вызов без значения
23 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
25 Объявляет — PythonSDKPaths PythonSDK = null;
27 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
31   Объявляет — var PythonRoot = System.Environment.GetEnvironmentVariable("UE_PYTHON_DIR");
32   Если PythonRoot != null
34     Записывает в PythonSDK значение DiscoverPythonSDK(PythonRoot)
35     Если !PythonSDK.IsValid()
37       Записывает в PythonSDK значение null
43 Если PythonSDK == null
47   Объявляет — var PotentialSDKs = GetPotentialPythonSDKs(Target);
48   Перебор — foreach (var PotentialSDK in PotentialSDKs)
50     Если PotentialSDK.IsValid()
52       Записывает в PythonSDK значение PotentialSDK
53       Выходит из ближайшего цикла или switch — break;
58 Если PythonSDK == null
60   Вызывает PublicDefinitions.Add("WITH_PYTHON=0")
61   Вызывает Console.WriteLine("Python SDK not found")
64 Иначе
66   Объявляет — string EngineRelativePythonRoot = PythonSDK.PythonRoot;
67   Объявляет — var IsEnginePython = EngineRelativePythonRoot.StartsWith(EngineDir);
68   Если IsEnginePython
71     Записывает в EngineRelativePythonRoot значение EngineRelativePythonRoot.Remove(0, EngineDir.Length)
72     Перебор — foreach(string FileName in Directory.EnumerateFiles(PythonSDK.PythonRoot, "*", SearchOption.AllDirectories))
74       Если !FileName.EndsWith(".pyc", System.StringComparison.OrdinalIgnoreCase)
76         Вызывает RuntimeDependencies.Add(FileName)
79     Записывает в EngineRelativePythonRoot значение Path.Combine("{ENGINE_DIR}", EngineRelativePythonRoot)
82   Вызывает PublicDefinitions.Add("WITH_PYTHON=1")
83   Вызывает PublicDefinitions.Add(string.Format("UE_PYTHON_DIR=\"{0}\"", EngineRelativePythonRoot.Replace('\\', '/')))
86   Если Target.Platform == UnrealTargetPlatform.Win64
88     Вызывает PublicDefinitions.Add("HAVE_ROUND=1")
91   Вызывает PublicSystemIncludePaths.AddRange(PythonSDK.PythonIncludePaths)
92   Вызывает PublicAdditionalLibraries.AddRange(PythonSDK.PythonLibs)
93   Вызывает AppendPythonRuntimeDependencies(Target, IsEnginePython)
```

<a id="sym-23761"></a>

## GetPotentialPythonSDKs

Source/ThirdParty/Python3/Python3.Build.cs, строка 109 · method

```
GetPotentialPythonSDKs(ReadOnlyTargetRules Target)
```

AST · строки 109–169

```
111 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
114 Объявляет — var PythonBinaryTPSDir = Path.Combine(EngineDir, "Binaries", "ThirdParty", "Python3");
115 Объявляет — var PythonSourceTPSDir = Path.Combine(EngineDir, "Source", "ThirdParty", "Python3");
117 Объявляет — var PotentialSDKs = new List<PythonSDKPaths>();
120 Если Target.Platform == UnrealTargetPlatform.Win64
122   Объявляет — var PlatformDir = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64";
124   Вызывает PotentialSDKs.AddRange( new PythonSDKPaths[] { new PythonSDKPaths(Path.Combine(PythonBinaryTPSDir, PlatformDir), new List<string>() { Path.Combine(PythonSourceTPSDir, PlatformDir, "include") }, new List<string>() { Path.Combine(PythonSourceTPSDir, PlatformDir, "libs", "python311.lib") }), // If you uncomment/add a discovery path here, ensure to discover the 64-bit version of Python. As of Python 3.9.7, the 32-bit version still available on Windows (and will crash the engine if used). To avoid editing this file, use UE_PYTHON_DIR environment variable. //DiscoverPythonSDK("C:/Program Files/Python311"), //DiscoverPythonSDK("C:/Python311"), } )
134 Иначе
134   Если Target.Platform == UnrealTargetPlatform.Mac
136     Вызывает PotentialSDKs.AddRange( new PythonSDKPaths[] { new PythonSDKPaths( Path.Combine(PythonBinaryTPSDir, "Mac"), new List<string>() { Path.Combine(PythonSourceTPSDir, "Mac", "include") }, new List<string>() { Path.Combine(PythonBinaryTPSDir, "Mac", "lib", "libpython3.11.dylib") }), } )
149   Иначе
149     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
151       Если Target.Architecture == UnrealArch.X64
153         Объявляет — var PlatformDir = Target.Platform.ToString();
155         Вызывает PotentialSDKs.AddRange( new PythonSDKPaths[] { new PythonSDKPaths( Path.Combine(PythonBinaryTPSDir, PlatformDir), new List<string>() { Path.Combine(PythonSourceTPSDir, PlatformDir, "include") }, new List<string>() { Path.Combine(PythonSourceTPSDir, PlatformDir, "lib", "libpython3.11.a") }), })
164         Вызывает PublicSystemLibraries.Add("util")
168 Возвращает PotentialSDKs
```

<a id="sym-23762"></a>

## AppendPythonRuntimeDependencies

Source/ThirdParty/Python3/Python3.Build.cs, строка 171 · method

```
AppendPythonRuntimeDependencies(ReadOnlyTargetRules Target, bool IsEnginePython)
```

AST · строки 171–192

```
173 Если Target.Platform == UnrealTargetPlatform.Linux && IsEnginePython
175   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/Python3/Linux/lib/libpython3.11.so.1.0")
181 Если Target.Platform == UnrealTargetPlatform.Win64 && IsEnginePython && (Target.LinkType == TargetLinkType.Monolithic || Target.bMergeModules)
183   Если Target.Architecture == UnrealArch.Arm64
185     Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/arm64/python311.dll", "$(EngineDir)/Binaries/ThirdParty/Python3/WinArm64/python311.dll", StagedFileType.NonUFS)
188   Иначе
189     Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/python311.dll", "$(EngineDir)/Binaries/ThirdParty/Python3/Win64/python311.dll", StagedFileType.NonUFS)
```

<a id="sym-23763"></a>

## DiscoverPythonSDK

Source/ThirdParty/Python3/Python3.Build.cs, строка 194 · method

```
DiscoverPythonSDK(string InPythonRoot)
```

AST · строки 194–272

```
196 Объявляет — string PythonRoot = InPythonRoot;
197 Объявляет — List<string> PythonIncludePaths = null;
198 Объявляет — List<string> PythonLibs = null;
201 Если PythonRoot != null
203   Объявляет — var PythonIncludePath = Path.Combine(PythonRoot, "include");
204   Если Target.Platform == UnrealTargetPlatform.Mac
207     Если Directory.Exists(PythonIncludePath)
209       Объявляет — string[] MatchingIncludePaths = Directory.GetDirectories(PythonIncludePath, "python*");
210       Если MatchingIncludePaths.Length > 0
212         Записывает в PythonIncludePath значение Path.Combine(PythonIncludePath, Path.GetFileName(MatchingIncludePaths[0]))
216   Если Directory.Exists(PythonIncludePath)
218     Записывает в PythonIncludePaths значение new List<string> { PythonIncludePath }
221   Иначе
222     Записывает в PythonRoot значение null
227 Если PythonRoot != null
229   Объявляет — string LibFolder = null;
230   Объявляет — string LibNamePattern = null;
231   Если Target.Platform == UnrealTargetPlatform.Win64
233     Записывает в LibFolder значение "libs"
234     Записывает в LibNamePattern значение "python311.lib"
236   Иначе
236     Если Target.Platform == UnrealTargetPlatform.Mac
238       Записывает в LibFolder значение "lib"
239       Записывает в LibNamePattern значение "libpython3.11.dylib"
241     Иначе
241       Если Target.Platform == UnrealTargetPlatform.Linux
243         Записывает в LibFolder значение "lib"
244         Записывает в LibNamePattern значение "libpython3.11.so"
247   Если LibFolder != null && LibNamePattern != null
249     Объявляет — var PythonLibPath = Path.Combine(PythonRoot, LibFolder);
251     Если Directory.Exists(PythonLibPath)
253       Объявляет — string[] MatchingLibFiles = Directory.GetFiles(PythonLibPath, LibNamePattern);
254       Если MatchingLibFiles.Length > 0
256         Записывает в PythonLibs значение new List<string>()
257         Перебор — foreach (var MatchingLibFile in MatchingLibFiles)
259           Вызывает PythonLibs.Add(MatchingLibFile)
265   Если PythonLibs == null
267     Записывает в PythonRoot значение null
271 Возвращает new PythonSDKPaths(PythonRoot, PythonIncludePaths, PythonLibs)
```

<a id="sym-23764"></a>

## PythonSDKPaths

Source/ThirdParty/Python3/Python3.Build.cs, строка 276 · method

```
PythonSDKPaths(string InPythonRoot, List<string> InPythonIncludePaths, List<string> InPythonLibs)
```

Границы Ctags · строки 276–281

```
278 Записывает в PythonRoot значение InPythonRoot
279 Записывает в PythonIncludePaths значение InPythonIncludePaths
280 Записывает в PythonLibs значение InPythonLibs
```

<a id="sym-23765"></a>

## IsValid

Source/ThirdParty/Python3/Python3.Build.cs, строка 283 · method

```
IsValid()
```

AST · строки 283–286

```
285 Возвращает PythonRoot != null && Directory.Exists(PythonRoot)
```

<a id="sym-23766"></a>

## RapidJSON

Source/ThirdParty/RapidJSON/RapidJSON.Build.cs, строка 8 · method

```
RapidJSON(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–14

```
10 Записывает в Type значение ModuleType.External
11 Записывает в IWYUSupport значение IWYUSupport.None
13 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "RapidJSON", "1.1.0"))
```

<a id="sym-23767"></a>

## RenderDoc

Source/ThirdParty/RenderDoc/RenderDoc.Build.cs, строка 7 · method

```
RenderDoc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в Type значение ModuleType.External
11 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
14   Объявляет — string ApiPath = Target.UEThirdPartySourceDirectory + "RenderDoc/";
15   Вызывает PublicSystemIncludePaths.Add(ApiPath)
```

<a id="sym-23768"></a>

## SDL3

Source/ThirdParty/SDL3/SDL3.Build.cs, строка 14 · method

```
SDL3(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–35

```
16 Записывает в Type значение ModuleType.External
19 Вызывает PublicDefinitions.Add("SDL_WITH_EPIC_EXTENSIONS=1")
21 Вызывает PublicSystemIncludePaths.Add(SDL3IncPath)
23 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
25   Если Target.Configuration == UnrealTargetConfiguration.Debug
28     Вызывает PublicAdditionalLibraries.Add(Path.Combine(SDL3LibPath, "Unix", Target.Architecture.LinuxName, "libSDL3_fPIC_Debug.a"))
31   Иначе
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(SDL3LibPath, "Unix", Target.Architecture.LinuxName, "libSDL3_fPIC.a"))
```

<a id="sym-23769"></a>

## SPIRVReflect

Source/ThirdParty/SPIRV-Reflect/SPIRVReflect.Build.cs, строка 8 · method

```
SPIRVReflect(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–56

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "SPIRV-Reflect/SPIRV-Reflect"))
14 Объявляет — string LibPath = Path.Combine(Target.UEThirdPartySourceDirectory, "SPIRV-Reflect/lib/");
15 Если Target.Platform == UnrealTargetPlatform.Mac
17   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
19     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "Mac/libSPIRV-Reflectd.a"))
22   Иначе
23     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "Mac/libSPIRV-Reflect.a"))
26 Иначе
26   Если Target.Platform == UnrealTargetPlatform.Win64
28     Если Target.Architecture == UnrealArch.Arm64
30       Записывает в LibPath значение Path.Combine(LibPath, "WinArm64", "VS2017")
33     Иначе
34       Записывает в LibPath значение Path.Combine(LibPath, "Win64", "VS2017")
37     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
39       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "SPIRV-Reflectd.lib"))
42     Иначе
43       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "SPIRV-Reflect.lib"))
46   Иначе
46     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
48       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "Linux", Target.Architecture.LinuxName, "libSPIRV-Reflect.a"))
51     Иначе
52       Объявляет — string Err = string.Format("Attempt to build against SPIRV-Reflect on unsupported platform {0}", Target.Platform);
53       Вызывает System.Console.WriteLine(Err)
54       Выбрасывает исключение — throw new BuildException(Err);
```

<a id="sym-23770"></a>

## ShaderConductor

Source/ThirdParty/ShaderConductor/ShaderConductor.Build.cs, строка 9 · method

```
ShaderConductor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Записывает в bRequiresPlatformSDK значение true
13 Записывает в Type значение ModuleType.External
15 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "ShaderConductor", "ShaderConductor", "Include"))
17 Если Target.Platform == UnrealTargetPlatform.Mac
19   Объявляет — string SCBinariesDir = Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", "Mac");
20   Вызывает AddDependency(SCBinariesDir, "libdxcompiler.dylib")
21   Вызывает AddDependency(SCBinariesDir, "libShaderConductor.dylib")
23 Иначе
23   Если Target.Platform == UnrealTargetPlatform.Win64
25     Объявляет — string SCArchDir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64";
26     Объявляет — string SCBinariesDir = Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", SCArchDir);
27     Вызывает AddDependency(SCBinariesDir, "dxcompiler.dll")
28     Вызывает AddDependency(SCBinariesDir, "ShaderConductor.dll", bAddPDB: true)
30     Объявляет — string SCLibPath = Path.Combine(Target.UEThirdPartySourceDirectory, "ShaderConductor", "ShaderConductor", "lib", SCArchDir, "ShaderConductor.lib");
31     Вызывает PublicAdditionalLibraries.Add(SCLibPath)
33   Иначе
33     Если Target.Platform == UnrealTargetPlatform.Linux
35       Объявляет — string SCBinariesDir = Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", "Linux", "x86_64-unknown-linux-gnu");
36       Вызывает AddDependency(SCBinariesDir, "libdxcompiler.so")
37       Вызывает AddDependency(SCBinariesDir, "libShaderConductor.so")
40     Иначе
41       Объявляет — string Err = string.Format("Attempt to build against ShaderConductor on unsupported platform {0}", Target.Platform);
42       Вызывает System.Console.WriteLine(Err)
43       Выбрасывает исключение — throw new BuildException(Err);
```

<a id="sym-23771"></a>

## AddDependency

Source/ThirdParty/ShaderConductor/ShaderConductor.Build.cs, строка 47 · method

```
AddDependency(string BinariesDir, string Filename, bool bAddPDB = false)
```

AST · строки 47–71

```
49 Объявляет — string FullPath = Path.Combine(BinariesDir, Filename);
50 Если Target.Platform == UnrealTargetPlatform.Win64
52   Вызывает PublicDelayLoadDLLs.Add(Filename)
53   Вызывает RuntimeDependencies.Add(FullPath, StagedFileType.NonUFS)
54   Если bAddPDB
56     Вызывает RuntimeDependencies.Add(Path.ChangeExtension(FullPath, ".pdb"), StagedFileType.DebugNonUFS)
59 Иначе
59   Если Target.Platform == UnrealTargetPlatform.Mac
61     Вызывает PublicDelayLoadDLLs.Add(FullPath)
62     Вызывает RuntimeDependencies.Add(FullPath)
63     Вызывает PublicAdditionalLibraries.Add(FullPath)
65   Иначе
65     Если Target.Platform == UnrealTargetPlatform.Linux
67       Вызывает PublicDelayLoadDLLs.Add(FullPath)
68       Вызывает RuntimeDependencies.Add(FullPath)
69       Вызывает PublicAdditionalLibraries.Add(FullPath)
```

<a id="sym-23772"></a>

## SoundTouchZ

Source/ThirdParty/SoundTouchZ/SoundTouchZ.Build.cs, строка 40 · method

```
SoundTouchZ(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 40–71

```
42 Записывает в Type значение ModuleType.External
44 Вызывает PublicDefinitions.Add(String.Format("WITH_SOUNDTOUCHZ={0}", bPlatformSupportsSoundTouchZ ? 1 : 0))
45 Вызывает PublicSystemIncludePaths.Add(IncludeDir)
47 Если bPlatformSupportsSoundTouchZ
49   Если Target.Platform == UnrealTargetPlatform.Android
51     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryRootDir, "lib", "Android", "arm64", "Release", "libSoundTouchZ.a"))
53   Иначе
53     Если Target.Platform == UnrealTargetPlatform.IOS
55       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryRootDir, "lib", "IOS", "Release", "libSoundTouchZ.a"))
57     Иначе
57       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
59         Объявляет — string PlatformSubdir = Target.Architecture == UnrealArch.Arm64 ? "Win64/arm64" : "Win64";
60         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryRootDir, "lib", PlatformSubdir, "Release", "SoundTouchZ.lib"))
62       Иначе
62         Если Target.Platform == UnrealTargetPlatform.Mac
64           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryRootDir, "lib", "Mac", "Release", "libSoundTouchZ.a"))
66         Иначе
66           Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
68             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryRootDir, "lib", "Linux", Target.Architecture.LinuxName, "libSoundTouchZ.a"))
```

<a id="sym-23773"></a>

## SpeedTree

Source/ThirdParty/SpeedTree/SpeedTree.Build.cs, строка 7 · method

```
SpeedTree(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–71

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — var bPlatformAllowed = ((Target.Platform == UnrealTargetPlatform.Win64) || (Target.Platform == UnrealTargetPlatform.Mac) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix));
14 Если bPlatformAllowed && Target.bCompileSpeedTree
17   Вызывает PublicDefinitions.Add("WITH_SPEEDTREE=1")
18   Вызывает PublicDefinitions.Add("SPEEDTREE_KEY=INSERT_KEY_HERE")
20   Объявляет — string SpeedTreePath = Target.UEThirdPartySourceDirectory + "SpeedTree/SpeedTreeSDK-v7.0/";
21   Вызывает PublicSystemIncludePaths.Add(SpeedTreePath + "Include")
23   Объявляет — string SpeedTree8Path = Target.UEThirdPartySourceDirectory + "SpeedTree/SpeedTreeDataBuffer/";
24   Вызывает PublicSystemIncludePaths.Add(SpeedTree8Path)
26   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
28     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
30       Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Windows/VC14.x64/SpeedTreeCore_Windows_v7.0_VC14_MTDLL64_Static_d.lib")
33     Иначе
34       Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Windows/VC14.x64/SpeedTreeCore_Windows_v7.0_VC14_MTDLL64_Static.lib")
37   Иначе
37     Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
39       Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
41         Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Windows/VC143.arm64/SpeedTreeCore_Windows_v7.0_VC143_MTDLLarm64_Static_d.lib")
44       Иначе
45         Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Windows/VC143.arm64/SpeedTreeCore_Windows_v7.0_VC143_MTDLLarm64_Static.lib")
48     Иначе
48       Если Target.Platform == UnrealTargetPlatform.Mac
50         Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
52           Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/MacOSX/Debug/libSpeedTreeCore.a")
55         Иначе
56           Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/MacOSX/Release/libSpeedTreeCore.a")
59       Иначе
59         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
61           Если Target.LinkType == TargetLinkType.Monolithic
63             Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Linux/" + Target.Architecture.LinuxName + "/Release/libSpeedTreeCore.a")
66           Иначе
67             Вызывает PublicAdditionalLibraries.Add(SpeedTreePath + "Lib/Linux/" + Target.Architecture.LinuxName + "/Release/libSpeedTreeCore_fPIC.a")
```

<a id="sym-23774"></a>

## Steamworks

Source/ThirdParty/Steamworks/Steamworks.build.cs, строка 10 · method

```
Steamworks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–120

```
13 Объявляет — double SteamVersionNumber = 1.64;
16 Объявляет — string SteamVersion = String.Format(CultureInfo.InvariantCulture, "v{0}", SteamVersionNumber).Replace(".", "");
18 Записывает в Type значение ModuleType.External
20 Вызывает PublicDefinitions.Add(String.Format(CultureInfo.InvariantCulture, "STEAM_SDK_VER=TEXT(\"{0}\")", SteamVersionNumber))
21 Вызывает PublicDefinitions.Add("STEAM_SDK_VER_PATH=TEXT(\"Steam" + SteamVersion + "\")")
23 Объявляет — string SdkBase = Target.UEThirdPartySourceDirectory + "Steamworks/Steam" + SteamVersion + "/sdk";
24 Если !Directory.Exists(SdkBase)
26   Объявляет — string Err = string.Format("steamworks SDK not found in {0}", SdkBase);
27   Вызывает System.Console.WriteLine(Err)
28   Выбрасывает исключение — throw new BuildException(Err);
31 Объявляет — string SteamBinariesDir = String.Format(Target.UEThirdPartyBinariesDirectory + "Steamworks/Steam{0}/", SteamVersion);
32 Объявляет — string ArchPlatformPrefix = "";
34 Если Target.Platform == UnrealTargetPlatform.Win64
36   Записывает в ArchPlatformPrefix значение "64"
37   Обновляет SteamBinariesDir операцией += с "Win64/"
41 Если Target.Type == TargetType.Server && Target.Platform == UnrealTargetPlatform.Win64
43   Объявляет — string SteamClientDll = SteamBinariesDir + String.Format("steamclient{0}.dll", ArchPlatformPrefix);
44   Объявляет — string SteamTier0Dll = SteamBinariesDir + String.Format("tier0_s{0}.dll", ArchPlatformPrefix);
45   Объявляет — string SteamVstDll = SteamBinariesDir + String.Format("vstdlib_s{0}.dll", ArchPlatformPrefix);
47   Если File.Exists(SteamClientDll) && File.Exists(SteamTier0Dll) && File.Exists(SteamVstDll)
49     Вызывает System.Console.WriteLine("Linking with bundled steamclient binaries")
50     Вызывает RuntimeDependencies.Add(SteamClientDll)
51     Вызывает RuntimeDependencies.Add(SteamTier0Dll)
52     Вызывает RuntimeDependencies.Add(SteamVstDll)
57 Вызывает PublicSystemIncludePaths.Add(SdkBase + "/public")
60 Объявляет — string LibraryPath = SdkBase + "/redistributable_bin/";
61 Если Target.Platform == UnrealTargetPlatform.Win64
63   Обновляет LibraryPath операцией += с "win64/"
65   Вызывает PublicAdditionalLibraries.Add(LibraryPath + String.Format("steam_api{0}.lib", ArchPlatformPrefix))
66   Вызывает PublicDelayLoadDLLs.Add(String.Format("steam_api{0}.dll", ArchPlatformPrefix))
67   Вызывает RuntimeDependencies.Add(SteamBinariesDir + String.Format("steam_api{0}.dll", ArchPlatformPrefix))
69 Иначе
69   Если Target.Platform == UnrealTargetPlatform.Mac
71     Обновляет LibraryPath операцией += с "osx/"
72     Обновляет SteamBinariesDir операцией += с "Mac/"
73     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libsteam_api.dylib")
75     Вызывает RuntimeDependencies.Add("$(BinaryOutputDir)/libsteam_api.dylib", LibraryPath + "libsteam_api.dylib")
77   Иначе
77     Если Target.Platform == UnrealTargetPlatform.Linux
79       Если Target.LinkType == TargetLinkType.Monolithic
81         Обновляет LibraryPath операцией += с "linux64/"
82         Вызывает PublicAdditionalLibraries.Add(LibraryPath + "libsteam_api.so")
85       Иначе
86         Обновляет LibraryPath операцией += с "linux64/libsteam_api.so"
87         Вызывает PublicDelayLoadDLLs.Add(LibraryPath)
90       Обновляет SteamBinariesDir операцией += с Target.Architecture.LinuxName
92       Вызывает PrivateRuntimeLibraryPaths.Add(SteamBinariesDir)
93       Вызывает PublicAdditionalLibraries.Add(SteamBinariesDir + "/libsteam_api.so")
94       Вызывает RuntimeDependencies.Add(SteamBinariesDir + "/libsteam_api.so")
96     Иначе
96       Если Target.Platform == UnrealTargetPlatform.Android
98         Обновляет SteamBinariesDir операцией += с "androidarm64"
99         Записывает в LibraryPath значение LibraryPath + "android/arm64/libsteam_api.so"
101         Если !Directory.Exists(SteamBinariesDir)
103           Объявляет — string Err = string.Format("steamworks bins directory not found in not found in {0}", SteamBinariesDir);
104           Вызывает System.Console.WriteLine(Err)
105           Выбрасывает исключение — throw new BuildException(Err);
108         Если !File.Exists(LibraryPath)
110           Объявляет — string Err = string.Format("steamworks lib not found in not found in {0}", LibraryPath);
111           Вызывает System.Console.WriteLine(Err)
112           Выбрасывает исключение — throw new BuildException(Err);
115         Вызывает PublicAdditionalLibraries.Add(LibraryPath)
117         Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
118         Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "Steamworks_APL.xml"))
```

<a id="sym-23775"></a>

## SuperLuminal

Source/ThirdParty/SuperLuminal/SuperLuminal.Build.cs, строка 10 · method

```
SuperLuminal(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–63

```
12 Записывает в Type значение ModuleType.External
14 Вложенное определение — string GetLibPath(string CrtFolder) => Path.Combine(ModuleDirectory, "Lib", Target.Architecture.WindowsLibDir, CrtFolder, "SuperLuminal.lib");
16 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.Configuration != UnrealTargetConfiguration.Shipping && (Target.Architecture == UnrealArch.X64 || Target.Architecture == UnrealArch.Arm64ec)
20   Объявляет — string SuperluminalInstallDir = OperatingSystem.IsWindows() ? Microsoft.Win32.Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Superluminal\Performance", "InstallDir", null) as string : null;
21   Если String.IsNullOrEmpty(SuperluminalInstallDir)
23     Записывает в SuperluminalInstallDir значение Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "Superluminal", "Performance")
26   Объявляет — string SuperluminalApiDir = Path.Combine(SuperluminalInstallDir, "API");
27   Объявляет — string SuperluminalLibDir = Path.Combine(SuperluminalApiDir, "lib", Target.Architecture.WindowsLibDir);
29   Если Target.Configuration != UnrealTargetConfiguration.Shipping && File.Exists(Path.Combine(SuperluminalApiDir, "include/Superluminal/PerformanceAPI_capi.h"))
32     Объявляет — string PerformanceLib;
33     Объявляет — string Crt;
34     Если Target.bDebugBuildsActuallyUseDebugCRT == true && Target.Configuration == UnrealTargetConfiguration.Debug
36       Записывает в PerformanceLib значение "PerformanceAPI_MDd.lib"
37       Записывает в Crt значение "MDd"
40     Иначе
41       Записывает в PerformanceLib значение "PerformanceAPI_MD.lib"
42       Записывает в Crt значение "MD"
45     Объявляет — string LibPath = GetLibPath(Crt);
47     Если FileItem.GetItemByPath(LibPath).Exists
49       Записывает в ExtraRootPath значение ("SuperLuminal", SuperluminalApiDir)
50       Вызывает PrivateDefinitions.Add("WITH_SUPERLUMINAL_PROFILER=1")
51       Вызывает PrivateIncludePaths.Add(Path.Combine(SuperluminalApiDir, "include/"))
52       Вызывает PublicAdditionalLibraries.Add(Path.Combine(SuperluminalLibDir, PerformanceLib))
53       Вызывает PublicAdditionalLibraries.Add(LibPath)
55       Завершает вызов без значения
59   Вызывает PrivateDefinitions.Add("WITH_SUPERLUMINAL_PROFILER=0")
62 Вызывает PublicAdditionalLibraries.Add(GetLibPath("Null"))
```

<a id="sym-23776"></a>

## TinyXML2

Source/ThirdParty/TinyXML2/TinyXML2.Build.cs, строка 13 · method

```
TinyXML2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–34

```
15 Записывает в Type значение ModuleType.External
17 Вызывает PublicSystemIncludePaths.Add(IncludePath)
19 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
21   Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
23     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, "Release", "tinyxml2.lib"))
26   Иначе
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", "Release", "tinyxml2.lib"))
30 Иначе
30   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libtinyxml2.a"))
```

<a id="sym-23777"></a>

## VHACD

Source/ThirdParty/VHACD/VHACD.Build.cs, строка 6 · method

```
VHACD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–55

```
8 Записывает в Type значение ModuleType.External
10 Объявляет — string VHACDDirectory = Target.UEThirdPartySourceDirectory + "VHACD/";
11 Объявляет — string VHACDLibPath = VHACDDirectory;
12 Вызывает PublicSystemIncludePaths.Add(VHACDDirectory + "public")
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Записывает в VHACDLibPath значение VHACDLibPath + "lib/Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/"
17   Если Target.Architecture == UnrealArch.Arm64
19     Обновляет VHACDLibPath операцией += с "arm64/"
22   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
24     Вызывает PublicAdditionalLibraries.Add(VHACDLibPath + "VHACDd.lib")
27   Иначе
28     Вызывает PublicAdditionalLibraries.Add(VHACDLibPath + "VHACD.lib")
31 Иначе
31   Если Target.Platform == UnrealTargetPlatform.Mac
33     Объявляет — string LibPath = VHACDDirectory + "Lib/Mac/";
34     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
36       Вызывает PublicAdditionalLibraries.Add(LibPath + "libVHACD_LIBd.a")
39     Иначе
40       Вызывает PublicAdditionalLibraries.Add(LibPath + "libVHACD_LIB.a")
42     Вызывает PublicFrameworks.AddRange(new string[] { "OpenCL" })
44   Иначе
44     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
46       Если Target.LinkType == TargetLinkType.Monolithic
48         Вызывает PublicAdditionalLibraries.Add(VHACDDirectory + "Lib/Linux/" + Target.Architecture.LinuxName + "/libVHACD.a")
51       Иначе
52         Вызывает PublicAdditionalLibraries.Add(VHACDDirectory + "Lib/Linux/" + Target.Architecture.LinuxName + "/libVHACD_fPIC.a")
```

<a id="sym-23778"></a>

## VSPerfExternalProfiler

Source/ThirdParty/VSPerfExternalProfiler/VSPerfExternalProfiler.Build.cs, строка 9 · method

```
VSPerfExternalProfiler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–17

```
11 Записывает в Type значение ModuleType.External
15 Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Lib", Target.Architecture.WindowsLibDir, "VSPerfExternalProfiler.lib"))
```

<a id="sym-23779"></a>

## Vorbis

Source/ThirdParty/Vorbis/Vorbis.Build.cs, строка 15 · method

```
Vorbis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 15–69

```
17 Записывает в Type значение ModuleType.External
19 Вызывает PublicSystemIncludePaths.Add(VorbisIncPath)
20 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
22 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
24   Если Target.Architecture == UnrealArch.Arm64
26     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, "WinArm64", "libvorbis_64.lib"))
29   Иначе
30     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, "win64", "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), "libvorbis_64.lib"))
31     Вызывает PublicDelayLoadDLLs.Add("libvorbis_64.dll")
33     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/Vorbis/Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/libvorbis_64.dll")
36 Иначе
36   Если Target.Platform == UnrealTargetPlatform.Mac
38     Объявляет — string DylibPath = Target.UEThirdPartyBinariesDirectory + "Vorbis/Mac/libvorbis.dylib";
39     Вызывает PublicDelayLoadDLLs.Add(DylibPath)
40     Вызывает RuntimeDependencies.Add(DylibPath)
42   Иначе
42     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
45       Объявляет — string[] Architectures = new string[] { "ARM64", "x64", };
50       Перебор — foreach(string Architecture in Architectures)
52         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, "Android", Architecture, "libvorbis.a"))
55     Иначе
55       Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
57         Объявляет — string LibExt = (Target.Architecture == UnrealArch.IOSSimulator) ? ".sim.a" : ".a";
58         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, PlatformSubdirectoryName, "libvorbis" + LibExt))
59         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, PlatformSubdirectoryName, "libvorbisenc" + LibExt))
60         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, PlatformSubdirectoryName, "libvorbisfile" + LibExt))
62       Иначе
62         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
64           Объявляет — string fPIC = (Target.LinkType == TargetLinkType.Monolithic) ? "" : "_fPIC";
67           Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisLibPath, "Unix", Target.Architecture.LinuxName, "libvorbis" + fPIC + ".a"))
```

<a id="sym-23780"></a>

## VorbisFile

Source/ThirdParty/Vorbis/VorbisFile.Build.cs, строка 14 · method

```
VorbisFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–58

```
16 Записывает в Type значение ModuleType.External
18 Вызывает PublicSystemIncludePaths.Add(VorbisFileIncPath)
19 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
21   Если Target.Architecture == UnrealArch.Arm64
23     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "WinArm64", "libvorbisfile_64.lib"))
26   Иначе
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "win64", "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), "libvorbisfile_64.lib"))
28     Вызывает PublicDelayLoadDLLs.Add("libvorbisfile_64.dll")
29     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/Vorbis/Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/libvorbisfile_64.dll")
32 Иначе
32   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
34     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "Android", "ARM64", "libvorbisfile.a"))
35     Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "Android", "x64", "libvorbisfile.a"))
37   Иначе
37     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
39       Объявляет — string fPIC = (Target.LinkType == TargetLinkType.Monolithic) ? "" : "_fPIC";
42       Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "Unix", Target.Architecture.LinuxName, "libvorbisfile" + fPIC + ".a"))
43       Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "Unix", Target.Architecture.LinuxName, "libvorbisenc" + fPIC + ".a"))
45     Иначе
45       Если Target.Platform == UnrealTargetPlatform.IOS
47         Объявляет — string LibExt = (Target.Architecture == UnrealArch.IOSSimulator) ? ".sim.a" : ".a";
48         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "IOS", "libvorbis" + LibExt))
49         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "IOS", "libvorbisfile" + LibExt))
50         Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "IOS", "libvorbisenc" + LibExt))
52       Иначе
52         Если Target.Platform == UnrealTargetPlatform.TVOS
54           Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "TVOS", "libvorbis.a"))
55           Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "TVOS", "libvorbisfile.a"))
56           Вызывает PublicAdditionalLibraries.Add(Path.Combine(VorbisFileLibPath, "TVOS", "libvorbisenc.a"))
```

<a id="sym-23781"></a>

## Vulkan

Source/ThirdParty/Vulkan/Vulkan.Build.cs, строка 9 · method

```
Vulkan(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Записывает в Type значение ModuleType.External
13 Объявляет — string RootPath = Target.UEThirdPartySourceDirectory + "Vulkan";
15 Вызывает PublicSystemIncludePaths.Add(RootPath + "/Include")
16 Вызывает PublicSystemIncludePaths.Add(RootPath + "/Include/vulkan")
18 Если Target.Platform == UnrealTargetPlatform.Win64
21   Вызывает PublicDelayLoadDLLs.Add("vulkan-1.dll")
25 Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "/Vulkan/profiles/include")
```

<a id="sym-23782"></a>

## GetVersionFromString

Source/ThirdParty/Vulkan/Vulkan.Build.cs, строка 28 · method

```
GetVersionFromString(string Text)
```

AST · строки 28–48

```
30 Объявляет — string Token = "#define VK_HEADER_VERSION ";
31 Объявляет — Int32 FoundIndex = Text.IndexOf(Token);
32 Если FoundIndex > 0
34   Объявляет — string Version = Text.Substring(FoundIndex + Token.Length, 5);
35   Объявляет — int Index = 0;
36   Цикл с условием — while (Version[Index] >= '0' && Version[Index] <= '9')
38     Операция — ++Index
41   Записывает в Version значение Version.Substring(0, Index)
43   Объявляет — int VersionNumber = Convert.ToInt32(Version);
44   Возвращает VersionNumber
47 Возвращает -1
```

<a id="sym-23783"></a>

## GetThirdPartyVersion

Source/ThirdParty/Vulkan/Vulkan.Build.cs, строка 50 · method

```
GetThirdPartyVersion()
```

AST · строки 50–63

```
52 Защищённый блок — try
55   Объявляет — string Text = File.ReadAllText("ThirdParty/Vulkan/Include/vulkan/vulkan_core.h");
56   Возвращает GetVersionFromString(Text)
58   Обработчик исключения — catch (Exception)
62 Возвращает -1
```

<a id="sym-23784"></a>

## GetSDKVersion

Source/ThirdParty/Vulkan/Vulkan.Build.cs, строка 65 · method

```
GetSDKVersion(string VulkanSDKIncludePath)
```

AST · строки 65–83

```
67 Защищённый блок — try
70   Объявляет — string Header = Path.Combine(VulkanSDKIncludePath, "vulkan/vulkan_core.h");
71   Если !File.Exists(Header)
73     Записывает в Header значение Path.Combine(VulkanSDKIncludePath, "vulkan/vulkan.h")
75   Объявляет — string Text = File.ReadAllText(Header);
76   Возвращает GetVersionFromString(Text)
78   Обработчик исключения — catch (Exception)
82 Возвращает -1
```

<a id="sym-23785"></a>

## GetSDKIncludePath

Source/ThirdParty/Vulkan/Vulkan.Build.cs, строка 85 · method

```
GetSDKIncludePath(string VulkanSDKPath)
```

AST · строки 85–102

```
87 Защищённый блок — try
90   Объявляет — string IncludePath = Path.Combine(VulkanSDKPath, "Include");
91   Если !Directory.Exists(IncludePath)
93     Записывает в IncludePath значение Path.Combine(VulkanSDKPath, "include")
95   Возвращает IncludePath
97   Обработчик исключения — catch (Exception)
101 Возвращает ""
```

<a id="sym-23786"></a>

## WebRTC

Source/ThirdParty/WebRTC/WebRTC.Build.cs, строка 28 · method

```
WebRTC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 28–155

```
30 Записывает в Type значение ModuleType.External
34 Если Target.Configuration != UnrealTargetConfiguration.Debug
36   Записывает в ConfigPath значение "Release"
39 Иначе
43   Записывает в ConfigPath значение "Release"
46 Если bShouldUseWebRTC
48   Объявляет — string WebRtcSdkPath;
49   Если bShouldUse5414WebRTC
51     Записывает в WebRtcSdkPath значение Target.UEThirdPartySourceDirectory + Path.Join("WebRTC", "5414")
52     Вызывает PublicDefinitions.Add("WEBRTC_5414=1")
55   Иначе
56     Записывает в WebRtcSdkPath значение Target.UEThirdPartySourceDirectory + Path.Join("WebRTC", "4664")
57     Вызывает PublicDefinitions.Add("WEBRTC_5414=0")
60   Объявляет — string VS2013Friendly_WebRtcSdkPath = Target.UEThirdPartySourceDirectory;
62   Объявляет — string PlatformSubdir = Target.Platform.ToString();
64   Объявляет — string IncludePath = Path.Combine(WebRtcSdkPath, "Include");
65   Вызывает PublicSystemIncludePaths.Add(IncludePath)
68   Объявляет — string CompatIncludesPath = Path.Combine(Target.UEThirdPartySourceDirectory, "WebRTC", "CompatInclude");
69   Вызывает PublicSystemIncludePaths.Add(CompatIncludesPath)
71   Объявляет — string AbslthirdPartyIncludePath = Path.Combine(IncludePath, "third_party", "abseil-cpp");
72   Вызывает PublicSystemIncludePaths.Add(AbslthirdPartyIncludePath)
75   Объявляет — string libyuvthirdPartyIncludePath = Path.Combine(IncludePath, "third_party", "libyuv", "include");
76   Вызывает PublicSystemIncludePaths.Add(libyuvthirdPartyIncludePath)
78   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
80     Вызывает PublicDefinitions.Add("WEBRTC_WIN=1")
82     Записывает в PlatformSubdir значение Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64"
83     Объявляет — string LibraryPath = Path.Combine(WebRtcSdkPath, "Lib", PlatformSubdir, ConfigPath);
85     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "webrtc.lib"))
88     Вызывает PublicSystemLibraries.Add("Secur32.lib")
91     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
95   Иначе
95     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
97       Вызывает PublicDefinitions.Add("WEBRTC_LINUX=1")
98       Вызывает PublicDefinitions.Add("WEBRTC_POSIX=1")
101       Объявляет — string LibraryPath = Path.Combine(WebRtcSdkPath, "Lib", PlatformSubdir, Target.Architecture.LinuxName, ConfigPath);
102       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libwebrtc.a"))
104     Иначе
104       Если Target.Platform == UnrealTargetPlatform.Mac && bShouldUse5414WebRTC
107         Вызывает PublicDefinitions.Add("WEBRTC_MAC=1")
108         Вызывает PublicDefinitions.Add("WEBRTC_POSIX=1")
110         Объявляет — string LibraryPath = Path.Combine(WebRtcSdkPath, "Lib", PlatformSubdir, ConfigPath);
111         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libwebrtc.a"))
113       Иначе
113         Если Target.Platform == UnrealTargetPlatform.IOS && bShouldUse5414WebRTC
116           Вызывает PublicDefinitions.Add("WEBRTC_MAC=1")
117           Вызывает PublicDefinitions.Add("WEBRTC_POSIX=1")
118           Вызывает PublicDefinitions.Add("WEBRTC_IOS=1")
120           Объявляет — string LibraryPath = Path.Combine(WebRtcSdkPath, "Lib", PlatformSubdir, ConfigPath);
121           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libwebrtc.a"))
123         Иначе
123           Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android) && bShouldUse5414WebRTC
125             Вызывает PublicDefinitions.Add("WEBRTC_POSIX=1")
126             Вызывает PublicDefinitions.Add("WEBRTC_ANDROID=1")
128             Объявляет — string[] Architectures = [ "arm64-v8a", "x86_64" ];
133             Перебор — foreach (string Architecture in Architectures)
135               Объявляет — string LibraryDirectory = Path.Combine(WebRtcSdkPath, "Lib", PlatformSubdir, Architecture, ConfigPath);
136               Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryDirectory, "libwebrtc.a"))
139             Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
140             Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "WebRTC_UPL.xml"))
143   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
144   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libOpus")
148   Если bShouldUse5414WebRTC
150     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "LibVpx")
154 Вызывает PublicDefinitions.Add("ABSL_ALLOCATOR_NOTHROW=1")
```

<a id="sym-23787"></a>

## WinHttp

Source/ThirdParty/WinHttp/WinHttp.Build.cs, строка 7 · method

```
WinHttp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemLibraries.Add("winhttp.lib")
12 Вызывает PublicDefinitions.Add("WITH_WINHTTP=1")
```

<a id="sym-23788"></a>

## GetAgilitySDKVersion

Source/ThirdParty/Windows/AgilitySDK/AgilitySDK.Build.cs, строка 14 · method

```
GetAgilitySDKVersion()
```

AST · строки 14–38

```
16 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, Target.BuildEnvironment == TargetBuildEnvironment.Unique ? DirectoryReference.FromFile(Target.ProjectFile) : null, Target.Platform);
18 Объявляет — string AgilitySDKVersion = DefaultVersion;
19 Если Ini.GetString("/Script/WindowsTargetPlatform.WindowsTargetSettings", "AgilitySDKVersion", out AgilitySDKVersion)
21   Объявляет — string AgilitySDKVersionPath = Path.Combine(ModuleDirectory, AgilitySDKVersion);
22   Если !Path.Exists(AgilitySDKVersionPath)
24     Вызывает Target.Logger.LogWarning($"AgilitySDK \"{AgilitySDKVersion}\" is not supported, falling back to \"{DefaultVersion}\"")
25     Записывает в AgilitySDKVersion значение DefaultVersion
28   Иначе
29     Вызывает Log.TraceInformationOnce($"Using configured AgilitySDK {AgilitySDKVersion}")
33 Иначе
34   Записывает в AgilitySDKVersion значение DefaultVersion
37 Возвращает AgilitySDKVersion
```

<a id="sym-23789"></a>

## AgilitySDK

Source/ThirdParty/Windows/AgilitySDK/AgilitySDK.Build.cs, строка 40 · method

```
AgilitySDK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 40–99

```
42 Записывает в Type значение ModuleType.External
44 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
46   Объявляет — string AgilitySDKVersion = GetAgilitySDKVersion();
47   Объявляет — string AgilitySDKDir = Path.Combine(ModuleDirectory, AgilitySDKVersion);
49   Вызывает PublicDependencyModuleNames.Add("DirectX")
52   Вызывает PublicDefinitions.Add("D3D12_CORE_ENABLED=1")
54   Объявляет — string BinarySrcPath = Path.Combine(AgilitySDKDir, "Binaries", Target.Architecture.WindowsLibDir);
67   Объявляет — string[] DllsToLoad = [ "D3D12Core.dll", "d3d12SDKLayers.dll" ];
73   Перебор — foreach (string DllToLoad in DllsToLoad)
75     Вызывает RuntimeDependencies.Add( $"$(TargetOutputDir)/D3D12/{Target.Architecture.WindowsLibDir}/{DllToLoad}", Path.Combine(BinarySrcPath, DllToLoad), StagedFileType.NonUFS )
82   Вызывает PublicDefinitions.Add("D3D12_MAX_DEVICE_INTERFACE=12")
83   Вызывает PublicDefinitions.Add("D3D12_MAX_COMMANDLIST_INTERFACE=10")
84   Вызывает PublicDefinitions.Add("D3D12_MAX_FEATURE_OPTIONS=21")
85   Вызывает PublicDefinitions.Add("D3D12_SUPPORTS_INFO_QUEUE=1")
86   Вызывает PublicDefinitions.Add("D3D12_SUPPORTS_DXGI_DEBUG=1")
87   Вызывает PublicDefinitions.Add("D3D12_SUPPORTS_DEBUG_COMMAND_LIST=1")
88   Вызывает PublicDefinitions.Add("DXGI_MAX_FACTORY_INTERFACE=7")
89   Вызывает PublicDefinitions.Add("DXGI_MAX_SWAPCHAIN_INTERFACE=4")
92   Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Include"))
94   Вызывает PublicSystemIncludePaths.Add(Path.Combine(AgilitySDKDir, "Include"))
97   Вызывает PublicSystemIncludePaths.Add(Path.Combine(AgilitySDKDir, "Include", "d3dx12"))
```

<a id="sym-23790"></a>

## DX11

Source/ThirdParty/Windows/DX11/DX11.Build.cs, строка 9 · method

```
DX11(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Записывает в Type значение ModuleType.External
13 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
15   Вызывает PublicDependencyModuleNames.Add("DirectX")
17   Объявляет — string[] AllD3DLibs = new string[] { "dxgi.lib", "d3d11.lib", "dxguid.lib", "dinput8.lib", "xapobase.lib", // do not add d3dcompiler to the list - the engine must explicitly load // the bundled compiler library to make shader compilation repeatable };
28   Объявляет — string DirectXSDKDir = Target.WindowsPlatform.DirectXLibDir;
29   Вызывает PublicAdditionalLibraries.AddRange(AllD3DLibs.Select(LibName => Path.Combine(DirectXSDKDir, LibName)))
31   Вызывает PublicDelayLoadDLLs.Add("d3d11.dll")
```

<a id="sym-23791"></a>

## DX11Audio

Source/ThirdParty/Windows/DX11/DX11Audio.Build.cs, строка 7 · method

```
DX11Audio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в Type значение ModuleType.External
11 Если Target.Platform == UnrealTargetPlatform.Win64
13   Вызывает PublicDependencyModuleNames.Add("DirectX")
15   Объявляет — string DirectXLibDir = Target.WindowsPlatform.DirectXLibDir;
16   Вызывает PublicAdditionalLibraries.AddRange( new string[] { Path.Combine(DirectXLibDir, "dxguid.lib"), Path.Combine(DirectXLibDir, "xapobase.lib") } )
```

<a id="sym-23792"></a>

## DX12

Source/ThirdParty/Windows/DX12/DX12.Build.cs, строка 9 · method

```
DX12(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–31

```
11 Записывает в Type значение ModuleType.External
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
15   Вызывает PublicDependencyModuleNames.Add("DirectX")
16   Вызывает PublicDependencyModuleNames.Add("AgilitySDK")
18   Объявляет — string[] AllD3DLibs = new string[] { "dxgi.lib", "d3d12.lib", "dxguid.lib", };
25   Объявляет — string DirectXSDKDir = Target.WindowsPlatform.DirectXLibDir;
26   Вызывает PublicAdditionalLibraries.AddRange(AllD3DLibs.Select(LibName => Path.Combine(DirectXSDKDir, LibName)))
29   Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "Windows", "D3DX12", "include"))
```

<a id="sym-23793"></a>

## DX9

Source/ThirdParty/Windows/DX9/DX9.Build.cs, строка 8 · method

```
DX9(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Вызывает PublicDependencyModuleNames.Add("DirectX")
16   Вызывает PublicAdditionalLibraries.AddRange( new string[] { LibDir + "d3d9.lib", LibDir + "dxguid.lib", LibDir + "dinput8.lib", LibDir + "xapobase.lib" } )
```

<a id="sym-23794"></a>

## DirectSound

Source/ThirdParty/Windows/DirectSound/DirectSound.Build.cs, строка 7 · method

```
DirectSound(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в Type значение ModuleType.External
11 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
13   Вызывает PublicDependencyModuleNames.Add("DirectX")
15   Объявляет — string DirectXLibDir = Target.WindowsPlatform.DirectXLibDir;
16   Вызывает PublicAdditionalLibraries.AddRange( new string[] { Path.Combine(DirectXLibDir, "dxguid.lib"), Path.Combine(DirectXLibDir, "dsound.lib") } )
```

<a id="sym-23795"></a>

## GetDir

Source/ThirdParty/Windows/DirectX/DirectX.Build.cs, строка 10 · method

```
GetDir(ReadOnlyTargetRules Target)
```

AST · строки 10–13

```
12 Возвращает Path.Combine(Target.UEThirdPartySourceDirectory, "Windows", "DirectX")
```

<a id="sym-23796"></a>

## GetIncludeDir

Source/ThirdParty/Windows/DirectX/DirectX.Build.cs, строка 16 · method

```
GetIncludeDir(ReadOnlyTargetRules Target)
```

AST · строки 16–19

```
18 Возвращает Path.Combine(GetDir(Target), "include")
```

<a id="sym-23797"></a>

## GetLibDir

Source/ThirdParty/Windows/DirectX/DirectX.Build.cs, строка 22 · method

```
GetLibDir(ReadOnlyTargetRules Target)
```

AST · строки 22–25

```
24 Возвращает Path.Combine(GetDir(Target), "Lib", Target.Architecture.WindowsLibDir) + "/"
```

<a id="sym-23798"></a>

## GetDllDir

Source/ThirdParty/Windows/DirectX/DirectX.Build.cs, строка 28 · method

```
GetDllDir(ReadOnlyTargetRules Target)
```

AST · строки 28–31

```
30 Возвращает Path.Combine(Target.RelativeEnginePath, "Binaries", "ThirdParty", "Windows", "DirectX", Target.Architecture.WindowsLibDir) + "/"
```

<a id="sym-23799"></a>

## DirectX

Source/ThirdParty/Windows/DirectX/DirectX.Build.cs, строка 33 · method

```
DirectX(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 33–38

```
35 Записывает в Type значение ModuleType.External
37 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "include"))
```

<a id="sym-23800"></a>

## WinPixEventRuntime

Source/ThirdParty/Windows/PIX/WinPixEventRuntime.Build.cs, строка 8 · method

```
WinPixEventRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
14   Объявляет — string ThirdPartyDir = Path.Combine(Target.UEThirdPartySourceDirectory, "Windows", "PIX");
15   Объявляет — string IncludeDir = Path.Combine(ThirdPartyDir, "include");
16   Объявляет — string LibrariesDir = Path.Combine(ThirdPartyDir, "Lib", Target.Architecture.WindowsLibDir);
17   Объявляет — string BinariesDir = Path.Combine("$(EngineDir)", "Binaries", "ThirdParty", "Windows", "WinPixEventRuntime", Target.Architecture.WindowsLibDir);
19   Объявляет — string BinaryBaseName = "WinPixEventRuntime";
20   Объявляет — string WinPixDll = BinaryBaseName + ".dll";
21   Объявляет — string WinPixLib = BinaryBaseName + ".lib";
23   Вызывает PublicDefinitions.Add("WITH_PIX_EVENT_RUNTIME=1")
25   Вызывает PublicSystemIncludePaths.Add(IncludeDir)
26   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesDir, WinPixLib))
27   Вызывает RuntimeDependencies.Add(Path.Combine(BinariesDir, WinPixDll))
28   Вызывает PublicDelayLoadDLLs.Add(WinPixDll)
31   Если Target.WindowsPlatform.Compiler != WindowsCompiler.Clang && Target.WindowsPlatform.bEnableAddressSanitizer
33     Вызывает PublicDefinitions.Add("PIX_ENABLE_BLOCK_ARGUMENT_COPY=0")
```

<a id="sym-23801"></a>

## VisualStudioDTE

Source/ThirdParty/Windows/VisualStudioDTE/VisualStudioDTE.Build.cs, строка 14 · method

```
VisualStudioDTE(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–42

```
16 Записывает в Type значение ModuleType.External
17 Записывает в IWYUSupport значение IWYUSupport.None
19 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
21 Если !OperatingSystem.IsWindows() || Target.Platform != UnrealTargetPlatform.Win64
24   Вызывает PublicDefinitions.Add("WITH_VISUALSTUDIO_DTE=0")
27 Иначе
29   Объявляет — string DteOlbPath;
30   Если TryGetDteOlbPath(out DteOlbPath)
32     Записывает в ExtraRootPath значение ("DteOlb", Path.GetDirectoryName(DteOlbPath))
33     Вызывает TypeLibraries.Add(new TypeLibrary(DteOlbPath, "lcid(\"0\") raw_interfaces_only named_guids", "dte80a.tlh"))
34     Вызывает PublicDefinitions.Add("WITH_VISUALSTUDIO_DTE=1")
37   Иначе
38     Вызывает Log.TraceWarningOnce("Unable to find Visual Studio SDK. Editor integration will be disabled")
39     Вызывает PublicDefinitions.Add("WITH_VISUALSTUDIO_DTE=0")
```

<a id="sym-23802"></a>

## TryGetDteOlbPath

Source/ThirdParty/Windows/VisualStudioDTE/VisualStudioDTE.Build.cs, строка 45 · method

```
TryGetDteOlbPath(out string OutDteOlbPath)
```

AST · строки 45–70

```
48 Объявляет — string AutoSdkDir = AutoSdkDirectory;
49 Если AutoSdkDir != null
51   Объявляет — string AutoSdkDteOlbPath = Path.Combine(AutoSdkDir, "Win64", "VisualStudioDTE", "dte80a.olb");
52   Если File.Exists(AutoSdkDteOlbPath)
54     Записывает в OutDteOlbPath значение AutoSdkDteOlbPath
55     Возвращает true
60 Объявляет — string RegistryPath = Registry.GetValue("HKEY_CLASSES_ROOT\\TypeLib\\{80CC9F66-E7D8-4DDD-85B6-D9E6CD0E93E2}\\8.0\\0\\win32", null, null) as string;
61 Если RegistryPath != null && File.Exists(RegistryPath)
63   Записывает в OutDteOlbPath значение RegistryPath
64   Возвращает true
68 Записывает в OutDteOlbPath значение null
69 Возвращает false
```

<a id="sym-23803"></a>

## XAudio2_9

Source/ThirdParty/Windows/XAudio2_9/XAudio2_9.Build.cs, строка 6 · method

```
XAudio2_9(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–20

```
8 Записывает в Type значение ModuleType.External
10 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
12   Вызывает PublicDelayLoadDLLs.Add("XAudio2_9.dll")
13   Вызывает PublicSystemLibraries.Add("xaudio2.lib")
14   Если Target.Architecture.bIsX64
17     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/Windows/XAudio2_9/x64/xaudio2_9redist.dll")
```

<a id="sym-23804"></a>

## XInput

Source/ThirdParty/Windows/XInput/XInput.Build.cs, строка 10 · method

```
XInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–21

```
12 Записывает в Type значение ModuleType.External
14 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
18   Вызывает PublicAdditionalLibraries.Add(Path.Combine(Target.WindowsPlatform.DirectXLibDir, "XInput.lib"))
19   Вызывает PublicDelayLoadDLLs.Add("XInput1_4.dll")
```

<a id="sym-23805"></a>

## Wintab

Source/ThirdParty/Wintab/Wintab.Build.cs, строка 7 · method

```
Wintab(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicIncludePaths.AddRange( [ ModuleDirectory ] )
```

<a id="sym-23806"></a>

## abseil

Source/ThirdParty/abseil/abseil.Build.cs, строка 104 · method

```
abseil(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 104–140

```
106 Записывает в Type значение ModuleType.External
108 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
109 Объявляет — string LibraryPath = Path.Combine(VersionPath, "lib");
111 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
113 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
115   Объявляет — string Prefix = Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release");
116   Перебор — foreach (string Lib in Libs)
118     Вызывает PublicAdditionalLibraries.Add(Path.Combine(Prefix, "lib" + Lib + ".a"))
121 Иначе
121   Если Target.Platform == UnrealTargetPlatform.Mac
123     Объявляет — string Prefix = Path.Combine(LibraryPath, "Mac", "Release");
124     Перебор — foreach (string Lib in Libs)
126       Вызывает PublicAdditionalLibraries.Add(Path.Combine(Prefix, "lib" + Lib + ".a"))
129   Иначе
129     Если Target.Platform == UnrealTargetPlatform.Win64
131       Объявляет — string ConfigName = "Release";
132       Объявляет — string Prefix = Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir.ToLowerInvariant(), ConfigName);
133       Перебор — foreach (string Lib in Libs)
135         Вызывает PublicAdditionalLibraries.Add(Path.Combine(Prefix, Lib + ".lib"))
139 Вызывает PublicDefinitions.Add("WITH_ABSEIL")
```

<a id="sym-23807"></a>

## Asio

Source/ThirdParty/asio/Asio.Build.cs, строка 10 · method

```
Asio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–52

```
12 Объявляет — string AsioPath = Path.Combine(Target.UEThirdPartySourceDirectory, "asio", Version);
13 Объявляет — string AsioMoudulePath = Path.Combine(Target.UEThirdPartySourceDirectory, "asio/Public");
15 Вызывает PublicSystemIncludePaths.Add(AsioPath)
16 Вызывает PublicSystemIncludePaths.Add(AsioMoudulePath)
18 Вызывает PrivateDependencyModuleNames.Add("Core")
20 Если Target.bCompileAsioSSLSupport
22   Вызывает PublicDependencyModuleNames.Add("OpenSSL")
23   Вызывает PublicDefinitions.Add("WITH_ASIO_SSL_SUPPORT=1")
26 Иначе
27   Вызывает PublicDefinitions.Add("WITH_ASIO_SSL_SUPPORT=0")
30 Вызывает PublicDefinitions.AddRange([ "ASIO_SEPARATE_COMPILATION", "ASIO_SOURCE", "ASIO_DYN_LINK", "ASIO_STANDALONE", "ASIO_NO_EXCEPTIONS", "ASIO_NO_TYPEID", // The following are explicitly set because IncludeTool is unable to // parse the __has_include() preprocessor statements in Asio's config.hpp "ASIO_HAS_STD_ARRAY", "ASIO_HAS_STD_ATOMIC", //"ASIO_HAS_STD_CALL_FUTURE", //"ASIO_HAS_STD_CALL_ONCE", //"ASIO_HAS_STD_CHRONO", //"ASIO_HAS_STD_MUTEX_AND_CONDVAR", //"ASIO_HAS_STD_STRING_VIEW", "ASIO_HAS_STD_SYSTEM_ERROR", //"ASIO_HAS_STD_THREAD", "ASIO_HAS_STD_TYPE_TRAITS", ])
```

<a id="sym-23808"></a>

## SetDynamicLibNameStrings

Source/ThirdParty/astcenc/astcenc.Build.cs, строка 11 · method

```
SetDynamicLibNameStrings()
```

AST · строки 11–36

```
13 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
15   Объявляет — string ArchName = (Target.Architecture == UnrealArch.Arm64) ? "winarm64" : "win64";
16   Записывает в DynamicLibNamePrefix значение "astcenc_thunk_" + ArchName + "_"
17   Записывает в DynamicLibNameSuffix значение ".dll"
19 Иначе
19   Если Target.Platform == UnrealTargetPlatform.Mac
21     Записывает в DynamicLibNamePrefix значение "libastcenc_thunk_osx64_"
22     Записывает в DynamicLibNameSuffix значение ".dylib"
24   Иначе
24     Если Target.Platform == UnrealTargetPlatform.Linux
26       Записывает в DynamicLibNamePrefix значение "libastcenc_thunk_linux64_"
27       Записывает в DynamicLibNameSuffix значение ".so"
30     Иначе
31       Выбрасывает исключение — throw new BuildException("Platform {0} not supported in astcec.", Target.Platform);
34 Вызывает PublicDefinitions.Add("ASTCENC_DLL_PREFIX=\"" + DynamicLibNamePrefix + "\"")
35 Вызывает PublicDefinitions.Add("ASTCENC_DLL_SUFFIX=\"" + DynamicLibNameSuffix + "\"")
```

<a id="sym-23809"></a>

## AddDynamicLibsForVersion

Source/ThirdParty/astcenc/astcenc.Build.cs, строка 38 · method

```
AddDynamicLibsForVersion(string Version)
```

AST · строки 38–51

```
40 Объявляет — string DynamicLibName = DynamicLibNamePrefix + Version + DynamicLibNameSuffix;
41 Объявляет — string FullDynamicLibName = Path.Combine(ModuleDirectory, "Thunks", DynamicLibName);
43 Если !File.Exists(FullDynamicLibName)
45   Выбрасывает исключение — throw new BuildException("Platform {0} can't find dynamic lib for astcenc: {1}", Target.Platform, FullDynamicLibName);
48 Записывает в FullDynamicLibName значение "$(EngineDir)/" + UnrealBuildTool.Utils.MakePathRelativeTo(FullDynamicLibName, EngineDirectory)
50 Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", DynamicLibName), FullDynamicLibName, StagedFileType.NonUFS)
```

<a id="sym-23810"></a>

## astcenc

Source/ThirdParty/astcenc/astcenc.Build.cs, строка 53 · method

```
astcenc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 53–65

```
55 Записывает в Type значение ModuleType.External
57 Вызывает PublicDefinitions.Add("WITH_ASTC_ENCODER=1")
59 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
61 Вызывает SetDynamicLibNameStrings()
63 Вызывает AddDynamicLibsForVersion("4.2.0")
64 Вызывает AddDynamicLibsForVersion("5.0.1")
```

<a id="sym-23811"></a>

## coremod

Source/ThirdParty/coremod/coremod.Build.cs, строка 8 · method

```
coremod(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–45

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string CoreModVersion = "4.2.6";
13 Объявляет — string LibraryPath = Target.UEThirdPartySourceDirectory + "coremod/coremod-" + CoreModVersion + "/";
15 Вызывает PublicSystemIncludePaths.Add(LibraryPath + "include/coremod")
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Если Target.Architecture == UnrealArch.Arm64
21     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/WinArm64/VS2022/" + "coremod.lib")
24   Иначе
25     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/Win64/VS2013/" + "coremod.lib")
28 Иначе
28   Если Target.Platform == UnrealTargetPlatform.Mac
30     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/Mac/libcoremodMac.a")
32   Иначе
32     Если Target.Platform == UnrealTargetPlatform.IOS
37     Иначе
37       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
39         Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/Linux/" + Target.Architecture.LinuxName + "/" + "libcoremodLinux.a")
41       Иначе
41         Если Target.Platform == UnrealTargetPlatform.Android
43           Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/Android/x64/libxmp-coremod.a")
```

<a id="sym-23812"></a>

## dr_libs

Source/ThirdParty/dr_libs/dr_libs.Build.cs, строка 30 · method

```
dr_libs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 30–70

```
32 Записывает в Type значение ModuleType.External
34 Вызывает PublicDefinitions.Add(String.Format("WITH_DR_LIBS_MP3={0}", bPlatformSupports_dr_libs_MP3 ? 1 : 0))
35 Если bPlatformSupports_dr_libs_MP3
37   Вызывает PublicDefinitions.Add(String.Format("DR_LIBS_VERSION_NUMBER=\"0.6.39\""))
38   Вызывает PublicSystemIncludePaths.Add(drlibsIncPath)
40   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
42     Объявляет — string LibraryPath = Path.Combine(drlibsLibPath, "Win64", "Release");
43     Если Target.Architecture == UnrealArch.Arm64
45       Записывает в LibraryPath значение Path.Combine(drlibsLibPath, "Win64", "arm64", "Release")
47     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "dr_libs.lib"))
49   Иначе
49     Если Target.Platform == UnrealTargetPlatform.Android
51       Объявляет — string LibraryPath = Path.Combine(drlibsLibPath, "Android", "arm64-v8a");
52       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libdr_libs_mp3-Android-Shipping.a"))
54     Иначе
54       Если Target.Platform == UnrealTargetPlatform.Mac
56         Объявляет — string LibraryPath = Path.Combine(drlibsLibPath, "Mac");
57         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libdr_libs_mp3-Mac-Shipping.a"))
59       Иначе
59         Если Target.Platform == UnrealTargetPlatform.IOS
61           Объявляет — string LibraryPath = Path.Combine(drlibsLibPath, "IOS");
62           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "libdr_libs_mp3-IOS-Shipping.a"))
64         Иначе
64           Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
66             Объявляет — string LibraryPath = Path.Combine(drlibsLibPath, "Linux");
67             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, Target.Architecture.LinuxName, "libdr_libs_mp3-Linux-Shipping.a"))
```

<a id="sym-23813"></a>

## etc2comp

Source/ThirdParty/etc2comp/etc2comp.Build.cs, строка 8 · method

```
etc2comp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicDefinitions.Add("WITH_ETC2COMP=1")
14 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "EtcLib", "Etc"))
15 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "EtcLib", "EtcCodec"))
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Объявляет — bool bUseDebugLibs = Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT;
20   Объявляет — string ConfigName = bUseDebugLibs ? "Debug" : "Release";
21   Объявляет — string ArchName = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64";
23   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", ArchName, ConfigName, "EtcLib.lib"))
25 Иначе
25   Если Target.Platform == UnrealTargetPlatform.Mac
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", "Mac", "Release", "libEtcLib.a"))
29   Иначе
29     Если Target.Platform == UnrealTargetPlatform.Linux
31       Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", "Linux", "Release", "libEtcLib.a"))
```

<a id="sym-23814"></a>

## heapprofd

Source/ThirdParty/heapprofd/heapprofd.Build.cs, строка 8 · method

```
heapprofd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string BasePath = Target.UEThirdPartySourceDirectory + "heapprofd";
13 Вызывает PublicSystemIncludePaths.Add(BasePath)
15 Если Target.Platform == UnrealTargetPlatform.Android && Target.Configuration != UnrealTargetConfiguration.Shipping
17   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
18   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "heapprofd_UPL.xml"))
19   Вызывает PublicDefinitions.Add("ANDROID_HEAP_PROFILING_SUPPORTED=1")
```

<a id="sym-23815"></a>

## HLSLCC

Source/ThirdParty/hlslcc/HLSLCC.Build.cs, строка 7 · method

```
HLSLCC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "hlslcc/hlslcc/src/hlslcc_lib")
13 Объявляет — string LibPath = Target.UEThirdPartySourceDirectory + "hlslcc/hlslcc/lib/";
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64/" : "Win64/";
17   Записывает в LibPath значение LibPath + ArchPath
18   Записывает в LibPath значение LibPath + "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName()
20   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
22     Вызывает PublicAdditionalLibraries.Add(LibPath + "/hlslccd_64.lib")
25   Иначе
26     Вызывает PublicAdditionalLibraries.Add(LibPath + "/hlslcc_64.lib")
29 Иначе
29   Если Target.Platform == UnrealTargetPlatform.Mac
31     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
33       Вызывает PublicAdditionalLibraries.Add(LibPath + "Mac/libhlslccd.a")
36     Иначе
37       Вызывает PublicAdditionalLibraries.Add(LibPath + "Mac/libhlslcc.a")
40   Иначе
40     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
42       Вызывает PublicAdditionalLibraries.Add(LibPath + "Linux/" + Target.Architecture.LinuxName + "/libhlslcc.a")
45     Иначе
46       Объявляет — string Err = string.Format("Attempt to build against HLSLCC on unsupported platform {0}", Target.Platform);
47       Вызывает System.Console.WriteLine(Err)
48       Выбрасывает исключение — throw new BuildException(Err);
```

<a id="sym-23816"></a>

## jemalloc

Source/ThirdParty/jemalloc/jemalloc.Build.cs, строка 7 · method

```
jemalloc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в Type значение ModuleType.External
11 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
14   Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "jemalloc/include/Unix/" + Target.Architecture.LinuxName)
15   Вызывает PublicAdditionalLibraries.Add(Target.UEThirdPartySourceDirectory + "jemalloc/lib/Unix/" + Target.Architecture.LinuxName + "/libjemalloc_pic.a")
```

<a id="sym-23817"></a>

## libFLAC

Source/ThirdParty/libFLAC/libFLAC.build.cs, строка 15 · method

```
libFLAC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 15–26

```
17 Записывает в Type значение ModuleType.External
19 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
21   Вызывает PublicDefinitions.Add("FLAC__NO_DLL=1")
22   Объявляет — string LibraryPath = FlacLibPath + "/Win64/Release/";
23   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "FLAC.lib")
24   Вызывает PublicSystemIncludePaths.Add(FlacIncPath)
```

<a id="sym-23818"></a>

## libGPUCounters

Source/ThirdParty/libGPUCounters/libGPUCounters.Build.cs, строка 8 · method

```
libGPUCounters(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Записывает в Type значение ModuleType.External
11 Объявляет — string BasePath = Target.UEThirdPartySourceDirectory + "libGPUCounters/";
12 Вызывает PublicSystemIncludePaths.Add(BasePath + "Public")
14 Если Target.Platform == UnrealTargetPlatform.Android && Target.Configuration != UnrealTargetConfiguration.Shipping
16   Вызывает PublicAdditionalLibraries.Add(BasePath + "lib/arm64-v8a/libGPUCounters.so")
18   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
19   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "libGPUCounters_UPL.xml"))
```

<a id="sym-23819"></a>

## UElibJPG

Source/ThirdParty/libJPG/UElibJPG.Build.cs, строка 7 · method

```
UElibJPG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string libJPGPath = Target.UEThirdPartySourceDirectory + "libJPG";
12 Вызывает PublicSystemIncludePaths.Add(libJPGPath)
14 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Off
```

<a id="sym-23820"></a>

## libOpus

Source/ThirdParty/libOpus/libOpus.build.cs, строка 15 · method

```
libOpus(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 15–116

```
17 Записывает в Type значение ModuleType.External
19 Объявляет — string LibraryPath = OpusLibPath + "/";
20 Объявляет — bool IsWinPlatform = Target.IsInPlatformGroup(UnrealPlatformGroup.Windows);
21 Объявляет — string OpusLibraryPath = Path.Combine(LibRootDirectory, "opus-1.3.1-12");
23 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
25   Если Target.Architecture == UnrealArch.Arm64
27     Обновляет LibraryPath операцией += с "Windows/VS2015/ARM64/Release/"
28     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "silk_common.lib")
29     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "silk_float.lib")
30     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "celt.lib")
31     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "opus.lib")
32     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "speex_resampler.lib")
33     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "opus.lib")
36   Иначе
37     Обновляет LibraryPath операцией += с "Windows/VS2012/x64/Release/"
43     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "speex_resampler.lib")
45     Объявляет — string ConfigPath = "";
46     Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
48       Записывает в ConfigPath значение "Debug"
51     Иначе
52       Записывает в ConfigPath значение "Release"
55     Объявляет — string OpusBinaryPath = Path.Combine(OpusLibraryPath, "bin", "Win64", ConfigPath);
56     Вызывает PublicAdditionalLibraries.Add(Path.Combine(OpusBinaryPath, "opus.lib"))
57     Вызывает PublicAdditionalLibraries.Add(Path.Combine(OpusBinaryPath, "opus_sse41.lib"))
60 Иначе
60   Если Target.Platform == UnrealTargetPlatform.Mac
62     Объявляет — string OpusPath = LibraryPath + "/Mac/libopus.a";
63     Объявляет — string SpeexPath = LibraryPath + "/Mac/libspeex_resampler.a";
65     Вызывает PublicAdditionalLibraries.Add(OpusPath)
66     Вызывает PublicAdditionalLibraries.Add(SpeexPath)
68   Иначе
68     Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
70       Объявляет — string OpusPath = $"{LibraryPath}{PlatformSubdirectoryName}/";
71       Если Target.Architecture == UnrealArch.IOSSimulator || Target.Architecture == UnrealArch.TVOSSimulator
73         Обновляет OpusPath операцией += с "libOpus.sim.a"
76       Иначе
77         Обновляет OpusPath операцией += с "libOpus.a"
79       Вызывает PublicAdditionalLibraries.Add(OpusPath)
81     Иначе
81       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
83         Если Target.LinkType == TargetLinkType.Monolithic
85           Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Unix/" + Target.Architecture.LinuxName + "/libopus.a")
88         Иначе
89           Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Unix/" + Target.Architecture.LinuxName + "/libopus_fPIC.a")
92         Если Target.LinkType == TargetLinkType.Monolithic
94           Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Unix/" + Target.Architecture.LinuxName + "/libresampler.a")
97         Иначе
98           Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Unix/" + Target.Architecture.LinuxName + "/libresampler_fPIC.a")
101       Иначе
101         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
103           Объявляет — string[] Architectures = new string[] { "ARM64", "x64" };
108           Перебор — foreach(string Architecture in Architectures)
110             Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Android/" + Architecture + "/libopus.a")
111             Вызывает PublicAdditionalLibraries.Add(LibraryPath + "Android/" + Architecture + "/libspeex_resampler.a")
115 Вызывает PublicSystemIncludePaths.Add(IsWinPlatform ? Path.Combine(OpusLibraryPath, "include") : OpusIncPath)
```

<a id="sym-23821"></a>

## UElibPNG

Source/ThirdParty/libPNG/UElibPNG.Build.cs, строка 28 · method

```
UElibPNG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 28–63

```
30 Записывает в Type значение ModuleType.External
32 Вызывает PublicDefinitions.Add("WITH_LIBPNG_1_6=" + (LibPNGVersion.Contains("-1.6.") ? "1" : "0"))
34 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
36   Объявляет — string LibConfig = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release";
37   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, "Win64", Target.Architecture.WindowsLibDir, LibConfig, "libpng.lib"))
39 Иначе
39   Если Target.Platform == UnrealTargetPlatform.Mac
41     Объявляет — string TargetConfig = Target.Configuration == UnrealTargetConfiguration.Debug ? "Debug" : "Release";
42     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, "Mac", TargetConfig, "libpng.a"))
44   Иначе
44     Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
46       Объявляет — string LibDir = (Target.Architecture == UnrealArch.IOSSimulator || Target.Architecture == UnrealArch.TVOSSimulator) ? "Simulator" : "Device";
49       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, PlatformSubdirectoryName, LibDir, "libpng.a"))
51     Иначе
51       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
53         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, "Android", "arm64", "libpng.a"))
54         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, "Android", "x64", "libpng.a"))
56       Иначе
56         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
58           Объявляет — string TargetConfig = Target.Configuration == UnrealTargetConfiguration.Debug ? "Debug" : "Release";
59           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPNGPath, "Unix", Target.Architecture.LinuxName, TargetConfig, "libpng.a"))
62 Вызывает PublicSystemIncludePaths.Add(IncPNGPath)
```

<a id="sym-23822"></a>

## libPhonon

Source/ThirdParty/libPhonon/LibPhonon.Build.cs, строка 8 · method

```
libPhonon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string LibraryPath = Target.UEThirdPartySourceDirectory + "libPhonon/phonon_api/";
13 Объявляет — string BinaryPath = "$(EngineDir)/Binaries/ThirdParty/Phonon/";
15 Вызывает PublicSystemIncludePaths.Add(LibraryPath + "include")
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Записывает в LibraryPath значение LibraryPath + "/lib/Win64/"
20   Вызывает PublicAdditionalLibraries.Add(LibraryPath + "phonon.lib")
22   Объявляет — string DllName = "phonon.dll";
25   Объявляет — string TrueAudioNextDllName = "tanrt64.dll";
26   Объявляет — string GPUUtilitiesDllName = "GPUUtilities.dll";
28   Вызывает PublicDelayLoadDLLs.Add(DllName)
29   Вызывает PublicDelayLoadDLLs.Add(TrueAudioNextDllName)
30   Вызывает PublicDelayLoadDLLs.Add(GPUUtilitiesDllName)
32   Обновляет BinaryPath операцией += с "Win64/"
34   Вызывает RuntimeDependencies.Add(BinaryPath + DllName)
35   Вызывает RuntimeDependencies.Add(BinaryPath + TrueAudioNextDllName)
36   Вызывает RuntimeDependencies.Add(BinaryPath + GPUUtilitiesDllName)
38 Иначе
38   Если Target.Platform == UnrealTargetPlatform.Android
40     Вызывает PublicAdditionalLibraries.Add(LibraryPath + "/lib/Android/libphonon.so")
```

<a id="sym-23823"></a>

## UELibSampleRate

Source/ThirdParty/libSampleRate/UElibSampleRate.Build.cs, строка 7 · method

```
UELibSampleRate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в IWYUSupport значение IWYUSupport.None
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-23824"></a>

## libWebSockets

Source/ThirdParty/libWebSockets/libWebSockets.Build.cs, строка 69 · method

```
libWebSockets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 69–111

```
71 Записывает в Type значение ModuleType.External
73 Если !Supported
75   Завершает вызов без значения
78 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
80   Объявляет — string PlatformSubdir = "Win64";
81   Если Target.Architecture == UnrealArch.Arm64
84     Записывает в PlatformSubdir значение Path.Combine(PlatformSubdir, "arm64")
87   Иначе
88     Записывает в PlatformSubdir значение Path.Combine(PlatformSubdir, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName())
90   Вызывает PublicSystemIncludePaths.Add(IncludeDirectory)
91   Вызывает PublicAdditionalLibraries.Add(Path.Combine(WebSocketsPackagePath, "lib", PlatformSubdir, ConfigName, "websockets_static.lib"))
93 Иначе
93   Если Target.Platform == UnrealTargetPlatform.Android
95     Вызывает PublicSystemIncludePaths.Add(Path.Combine(WebSocketsPackagePath, "include", Target.Platform.ToString(), "ARM64"))
96     Вызывает PublicSystemIncludePaths.Add(Path.Combine(WebSocketsPackagePath, "include", Target.Platform.ToString(), "x64"))
97     Вызывает PublicSystemIncludePaths.Add(Path.Combine(WebSocketsPackagePath, "include", Target.Platform.ToString()))
98     Вызывает PublicAdditionalLibraries.Add(Path.Combine(WebSocketsPackagePath, "lib", Target.Platform.ToString(), "ARM64", ConfigName, "libwebsockets.a"))
99     Вызывает PublicAdditionalLibraries.Add(Path.Combine(WebSocketsPackagePath, "lib", Target.Platform.ToString(), "x64", ConfigName, "libwebsockets.a"))
102   Иначе
103     Вызывает PublicSystemIncludePaths.Add(IncludeDirectory)
104     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryDirectory, DefaultLibraryName))
107 Если bRequireOpenSSL
109   Вызывает PublicDependencyModuleNames.Add("OpenSSL")
```

<a id="sym-23825"></a>

## libav

Source/ThirdParty/libav/libav.Build.cs, строка 9 · method

```
libav(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–58

```
11 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
19 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
21 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
23   Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
24   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", "Linux", Target.Architecture.LinuxName);
28   Объявляет — string [] FilesToProbe = new string [] { Path.Combine(IncPath, "libavcodec", "avcodec.h"), Path.Combine(IncPath, "libavutil", "avutil.h"), Path.Combine(LibPath, "libavcodec.so"), Path.Combine(LibPath, "libavutil.so") };
34   Объявляет — bool bHaveRequiredFiles = true;
35   Перебор — foreach(string Probe in FilesToProbe)
37     Объявляет — bool bHaveFile = File.Exists(Probe);
39     Если !bHaveFile
41       Записывает в bHaveRequiredFiles значение false
42       Выходит из ближайшего цикла или switch — break;
46   Если bHaveRequiredFiles
48     Вызывает PrivateIncludePaths.Add(Path.Combine(IncPath))
49     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libavcodec.so"))
50     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libavutil.so"))
51     Вызывает PublicDefinitions.Add("WITH_LIBAV=1")
54   Иначе
55     Вызывает PublicDefinitions.Add("WITH_LIBAV=0")
```

<a id="sym-23826"></a>

## libcurl

Source/ThirdParty/libcurl/libcurl.Build.cs, строка 9 · method

```
libcurl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–97

```
11 Записывает в Type значение ModuleType.External
13 Вызывает PublicDefinitions.Add("WITH_LIBCURL=1")
14 Вызывает PublicDefinitions.Add("CURL_STATICLIB=1")
15 Если Target.Configuration == UnrealTargetConfiguration.Test || Target.Configuration == UnrealTargetConfiguration.Shipping
17   Записывает в bDebugMode значение false
20 Если bDebugMode
22   Вызывает PublicDefinitions.Add("LIBCURL_EXTERNAL_ASSERT_HANDLER=1")
25 Объявляет — string LibCurlPath = Target.UEThirdPartySourceDirectory + "libcurl/8.15.0/";
26 Вызывает PublicSystemIncludePaths.Add(Path.Combine(LibCurlPath, "include"))
28 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
30   Если bDebugMode
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Unix", Target.Architecture.LinuxName, "Debug", "libcurl-d.a"))
35   Иначе
36     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Unix", Target.Architecture.LinuxName, "Release", "libcurl.a"))
39 Иначе
39   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
41     Объявляет — string[] Architectures = new string[] { "ARM64", "x64", };
46     Перебор — foreach(var Architecture in Architectures)
48       Если bDebugMode
50         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Android", Architecture, "Debug", "libcurl-d.a"))
53       Иначе
54         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Android", Architecture, "Release", "libcurl.a"))
58   Иначе
58     Если Target.Platform == UnrealTargetPlatform.Mac
60       Если bDebugMode
62         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Mac", "Debug", "libcurl-d.a"))
65       Иначе
66         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", "Mac", "Release", "libcurl.a"))
69       Вызывает PublicFrameworks.Add("SystemConfiguration")
71     Иначе
71       Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && !Target.WindowsPlatform.bUseXCurl
73         Объявляет — string PlatformSubdir = "Win64";
74         Если Target.Architecture == UnrealArch.Arm64
77           Записывает в PlatformSubdir значение Path.Combine(PlatformSubdir, "arm64")
80         Если bDebugMode
82           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", PlatformSubdir, "Debug", "libcurl-d.lib"))
85         Иначе
86           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibCurlPath, "lib", PlatformSubdir, "Release", "libcurl.lib"))
91 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "nghttp2", "OpenSSL", "zlib" })
```

<a id="sym-23827"></a>

## LibDav1d

Source/ThirdParty/libdav1d/libdav1d.build.cs, строка 14 · method

```
LibDav1d(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–45

```
16 Записывает в Type значение ModuleType.External
18 Объявляет — bool bHaveLibDav1d = false;
20 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
22   Записывает в bHaveLibDav1d значение true
23   Объявляет — string Config = "Release";
24   Объявляет — string PlatformSubdir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64";
25   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibAomLibraryPath, PlatformSubdir, Config, "libdav1d.a"))
26   Вызывает PublicSystemIncludePaths.Add(LibAomIncludePath)
28 Иначе
28   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture != UnrealArch.Arm64
30     Записывает в bHaveLibDav1d значение true
31     Объявляет — string PlatformSubdir = Target.Architecture.LinuxName;
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibAomLibraryPath, "Linux", PlatformSubdir, "libdav1d.a"))
33     Вызывает PublicSystemIncludePaths.Add(LibAomIncludePath)
36 Если bHaveLibDav1d
38   Вызывает PublicDefinitions.Add("WITH_LIBDAV1D_AV1_DECODER=1")
41 Иначе
42   Вызывает PublicDefinitions.Add("WITH_LIBDAV1D_AV1_DECODER=0")
```

<a id="sym-23828"></a>

## LibJpegTurbo

Source/ThirdParty/libjpeg-turbo/LibJpegTurbo.Build.cs, строка 14 · method

```
LibJpegTurbo(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–33

```
16 Записывает в Type значение ModuleType.External
18 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
20 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
22   Объявляет — string ArchDir = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
23   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", ArchDir, "Release", "turbojpeg-static.lib"))
25 Иначе
25   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libturbojpeg.a"))
29   Иначе
29     Если Target.Platform == UnrealTargetPlatform.Mac
31       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libturbojpeg.a"))
```

<a id="sym-23829"></a>

## libpas

Source/ThirdParty/libpas/src/libpas/libpas.Build.cs, строка 9 · method

```
libpas(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–58

```
11 Записывает в bRequiresPlatformSDK значение true
14 Записывает в bDisableStaticAnalysis значение true
16 Записывает в CppCompileWarningSettings.UnreachableCodeWarningLevel значение WarningLevel.Off
17 Записывает в IWYUSupport значение IWYUSupport.None
18 Обновляет UnityFileTypes операцией |= с UnityFileType.C
19 Записывает в CStandard значение CStandardVersion.None
22 Объявляет — string libpasDirectory = "ThirdParty/libpas";
24 Если Target.Platform == UnrealTargetPlatform.Win64 && !Target.WindowsPlatform.Compiler.IsClang()
27   Записывает в Type значение ModuleType.External
29   Объявляет — string libpasConfigName;
30   Выбор ветви — switch (Target.Configuration)
31     Операция — { case UnrealTargetConfiguration.Debug: libpasConfigName = "DebugUE"; break; default: libpasConfigName = "ReleaseUE"; break; }
40   Объявляет — string ArchName = Target.Architecture == UnrealArch.Arm64 ? "ARM64" : "x64";
41   Вызывает PublicAdditionalLibraries.Add(Path.Combine(libpasDirectory, ArchName, libpasConfigName, "libpas.lib"))
44   Вызывает PublicDefinitions.Add("LIBPAS_API=")
48 Вызывает PublicDefinitions.Add("PAS_API=LIBPAS_API")
49 Вызывает PublicDefinitions.Add("PAS_BAPI=LIBPAS_API")
52 Вызывает PublicDefinitions.Add("PAS_UE=1")
55 Вызывает PublicSystemIncludePaths.Add(Path.Combine(libpasDirectory, "src", "libpas", "ue_include"))
57 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-23830"></a>

## libstrophe

Source/ThirdParty/libstrophe/libstrophe.Build.cs, строка 22 · method

```
libstrophe(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–54

```
24 Записывает в Type значение ModuleType.External
26 Вызывает PrivateDefinitions.Add("XML_STATIC")
27 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, StropheVersion))
29 Если bRequireExpat
31   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Expat")
34 Если Target.Platform == UnrealTargetPlatform.Android
36   Вызывает PublicAdditionalLibraries.Add(Path.Combine(StropheLibRootPath, "Android", "arm64", ConfigName, "libstrophe.a"))
37   Вызывает PublicAdditionalLibraries.Add(Path.Combine(StropheLibRootPath, "Android", "x64", ConfigName, "libstrophe.a"))
39 Иначе
39   Если Target.Platform == UnrealTargetPlatform.IOS || Target.Platform == UnrealTargetPlatform.Mac
41     Вызывает PublicAdditionalLibraries.Add(Path.Combine(StropheLibRootPath, Target.Platform.ToString(), ConfigName, "libstrophe.a"))
42     Вызывает PublicSystemLibraries.Add("resolv")
44   Иначе
44     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
46       Объявляет — string PlatformSubdir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName();
47       Вызывает PublicAdditionalLibraries.Add(Path.Combine(StropheLibRootPath, PlatformSubdir, ConfigName, "strophe.lib"))
49     Иначе
49       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
51         Вызывает PublicAdditionalLibraries.Add(Path.Combine(StropheLibRootPath, "Unix", Target.Architecture.LinuxName.ToString(), ConfigName, "libstrophe" + ((Target.LinkType != TargetLinkType.Monolithic) ? "_fPIC" : "") + ".a"))
52         Вызывает PublicSystemLibraries.Add("resolv")
```

<a id="sym-23831"></a>

## LibVpx

Source/ThirdParty/libvpx/libvpx.build.cs, строка 15 · method

```
LibVpx(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 15–101

```
17 Записывает в Type значение ModuleType.External
18 Объявляет — string LibraryPath = LibvpxLibraryPath + "/";
19 Объявляет — string PlatformSubdir = Target.Platform.ToString();
21 Если LibVPXVersionNumber >= new System.Version(1, 15, 1)
23   Объявляет — string Config = "Release";
24   Записывает в PlatformSubdir значение Target.Architecture == UnrealArch.Arm64 ? "Arm64" : "x86_64"
25   Объявляет — string libraryName = "libvpx";
29   Если Target.Platform == UnrealTargetPlatform.Win64
31     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "Win", PlatformSubdir, Config, $"{libraryName}.lib"))
33   Иначе
33     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
35       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "Linux", PlatformSubdir, Config, $"{libraryName}.a"))
37     Иначе
37       Если Target.Platform == UnrealTargetPlatform.Mac
39         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "Mac", Config, $"{libraryName}.a"))
44       Иначе
44         Если Target.Platform == UnrealTargetPlatform.Android
46           Объявляет — string[] Architectures = [ "Arm64", "x86_64", ];
51           Перебор — foreach (string Architecture in Architectures)
53             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Android", Architecture, Config, $"{libraryName}.a"))
56         Иначе
56           Если Target.Platform == UnrealTargetPlatform.IOS
58             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "IOS", Config, $"{libraryName}.a"))
60   Вызывает PublicSystemIncludePaths.Add(LibvpxIncludePath)
64 Иначе
65   Объявляет — string Config = Target.Configuration == UnrealTargetConfiguration.Debug ? "Debug" : "Release";
67   Если Target.Platform == UnrealTargetPlatform.Win64
70     Записывает в Config значение "Release"
71     Записывает в PlatformSubdir значение Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64"
72     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, PlatformSubdir, Config, "libvpx.lib"))
74   Иначе
74     Если Target.Platform == UnrealTargetPlatform.Android
76       Объявляет — string[] Architectures = [ "arm64-v8a", "x86_64", ];
81       Записывает в Config значение "Release"
82       Перебор — foreach (string Architecture in Architectures)
84         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, PlatformSubdir, Architecture, Config, "libvpx.a"))
87     Иначе
87       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
89         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "Unix", Target.Architecture.LinuxName, ((Target.LinkType == TargetLinkType.Monolithic) ? "libvpx.a" : "libvpx_fPIC.a")))
91       Иначе
91         Если Target.Platform == UnrealTargetPlatform.Mac
93           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "Mac", ((Target.LinkType == TargetLinkType.Monolithic) ? "libvpx.a" : "libvpx_fPIC.a")))
95         Иначе
95           Если Target.Platform == UnrealTargetPlatform.IOS
97             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibvpxLibraryPath, "IOS", "libvpx.a"))
99   Вызывает PublicSystemIncludePaths.Add(LibvpxIncludePath)
```

<a id="sym-23832"></a>

## libzip

Source/ThirdParty/libzip/libzip.Build.cs, строка 10 · method

```
libzip(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–34

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicDependencyModuleNames.Add("OpenSSL")
15 Вызывает PublicDependencyModuleNames.Add("zlib")
17 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
18 Объявляет — string LibraryPath = Path.Combine(VersionPath, "lib");
20 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
22 Если Target.Platform == UnrealTargetPlatform.Win64
24   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, "Release", "zip.lib"))
26 Иначе
26   Если Target.Platform == UnrealTargetPlatform.Mac
28     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libzip.a"))
30   Иначе
30     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
32       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libzip.a"))
```

<a id="sym-23833"></a>

## metis

Source/ThirdParty/metis/metis.Build.cs, строка 13 · method

```
metis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–37

```
15 Записывает в Type значение ModuleType.External
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GKlib" } )
25 Если Target.Platform == UnrealTargetPlatform.Win64
27   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, BuildConfig, "metis.lib"))
29 Иначе
29   Если Target.Platform == UnrealTargetPlatform.Linux
31     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Linux", Target.Architecture.LinuxName, BuildConfig, "libmetis.a"))
33   Иначе
33     Если Target.Platform == UnrealTargetPlatform.Mac
35       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", BuildConfig, "libmetis.a"))
```

<a id="sym-23834"></a>

## mimalloc

Source/ThirdParty/mimalloc/mimalloc.Build.cs, строка 10 · method

```
mimalloc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–16

```
12 Записывает в Type значение ModuleType.External
14 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, Version, "include"))
15 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, Version, "src"))
```

<a id="sym-23835"></a>

## mimalloc212

Source/ThirdParty/mimalloc/mimalloc212.Build.cs, строка 12 · method

```
mimalloc212(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–18

```
14 Записывает в Type значение ModuleType.External
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, Version, "include"))
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, Version, "src"))
```

<a id="sym-23836"></a>

## nanoflann

Source/ThirdParty/nanoflann/nanoflann.Build.cs, строка 10 · method

```
nanoflann(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–17

```
12 Записывает в Type значение ModuleType.External
14 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
```

<a id="sym-23837"></a>

## Nanosvg

Source/ThirdParty/nanosvg/nanosvg.Build.cs, строка 8 · method

```
Nanosvg(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Записывает в IWYUSupport значение IWYUSupport.None
12 Вызывает PublicDefinitions.Add("NSVG_USE_BGRA=1")
14 Вызывает PublicSystemIncludePaths.Add(Path.Join(ModuleDirectory, "src"))
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-23838"></a>

## nghttp2

Source/ThirdParty/nghttp2/nghttp2.Build.cs, строка 10 · method

```
nghttp2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–65

```
12 Записывает в Type значение ModuleType.External
14 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
15 Объявляет — string LibraryPath = Path.Combine(VersionPath, "lib");
16 Объявляет — string IncludePath = Path.Combine(VersionPath, "include");
18 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
20   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libnghttp2.a"))
21   Вызывает PublicSystemIncludePaths.Add(IncludePath)
22   Вызывает AddAdditionalDependencies()
24 Иначе
24   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
26     Объявляет — string[] Architectures = new string[] { "ARM64", "x64", };
31     Перебор — foreach(var Architecture in Architectures)
33       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Android", Architecture, "Release", "libnghttp2.a"))
35     Вызывает PublicSystemIncludePaths.Add(IncludePath)
36     Вызывает AddAdditionalDependencies()
38   Иначе
38     Если Target.Platform == UnrealTargetPlatform.Mac
40       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libnghttp2.a"))
41       Вызывает PublicSystemIncludePaths.Add(IncludePath)
42       Вызывает AddAdditionalDependencies()
44     Иначе
44       Если Target.Platform == UnrealTargetPlatform.IOS
46         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "IOS", "Release", "libnghttp2.a"))
47         Вызывает PublicSystemIncludePaths.Add(IncludePath)
49       Иначе
49         Если Target.Platform.IsInGroup(UnrealPlatformGroup.Microsoft)
51           Объявляет — string PlatformSubdir = "Win64";
52           Если Target.Architecture == UnrealArch.Arm64
55             Записывает в PlatformSubdir значение Path.Combine(PlatformSubdir, "arm64")
57           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, PlatformSubdir, "Release", "nghttp2.lib"))
58           Вызывает PublicSystemIncludePaths.Add(IncludePath)
59           Вызывает PublicDefinitions.Add("NGHTTP2_STATICLIB=1")
60           Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
62             Вызывает AddAdditionalDependencies()
```

<a id="sym-23839"></a>

## AddAdditionalDependencies

Source/ThirdParty/nghttp2/nghttp2.Build.cs, строка 67 · method

```
AddAdditionalDependencies()
```

AST · строки 67–75

```
70 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "OpenSSL", "zlib" })
```

<a id="sym-23840"></a>

## nvTextureTools

Source/ThirdParty/nvTextureTools/nvTextureTools.Build.cs, строка 7 · method

```
nvTextureTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–74

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string nvttPath = Target.UEThirdPartySourceDirectory + "nvTextureTools/nvTextureTools-2.0.8/";
13 Объявляет — string nvttLibPath = nvttPath + "lib";
15 Вызывает PublicSystemIncludePaths.Add(nvttPath + "src/src")
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Обновляет nvttLibPath операцией += с ("/Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/")
20   Если Target.Architecture == UnrealArch.Arm64
22     Обновляет nvttLibPath операцией += с "ARM64/"
25   Вызывает PublicAdditionalLibraries.Add(nvttLibPath + "nvtt_64.lib")
27   Вызывает PublicDelayLoadDLLs.Add("nvtt_64.dll")
30   Если Target.Architecture == UnrealArch.Arm64
32     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/nvTextureTools/Win64/ARM64/nvtt_64.dll")
35   Иначе
36     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/nvTextureTools/Win64/nvtt_64.dll")
37     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/nvTextureTools/Win64/AVX2/nvtt_64.dll")
40 Иначе
40   Если Target.Platform == UnrealTargetPlatform.Mac
42     Объявляет — string NVCorePath = Target.UEThirdPartyBinariesDirectory + "nvTextureTools/Mac/libnvcore.dylib";
43     Объявляет — string NVImagePath = Target.UEThirdPartyBinariesDirectory + "nvTextureTools/Mac/libnvimage.dylib";
44     Объявляет — string NVMathPath = Target.UEThirdPartyBinariesDirectory + "nvTextureTools/Mac/libnvmath.dylib";
45     Объявляет — string NVTTPath = Target.UEThirdPartyBinariesDirectory + "nvTextureTools/Mac/libnvtt.dylib";
47     Вызывает PublicDelayLoadDLLs.Add(NVCorePath)
48     Вызывает PublicDelayLoadDLLs.Add(NVImagePath)
49     Вызывает PublicDelayLoadDLLs.Add(NVMathPath)
50     Вызывает PublicDelayLoadDLLs.Add(NVTTPath)
52     Вызывает RuntimeDependencies.Add(NVCorePath)
53     Вызывает RuntimeDependencies.Add(NVImagePath)
54     Вызывает RuntimeDependencies.Add(NVMathPath)
55     Вызывает RuntimeDependencies.Add(NVTTPath)
57     Вызывает PublicAdditionalLibraries.Add(nvttPath + "lib/Mac/libsquish.a")
59   Иначе
59     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
61       Объявляет — string NvBinariesDir = Target.UEThirdPartyBinariesDirectory + "nvTextureTools/Linux/" + Target.Architecture.LinuxName;
62       Вызывает PrivateRuntimeLibraryPaths.Add(NvBinariesDir)
64       Вызывает PublicAdditionalLibraries.Add(NvBinariesDir + "/libnvcore.so")
65       Вызывает PublicAdditionalLibraries.Add(NvBinariesDir + "/libnvimage.so")
66       Вызывает PublicAdditionalLibraries.Add(NvBinariesDir + "/libnvmath.so")
67       Вызывает PublicAdditionalLibraries.Add(NvBinariesDir + "/libnvtt.so")
69       Вызывает RuntimeDependencies.Add(NvBinariesDir + "/libnvcore.so")
70       Вызывает RuntimeDependencies.Add(NvBinariesDir + "/libnvimage.so")
71       Вызывает RuntimeDependencies.Add(NvBinariesDir + "/libnvmath.so")
72       Вызывает RuntimeDependencies.Add(NvBinariesDir + "/libnvtt.so")
```

<a id="sym-23841"></a>

## nvTriStrip

Source/ThirdParty/nvTriStrip/nvTriStrip.Build.cs, строка 7 · method

```
nvTriStrip(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string NvTriStripPath = Target.UEThirdPartySourceDirectory + "nvTriStrip/nvTriStrip-1.0.0/";
12 Вызывает PublicSystemIncludePaths.Add(NvTriStripPath + "Inc")
14 Объявляет — string NvTriStripLibPath = NvTriStripPath + "Lib/";
16 Если Target.Platform == UnrealTargetPlatform.Win64
18   Обновляет NvTriStripLibPath операцией += с "Win64/VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName()
19   Если Target.Architecture == UnrealArch.Arm64
21     Обновляет NvTriStripLibPath операцией += с "/ARM64"
24   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
26     Вызывает PublicAdditionalLibraries.Add(NvTriStripLibPath + "/nvTriStripD_64.lib")
29   Иначе
30     Вызывает PublicAdditionalLibraries.Add(NvTriStripLibPath + "/nvTriStrip_64.lib")
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Mac
35     Объявляет — string Postfix = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "d" : "";
36     Вызывает PublicAdditionalLibraries.Add(NvTriStripLibPath + "Mac/libnvtristrip" + Postfix + ".a")
38   Иначе
38     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
40       Объявляет — string Postfix = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "d" : "";
41       Вызывает PublicAdditionalLibraries.Add(NvTriStripLibPath + "Linux/" + Target.Architecture.LinuxName + "/libnvtristrip" + Postfix + ".a")
```

<a id="sym-23842"></a>

## nvTessLib

Source/ThirdParty/nvtesslib/nvTessLib.Build.cs, строка 6 · method

```
nvTessLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–12

```
8 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "nvtesslib/inc")
```

<a id="sym-23843"></a>

## UEOpenExr

Source/ThirdParty/openexr/UEOpenExr.Build.cs, строка 9 · method

```
UEOpenExr(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–86

```
11 Записывает в Type значение ModuleType.External
13 Вызывает PublicDependencyModuleNames.Add("Imath")
15 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
17 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "openexr-3.4.3");
19 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
23 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include", "OpenEXR"))
25 Объявляет — List<string> OpenEXRLibraries = new List<string> { "Iex", "IlmThread", "OpenEXR", "OpenEXRCore", "OpenEXRUtil" };
33 Объявляет — string DebugLibPostfix = bDebug ? "_d" : "";
34 Объявляет — string ExrLibPostfix = "-3_4" + DebugLibPostfix;
36 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
38   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
44   Перебор — foreach (string OpenEXRLibrary in OpenEXRLibraries)
46     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, OpenEXRLibrary + ExrLibPostfix + ".lib"))
50   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "openjph.0.24" + DebugLibPostfix + ".lib"))
53 Иначе
53   Если Target.Platform == UnrealTargetPlatform.Mac
55     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
60     Перебор — foreach (string OpenEXRLibrary in OpenEXRLibraries)
62       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "lib" + OpenEXRLibrary + ExrLibPostfix + ".a"))
66     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "libopenjph" + DebugLibPostfix + ".a"))
69   Иначе
69     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
71       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
77       Перебор — foreach (string OpenEXRLibrary in OpenEXRLibraries)
79         Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "lib" + OpenEXRLibrary + ExrLibPostfix + ".a"))
83       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, "libopenjph" + DebugLibPostfix + ".a"))
```

<a id="sym-23844"></a>

## portmidi

Source/ThirdParty/portmidi/portmidi.Build.cs, строка 7 · method

```
portmidi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemIncludePaths.Add(Target.UEThirdPartySourceDirectory + "portmidi/include")
13 Если Target.Platform == UnrealTargetPlatform.Win64
15   Объявляет — string PlatformSubdir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64";
16   Вызывает PublicAdditionalLibraries.Add(Target.UEThirdPartySourceDirectory + $"portmidi/lib/{PlatformSubdir}/portmidi_64.lib")
18 Иначе
18   Если Target.Platform == UnrealTargetPlatform.Mac
20     Вызывает PublicAdditionalLibraries.Add(Target.UEThirdPartySourceDirectory + "portmidi/lib/Mac/libportmidi.a")
21     Вызывает PublicFrameworks.Add("CoreAudio")
22     Вызывает PublicFrameworks.Add("CoreMIDI")
```

<a id="sym-23845"></a>

## pugixml

Source/ThirdParty/pugixml/pugixml.Build.cs, строка 8 · method

```
pugixml(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–58

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
14 Объявляет — string DeploymentDirectory = Path.Combine(ModuleDirectory, "Deploy", "pugixml-1.15");
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(DeploymentDirectory, "include"))
18 Объявляет — string LibPostfix = bDebug ? "_d" : "";
20 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
22   Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
28   Объявляет — string StaticLibName = "pugixml" + LibPostfix + ".lib";
30   Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
33 Иначе
33   Если Target.Platform == UnrealTargetPlatform.Mac
35     Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Mac", "lib");
40     Объявляет — string StaticLibName = "libpugixml" + LibPostfix + ".a";
42     Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
45   Иначе
45     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
47       Объявляет — string LibDirectory = Path.Combine( DeploymentDirectory, "Unix", Target.Architecture.LinuxName, "lib");
53       Объявляет — string StaticLibName = "libpugixml" + LibPostfix + ".a";
55       Вызывает PublicAdditionalLibraries.Add( Path.Combine(LibDirectory, StaticLibName))
```

<a id="sym-23846"></a>

## RPCLib

Source/ThirdParty/rpclib/rpclib.Build.cs, строка 11 · method

```
RPCLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–32

```
13 Записывает в Type значение ModuleType.External
15 Объявляет — string VersionPath = Path.Combine(ModuleDirectory, Version);
16 Объявляет — string LibraryPath = Path.Combine(VersionPath, "lib");
18 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
20 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
22   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "librpc.a"))
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Mac
26     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "librpc.a"))
28   Иначе
28     Если Target.Platform == UnrealTargetPlatform.Win64
30       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.WindowsPlatform.Architecture.WindowsLibDir, "Release", "rpc.lib"))
```

<a id="sym-23847"></a>

## simde

Source/ThirdParty/simde/simde.Build.cs, строка 8 · method

```
simde(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–16

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
13 Вызывает PublicSystemIncludePaths.Add(Path.Join(ModuleDirectory, "include"))
15 Записывает в bDisableStaticAnalysis значение true
```

<a id="sym-23848"></a>

## stb_image_resize2

Source/ThirdParty/stb_image_resize/stb_image_resize2.Build.cs, строка 8 · method

```
stb_image_resize2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–13

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
```

<a id="sym-23849"></a>

## VKQuality

Source/ThirdParty/vkquality/VKQuality.Build.cs, строка 9 · method

```
VKQuality(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–21

```
11 Записывает в Type значение ModuleType.External
12 Объявляет — string VKQualityBasePath = Target.UEThirdPartySourceDirectory + "vkquality";
14 Если Target.Platform == UnrealTargetPlatform.Android
16   Вызывает PublicSystemIncludePaths.Add(VKQualityBasePath + "/vkq_library/vkquality/src/main/cpp")
18   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
19   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "VKQuality_UPL.xml"))
```

<a id="sym-23850"></a>

## xxhash

Source/ThirdParty/xxhash/xxhash.Build.cs, строка 8 · method

```
xxhash(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–13

```
10 Записывает в Type значение ModuleType.External
12 Вызывает PublicSystemIncludePaths.Add(ModuleDirectory)
```

<a id="sym-23851"></a>

## zlib

Source/ThirdParty/zlib/zlib.Build.cs, строка 12 · method

```
zlib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–42

```
14 Записывает в Type значение ModuleType.External
16 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include"))
17 Вызывает PublicSystemIncludePaths.Add(Path.Combine(VersionPath, "include", "minizip"))
19 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
21   Если Target.WindowsPlatform.Architecture == UnrealArch.Arm64
23     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", Target.Architecture.WindowsLibDir, "Release", "zlibstatic.lib"))
26   Иначе
27     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Win64", "Release", "zlibstatic.lib"))
30 Иначе
30   Если Target.Platform == UnrealTargetPlatform.Mac
32     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Mac", "Release", "libz.a"))
34   Иначе
34     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
36       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibraryPath, "Unix", Target.Architecture.LinuxName, "Release", "libz.a"))
38     Иначе
38       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android) || Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
40         Вызывает PublicSystemLibraries.Add("z")
```

<a id="sym-23852"></a>

## UnrealEditorTarget

Source/UnrealEditor.Target.cs, строка 8 · method

```
UnrealEditorTarget( TargetInfo Target )
```

Границы Ctags · строки 8–15

```
10 Записывает в Type значение TargetType.Editor
11 Записывает в IncludeOrderVersion значение EngineIncludeOrderVersion.Latest
12 Записывает в BuildEnvironment значение TargetBuildEnvironment.Shared
13 Записывает в bBuildAllModules значение true
14 Вызывает ExtraModuleNames.Add("UnrealGame")
```

<a id="sym-23853"></a>

## UnrealGameTarget

Source/UnrealGame.Target.cs, строка 9 · method

```
UnrealGameTarget( TargetInfo Target )
```

Границы Ctags · строки 9–16

```
11 Записывает в Type значение TargetType.Game
12 Записывает в IncludeOrderVersion значение EngineIncludeOrderVersion.Latest
13 Записывает в BuildEnvironment значение TargetBuildEnvironment.Shared
15 Вызывает ExtraModuleNames.Add("UnrealGame")
```

<a id="sym-23854"></a>

## DEFINE_LOG_CATEGORY

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogOXRVisionOS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-23855"></a>

## OXRVisionOS::xrGetInstanceProcAddr

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 63 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetInstanceProcAddr(XrInstance instance,const char * name,PFN_xrVoidFunction * function)
```

AST · строки 63–95

```
68 Если (instance == XR_NULL_HANDLE)
70   Объявляет — PFN_xrVoidFunction* itr = GlobalFunctionMap.Find(name);
71   Если (itr)
73     Записывает в *function значение *itr
74     Возвращает XrResult::XR_SUCCESS
76   Иначе
78     Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
82 Иначе
84   Объявляет — PFN_xrVoidFunction* itr = InstanceFunctionMap.Find(name);
85   Если (itr)
87     Записывает в *function значение *itr
88     Возвращает XrResult::XR_SUCCESS
90   Иначе
92     Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-23856"></a>

## OXRVisionOS::xrEnumerateApiLayerProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 100 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

AST · строки 100–112

```
105 Объявляет — FOXRVisionOS* Module = FOXRVisionOS::Get();
106 Вызывает OXRVISIONOS_CHECK_MODULE_EARLY_RETURN(Module)
108 Возвращает Module->XrEnumerateApiLayerProperties( propertyCapacityInput, propertyCountOutput, properties)
```

<a id="sym-23857"></a>

## OXRVisionOS::xrEnumerateInstanceExtensionProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 114 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

AST · строки 114–128

```
120 Объявляет — FOXRVisionOS* Module = FOXRVisionOS::Get();
121 Вызывает OXRVISIONOS_CHECK_MODULE_EARLY_RETURN(Module)
123 Возвращает Module->XrEnumerateInstanceExtensionProperties( layerName, propertyCapacityInput, propertyCountOutput, properties)
```

<a id="sym-23858"></a>

## OXRVisionOS::xrCreateInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 130 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

AST · строки 130–140

```
134 Объявляет — FOXRVisionOS* Module = FOXRVisionOS::Get();
135 Вызывает OXRVISIONOS_CHECK_MODULE_EARLY_RETURN(Module)
137 Объявляет — XrResult Result = Module->XrCreateInstance(createInfo, instance);
138 Вызывает OXRVISIONOS_LOG_RESULT(Result)
139 Возвращает Result
```

<a id="sym-23859"></a>

## OXRVisionOS::xrDestroyInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 145 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroyInstance(XrInstance instance)
```

AST · строки 145–159

```
148 Объявляет — FOXRVisionOS* Module = FOXRVisionOS::Get();
149 Вызывает check(Module)
150 Если (Module == nullptr)
152   Вызывает check(false)
153   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
156 Объявляет — XrResult Result = Module->XrDestroyInstance(instance);
157 Вызывает OXRVISIONOS_LOG_RESULT(Result)
158 Возвращает Result
```

<a id="sym-23860"></a>

## OXRVisionOS::xrGetInstanceProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 161 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

AST · строки 161–169

```
165 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
167 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
168 Возвращает Instance->XrGetInstanceProperties(instanceProperties)
```

<a id="sym-23861"></a>

## OXRVisionOS::xrPollEvent

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 171 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

AST · строки 171–179

```
175 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
177 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
178 Возвращает Instance->XrPollEvent(eventData)
```

<a id="sym-23862"></a>

## OXRVisionOS::xrResultToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 183 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

AST · строки 183–205

```
188 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
189 Выбор ветви — switch (value)
191   Вызывает XR_LIST_ENUM_XrResult(OXRVISIONOS_XR_RESULT_STR)
192   Ветка default
194     Если (value > 0)
196       Вызывает FCStringAnsi::Snprintf(buffer, XR_MAX_RESULT_STRING_SIZE, "XR_UNKNOWN_SUCCESS_%i", int(value))
198     Иначе
200       Вызывает FCStringAnsi::Snprintf(buffer, XR_MAX_RESULT_STRING_SIZE, "XR_UNKNOWN_FAILURE_%i", int(value))
202     Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23863"></a>

## OXRVisionOS::xrStructureTypeToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 209 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

AST · строки 209–224

```
214 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
215 Выбор ветви — switch (value)
217   Вызывает XR_LIST_ENUM_XrStructureType(OXRVISIONOS_XR_STRUCTURETYPE_STR)
218   Ветка default
220     Вызывает FCStringAnsi::Snprintf(buffer, XR_MAX_STRUCTURE_NAME_SIZE, "XR_UNKNOWN_STRUCTURE_TYPE_ %i", int(value))
221     Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23864"></a>

## OXRVisionOS::xrGetSystem

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 226 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

AST · строки 226–237

```
231 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
232 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
234 Объявляет — XrResult Result = Instance->XrGetSystem(getInfo, systemId);
235 Вызывает OXRVISIONOS_LOG_RESULT(Result)
236 Возвращает Result
```

<a id="sym-23865"></a>

## OXRVisionOS::xrGetSystemProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 239 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

AST · строки 239–247

```
244 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
245 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
246 Возвращает Instance->XrGetSystemProperties(systemId, properties)
```

<a id="sym-23866"></a>

## OXRVisionOS::xrEnumerateEnvironmentBlendModes

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 249 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

AST · строки 249–264

```
257 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
258 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
259 Возвращает Instance->XrEnumerateEnvironmentBlendModes( systemId, viewConfigurationType, environmentBlendModeCapacityInput, environmentBlendModeCountOutput, environmentBlendModes)
```

<a id="sym-23867"></a>

## OXRVisionOS::xrCreateSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 266 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

AST · строки 266–276

```
271 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
272 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
273 Объявляет — XrResult Result = Instance->XrCreateSession(createInfo, session);
274 Вызывает OXRVISIONOS_LOG_RESULT(Result)
275 Возвращает Result
```

<a id="sym-23868"></a>

## OXRVisionOS::xrDestroySession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 278 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroySession(XrSession session)
```

AST · строки 278–287

```
281 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
283 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
284 Объявляет — XrResult Result = Session->XrDestroySession();
285 Вызывает OXRVISIONOS_LOG_RESULT(Result)
286 Возвращает Result
```

<a id="sym-23869"></a>

## OXRVisionOS::xrEnumerateReferenceSpaces

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 289 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

AST · строки 289–301

```
295 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
297 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
298 Возвращает Session->XrEnumerateReferenceSpaces( spaceCapacityInput, spaceCountOutput, spaces)
```

<a id="sym-23870"></a>

## OXRVisionOS::xrCreateReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 303 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 303–313

```
308 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
310 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
311 Возвращает Session->XrCreateReferenceSpace( createInfo, space)
```

<a id="sym-23871"></a>

## OXRVisionOS::xrGetReferenceSpaceBoundsRect

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 315 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

AST · строки 315–325

```
320 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
322 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
323 Возвращает Session->XrGetReferenceSpaceBoundsRect( referenceSpaceType, bounds)
```

<a id="sym-23872"></a>

## OXRVisionOS::xrCreateActionSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 327 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 327–337

```
332 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
334 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
335 Возвращает Session->XrCreateActionSpace(createInfo, space)
```

<a id="sym-23873"></a>

## OXRVisionOS::xrLocateSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 339 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

AST · строки 339–349

```
345 Объявляет — FOXRVisionOSSpace* Space = (FOXRVisionOSSpace*)space;
346 Возвращает Space->XrLocateSpace(baseSpace, time, location)
```

<a id="sym-23874"></a>

## OXRVisionOS::xrDestroySpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 351 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroySpace(XrSpace space)
```

AST · строки 351–356

```
354 Объявляет — FOXRVisionOSSpace* Space = (FOXRVisionOSSpace*)space;
355 Возвращает Space->XrDestroySpace()
```

<a id="sym-23875"></a>

## OXRVisionOS::xrEnumerateViewConfigurations

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 358 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

AST · строки 358–371

```
365 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
366 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
367 Возвращает Instance->XrEnumerateViewConfigurations( systemId, viewConfigurationTypeCapacityInput, viewConfigurationTypeCountOutput, viewConfigurationTypes)
```

<a id="sym-23876"></a>

## OXRVisionOS::xrGetViewConfigurationProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 373 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

AST · строки 373–384

```
379 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
380 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
381 Возвращает Instance->XrGetViewConfigurationProperties( systemId, viewConfigurationType, configurationProperties)
```

<a id="sym-23877"></a>

## OXRVisionOS::xrEnumerateViewConfigurationViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 386 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

AST · строки 386–401

```
394 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
395 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
396 Возвращает Instance->XrEnumerateViewConfigurationViews( systemId, viewConfigurationType, viewCapacityInput, viewCountOutput, views)
```

<a id="sym-23878"></a>

## OXRVisionOS::xrEnumerateSwapchainFormats

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 403 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

AST · строки 403–415

```
409 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
411 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
412 Возвращает Session->XrEnumerateSwapchainFormats(formatCapacityInput, formatCountOutput, formats)
```

<a id="sym-23879"></a>

## OXRVisionOS::xrCreateSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 417 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

AST · строки 417–427

```
422 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
424 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
425 Возвращает Session->XrCreateSwapchain(createInfo, swapchain)
```

<a id="sym-23880"></a>

## OXRVisionOS::xrDestroySwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 429 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroySwapchain(XrSwapchain swapchain)
```

AST · строки 429–435

```
432 Вызывает OXRVISIONOS_CHECK_SWAPCHAIN_EARLY_RETURN(swapchain)
433 Объявляет — FOXRVisionOSSwapchain* Swapchain = (FOXRVisionOSSwapchain*)swapchain;
434 Возвращает Swapchain->XrDestroySwapchain()
```

<a id="sym-23881"></a>

## OXRVisionOS::xrEnumerateSwapchainImages

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 437 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

AST · строки 437–449

```
443 Вызывает OXRVISIONOS_CHECK_SWAPCHAIN_EARLY_RETURN(swapchain)
444 Объявляет — FOXRVisionOSSwapchain* Swapchain = (FOXRVisionOSSwapchain*)swapchain;
445 Возвращает Swapchain->XrEnumerateSwapchainImages( imageCapacityInput, imageCountOutput, images)
```

<a id="sym-23882"></a>

## OXRVisionOS::xrAcquireSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 451 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

AST · строки 451–461

```
456 Вызывает OXRVISIONOS_CHECK_SWAPCHAIN_EARLY_RETURN(swapchain)
457 Объявляет — FOXRVisionOSSwapchain* Swapchain = (FOXRVisionOSSwapchain*)swapchain;
458 Возвращает Swapchain->XrAcquireSwapchainImage( acquireInfo, index)
```

<a id="sym-23883"></a>

## OXRVisionOS::xrWaitSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 463 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 463–470

```
467 Вызывает OXRVISIONOS_CHECK_SWAPCHAIN_EARLY_RETURN(swapchain)
468 Объявляет — FOXRVisionOSSwapchain* Swapchain = (FOXRVisionOSSwapchain*)swapchain;
469 Возвращает Swapchain->XrWaitSwapchainImage(waitInfo)
```

<a id="sym-23884"></a>

## OXRVisionOS::xrReleaseSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 472 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 472–479

```
476 Вызывает OXRVISIONOS_CHECK_SWAPCHAIN_EARLY_RETURN(swapchain)
477 Объявляет — FOXRVisionOSSwapchain* Swapchain = (FOXRVisionOSSwapchain*)swapchain;
478 Возвращает Swapchain->XrReleaseSwapchainImage(releaseInfo)
```

<a id="sym-23885"></a>

## OXRVisionOS::xrBeginSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 481 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

AST · строки 481–491

```
485 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
487 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
488 Объявляет — XrResult Result = Session->XrBeginSession(beginInfo);
489 Вызывает OXRVISIONOS_LOG_RESULT(Result)
490 Возвращает Result
```

<a id="sym-23886"></a>

## OXRVisionOS::xrEndSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 493 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEndSession(XrSession session)
```

AST · строки 493–502

```
496 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
498 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
499 Объявляет — XrResult Result = Session->XrEndSession();
500 Вызывает OXRVISIONOS_LOG_RESULT(Result)
501 Возвращает Result
```

<a id="sym-23887"></a>

## OXRVisionOS::xrRequestExitSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 504 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrRequestExitSession(XrSession session)
```

AST · строки 504–513

```
507 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
509 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
510 Объявляет — XrResult Result = Session->XrRequestExitSession();
511 Вызывает OXRVISIONOS_LOG_RESULT(Result)
512 Возвращает Result
```

<a id="sym-23888"></a>

## OXRVisionOS::xrWaitFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 515 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

AST · строки 515–524

```
520 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
522 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
523 Возвращает Session->XrWaitFrame(frameWaitInfo, frameState)
```

<a id="sym-23889"></a>

## OXRVisionOS::xrBeginFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 526 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

AST · строки 526–534

```
530 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
532 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
533 Возвращает Session->XrBeginFrame(frameBeginInfo)
```

<a id="sym-23890"></a>

## OXRVisionOS::xrEndFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 536 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

AST · строки 536–544

```
540 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
542 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
543 Возвращает Session->XrEndFrame(frameEndInfo)
```

<a id="sym-23891"></a>

## OXRVisionOS::xrLocateViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 546 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

AST · строки 546–562

```
556 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
557 Возвращает Session->XrLocateViews(viewLocateInfo, viewState, viewCapacityInput, viewCountOutput, views)
```

<a id="sym-23892"></a>

## OXRVisionOS::xrStringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 564 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

AST · строки 564–574

```
569 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
570 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
571 Возвращает Instance->XrStringToPath( pathString, path)
```

<a id="sym-23893"></a>

## OXRVisionOS::xrPathToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 576 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 576–590

```
583 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
584 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
585 Возвращает Instance->XrPathToString( path, bufferCapacityInput, bufferCountOutput, buffer)
```

<a id="sym-23894"></a>

## OXRVisionOS::xrCreateActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 592 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

AST · строки 592–601

```
597 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
598 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
599 Возвращает Instance->XrCreateActionSet(createInfo, actionSet)
```

<a id="sym-23895"></a>

## OXRVisionOS::xrDestroyActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 603 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroyActionSet(XrActionSet actionSet)
```

AST · строки 603–608

```
606 Объявляет — FOXRVisionOSActionSet* ActionSet = (FOXRVisionOSActionSet*)actionSet;
607 Возвращает ActionSet->XrDestroyActionSet()
```

<a id="sym-23896"></a>

## OXRVisionOS::xrCreateAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 610 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

AST · строки 610–618

```
615 Объявляет — FOXRVisionOSActionSet* ActionSet = (FOXRVisionOSActionSet*)actionSet;
616 Возвращает ActionSet->XrCreateAction(createInfo, action)
```

<a id="sym-23897"></a>

## OXRVisionOS::xrDestroyAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 620 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroyAction(XrAction action)
```

AST · строки 620–625

```
623 Объявляет — FOXRVisionOSAction* Action = (FOXRVisionOSAction*)action;
624 Возвращает Action->XrDestroyAction()
```

<a id="sym-23898"></a>

## OXRVisionOS::xrSuggestInteractionProfileBindings

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 627 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

AST · строки 627–634

```
631 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
632 Объявляет — FOXRVisionOSInstance* Instance = (FOXRVisionOSInstance*)instance;
633 Возвращает Instance->XrSuggestInteractionProfileBindings(suggestedBindings)
```

<a id="sym-23899"></a>

## OXRVisionOS::xrAttachSessionActionSets

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 636 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

AST · строки 636–644

```
640 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
642 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
643 Возвращает Session->XrAttachSessionActionSets(attachInfo)
```

<a id="sym-23900"></a>

## OXRVisionOS::xrGetCurrentInteractionProfile

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 646 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

AST · строки 646–653

```
651 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
652 Возвращает Session->XrGetCurrentInteractionProfile(topLevelUserPath, interactionProfile)
```

<a id="sym-23901"></a>

## OXRVisionOS::xrGetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 655 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

AST · строки 655–662

```
660 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
661 Возвращает Session->XrGetActionStateBoolean(getInfo, state)
```

<a id="sym-23902"></a>

## OXRVisionOS::xrGetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 664 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

AST · строки 664–671

```
669 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
670 Возвращает Session->XrGetActionStateFloat(getInfo, state)
```

<a id="sym-23903"></a>

## OXRVisionOS::xrGetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 673 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

AST · строки 673–680

```
678 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
679 Возвращает Session->XrGetActionStateVector2f(getInfo, state)
```

<a id="sym-23904"></a>

## OXRVisionOS::xrGetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 682 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

AST · строки 682–689

```
687 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
688 Возвращает Session->XrGetActionStatePose(getInfo, state)
```

<a id="sym-23905"></a>

## OXRVisionOS::xrSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 691 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

AST · строки 691–699

```
695 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
697 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
698 Возвращает Session->XrSyncActions(syncInfo)
```

<a id="sym-23906"></a>

## OXRVisionOS::xrEnumerateBoundSourcesForAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 701 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

AST · строки 701–714

```
708 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
709 Возвращает Session->XrEnumerateBoundSourcesForAction( enumerateInfo, sourceCapacityInput, sourceCountOutput, sources)
```

<a id="sym-23907"></a>

## OXRVisionOS::xrGetInputSourceLocalizedName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 716 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 716–725

```
724 Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-23908"></a>

## OXRVisionOS::xrApplyHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 727 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

AST · строки 727–738

```
732 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
734 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
735 Возвращает Session->XrApplyHapticFeedback( hapticActionInfo, hapticFeedback)
```

<a id="sym-23909"></a>

## OXRVisionOS::xrStopHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 740 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

AST · строки 740–749

```
744 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
746 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
747 Возвращает Session->XrStopHapticFeedback( hapticActionInfo)
```

<a id="sym-23910"></a>

## OXRVisionOS::xrCreateHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 752 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrCreateHandTrackerEXT(XrSession session,const XrHandTrackerCreateInfoEXT * createInfo,XrHandTrackerEXT * handTracker)
```

AST · строки 752–763

```
757 Вызывает OXRVISIONOS_CHECK_SESSION_EARLY_RETURN(session)
759 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)session;
760 Возвращает Session->XrCreateHandTrackerEXT( createInfo, handTracker)
```

<a id="sym-23911"></a>

## OXRVisionOS::xrDestroyHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 765 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrDestroyHandTrackerEXT(XrHandTrackerEXT handTracker)
```

AST · строки 765–770

```
768 Объявляет — FOXRVisionOSSession::FOXRVisionOSHandTracker* HandTracker = (FOXRVisionOSSession::FOXRVisionOSHandTracker*)handTracker;
769 Возвращает HandTracker->XrDestroyHandTrackerEXT()
```

<a id="sym-23912"></a>

## OXRVisionOS::xrLocateHandJointsEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 772 · function

```
XRAPI_ATTR XrResult XRAPI_CALL OXRVisionOS::xrLocateHandJointsEXT(XrHandTrackerEXT handTracker,const XrHandJointsLocateInfoEXT * locateInfo,XrHandJointLocationsEXT * locations)
```

AST · строки 772–781

```
777 Объявляет — FOXRVisionOSSession::FOXRVisionOSHandTracker* HandTracker = (FOXRVisionOSSession::FOXRVisionOSHandTracker*)handTracker;
778 Возвращает HandTracker->XrLocateHandJointsEXT( locateInfo, locations)
```

<a id="sym-23913"></a>

## OXRVisionOS::BuildFunctionMaps

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 790 · function

```
void OXRVisionOS::BuildFunctionMaps()
```

AST · строки 790–798

```
792 Вызывает ENUM_XR_ENTRYPOINTS_GLOBAL(OXRVISIONOS_MAP_GLOBAL_FUNCTION)
793 Вызывает ENUM_XR_ENTRYPOINTS(OXRVISIONOS_MAP_INSTANCE_FUNCTION)
795 Вызывает OXRVISIONOS_MAP_INSTANCE_FUNCTION_EXT(xrCreateHandTrackerEXT)
796 Вызывает OXRVISIONOS_MAP_INSTANCE_FUNCTION_EXT(xrDestroyHandTrackerEXT)
797 Вызывает OXRVISIONOS_MAP_INSTANCE_FUNCTION_EXT(xrLocateHandJointsEXT)
```

<a id="sym-23914"></a>

## OXRVisionOS::ClearFunctionMaps

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 803 · function

```
void OXRVisionOS::ClearFunctionMaps()
```

AST · строки 803–807

```
805 Вызывает GlobalFunctionMap.Reset()
806 Вызывает InstanceFunctionMap.Reset()
```

<a id="sym-23915"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 811 · function

```
IMPLEMENT_MODULE(FOXRVisionOS,OXRVisionOS)
```

Границы Ctags · строки 811–825

```
815 Вызывает RegisterOpenXRExtensionModularFeature()
816 Вызывает IModularFeatures::Get().RegisterModularFeature(GetFeatureName(), this)
818 Вызывает OXRVisionOS::BuildFunctionMaps()
820 Вызывает SupportedExtensions.Add(XR_KHR_COMPOSITION_LAYER_DEPTH_EXTENSION_NAME, XR_KHR_composition_layer_depth_SPEC_VERSION)
821 Вызывает SupportedExtensions.Add(XR_EPIC_OXRVISIONOS_CONTROLLER_NAME, XR_EPIC_oxrvisionos_controller_SPEC_VERSION)
822 Вызывает SupportedExtensions.Add(XR_EXT_HAND_TRACKING_EXTENSION_NAME, XR_EXT_hand_tracking)
```

<a id="sym-23916"></a>

## FOXRVisionOS::ShutdownModule

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 827 · function

```
void FOXRVisionOS::ShutdownModule()
```

AST · строки 827–831

```
829 Вызывает OXRVisionOS::ClearFunctionMaps()
830 Записывает в Instance значение nullptr
```

<a id="sym-23917"></a>

## FOXRVisionOS::GetCustomLoader

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 833 · function

```
bool FOXRVisionOS::GetCustomLoader(PFN_xrGetInstanceProcAddr * OutGetProcAddr)
```

AST · строки 833–837

```
835 Записывает в *OutGetProcAddr значение &OXRVisionOS::xrGetInstanceProcAddr
836 Возвращает true
```

<a id="sym-23918"></a>

## FOXRVisionOS::GetCustomRenderBridge

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 839 · function

```
FOpenXRRenderBridge * FOXRVisionOS::GetCustomRenderBridge(XrInstance InInstance)
```

AST · строки 839–843

```
841 Записывает в RenderBridge значение CreateRenderBridge_OXRVisionOS(InInstance)
842 Возвращает RenderBridge
```

<a id="sym-23919"></a>

## FOXRVisionOS::OnBeginRendering_GameThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 845 · function

```
void FOXRVisionOS::OnBeginRendering_GameThread(XrSession InSession,FSceneViewFamily & InViewFamily,TArrayView<const uint32> VisibleLayers)
```

AST · строки 845–853

```
847 Если (!FOXRVisionOSInstance::CheckSession(InSession))
849   Завершает вызов без значения
851 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)InSession;
852 Вызывает Session->OnBeginRendering_GameThread()
```

<a id="sym-23920"></a>

## FOXRVisionOS::OnBeginRendering_RenderThread_PreDeviceLocationUpdate

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 855 · function

```
void FOXRVisionOS::OnBeginRendering_RenderThread_PreDeviceLocationUpdate(XrSession InSession,FRDGBuilder & GraphBuilder)
```

AST · строки 855–863

```
857 Если (!FOXRVisionOSInstance::CheckSession(InSession))
859   Завершает вызов без значения
861 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)InSession;
862 Вызывает Session->OnBeginRendering_RenderThread_PreDeviceLocationUpdate()
```

<a id="sym-23921"></a>

## FOXRVisionOS::Get

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 865 · function

```
FOXRVisionOS * FOXRVisionOS::Get()
```

AST · строки 865–878

```
867 Объявляет — TArray<FOXRVisionOS*> Impls = IModularFeatures::Get().GetModularFeatureImplementations<FOXRVisionOS>(GetFeatureName());
870 Вызывает check(Impls.Num() <= 1)
872 Если (Impls.Num() > 0)
874   Вызывает check(Impls[0])
875   Возвращает Impls[0]
877 Возвращает nullptr
```

<a id="sym-23922"></a>

## FOXRVisionOS::XrEnumerateApiLayerProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 880 · function

```
XrResult FOXRVisionOS::XrEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

AST · строки 880–894

```
885 Если (properties == nullptr)
887   Записывает в *propertyCountOutput значение 0
888   Возвращает XrResult::XR_SUCCESS
890 Иначе
892   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
```

<a id="sym-23923"></a>

## FOXRVisionOS::IsExtensionSupported

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 896 · function

```
bool FOXRVisionOS::IsExtensionSupported(const ANSICHAR * InName) const
```

Возвращает результат SupportedExtensions.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает SupportedExtensions.Contains(InName)
```

<a id="sym-23924"></a>

## FOXRVisionOS::PostSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 900 · function

```
void FOXRVisionOS::PostSyncActions(XrSession InSession)
```

AST · строки 900–908

```
902 Если (!FOXRVisionOSInstance::CheckSession(InSession))
904   Завершает вызов без значения
906 Объявляет — FOXRVisionOSSession* Session = (FOXRVisionOSSession*)InSession;
907 Вызывает Session->OnPostSyncActions()
```

<a id="sym-23925"></a>

## FOXRVisionOS::XrEnumerateInstanceExtensionProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 910 · function

```
XrResult FOXRVisionOS::XrEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

AST · строки 910–942

```
916 Если (propertyCountOutput == nullptr)
918   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
920 Если (propertyCapacityInput != 0 && properties == nullptr)
922   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
925 Записывает в *propertyCountOutput значение SupportedExtensions.Num()
926 Если (propertyCapacityInput != 0)
928   Если (propertyCapacityInput < *propertyCountOutput)
930     Возвращает XR_ERROR_SIZE_INSUFFICIENT
933   Объявляет — int Index = 0;
934   Перебор — for (const auto& Pair : SupportedExtensions)
936     Вызывает FCStringAnsi::Strncpy(properties[Index].extensionName, Pair.Key, XR_MAX_EXTENSION_NAME_SIZE)
937     Записывает в properties[Index].extensionVersion значение Pair.Value
938     Операция — ++Index
941 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23926"></a>

## FOXRVisionOS::XrCreateInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 944 · function

```
XrResult FOXRVisionOS::XrCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

AST · строки 944–958

```
949 Если (Instance.IsValid())
951   Возвращает XrResult::XR_ERROR_LIMIT_REACHED
954 Объявляет — XrResult Ret = FOXRVisionOSInstance::Create(Instance, createInfo, this);
955 Записывает в *instance значение (XrInstance)Instance.Get()
956 Возвращает Ret
```

<a id="sym-23927"></a>

## FOXRVisionOS::XrDestroyInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.cpp, строка 960 · function

```
XrResult FOXRVisionOS::XrDestroyInstance(XrInstance instance)
```

AST · строки 960–967

```
963 Вызывает OXRVISIONOS_CHECK_INSTANCE_EARLY_RETURN(instance)
965 Записывает в Instance значение nullptr
966 Возвращает XR_SUCCESS
```

<a id="sym-23928"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOXRVisionOS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-23929"></a>

## VOSThreadString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 21 · function

```
const TCHAR * VOSThreadString()
```

AST · строки 21–39

```
23 Если (IsInGameThread())
25   Возвращает TEXT("T~G")
27 Иначе
27   Если (IsInRenderingThread())
29     Возвращает TEXT("T~R")
31   Иначе
31     Если (IsInRHIThread())
33       Возвращает TEXT("T~I")
35     Иначе
37       Возвращает TEXT("T~?")
```

<a id="sym-23930"></a>

## FOXRVisionOS::StartupModule

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 49 · prototype

```
void FOXRVisionOS::StartupModule()
```

Комментарий исходника

```
*********************************************************************
```

<a id="sym-23931"></a>

## FOXRVisionOS::ShutdownModule

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 50 · prototype

```
void FOXRVisionOS::ShutdownModule()
```

[Разбор связанной реализации](symbols-0024.md#sym-23916)

<a id="sym-23932"></a>

## FOXRVisionOS::GetDisplayName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 55 · function

```
FString FOXRVisionOS::GetDisplayName()
```

AST · строки 55–58

```
57 Возвращает FString(TEXT("OXRVisionOS"))
```

<a id="sym-23933"></a>

## FOXRVisionOS::GetCustomLoader

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 59 · prototype

```
bool FOXRVisionOS::GetCustomLoader(PFN_xrGetInstanceProcAddr * OutGetProcAddr)
```

[Разбор связанной реализации](symbols-0024.md#sym-23917)

<a id="sym-23934"></a>

## FOXRVisionOS::IsStandaloneStereoOnlyDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 60 · function

```
bool FOXRVisionOS::IsStandaloneStereoOnlyDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-23935"></a>

## FOXRVisionOS::GetCustomRenderBridge

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 61 · prototype

```
class:FOpenXRRenderBridge * FOXRVisionOS::GetCustomRenderBridge(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0024.md#sym-23918)

<a id="sym-23936"></a>

## FOXRVisionOS::RequiresRHIContext

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 62 · function

```
bool FOXRVisionOS::RequiresRHIContext() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-23937"></a>

## FOXRVisionOS::OnBeginRendering_GameThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 63 · prototype

```
void FOXRVisionOS::OnBeginRendering_GameThread(XrSession InSession,FSceneViewFamily & InViewFamily,TArrayView<const uint32> VisibleLayers)
```

[Разбор связанной реализации](symbols-0024.md#sym-23919)

<a id="sym-23938"></a>

## FOXRVisionOS::OnBeginRendering_RenderThread_PreDeviceLocationUpdate

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 64 · prototype

```
void FOXRVisionOS::OnBeginRendering_RenderThread_PreDeviceLocationUpdate(XrSession InSession,FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0024.md#sym-23920)

<a id="sym-23939"></a>

## FOXRVisionOS::Get

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 69 · prototype

```
FOXRVisionOS * FOXRVisionOS::Get()
```

[Разбор связанной реализации](symbols-0024.md#sym-23921)

Комментарий исходника

```
*********************************************************************
```

<a id="sym-23940"></a>

## FOXRVisionOS::GetInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 70 · function

```
const FOXRVisionOSInstance * FOXRVisionOS::GetInstance()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Instance.Get()
```

<a id="sym-23941"></a>

## FOXRVisionOS::XrEnumerateApiLayerProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 73 · prototype

```
XrResult FOXRVisionOS::XrEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

[Разбор связанной реализации](symbols-0024.md#sym-23922)

<a id="sym-23942"></a>

## FOXRVisionOS::XrEnumerateInstanceExtensionProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 78 · prototype

```
XrResult FOXRVisionOS::XrEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

[Разбор связанной реализации](symbols-0024.md#sym-23925)

<a id="sym-23943"></a>

## FOXRVisionOS::XrCreateInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 84 · prototype

```
XrResult FOXRVisionOS::XrCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

[Разбор связанной реализации](symbols-0024.md#sym-23926)

<a id="sym-23944"></a>

## FOXRVisionOS::XrDestroyInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 88 · prototype

```
XrResult FOXRVisionOS::XrDestroyInstance(XrInstance instance)
```

[Разбор связанной реализации](symbols-0024.md#sym-23927)

<a id="sym-23945"></a>

## FOXRVisionOS::CheckInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 91 · function

```
bool FOXRVisionOS::CheckInstance(XrInstance instance)
```

AST · строки 91–91

```
91 Возвращает (instance != XR_NULL_HANDLE) && (instance == (XrInstance)Instance.Get())
```

<a id="sym-23946"></a>

## FOXRVisionOS::GetRenderBridge

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 93 · function

```
FOpenXRRenderBridge * FOXRVisionOS::GetRenderBridge() const
```

AST · строки 93–96

```
95 Возвращает RenderBridge
```

<a id="sym-23947"></a>

## FOXRVisionOS::IsExtensionSupported

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 98 · prototype

```
bool FOXRVisionOS::IsExtensionSupported(const ANSICHAR * InName) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23923)

<a id="sym-23948"></a>

## FOXRVisionOS::PostSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 99 · prototype

```
void FOXRVisionOS::PostSyncActions(XrSession InSession)
```

[Разбор связанной реализации](symbols-0024.md#sym-23924)

<a id="sym-23949"></a>

## FOXRVisionOS::GetFeatureName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 102 · function

```
FName FOXRVisionOS::GetFeatureName()
```

AST · строки 102–106

```
104 Объявляет — static FName FeatureName = FName(TEXT("OXRVisionOS"));
105 Возвращает FeatureName
```

<a id="sym-23950"></a>

## FOXRVisionOS::FStringToVersionKeyFunc::Matches

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 117 · function

```
bool FOXRVisionOS::FStringToVersionKeyFunc::Matches(const ANSICHAR * A,const ANSICHAR * B)
```

AST · строки 117–120

```
119 Возвращает TCString<ANSICHAR>::Stricmp(A, B) == 0
```

<a id="sym-23951"></a>

## FOXRVisionOS::FStringToVersionKeyFunc::GetKeyHash

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 122 · function

```
uint32 FOXRVisionOS::FStringToVersionKeyFunc::GetKeyHash(const ANSICHAR * Key)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FCrc::Strihash_DEPRECATED(Key)
```

<a id="sym-23952"></a>

## FOXRVisionOS::FStringToVersionKeyFunc::GetSetKey

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS.h, строка 127 · function

```
KeyInitType FOXRVisionOS::FStringToVersionKeyFunc::GetSetKey(ElementInitType Element)
```

AST · строки 127–130

```
129 Возвращает Element.Key
```

<a id="sym-23953"></a>

## FOXRVisionOSAction::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 10 · function

```
XrResult FOXRVisionOSAction::Create(TSharedPtr<FOXRVisionOSAction,ESPMode::ThreadSafe> & OutAction,const XrActionCreateInfo * createInfo,FOXRVisionOSActionSet * ActionSet)
```

AST · строки 10–30

```
12 Если (createInfo == nullptr || ActionSet == nullptr)
14   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
17 Если (createInfo->type != XR_TYPE_ACTION_CREATE_INFO)
19   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
22 Записывает в OutAction значение MakeShared<FOXRVisionOSAction, ESPMode::ThreadSafe>(createInfo, ActionSet)
23 Если (OutAction->bCreateFailed)
25   Записывает в OutAction значение nullptr
26   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
29 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23954"></a>

## FOXRVisionOSAction::FOXRVisionOSAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 32 · function

```
FOXRVisionOSAction::FOXRVisionOSAction(const XrActionCreateInfo * createInfo,FOXRVisionOSActionSet * InActionSet)
```

AST · строки 32–47

```
34 Записывает в ActionSet значение InActionSet
36 Вызывает check(createInfo->next == nullptr)
37 Записывает в ActionName значение FName(createInfo->actionName)
38 Записывает в ActionType значение createInfo->actionType
39 Вызывает SubactionPathBoundSourcesAndStates.Add(XR_NULL_PATH)
40 Цикл — for (int i = 0; i < createInfo->countSubactionPaths; i++)
42   Объявляет — XrPath SubActionPath = createInfo->subactionPaths[i];
43   Объявляет — SubActionPathBinding& NewBinding = SubactionPathBoundSourcesAndStates.Add(SubActionPath);
44   Вызывает FMemory::Memzero(&NewBinding.ActionState, sizeof(ActionStateUnion))
46 Вызывает FCStringAnsi::Strncpy(LocalizedActionName, createInfo->localizedActionName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
```

<a id="sym-23955"></a>

## FOXRVisionOSAction::~FOXRVisionOSAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 49 · function

```
FOXRVisionOSAction::~FOXRVisionOSAction()
```

AST · строки 49–55

```
51 Если (bCreateFailed)
53   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSAction because create failed.")
```

<a id="sym-23956"></a>

## FOXRVisionOSAction::XrDestroyAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 57 · function

```
XrResult FOXRVisionOSAction::XrDestroyAction()
```

Возвращает результат ActionSet->DestroyAction с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–61

```
60 Возвращает ActionSet->DestroyAction(this)
```

<a id="sym-23957"></a>

## FOXRVisionOSAction::GetActionStateTranslation

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 63 · function

```
FOXRVisionOSAction::EActionStateTranslation FOXRVisionOSAction::GetActionStateTranslation(EOXRVisionOSControllerButton Button) const
```

AST · строки 63–71

```
65 Если (ActionType == XR_ACTION_TYPE_BOOLEAN_INPUT && FOXRVisionOSController::IsFloatButton(Button))
67   Возвращает FOXRVisionOSAction::EActionStateTranslation::FloatAsBool
70 Возвращает FOXRVisionOSAction::EActionStateTranslation::None
```

<a id="sym-23958"></a>

## FOXRVisionOSAction::BindSource

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 73 · function

```
void FOXRVisionOSAction::BindSource(XrPath AppPath,EOXRVisionOSControllerButton Button)
```

AST · строки 73–96

```
75 Вызывает BoundPaths.AddUnique(AppPath)
77 Объявляет — char* PathString = ActionSet->GetInstance()->PathToString(AppPath);
78 Перебор — for (auto& Elem : SubactionPathBoundSourcesAndStates)
80   Если (Elem.Key == XR_NULL_PATH)
83     Вызывает Elem.Value.Buttons.Emplace(Button, GetActionStateTranslation(Button))
85   Иначе
88     Объявляет — char* SubactionPathString = ActionSet->GetInstance()->PathToString(Elem.Key);
89     Объявляет — int32 Len = FCStringAnsi::Strlen(SubactionPathString);
90     Если (0 == FCStringAnsi::Strncmp(SubactionPathString, PathString, Len))
92       Вызывает Elem.Value.Buttons.Emplace(Button, GetActionStateTranslation(Button))
```

<a id="sym-23959"></a>

## FOXRVisionOSAction::GetBoundSources

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 98 · function

```
const TArray<XrPath> & FOXRVisionOSAction::GetBoundSources() const
```

Границы Ctags · строки 98–101

```
100 Возвращает BoundPaths
```

<a id="sym-23960"></a>

## FOXRVisionOSAction::GetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 103 · function

```
XrResult FOXRVisionOSAction::GetActionStateBoolean(XrPath SubActionPath,XrActionStateBoolean & OutState) const
```

AST · строки 103–119

```
105 Если (ActionType != XR_ACTION_TYPE_BOOLEAN_INPUT)
107   Возвращает XrResult::XR_ERROR_ACTION_TYPE_MISMATCH
110 Объявляет — const SubActionPathBinding* Binding = SubactionPathBoundSourcesAndStates.Find(SubActionPath);
111 Если (Binding == nullptr)
113   Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
116 Записывает в OutState значение Binding->ActionState.Boolean
118 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23961"></a>

## FOXRVisionOSAction::GetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 121 · function

```
XrResult FOXRVisionOSAction::GetActionStateFloat(XrPath SubActionPath,XrActionStateFloat & OutState) const
```

AST · строки 121–137

```
123 Если (ActionType != XR_ACTION_TYPE_FLOAT_INPUT)
125   Возвращает XrResult::XR_ERROR_ACTION_TYPE_MISMATCH
128 Объявляет — const SubActionPathBinding* Binding = SubactionPathBoundSourcesAndStates.Find(SubActionPath);
129 Если (Binding == nullptr)
131   Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
134 Записывает в OutState значение Binding->ActionState.Float
136 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23962"></a>

## FOXRVisionOSAction::GetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 139 · function

```
XrResult FOXRVisionOSAction::GetActionStateVector2f(XrPath SubActionPath,XrActionStateVector2f & OutState) const
```

AST · строки 139–155

```
141 Если (ActionType != XR_ACTION_TYPE_VECTOR2F_INPUT)
143   Возвращает XrResult::XR_ERROR_ACTION_TYPE_MISMATCH
146 Объявляет — const SubActionPathBinding* Binding = SubactionPathBoundSourcesAndStates.Find(SubActionPath);
147 Если (Binding == nullptr)
149   Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
152 Записывает в OutState значение Binding->ActionState.Vector2f
154 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23963"></a>

## FOXRVisionOSAction::GetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 157 · function

```
XrResult FOXRVisionOSAction::GetActionStatePose(XrPath SubActionPath,XrActionStatePose & OutState) const
```

AST · строки 157–173

```
159 Если (ActionType != XR_ACTION_TYPE_POSE_INPUT)
161   Возвращает XrResult::XR_ERROR_ACTION_TYPE_MISMATCH
164 Объявляет — const SubActionPathBinding* Binding = SubactionPathBoundSourcesAndStates.Find(SubActionPath);
165 Если (Binding == nullptr)
167   Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
170 Записывает в OutState значение Binding->ActionState.Pose
172 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23964"></a>

## FOXRVisionOSAction::Sync

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 175 · function

```
void FOXRVisionOSAction::Sync(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker)
```

AST · строки 175–203

```
177 Перебор — for (auto& Elem : SubactionPathBoundSourcesAndStates)
179   Объявляет — ActionStateUnion & State = Elem.Value.ActionState;
180   Объявляет — TArray<TPair<EOXRVisionOSControllerButton, EActionStateTranslation>>& Buttons = Elem.Value.Buttons;
182   Выбор ветви — switch (ActionType)
184     Ветка XR_ACTION_TYPE_BOOLEAN_INPUT
185       Вызывает SyncPathsBoolean(Controllers, Buttons, State.Boolean)
186       Выходит из ближайшего цикла или switch — break;
187     Ветка XR_ACTION_TYPE_FLOAT_INPUT
188       Вызывает SyncPathsFloat(Controllers, Buttons, State.Float)
189       Выходит из ближайшего цикла или switch — break;
190     Ветка XR_ACTION_TYPE_VECTOR2F_INPUT
191       Вызывает SyncPathsVector2f(Controllers, Buttons, State.Vector2f)
192       Выходит из ближайшего цикла или switch — break;
193     Ветка XR_ACTION_TYPE_POSE_INPUT
194       Вызывает SyncPathsPose(Tracker, Buttons, State.Pose)
195       Выходит из ближайшего цикла или switch — break;
196     Ветка XR_ACTION_TYPE_VIBRATION_OUTPUT
197       Выходит из ближайшего цикла или switch — break;
198     Ветка default
199       Вызывает check(false)
200       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-23965"></a>

## FOXRVisionOSAction::SyncPathsBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 205 · function

```
void FOXRVisionOSAction::SyncPathsBoolean(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateBoolean & OutActionState)
```

AST · строки 205–264

```
209 Объявляет — bool bNewValue = false;
210 Объявляет — bool bNewActive = false;
211 Объявляет — XrTime NewTime = 0;
212 Перебор — for (const TPair<EOXRVisionOSControllerButton, EActionStateTranslation>& Button : Buttons)
214   Объявляет — bool bValue = false;
215   Объявляет — bool bActive = false;
216   Объявляет — XrTime Time = 0;
217   Выбор ветви — switch (Button.Value)
219     Ветка EActionStateTranslation::None
220       Вызывает Controllers->GetActionStateBoolean(Button.Key, bValue, bActive, Time)
221       Выходит из ближайшего цикла или switch — break;
222     Ветка EActionStateTranslation::FloatAsBool
224       Объявляет — float fValue;
225       Вызывает Controllers->GetActionStateFloat(Button.Key, fValue, bActive, Time)
227       Записывает в bValue значение OutActionState.currentState
228       Если (bValue && fValue == 0.0f)
230         Записывает в bValue значение false
232       Иначе
232         Если (!bValue && fValue > 0.9f)
234           Записывает в bValue значение true
237       Выходит из ближайшего цикла или switch — break;
238     Ветка default
239       Вызывает check(false)
240       Выходит из ближайшего цикла или switch — break;
242   Если (bActive)
244     Записывает в bNewActive значение true
245     Обновляет bNewValue операцией |= с bValue
246     Записывает в NewTime значение Time
249 Записывает в OutActionState.isActive значение bNewActive
250 Если (OutActionState.isActive)
252   Записывает в OutActionState.changedSinceLastSync значение OutActionState.currentState != bNewValue
253   Если (OutActionState.changedSinceLastSync)
255     Записывает в OutActionState.lastChangeTime значение NewTime
257   Записывает в OutActionState.currentState значение bNewValue
```

<a id="sym-23966"></a>

## FOXRVisionOSAction::SyncPathsFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 266 · function

```
void FOXRVisionOSAction::SyncPathsFloat(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateFloat & OutActionState)
```

AST · строки 266–306

```
270 Объявляет — bool bNoValueYetRead = true;
271 Объявляет — float fNewValue = 0.0f;
272 Объявляет — bool bNewActive = false;
273 Объявляет — XrTime NewTime = 0;
274 Перебор — for (const TPair<EOXRVisionOSControllerButton, EActionStateTranslation>& Button : Buttons)
276   Объявляет — float fValue = 0.0f;
277   Объявляет — bool bActive = false;
278   Объявляет — XrTime Time = 0;
279   Вызывает Controllers->GetActionStateFloat(Button.Key, fValue, bActive, Time)
280   Если (bActive)
282     Записывает в bNewActive значение true
283     Если (bNoValueYetRead || FMath::Abs(fValue) > FMath::Abs(fNewValue))
285       Записывает в bNoValueYetRead значение false
286       Записывает в fNewValue значение fValue
287       Записывает в NewTime значение Time
291 Записывает в OutActionState.isActive значение bNewActive
292 Если (OutActionState.isActive)
294   Записывает в OutActionState.changedSinceLastSync значение OutActionState.currentState != fNewValue
295   Если (OutActionState.changedSinceLastSync)
297     Записывает в OutActionState.lastChangeTime значение NewTime
299   Записывает в OutActionState.currentState значение fNewValue
```

<a id="sym-23967"></a>

## FOXRVisionOSAction::SyncPathsVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 308 · function

```
void FOXRVisionOSAction::SyncPathsVector2f(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateVector2f & OutActionState)
```

AST · строки 308–352

```
312 Объявляет — bool bNoValueYetRead = true;
313 Объявляет — XrVector2f NewValue = { 0.0f, 0.0f };
314 Объявляет — float NewMagnitudeSq = 0.0f;
315 Объявляет — bool bNewActive = false;
316 Объявляет — XrTime NewTime = 0;
317 Перебор — for (const TPair<EOXRVisionOSControllerButton, EActionStateTranslation>& Button : Buttons)
319   Объявляет — XrVector2f Value = {0.0f, 0.0f};
320   Объявляет — bool bActive = false;
321   Объявляет — XrTime Time = 0;
322   Вызывает Controllers->GetActionStateVector2f(Button.Key, Value, bActive, Time)
323   Если (bActive)
325     Записывает в bNewActive значение true
326     Объявляет — const float MagnitudeSq = (Value.x * Value.x) + (Value.y * Value.y);
327     Если (bNoValueYetRead || (MagnitudeSq > NewMagnitudeSq))
329       Записывает в bNoValueYetRead значение false
330       Записывает в NewMagnitudeSq значение MagnitudeSq
331       Записывает в NewValue значение Value
332       Записывает в NewTime значение Time
336 Записывает в OutActionState.isActive значение bNewActive
337 Если (OutActionState.isActive)
339   Записывает в OutActionState.changedSinceLastSync значение (OutActionState.currentState.x != NewValue.x) || (OutActionState.currentState.y != NewValue.y)
340   Если (OutActionState.changedSinceLastSync)
342     Записывает в OutActionState.lastChangeTime значение NewTime
344   Записывает в OutActionState.currentState значение NewValue
```

<a id="sym-23968"></a>

## FOXRVisionOSAction::SyncPathsPose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 354 · function

```
void FOXRVisionOSAction::SyncPathsPose(TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStatePose & OutActionState)
```

AST · строки 354–369

```
358 Объявляет — bool bNewActive = false;
359 Перебор — for (const TPair<EOXRVisionOSControllerButton, EActionStateTranslation>& Button : Buttons)
361   Объявляет — bool bActive = false;
362   Вызывает Tracker->GetActionStatePose(Button.Key, bActive)
363   Если (bActive)
365     Записывает в bNewActive значение true
368 Записывает в OutActionState.isActive значение bNewActive
```

<a id="sym-23969"></a>

## FOXRVisionOSAction::GetPoseButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.cpp, строка 371 · function

```
EOXRVisionOSControllerButton FOXRVisionOSAction::GetPoseButton(XrPath SubactionPath) const
```

AST · строки 371–390

```
373 Объявляет — const SubActionPathBinding* Binding = SubactionPathBoundSourcesAndStates.Find(SubactionPath);
375 Если (Binding)
377   Если (Binding->Buttons.Num() > 0)
379     Возвращает Binding->Buttons[0].Key
381   Иначе
383     Возвращает EOXRVisionOSControllerButton::NullInput
386 Иначе
388   Возвращает EOXRVisionOSControllerButton::NullInput
```

<a id="sym-23970"></a>

## FOXRVisionOSAction::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 17 · prototype

```
XrResult FOXRVisionOSAction::Create(TSharedPtr<FOXRVisionOSAction,ESPMode::ThreadSafe> & OutAction,const XrActionCreateInfo * createInfo,FOXRVisionOSActionSet * ActionSet)
```

[Разбор связанной реализации](symbols-0024.md#sym-23953)

<a id="sym-23971"></a>

## FOXRVisionOSAction::FOXRVisionOSAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 18 · prototype

```
FOXRVisionOSAction::FOXRVisionOSAction(const XrActionCreateInfo * createInfo,FOXRVisionOSActionSet * ActionSet)
```

[Разбор связанной реализации](symbols-0024.md#sym-23954)

<a id="sym-23972"></a>

## FOXRVisionOSAction::~FOXRVisionOSAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 19 · prototype

```
FOXRVisionOSAction::~FOXRVisionOSAction()
```

[Разбор связанной реализации](symbols-0024.md#sym-23955)

<a id="sym-23973"></a>

## FOXRVisionOSAction::XrDestroyAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 20 · prototype

```
XrResult FOXRVisionOSAction::XrDestroyAction()
```

[Разбор связанной реализации](symbols-0024.md#sym-23956)

<a id="sym-23974"></a>

## FOXRVisionOSAction::GetActionType

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 22 · function

```
XrActionType FOXRVisionOSAction::GetActionType() const
```

AST · строки 22–22

```
22 Возвращает ActionType
```

<a id="sym-23975"></a>

## FOXRVisionOSAction::GetActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 23 · function

```
const FOXRVisionOSActionSet & FOXRVisionOSAction::GetActionSet() const
```

Границы Ctags · строки 23–23

```
23 Вызывает check(ActionSet)
23 Возвращает *ActionSet
```

<a id="sym-23976"></a>

## FOXRVisionOSAction::BindSource

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 25 · prototype

```
void FOXRVisionOSAction::BindSource(XrPath AppPath,EOXRVisionOSControllerButton Button)
```

[Разбор связанной реализации](symbols-0024.md#sym-23958)

<a id="sym-23977"></a>

## FOXRVisionOSAction::GetBoundSources

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 26 · prototype

```
const TArray<XrPath> & FOXRVisionOSAction::GetBoundSources() const
```

[Разбор связанной реализации](symbols-0024.md#sym-23959)

<a id="sym-23978"></a>

## FOXRVisionOSAction::GetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 28 · prototype

```
XrResult FOXRVisionOSAction::GetActionStateBoolean(XrPath SubActionPath,XrActionStateBoolean & OutState) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23960)

<a id="sym-23979"></a>

## FOXRVisionOSAction::GetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 29 · prototype

```
XrResult FOXRVisionOSAction::GetActionStateFloat(XrPath SubActionPath,XrActionStateFloat & OutState) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23961)

<a id="sym-23980"></a>

## FOXRVisionOSAction::GetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 30 · prototype

```
XrResult FOXRVisionOSAction::GetActionStateVector2f(XrPath SubActionPath,XrActionStateVector2f & OutState) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23962)

<a id="sym-23981"></a>

## FOXRVisionOSAction::GetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 31 · prototype

```
XrResult FOXRVisionOSAction::GetActionStatePose(XrPath SubActionPath,XrActionStatePose & OutState) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23963)

<a id="sym-23982"></a>

## FOXRVisionOSAction::Sync

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 33 · prototype

```
void FOXRVisionOSAction::Sync(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker)
```

[Разбор связанной реализации](symbols-0024.md#sym-23964)

<a id="sym-23983"></a>

## FOXRVisionOSAction::GetPoseButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 34 · prototype

```
EOXRVisionOSControllerButton FOXRVisionOSAction::GetPoseButton(XrPath SubactionPath) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23969)

<a id="sym-23984"></a>

## FOXRVisionOSAction::GetActionName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 36 · function

```
FName FOXRVisionOSAction::GetActionName() const
```

AST · строки 36–36

```
36 Возвращает ActionName
```

<a id="sym-23985"></a>

## FOXRVisionOSAction::GetActionStateTranslation

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 66 · prototype

```
EActionStateTranslation FOXRVisionOSAction::GetActionStateTranslation(EOXRVisionOSControllerButton Button) const
```

[Разбор связанной реализации](symbols-0024.md#sym-23957)

<a id="sym-23986"></a>

## FOXRVisionOSAction::SyncPathsBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 69 · prototype

```
void FOXRVisionOSAction::SyncPathsBoolean(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateBoolean & OutActionState)
```

[Разбор связанной реализации](symbols-0024.md#sym-23965)

<a id="sym-23987"></a>

## FOXRVisionOSAction::SyncPathsFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 70 · prototype

```
void FOXRVisionOSAction::SyncPathsFloat(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateFloat & OutActionState)
```

[Разбор связанной реализации](symbols-0024.md#sym-23966)

<a id="sym-23988"></a>

## FOXRVisionOSAction::SyncPathsVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 71 · prototype

```
void FOXRVisionOSAction::SyncPathsVector2f(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStateVector2f & OutActionState)
```

[Разбор связанной реализации](symbols-0024.md#sym-23967)

<a id="sym-23989"></a>

## FOXRVisionOSAction::SyncPathsPose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAction.h, строка 72 · prototype

```
void FOXRVisionOSAction::SyncPathsPose(TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker,const TArray<TPair<EOXRVisionOSControllerButton,EActionStateTranslation>> & Buttons,XrActionStatePose & OutActionState)
```

[Разбор связанной реализации](symbols-0024.md#sym-23968)

<a id="sym-23990"></a>

## FOXRVisionOSActionSet::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 8 · function

```
XrResult FOXRVisionOSActionSet::Create(TSharedPtr<FOXRVisionOSActionSet,ESPMode::ThreadSafe> & OutActionSet,const XrActionSetCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

AST · строки 8–28

```
10 Если (createInfo == nullptr || Instance == nullptr)
12   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
15 Если (createInfo->type != XR_TYPE_ACTION_SET_CREATE_INFO)
17   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
21 Записывает в OutActionSet значение MakeShared<FOXRVisionOSActionSet, ESPMode::ThreadSafe>(createInfo, Instance)
22 Если (OutActionSet->bCreateFailed)
24   Записывает в OutActionSet значение nullptr
25   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
27 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23991"></a>

## FOXRVisionOSActionSet::FOXRVisionOSActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 30 · function

```
FOXRVisionOSActionSet::FOXRVisionOSActionSet(const XrActionSetCreateInfo * createInfo,FOXRVisionOSInstance * InInstance)
```

AST · строки 30–35

```
32 Записывает в Instance значение InInstance
34 Записывает в CreateInfo значение *createInfo
```

<a id="sym-23992"></a>

## FOXRVisionOSActionSet::~FOXRVisionOSActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 37 · function

```
FOXRVisionOSActionSet::~FOXRVisionOSActionSet()
```

AST · строки 37–43

```
39 Если (bCreateFailed)
41   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSActionSet because session create failed.")
```

<a id="sym-23993"></a>

## FOXRVisionOSActionSet::XrDestroyActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 45 · function

```
XrResult FOXRVisionOSActionSet::XrDestroyActionSet()
```

Возвращает результат Instance->DestroyActionSet с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает Instance->DestroyActionSet(this)
```

<a id="sym-23994"></a>

## FOXRVisionOSActionSet::XrCreateAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 51 · function

```
XrResult FOXRVisionOSActionSet::XrCreateAction(const XrActionCreateInfo * createInfo,XrAction * action)
```

AST · строки 51–68

```
55 Если (IsAttached())
57   Возвращает XR_ERROR_ACTIONSETS_ALREADY_ATTACHED
60 Объявляет — TSharedPtr<FOXRVisionOSAction, ESPMode::ThreadSafe> NewAction;
61 Объявляет — XrResult Ret = FOXRVisionOSAction::Create(NewAction, createInfo, this);
62 Если (Ret == XrResult::XR_SUCCESS)
64   Вызывает Actions.Add(NewAction)
65   Записывает в *action значение (XrAction)NewAction.Get()
67 Возвращает Ret
```

<a id="sym-23995"></a>

## FOXRVisionOSActionSet::DestroyAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 70 · function

```
XrResult FOXRVisionOSActionSet::DestroyAction(FOXRVisionOSAction * Action)
```

AST · строки 70–82

```
72 Объявляет — uint32 ArrayIndex = Actions.IndexOfByPredicate([Action](const TSharedPtr<FOXRVisionOSAction, ESPMode::ThreadSafe>& Data) { return (Data.Get() == Action); });
74 Если (ArrayIndex == INDEX_NONE)
76   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
79 Вызывает Actions.RemoveAtSwap(ArrayIndex)
81 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23996"></a>

## FOXRVisionOSActionSet::DestroyAction::__anon435b5f580102

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 72 · function

```
FOXRVisionOSActionSet::DestroyAction::__anon435b5f580102(const TSharedPtr<FOXRVisionOSAction, ESPMode::ThreadSafe>& Data)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [Action]
72 Возвращает (Data.Get() == Action)
```

<a id="sym-23997"></a>

## FOXRVisionOSActionSet::Attach

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 84 · function

```
XrResult FOXRVisionOSActionSet::Attach(FOXRVisionOSSession * InSession)
```

AST · строки 84–89

```
86 Записывает в Session значение InSession
88 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-23998"></a>

## FOXRVisionOSActionSet::ClearActive

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 91 · function

```
void FOXRVisionOSActionSet::ClearActive()
```

Выполняет присваивание bAllActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в bAllActive значение false
```

<a id="sym-23999"></a>

## FOXRVisionOSActionSet::SetActive

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 96 · function

```
void FOXRVisionOSActionSet::SetActive(XrPath SubActionPath)
```

AST · строки 96–105

```
98 Записывает в bAllActive значение true
100 Если (SubActionPath != XR_NULL_PATH)
103   Вызывает check(false)
```

<a id="sym-24000"></a>

## FOXRVisionOSActionSet::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.cpp, строка 107 · function

```
void FOXRVisionOSActionSet::SyncActions(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker)
```

AST · строки 107–119

```
109 Если (bAllActive == false)
111   Завершает вызов без значения
114 Перебор — for (TSharedPtr<FOXRVisionOSAction, ESPMode::ThreadSafe>& Action : Actions)
117   Вызывает Action->Sync(Controllers, Tracker)
```

