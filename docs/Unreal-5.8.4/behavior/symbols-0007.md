# Записи 6001–7000

[По модулям](README.md) · [Предыдущий том](symbols-0006.md) · [Следующий том](symbols-0008.md)

<a id="sym-6001"></a>

## SetTestState

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 829 · method

```
SetTestState(TestStateType InState)
```

AST · строки 829–833

```
831 Объявляет — TestResult CurrentTest = GetCurrentTest();
832 Записывает в CurrentTest.State значение InState
```

<a id="sym-6002"></a>

## SetTestTimeElapseSec

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 838 · method

```
SetTestTimeElapseSec(float InTimeElapseSec)
```

AST · строки 838–842

```
840 Объявляет — TestResult CurrentTest = GetCurrentTest();
841 Записывает в CurrentTest.TimeElapseSec значение InTimeElapseSec
```

<a id="sym-6003"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 849 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

AST · строки 849–855

```
851 Объявляет — Dictionary<string, object> Properties = new Dictionary<string, object>();
852 Вызывает MessageTemplate.ParsePropertyValues(Message, Args, Properties)
853 Записывает в Message значение MessageTemplate.Render(Message, Properties)
854 Вызывает AddEvent(DateTime.UtcNow.ToString(UnrealAutomationEntry.DateTimeFormat), Type, Message, "gauntlet", null)
```

<a id="sym-6004"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 864 · method

```
AddEvent(string InDateTime, EventType InType, string InMessage, string InTag, string InContext)
```

AST · строки 864–872

```
866 Объявляет — TestResult CurrentTest = GetCurrentTest();
867 Объявляет — TestEvent Event = CurrentTest.NewEvent(InDateTime, InType, InMessage, InTag, InContext);
868 Если InType == EventType.Error
870   Вызывает IndexTestError(Event.Hash, CurrentTest.TestUID, InMessage, InTag)
```

<a id="sym-6005"></a>

## AddArtifactToLastEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 880 · method

```
AddArtifactToLastEvent(string InTag, string InFilePath, string InReferencePath = null)
```

AST · строки 880–895

```
882 Объявляет — TestEvent LastEvent = GetCurrentTest().GetLastEvent();
883 Если AttachArtifact(InFilePath, InReferencePath)
885   Если InReferencePath == null
887     Записывает в InReferencePath значение Path.GetFileName(InFilePath)
889   Вызывает LastEvent.NewArtifacts(InTag, InReferencePath)
891   Возвращает true
894 Возвращает false
```

<a id="sym-6006"></a>

## AttachDeviceLog

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 897 · method

```
AttachDeviceLog(string InstanceName, string LogPath, string LogName)
```

AST · строки 897–909

```
899 Если AttachArtifact(LogPath, LogName)
901   Объявляет — Device item = Devices.LastOrDefault(D => D.AppInstanceName == InstanceName);
902   Если item != null
904     Записывает в item.AppInstanceLog значение LogName
905     Возвращает true
908 Возвращает false
```

<a id="sym-6007"></a>

## GetTestDataKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 911 · method

```
GetTestDataKey(string BaseKey = null)
```

AST · строки 911–914

```
913 Возвращает base.GetTestDataKey()
```

<a id="sym-6008"></a>

## GetReportDependencies

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 915 · method

```
GetReportDependencies()
```

AST · строки 915–924

```
918 Объявляет — var Reports = base.GetReportDependencies();
920 Объявляет — var Key = string.Format("{0} Result Details::{1}", Type, TestSessionInfo.TestResultsTestDataUID);
921 Записывает в Reports[Key] значение TestResults
923 Возвращает Reports
```

<a id="sym-6009"></a>

## FromUnrealAutomatedTests

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 935 · method

```
FromUnrealAutomatedTests(UnrealAutomatedTestPassResults InTestPassResults, string InName, string InSuite, string InReportPath, string InHordeArtifactPath)
```

AST · строки 935–1076

```
937 Объявляет — AutomatedTestSessionData_legacy OutTestPassResults = new AutomatedTestSessionData_legacy(InName);
938 Вызывает OutTestPassResults.SetOutputArtifactPath(InHordeArtifactPath)
939 Если InTestPassResults.Devices != null
941   Перебор — foreach (UnrealAutomationDevice InDevice in InTestPassResults.Devices)
943     Объявляет — Device ConvertedDevice = OutTestPassResults.NewDevice(InDevice.DeviceName, InDevice.Instance, InDevice.AppInstanceLog);
944     Вызывает ConvertedDevice.SetMetaData("platform", InDevice.Platform)
945     Вызывает ConvertedDevice.SetMetaData("os_version", InDevice.OSVersion)
946     Вызывает ConvertedDevice.SetMetaData("model", InDevice.Model)
947     Вызывает ConvertedDevice.SetMetaData("gpu", InDevice.GPU)
948     Вызывает ConvertedDevice.SetMetaData("cpumodel", InDevice.CPUModel)
949     Вызывает ConvertedDevice.SetMetaData("ram_in_gb", InDevice.RAMInGB.ToString())
950     Вызывает ConvertedDevice.SetMetaData("render_mode", InDevice.RenderMode)
951     Вызывает ConvertedDevice.SetMetaData("rhi", InDevice.RHI)
954 Записывает в OutTestPassResults.TestSessionInfo.DateTime значение InTestPassResults.ReportCreatedOn
955 Записывает в OutTestPassResults.TestSessionInfo.TimeElapseSec значение InTestPassResults.TotalDuration
956 Если InTestPassResults.Tests != null
958   Перебор — foreach (UnrealAutomatedTestResult InTestResult in InTestPassResults.Tests)
960     Объявляет — string TestDateTime = InTestResult.DateTime;
961     Если TestDateTime == "0001.01.01-00.00.00"
964       Записывает в TestDateTime значение null
966     Вызывает OutTestPassResults.SetTest(InTestResult.FullTestPath, InTestResult.Tags, InSuite, InTestResult.DeviceInstance, InTestResult.DateTime)
967     Перебор — foreach (UnrealAutomationEntry InTestEntry in InTestResult.Entries)
969       Объявляет — string Tag = "entry";
970       Объявляет — string Context = InTestEntry.Event.Context;
971       Объявляет — string Artifact = InTestEntry.Event.Artifact;
972       Объявляет — UnrealAutomationArtifact IntArtifactEntry = null;
974       Если !string.IsNullOrEmpty(Artifact) && Artifact.Substring(0, 4) != "0000"
976         Записывает в IntArtifactEntry значение InTestResult.Artifacts.Find(A => A.Id == Artifact)
977         Если IntArtifactEntry != null && IntArtifactEntry.Type == "Comparison"
980           Записывает в Tag значение "image comparison"
981           Записывает в Context значение IntArtifactEntry.Name
984       Если string.IsNullOrEmpty(Context) && !string.IsNullOrEmpty(InTestEntry.Filename)
986         Записывает в Context значение string.Format("{0} @line:{1}", InTestEntry.Filename, InTestEntry.LineNumber.ToString())
989       Если InTestEntry.Event.Type == EventType.Error && Tag == "entry" && InTestEntry.Event.IsCriticalFailure
991         Записывает в Tag значение "crash"
994       Вызывает OutTestPassResults.AddEvent(InTestEntry.Timestamp, InTestEntry.Event.Type, InTestEntry.Event.Message, Tag, Context)
995       Объявляет — bool IsInfo = InTestEntry.Event.Type == EventType.Info;
997       Если IntArtifactEntry != null
999         Объявляет — List<string> FailedToAttached = new List<string>();
1000         Объявляет — string ArtifactFilePath = IntArtifactEntry.Files.GetValueOrDefault("difference");
1001         Если !IsInfo && !string.IsNullOrEmpty(ArtifactFilePath)
1003           Если !OutTestPassResults.AddArtifactToLastEvent( "difference", Path.Combine(InReportPath, ArtifactFilePath), ArtifactFilePath )
1009             Вызывает FailedToAttached.Add(ArtifactFilePath)
1012         Записывает в ArtifactFilePath значение IntArtifactEntry.Files.GetValueOrDefault("approved")
1013         Если !IsInfo && !string.IsNullOrEmpty(ArtifactFilePath)
1015           Если !OutTestPassResults.AddArtifactToLastEvent( "approved", Path.Combine(InReportPath, ArtifactFilePath), ArtifactFilePath )
1021             Вызывает FailedToAttached.Add(ArtifactFilePath)
1024         Записывает в ArtifactFilePath значение IntArtifactEntry.Files.GetValueOrDefault("unapproved")
1025         Если !string.IsNullOrEmpty(ArtifactFilePath)
1027           Объявляет — string AbsoluteLocation = Path.Combine(InReportPath, ArtifactFilePath);
1028           Если !OutTestPassResults.AddArtifactToLastEvent( "unapproved", AbsoluteLocation, ArtifactFilePath )
1034             Вызывает FailedToAttached.Add(ArtifactFilePath)
1037           Объявляет — string MetadataLocation = Utils.SystemHelpers.GetFullyQualifiedPath(Path.GetDirectoryName(AbsoluteLocation));
1038           Если !IsInfo && Directory.Exists(MetadataLocation)
1040             Объявляет — string[] JsonMetadataFiles = System.IO.Directory.GetFiles(MetadataLocation, "*.json");
1041             Если JsonMetadataFiles.Length > 0
1043               Объявляет — int LastSlash = ArtifactFilePath.LastIndexOf("/");
1044               Объявляет — string RelativeLocation = ArtifactFilePath.Substring(0, LastSlash);
1045               Вызывает OutTestPassResults.AddEvent( InTestEntry.Timestamp, EventType.Info, "The image reference can be updated by pointing the Screen Comparison tab from the Test Automation window to the artifacts from this test.", "image comparison metadata", null )
1051               Перебор — foreach (string JsonFile in JsonMetadataFiles)
1053                 Объявляет — string JsonArtifactName = RelativeLocation + "/" + Path.GetFileName(JsonFile);
1054                 Если !OutTestPassResults.AddArtifactToLastEvent("json metadata", JsonFile, JsonArtifactName)
1056                   Вызывает FailedToAttached.Add(JsonArtifactName)
1062         Если FailedToAttached.Count() > 0
1064           Перебор — foreach (var Item in FailedToAttached)
1066             Вызывает OutTestPassResults.AddEvent(EventType.Warning, string.Format("Failed to attached Artifact {0}.", Item))
1071     Вызывает OutTestPassResults.SetTestState(InTestResult.State)
1072     Вызывает OutTestPassResults.SetTestTimeElapseSec(InTestResult.Duration)
1075 Возвращает OutTestPassResults
```

<a id="sym-6010"></a>

## TestRole

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1090 · method

```
TestRole(UnrealTestRole Role, UnrealTestRoleContext Context)
```

Границы Ctags · строки 1090–1095

```
1092 Записывает в Type значение Role.Type.ToString()
1093 Записывает в Platform значение Context.Platform.ToString()
1094 Записывает в Configuration значение Context.Configuration.ToString()
```

<a id="sym-6011"></a>

## SimpleTestReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1103 · method

```
SimpleTestReport()
```

Границы Ctags · строки 1103–1106

```
1104 Пустое тело функции.
```

<a id="sym-6012"></a>

## SimpleTestReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1108 · method

```
SimpleTestReport(Gauntlet.TestResult TestResult, UnrealTestContext Context, UnrealTestConfiguration Configuration)
```

Границы Ctags · строки 1108–1123

```
1111 Записывает в BuildChangeList значение Context.BuildInfo.Changelist
1112 Записывает в this.TestResult значение TestResult.ToString()
1115 Объявляет — UnrealTestRole MainRole = Configuration.GetMainRequiredRole();
1116 Записывает в this.MainRole значение new TestRole(MainRole, Context.GetRoleContext(MainRole.Type))
1118 Объявляет — IEnumerable<UnrealTestRole> Roles = Configuration.RequiredRoles.Values.SelectMany(V => V);
1119 Перебор — foreach (UnrealTestRole Role in Roles)
1121   Вызывает this.Roles.Add(new TestRole(Role, Context.GetRoleContext(Role.Type)))
```

<a id="sym-6013"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1140 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

AST · строки 1140–1156

```
1142 Объявляет — Dictionary<string, object> Properties = new Dictionary<string, object>();
1143 Вызывает MessageTemplate.ParsePropertyValues(Message, Args, Properties)
1144 Записывает в Message значение MessageTemplate.Render(Message, Properties)
1146 Выбор ветви — switch (Type)
1147   Операция — { case EventType.Error: Errors.Add(Message); break; case EventType.Warning: Warnings.Add(Message); break; }
```

<a id="sym-6014"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1158 · method

```
AttachArtifact(string ArtifactPath, string Name = null)
```

AST · строки 1158–1166

```
1160 Если base.AttachArtifact(ArtifactPath, Name)
1162   Вызывает Logs.Add(string.Format("Attached artifact: {0}", Name ?? Path.GetFileName(ArtifactPath)))
1163   Возвращает true
1165 Возвращает false
```

<a id="sym-6015"></a>

## AttachDeviceLog

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1168 · method

```
AttachDeviceLog(string InstanceName, string LogPath, string LogName)
```

AST · строки 1168–1175

```
1170 Если AttachArtifact(LogPath, LogName)
1172   Вызывает Logs.Add(string.Format("Attached Log for device {0}: {1}", InstanceName, LogName))
1174 Возвращает true
```

<a id="sym-6016"></a>

## GetTestDataKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1196 · method

```
GetTestDataKey(string? BaseKey = null)
```

AST · строки 1196–1199

```
1198 Возвращает Key
```

<a id="sym-6017"></a>

## GetTestData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1206 · method

```
GetTestData()
```

AST · строки 1206–1209

```
1208 Возвращает Data
```

<a id="sym-6018"></a>

## GenerateKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1216 · method

```
GenerateKey(string InName)
```

AST · строки 1216–1219

```
1218 Возвращает Hasher.ComputeHash(InName, Hasher.DefaultAlgo, 8)
```

<a id="sym-6019"></a>

## AutomatedTestSessionData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1229 · method

```
AutomatedTestSessionData()
```

Границы Ctags · строки 1229–1233

```
1232 Вызывает LogValueFormatter.RegisterFormatter(typeof(TestLogValue), new TestLogValueFormatter())
```

<a id="sym-6020"></a>

## AutomatedTestSessionData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1235 · method

```
AutomatedTestSessionData(string InKey, string? InName = null)
```

Границы Ctags · строки 1235–1239

```
1237 Записывает в Key значение InKey
1238 Записывает в Data значение new TestSession(string.IsNullOrEmpty(InName) ? InKey : InName, this)
```

<a id="sym-6021"></a>

## AutomatedTestSessionData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1241 · method

```
AutomatedTestSessionData(ITestAuditMetadata InAudit)
```

Границы Ctags · строки 1241–1260

```
1243 Записывает в Data.summary.commandline значение InAudit.TestCommandLine
1245 Вызывает AddTestRecipe(InAudit.TestNodeClass, InAudit.TestVersion.ToString(), InAudit.TestTimeoutMinutes, InAudit.TestParams)
1247 Если InAudit.TestIntent != null || InAudit.TestHarness != null || InAudit.TestProfile != null || InAudit.TestTeam != null
1252   Вызывает AddTestDescription(InAudit.TestTeam?.ToString(), InAudit.TestIntent, InAudit.TestHarness?.ToString(), InAudit.TestProfile?.ToString())
1255 Объявляет — string[]? InTags = InAudit.TestTags?.Select(Tag => Tag.ToString()).ToArray();
1256 Если InTags != null
1258   Вызывает AddTestTags(InTags)
```

<a id="sym-6022"></a>

## TestDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1273 · method

```
TestDevice(string InName, string InKey)
```

Границы Ctags · строки 1273–1278

```
1275 Записывает в name значение InName
1276 Записывает в key значение InKey
1277 Записывает в metadata значение new Dictionary<string, string>()
```

<a id="sym-6023"></a>

## TestSessionSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1295 · method

```
TestSessionSummary(string InName)
```

Границы Ctags · строки 1295–1298

```
1297 Записывает в testName значение InName
```

<a id="sym-6024"></a>

## TestDescription

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1311 · method

```
TestDescription(string? InTeam = null, string? InProfile = null, string? InHarness = null, string? InIntent = null)
```

Границы Ctags · строки 1311–1317

```
1313 Записывает в team значение InTeam
1314 Записывает в profile значение InProfile
1315 Записывает в harness значение InHarness
1316 Записывает в intent значение InIntent
```

<a id="sym-6025"></a>

## TestRecipe

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1330 · method

```
TestRecipe(string InNodeClass, string InVersion, float InTimeoutMinutes = 0)
```

Границы Ctags · строки 1330–1335

```
1332 Записывает в nodeClass значение InNodeClass
1333 Записывает в version значение InVersion
1334 Записывает в timeoutMinutes значение InTimeoutMinutes
```

<a id="sym-6026"></a>

## TestPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1369 · method

```
TestPhase(string InName, string? InKey = null, TestSession? InSession = null)
```

Границы Ctags · строки 1369–1380

```
1371 Записывает в key значение string.IsNullOrEmpty(InKey) ? GenerateKey(InName) : ValidateKey(InKey)
1372 Записывает в name значение InName
1373 Записывает в deviceKeys значение new HashSet<string>()
1374 Записывает в outcome значение TestPhaseOutcome.Unknown
1375 Записывает в eventStream значение new TestEventStream(session?.report, this)
1376 Если InSession != null
1378   Вызывает AttachToSession(InSession)
```

<a id="sym-6027"></a>

## SetTiming

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1387 · method

```
SetTiming(DateTime StartTime, float TimeElapse)
```

AST · строки 1387–1391

```
1389 Записывает в dateTime значение StartTime.ToString("s", CultureInfo.InvariantCulture)
1390 Записывает в timeElapseSec значение TimeElapse
```

<a id="sym-6028"></a>

## SetOutcome

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1397 · method

```
SetOutcome(TestPhaseOutcome OutCome)
```

AST · строки 1397–1402

```
1399 Вызывает UpdatePhasesCount(PhaseCount.Out)
1400 Записывает в outcome значение OutCome
1401 Вызывает UpdatePhasesCount()
```

<a id="sym-6029"></a>

## SetOutcome

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1408 · method

```
SetOutcome(TestStateType State)
```

AST · строки 1408–1413

```
1410 Вызывает UpdatePhasesCount(PhaseCount.Out)
1411 Записывает в outcome значение TestStateToPhaseOutcome(State)
1412 Вызывает UpdatePhasesCount()
```

<a id="sym-6030"></a>

## SetOutcome

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1419 · method

```
SetOutcome(Gauntlet.TestResult State)
```

AST · строки 1419–1424

```
1421 Вызывает UpdatePhasesCount(PhaseCount.Out)
1422 Записывает в outcome значение TestResultToPhaseOutcome(State)
1423 Вызывает UpdatePhasesCount()
```

<a id="sym-6031"></a>

## AttachToSession

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1430 · method

```
AttachToSession(TestSession InSession)
```

AST · строки 1430–1440

```
1432 Записывает в session значение InSession
1433 Если session.report != null
1435   Вызывает eventStream.AttachToReport(session.report)
1437 Вызывает session.phases.Add(this)
1438 Обновляет session.summary.phasesTotalCount операцией += с 1
1439 Вызывает UpdatePhasesCount()
```

<a id="sym-6032"></a>

## UpdatePhasesCount

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1451 · method

```
UpdatePhasesCount(PhaseCount Direction = PhaseCount.In)
```

AST · строки 1451–1477

```
1453 Если session == null
1455   Завершает вызов без значения
1457 Объявляет — int Incr = Direction == PhaseCount.In ? 1 : -1;
1458 Выбор ветви — switch (outcome)
1459   Операция — { case TestPhaseOutcome.Failed: session.summary.phasesFailedCount += Incr; break; case TestPhaseOutcome.Success: session.summary.phasesSucceededCount += Incr; break; case TestPhaseOutcome.Skipped: // Remove from total count session.summary.phasesTotalCount -= Incr; break; default: session.summary.phasesUndefinedCount += Incr; break; }
```

<a id="sym-6033"></a>

## CompileErrorFingerprint

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1482 · method

```
CompileErrorFingerprint()
```

AST · строки 1482–1488

```
1484 Если !string.IsNullOrEmpty(errorFingerprint) && errorFingerprint.Length > 8
1486   Записывает в errorFingerprint значение Hasher.ComputeHash(errorFingerprint, Hasher.DefaultAlgo, 8)
```

<a id="sym-6034"></a>

## AddTags

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1494 · method

```
AddTags(IEnumerable<string> NewTags)
```

AST · строки 1494–1501

```
1496 Если tags == null
1498   Записывает в tags значение new(new TagComparer())
1500 Вызывает tags.UnionWith(NewTags)
```

<a id="sym-6035"></a>

## AddTags

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1507 · method

```
AddTags(IEnumerable<TestTag> NewTags)
```

AST · строки 1507–1510

```
1509 Вызывает AddTags(NewTags.Select(Tag => Tag.ToString()))
```

<a id="sym-6036"></a>

## GetStream

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1517 · method

```
GetStream()
```

AST · строки 1517–1520

```
1519 Возвращает eventStream
```

<a id="sym-6037"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1525 · method

```
Equals(string? TagA, string? TagB)
```

AST · строки 1525–1536

```
1527 Если TagA == null && TagB == null
1529   Возвращает true
1531 Иначе
1531   Если TagA == null || TagB == null
1533     Возвращает false
1535 Возвращает TagA.Equals(TagB, StringComparison.CurrentCultureIgnoreCase)
```

<a id="sym-6038"></a>

## GetHashCode

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1538 · method

```
GetHashCode([DisallowNull] string Tag)
```

AST · строки 1538–1541

```
1540 Возвращает Tag.ToLower().GetHashCode()
```

<a id="sym-6039"></a>

## TestSession

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1562 · method

```
TestSession(string InName, AutomatedTestSessionData? InReport = null)
```

Границы Ctags · строки 1562–1568

```
1564 Записывает в summary значение new TestSessionSummary(InName)
1565 Записывает в phases значение new List<TestPhase>()
1566 Записывает в devices значение new Dictionary<string, TestDevice>()
1567 Записывает в report значение InReport
```

<a id="sym-6040"></a>

## SetSessionTiming

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1576 · method

```
SetSessionTiming(DateTime StartTime, float TimeElapse)
```

AST · строки 1576–1580

```
1578 Записывает в Data.summary.dateTime значение StartTime.ToString("s", CultureInfo.InvariantCulture)
1579 Записывает в Data.summary.timeElapseSec значение TimeElapse
```

<a id="sym-6041"></a>

## AddDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1588 · method

```
AddDevice(string InName, string? InKey = null)
```

AST · строки 1588–1600

```
1590 Объявляет — string Key = ValidateKey(InKey ?? InName);
1591 Если Data.devices.ContainsKey(Key)
1594   Вызывает Data.devices.Remove(Key)
1595   Вызывает Log.Verbose("Device (Key) '{Name}' already exists in the report. It is being replaced.", InName, Key)
1597 Объявляет — TestDevice Device = new TestDevice(InName, Key);
1598 Вызывает Data.devices.Add(Key, Device)
1599 Возвращает Device
```

<a id="sym-6042"></a>

## GetDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1607 · method

```
GetDevice(string Key)
```

AST · строки 1607–1610

```
1609 Возвращает Data.devices.GetValueOrDefault(Key)
```

<a id="sym-6043"></a>

## GetDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1616 · method

```
GetDevices()
```

AST · строки 1616–1619

```
1618 Возвращает Data.devices.Values.ToList()
```

<a id="sym-6044"></a>

## AttachDeviceLog

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1621 · method

```
AttachDeviceLog(string InstanceName, string LogPath, string LogName)
```

AST · строки 1621–1635

```
1623 Если AttachArtifact(LogPath, LogName)
1625   Объявляет — var Device = Data.devices.GetValueOrDefault(InstanceName);
1626   Если Device != null
1628     Объявляет — string LogPathForHorde = Path.GetRelativePath(Globals.UnrealRootDir, Path.Combine(OutputArtifactPath, LogName));
1629     Записывает в Device.appInstanceLogPath значение FileUtils.ConvertPathToUnix(LogPathForHorde)
1630     Возвращает true
1634 Возвращает false
```

<a id="sym-6045"></a>

## AddPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1643 · method

```
AddPhase(string InName, string? InKey = null)
```

AST · строки 1643–1648

```
1645 Объявляет — TestPhase Phase = new TestPhase(InName, InKey, Data);
1646 Записывает в CurrentPhase значение Phase
1647 Возвращает Phase
```

<a id="sym-6046"></a>

## GetPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1655 · method

```
GetPhase(string Key)
```

AST · строки 1655–1658

```
1657 Возвращает Data.phases.FirstOrDefault(P => P.key == Key)
```

<a id="sym-6047"></a>

## SetCurrentPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1665 · method

```
SetCurrentPhase(string Key)
```

AST · строки 1665–1673

```
1667 Объявляет — TestPhase? Phase = GetPhase(Key);
1668 Если Phase == null
1670   Выбрасывает исключение — throw new AutomationException("Could not find Phase '{0}'", Key);
1672 Записывает в CurrentPhase значение Phase
```

<a id="sym-6048"></a>

## SetCurrentPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1679 · method

```
SetCurrentPhase(TestPhase InPhase)
```

AST · строки 1679–1683

```
1681 Вызывает InPhase.AttachToSession(Data)
1682 Записывает в CurrentPhase значение InPhase
```

<a id="sym-6049"></a>

## AttachPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1689 · method

```
AttachPhase(TestPhase InPhase)
```

AST · строки 1689–1692

```
1691 Вызывает InPhase.AttachToSession(Data)
```

<a id="sym-6050"></a>

## GetCurrentPhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1698 · method

```
GetCurrentPhase()
```

AST · строки 1698–1701

```
1700 Возвращает CurrentPhase
```

<a id="sym-6051"></a>

## AddTestTags

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1707 · method

```
AddTestTags(IEnumerable<string> NewTags)
```

AST · строки 1707–1714

```
1709 Если Data.tags == null
1711   Записывает в Data.tags значение new(new TagComparer())
1713 Вызывает Data.tags.UnionWith(NewTags)
```

<a id="sym-6052"></a>

## AddTestDescription

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1723 · method

```
AddTestDescription(string? Team, string? Intent, string? Harness, string? Profile)
```

AST · строки 1723–1726

```
1725 Записывает в Data.description значение new TestDescription(Team, Profile, Harness, Intent)
```

<a id="sym-6053"></a>

## AddTestRecipe

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1735 · method

```
AddTestRecipe(string NodeClass, string Version, float TimeoutMinutes = 0, Dictionary<string, object>? Params = null)
```

AST · строки 1735–1739

```
1737 Записывает в Data.recipe значение new TestRecipe(NodeClass, Version, TimeoutMinutes)
1738 Записывает в Data.recipe.@params значение Params
```

<a id="sym-6054"></a>

## HasAnyEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1768 · method

```
HasAnyEvent()
```

AST · строки 1768–1771

```
1770 Возвращает stream.Any()
```

<a id="sym-6055"></a>

## GetEvents

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1777 · method

```
GetEvents()
```

AST · строки 1777–1780

```
1779 Возвращает stream
```

<a id="sym-6056"></a>

## AttachToReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1786 · method

```
AttachToReport(AutomatedTestSessionData InReport)
```

AST · строки 1786–1789

```
1788 Записывает в report значение InReport
```

<a id="sym-6057"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1795 · method

```
AddEvent(LogEvent Event)
```

AST · строки 1795–1809

```
1797 Вызывает stream.Add(Event)
1798 Выбор ветви — switch (Event.Level)
1799   Операция — { case Logging.LogLevel.Critical: case Logging.LogLevel.Error: phase.errorFingerprint = (phase.errorFingerprint ?? "") + GenerateHash(Event.Message); break; case Logging.LogLevel.Warning: phase.hasWarning = true; break; }
```

<a id="sym-6058"></a>

## FilterEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1811 · method

```
FilterEvent(string Text)
```

AST · строки 1811–1819

```
1813 Записывает в Text значение Text.Trim().ToUpperInvariant()
1814 Записывает в Text значение Regex_pathstring.Replace(Text, "")
1815 Записывает в Text значение Regex_hexstring.Replace(Text, "H")
1816 Записывает в Text значение Regex_numbertimestampstring.Replace(Text, "n")
1818 Возвращает Text
```

<a id="sym-6059"></a>

## GenerateHash

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1820 · method

```
GenerateHash(string InText)
```

AST · строки 1820–1823

```
1822 Возвращает Hasher.ComputeHash(FilterEvent(InText), Hasher.DefaultAlgo, 8)
```

<a id="sym-6060"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1832 · method

```
AddEvent(DateTime Time, Logging.LogLevel Level, string Message, params object[] Args)
```

AST · строки 1832–1846

```
1834 Объявляет — string? Format = null;
1835 Объявляет — Dictionary<string, object?>? Properties = null;
1836 Если Args.Any()
1838   Записывает в Format значение Message
1839   Записывает в Properties значение new Dictionary<string, object?>()
1840   Вызывает MessageTemplate.ParsePropertyValues(Format, Args, Properties!)
1841   Записывает в Message значение MessageTemplate.Render(Format, Properties!)
1843 Объявляет — Logging.EventId EventId = Level == Logging.LogLevel.Critical ? KnownLogEvents.Gauntlet_FatalEvent : KnownLogEvents.Gauntlet_TestEvent;
1844 Объявляет — LogEvent Event = new LogEvent(Time, Level, EventId, Message, Format, Properties, null);
1845 Вызывает AddEvent(Event)
```

<a id="sym-6061"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1854 · method

```
AddEvent(Logging.LogLevel Level, string Message, params object[] Args)
```

AST · строки 1854–1857

```
1856 Вызывает AddEvent(DateTime.UtcNow, Level, Message, Args)
```

<a id="sym-6062"></a>

## AddInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1864 · method

```
AddInfo(string Format, params object[] Args)
```

AST · строки 1864–1867

```
1866 Вызывает AddEvent(Logging.LogLevel.Information, Format, Args)
```

<a id="sym-6063"></a>

## AddWarning

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1874 · method

```
AddWarning(string Format, params object[] Args)
```

AST · строки 1874–1877

```
1876 Вызывает AddEvent(Logging.LogLevel.Warning, Format, Args)
```

<a id="sym-6064"></a>

## AddError

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1884 · method

```
AddError(string Format, params object[] Args)
```

AST · строки 1884–1887

```
1886 Вызывает AddEvent(Logging.LogLevel.Error, Format, Args)
```

<a id="sym-6065"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1893 · method

```
AddEvent(ITestEvent Event)
```

AST · строки 1893–1909

```
1895 Объявляет — string Message = Event.Summary;
1896 Объявляет — Logging.LogLevel Level = EventSeverityToLogLevel(Event.Severity);
1897 Объявляет — List<object> Params = new List<object>();
1898 Если Event.Details.Any()
1900   Обновляет Message операцией += с "\n{Details}"
1901   Вызывает Params.Add(string.Join("\n", Event.Details))
1903 Если Event.Callstack.Any()
1905   Обновляет Message операцией += с "\n{Callstack}"
1906   Вызывает Params.Add(string.Join("\n", Event.Callstack))
1908 Вызывает AddEvent(Event.Time, Level, Message, Args: Params.ToArray())
```

<a id="sym-6066"></a>

## AddURLLink

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1918 · method

```
AddURLLink(DateTime Time, Logging.LogLevel Level, string Name, string URL)
```

AST · строки 1918–1927

```
1920 Объявляет — string Token = TestLogValueTypes.url.ToLower();
1921 Объявляет — var Properties = new Dictionary<string, object?>() { { Token, TestLogValue.CreateURLLink(Name, URL) } };
1922 Объявляет — string Format = $"{{{Token}}}";
1923 Объявляет — string LogMessage = MessageTemplate.Render(Format, Properties);
1924 Объявляет — LogEvent Event = new LogEvent(Time, Level, KnownLogEvents.Gauntlet_TestEvent, LogMessage, Format, Properties, null);
1926 Вызывает AddEvent(Event)
```

<a id="sym-6067"></a>

## AddArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1936 · method

```
AddArtifact(DateTime Time, Logging.LogLevel Level, string Format, ILogArtifact Artifact)
```

AST · строки 1936–1952

```
1938 Если report == null
1940   Вызывает AddWarning("Phase not attached to a report. Failed to attached Artifact {Name}.", Artifact.ToString()!)
1943 Иначе
1944   Вызывает Artifact.AttachTo(report)
1947 Объявляет — var Properties = Artifact.ToProperties();
1948 Объявляет — string Message = MessageTemplate.Render(Format, Properties);
1950 Объявляет — LogEvent Event = new LogEvent(Time, Level, KnownLogEvents.Gauntlet_TestEvent, Message, Format, Properties, null);
1951 Вызывает AddEvent(Event)
```

<a id="sym-6068"></a>

## AddImageComparison

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1961 · method

```
AddImageComparison(DateTime Time, Logging.LogLevel Level, string Format, ImageComparisonFiles Artifact)
```

AST · строки 1961–1976

```
1963 Объявляет — bool IsError = Level == Logging.LogLevel.Error;
1964 Если !IsError
1967   Записывает в Artifact.Files[TestLogValueTypes.approved] значение null
1968   Записывает в Artifact.Files[TestLogValueTypes.approvedMetadata] значение null
1971 Вызывает AddArtifact(Time, Level, Format, Artifact)
1972 Если IsError
1974   Вызывает AddInfo("The image reference can be updated by pointing the Screen Comparison tab from the Test Automation window to the artifacts from this test.")
```

<a id="sym-6069"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1983 · method

```
AddEvent(LogEvent Event)
```

AST · строки 1983–1986

```
1985 Вызывает GetEventStream().AddEvent(Event)
```

<a id="sym-6070"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 1995 · method

```
AddEvent(DateTime Time, Logging.LogLevel Level, string Message, params object[] Args)
```

AST · строки 1995–1998

```
1997 Вызывает GetEventStream().AddEvent(Time, Level, Message, Args)
```

<a id="sym-6071"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2006 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

AST · строки 2006–2009

```
2008 Вызывает AddEvent(DateTime.UtcNow, EventTypeToLogLevel(Type), Message, Args)
```

<a id="sym-6072"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2017 · method

```
AttachArtifact(ref string FilePath, string? Name = null)
```

AST · строки 2017–2026

```
2019 Если AttachArtifact(FilePath, Name)
2021   Записывает в FilePath значение Path.Combine(OutputArtifactPath, Name ?? Path.GetFileName(FilePath))
2022   Записывает в FilePath значение FileUtils.ConvertPathToUnix(Path.GetRelativePath(Globals.UnrealRootDir, FilePath))
2023   Возвращает true
2025 Возвращает false
```

<a id="sym-6073"></a>

## AttachArtifactOrWarn

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2034 · method

```
AttachArtifactOrWarn(ref string? FilePath, string? Name = null)
```

AST · строки 2034–2043

```
2036 Если FilePath != null && !AttachArtifact(ref FilePath, Name)
2038   Вызывает AddWarning("Failed to attached Artifact {FilePath}.", Path.GetRelativePath(Globals.UnrealRootDir, FilePath))
2039   Записывает в FilePath значение null
2040   Возвращает false
2042 Возвращает true
```

<a id="sym-6074"></a>

## TestLogValue

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2076 · method

```
TestLogValue(string InType, string InText, Dictionary<Utf8String, object?> InProperties)
```

Границы Ctags · строки 2076–2081

```
2078 Записывает в Type значение new Utf8String(InType)
2079 Записывает в Text значение InText
2080 Записывает в Properties значение InProperties
```

<a id="sym-6075"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2083 · method

```
ToString()
```

AST · строки 2083–2086

```
2085 Возвращает Text
```

<a id="sym-6076"></a>

## CreateURLLink

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2091 · method

```
CreateURLLink(string Text, string URL)
```

AST · строки 2091–2094

```
2093 Возвращает new TestLogValue(TestLogValueTypes.url, Text, new Dictionary<Utf8String, object?>() { { new Utf8String("href"), URL } })
```

<a id="sym-6077"></a>

## Format

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2102 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 2102–2117

```
2104 Объявляет — TestLogValue entry = (TestLogValue)value;
2105 Вызывает writer.WriteStartObject()
2106 Вызывает writer.WriteString(TestLogValueTypes.Type, entry.Type)
2107 Вызывает writer.WriteString(TestLogValueTypes.Text, entry.ToString())
2108 Если entry.Properties != null
2110   Перебор — foreach (KeyValuePair<Utf8String, object?> pair in entry.Properties)
2112     Вызывает writer.WritePropertyName(pair.Key)
2113     Вызывает writer.WriteStringValue(pair.Value?.ToString())
2116 Вызывает writer.WriteEndObject()
```

<a id="sym-6078"></a>

## AttachTo

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2125 · method

```
AttachTo(AutomatedTestSessionData Report)
```

Явное объявление · строки 2125–2125

```
2125 Объявляет член интерфейса ILogArtifact. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6079"></a>

## ToProperties

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2126 · method

```
ToProperties()
```

Явное объявление · строки 2126–2126

```
2126 Объявляет член интерфейса ILogArtifact. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6080"></a>

## ArtifactFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2140 · method

```
ArtifactFiles(string InType, string InName, Dictionary<string, string?> InFiles, string InRootPath)
```

Границы Ctags · строки 2140–2147

```
2142 Записывает в Type значение InType
2143 Записывает в Token значение Type.ToLower().Replace(" ", "_")
2144 Записывает в Name значение InName
2145 Записывает в Files значение new(InFiles)
2146 Записывает в RootPath значение InRootPath
```

<a id="sym-6081"></a>

## ArtifactFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2149 · method

```
ArtifactFiles(string InName, Dictionary<string, string?> InFiles, string InRootPath)
```

Границы Ctags · строки 2149–2150

```
2150 Пустое тело функции.
```

<a id="sym-6082"></a>

## AttachFileTo

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2152 · method

```
AttachFileTo(ref string? FilePath, AutomatedTestSessionData Report)
```

AST · строки 2152–2167

```
2154 Если string.IsNullOrEmpty(FilePath)
2157   Возвращает true
2159 Объявляет — string? Name = null;
2160 Если !Path.IsPathFullyQualified(FilePath)
2162   Записывает в Name значение FilePath
2163   Если !string.IsNullOrEmpty(RootPath)
2164     Записывает в FilePath значение Path.Combine(RootPath, FilePath)
2166 Возвращает Report.AttachArtifactOrWarn(ref FilePath, Name)
```

<a id="sym-6083"></a>

## AttachTo

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2169 · method

```
AttachTo(AutomatedTestSessionData Report)
```

AST · строки 2169–2183

```
2171 Объявляет — bool AllAttached = true;
2172 Перебор — foreach (string Key in Files.Keys.ToList())
2174   Объявляет — string? FilePath = Files[Key];
2175   Если !AttachFileTo(ref FilePath, Report)
2177     Записывает в AllAttached значение AllAttached && false
2179   Записывает в Files[Key] значение FilePath
2182 Возвращает AllAttached
```

<a id="sym-6084"></a>

## ToProperties

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2185 · method

```
ToProperties()
```

AST · строки 2185–2199

```
2187 Объявляет — Dictionary<Utf8String, object?> Prop = new Dictionary<Utf8String, object?>();
2188 Перебор — foreach(var Item in Files)
2190   Если !string.IsNullOrEmpty(Item.Value)
2192     Вызывает Prop.Add(new Utf8String(Item.Key.ToLower()), Item.Value)
2195 Объявляет — TestLogValue Value = new TestLogValue(Type, Name, Prop);
2196 Объявляет — Dictionary<string, object?> EventProperties = new Dictionary<string, object?> { { Token, Value } };
2198 Возвращает EventProperties
```

<a id="sym-6085"></a>

## ImageComparisonFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2207 · method

```
ImageComparisonFiles(string InName, Dictionary<string, string?> InFiles, string InRootPath, bool AddMetadataFiles = false)
```

Границы Ctags · строки 2207–2224

```
2209 Объявляет — string? FilePath = Files.GetValueOrDefault(TestLogValueTypes.unapproved);
2210 Если AddMetadataFiles && !string.IsNullOrEmpty(FilePath)
2212   Вызывает Files.Add(TestLogValueTypes.unapprovedMetadata, Path.ChangeExtension(FilePath, ".json"))
2214 Записывает в FilePath значение Files.GetValueOrDefault(TestLogValueTypes.approved)
2215 Если AddMetadataFiles && !string.IsNullOrEmpty(FilePath)
2217   Вызывает Files.Add(TestLogValueTypes.approvedMetadata, Path.ChangeExtension(FilePath, ".json"))
2219 Записывает в FilePath значение Files.GetValueOrDefault(TestLogValueTypes.difference)
2220 Если AddMetadataFiles && !string.IsNullOrEmpty(FilePath)
2222   Вызывает Files.Add(TestLogValueTypes.differenceReport, Path.Combine(Path.GetDirectoryName(FilePath)!, "Report.json"))
```

<a id="sym-6086"></a>

## EmbeddedHTMLFile

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2232 · method

```
EmbeddedHTMLFile(string InName, string InFile, string InRootPath)
```

Границы Ctags · строки 2232–2233

```
2233 Пустое тело функции.
```

<a id="sym-6087"></a>

## EventTypeToLogLevel

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2236 · method

```
EventTypeToLogLevel(EventType Type)
```

AST · строки 2236–2255

```
2238 Объявляет — Logging.LogLevel Level = Logging.LogLevel.None;
2239 Выбор ветви — switch (Type)
2240   Операция — { case EventType.Info: Level = Logging.LogLevel.Information; break; case EventType.Warning: Level = Logging.LogLevel.Warning; break; case EventType.Error: Level = Logging.LogLevel.Error; break; }
2254 Возвращает Level
```

<a id="sym-6088"></a>

## EventSeverityToLogLevel

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2257 · method

```
EventSeverityToLogLevel(EventSeverity Type)
```

AST · строки 2257–2280

```
2259 Объявляет — Logging.LogLevel Level = Logging.LogLevel.None;
2260 Выбор ветви — switch (Type)
2261   Операция — { case EventSeverity.Info: Level = Logging.LogLevel.Information; break; case EventSeverity.Warning: Level = Logging.LogLevel.Warning; break; case EventSeverity.Error: Level = Logging.LogLevel.Error; break; case EventSeverity.Fatal: Level = Logging.LogLevel.Critical; break; }
2279 Возвращает Level
```

<a id="sym-6089"></a>

## TestStateToPhaseOutcome

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2282 · method

```
TestStateToPhaseOutcome(TestStateType State)
```

AST · строки 2282–2310

```
2284 Объявляет — TestPhaseOutcome Outcome = TestPhaseOutcome.Unknown;
2285 Выбор ветви — switch (State)
2286   Операция — { case TestStateType.Fail: Outcome = TestPhaseOutcome.Failed; break; case TestStateType.InProcess: case TestStateType.Interrupted: Outcome = TestPhaseOutcome.Interrupted; break; case TestStateType.NotRun: case TestStateType.Unknown: Outcome = TestPhaseOutcome.NotRun; break; case TestStateType.Success: Outcome = TestPhaseOutcome.Success; break; case TestStateType.Skipped: Outcome = TestPhaseOutcome.Skipped; break; }
2309 Возвращает Outcome
```

<a id="sym-6090"></a>

## TestResultToPhaseOutcome

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2312 · method

```
TestResultToPhaseOutcome(Gauntlet.TestResult State)
```

AST · строки 2312–2341

```
2314 Объявляет — TestPhaseOutcome Outcome = TestPhaseOutcome.Unknown;
2315 Выбор ветви — switch (State)
2316   Операция — { case Gauntlet.TestResult.Failed: Outcome = TestPhaseOutcome.Failed; break; case Gauntlet.TestResult.TimedOut: case Gauntlet.TestResult.Cancelled: case Gauntlet.TestResult.WantRetry: case Gauntlet.TestResult.OperationalException: Outcome = TestPhaseOutcome.Interrupted; break; case Gauntlet.TestResult.Invalid: Outcome = TestPhaseOutcome.NotRun; break; case Gauntlet.TestResult.Passed: Outcome = TestPhaseOutcome.Success; break; case Gauntlet.TestResult.InsufficientDevices: Outcome = TestPhaseOutcome.Skipped; break; }
2340 Возвращает Outcome
```

<a id="sym-6091"></a>

## GetEventStream

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2349 · method

```
GetEventStream(string? InPhaseKey = null)
```

AST · строки 2349–2362

```
2351 Если InPhaseKey == null && CurrentPhase == null
2353   Вызывает AddPhase("Main")
2355 Объявляет — string PhaseKey = string.IsNullOrEmpty(InPhaseKey) ? CurrentPhase!.key : InPhaseKey;
2356 Объявляет — TestPhase? Phase = GetPhase(PhaseKey);
2357 Если Phase == null
2359   Выбрасывает исключение — throw new AutomationException("No Phase '{0}' set in Test '{1}'", PhaseKey, Key);
2361 Возвращает Phase.GetStream()
```

<a id="sym-6092"></a>

## FinalizeReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2365 · method

```
FinalizeReport()
```

AST · строки 2365–2411

```
2368 Объявляет — string OutputDir = Path.Combine(OutputArtifactPath, "EventStreams");
2369 Если !Directory.Exists(OutputDir)
2371   Вызывает Directory.CreateDirectory(OutputDir)
2373 Вызывает Log.Verbose("Writing Phase Event Streams at {0}", OutputDir)
2374 Перебор — foreach (TestPhase Phase in Data.phases)
2376   Объявляет — string? OutputFilePath = null;
2377   Объявляет — TestEventStream Stream = Phase.GetStream();
2379   Если Stream.HasAnyEvent()
2381     Объявляет — string FileName = $"EventStreams/{Phase.key}.json";
2382     Записывает в OutputFilePath значение Path.Combine(OutputArtifactPath, FileName)
2384     Защищённый блок — try
2386       Вызывает File.WriteAllText(OutputFilePath, JsonSerializer.Serialize(Stream.GetEvents(), GetDefaultJsonOptions()))
2387       Если !AttachArtifact(ref OutputFilePath, FileName)
2389         Записывает в OutputFilePath значение null
2392       Обработчик исключения — catch (Exception Ex)
2394         Вызывает Log.Error("Failed to save Event Stream for '{0}'. {1}", Phase.key, Ex)
2397     Вызывает Phase.CompileErrorFingerprint()
2400   Записывает в Phase.eventStreamPath значение OutputFilePath
2401   Если Phase.outcome == TestPhaseOutcome.Unknown
2403     Вызывает Phase.SetOutcome(Phase.errorFingerprint == null ? TestStateType.Success : TestStateType.Fail)
2406   Если Phase.tags != null
2408     Вызывает AddTestTags(Phase.tags)
```

<a id="sym-6093"></a>

## ConvertUETimeStringToDateTime

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2413 · method

```
ConvertUETimeStringToDateTime(string StringTime)
```

AST · строки 2413–2416

```
2415 Возвращает UnrealAutomationEntry.GetTimestampAsDateTime(StringTime)
```

<a id="sym-6094"></a>

## PopulateFromUnrealAutomatedTests

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2424 · method

```
PopulateFromUnrealAutomatedTests(UnrealAutomatedTestPassResults InTestPassResults, string InReportPath)
```

AST · строки 2424–2501

```
2426 Если string.IsNullOrEmpty(Data.summary.dateTime)
2428   Объявляет — DateTime SessionTime = ConvertUETimeStringToDateTime(InTestPassResults.ReportCreatedOn);
2429   Вызывает SetSessionTiming(SessionTime, InTestPassResults.TotalDuration)
2432 Если InTestPassResults.Devices != null
2434   Перебор — foreach (UnrealAutomationDevice InDevice in InTestPassResults.Devices)
2436     Объявляет — TestDevice ConvertedDevice = AddDevice(InDevice.DeviceName, InDevice.Instance);
2437     Записывает в ConvertedDevice.appInstanceLogPath значение InDevice.AppInstanceLog
2438     Вызывает ConvertedDevice.metadata.Add("platform", InDevice.Platform)
2439     Вызывает ConvertedDevice.metadata.Add("os_version", InDevice.OSVersion)
2440     Вызывает ConvertedDevice.metadata.Add("model", InDevice.Model)
2441     Вызывает ConvertedDevice.metadata.Add("gpu", InDevice.GPU)
2442     Вызывает ConvertedDevice.metadata.Add("cpumodel", InDevice.CPUModel)
2443     Вызывает ConvertedDevice.metadata.Add("ram_in_gb", InDevice.RAMInGB.ToString())
2444     Вызывает ConvertedDevice.metadata.Add("render_mode", InDevice.RenderMode)
2445     Вызывает ConvertedDevice.metadata.Add("rhi", InDevice.RHI)
2448 Если InTestPassResults.Tests != null
2450   Перебор — foreach (UnrealAutomatedTestResult InTestResult in InTestPassResults.Tests)
2452     Объявляет — TestPhase Phase = AddPhase(InTestResult.FullTestPath);
2453     Если InTestResult.Tags.Count > 0
2455       Вызывает Phase.AddTags(InTestResult.Tags)
2457     Записывает в Phase.deviceKeys значение InTestResult.DeviceInstance.ToHashSet()
2458     Объявляет — string TestDateTime = InTestResult.DateTime;
2459     Объявляет — DateTime PhaseTime = ConvertUETimeStringToDateTime(TestDateTime);
2460     Вызывает Phase.SetTiming(PhaseTime, InTestResult.Duration)
2461     Вызывает Phase.SetOutcome(InTestResult.State)
2462     Объявляет — TestEventStream Stream = Phase.GetStream();
2463     Объявляет — bool hasCriticalFailure = false;
2464     Перебор — foreach (UnrealAutomationEntry InTestEntry in InTestResult.Entries)
2466       Объявляет — string Artifact = InTestEntry.Event.Artifact;
2468       Если !string.IsNullOrEmpty(Artifact) && Artifact.Substring(0, 4) != "0000"
2470         Объявляет — UnrealAutomationArtifact? ArtifactEntry = InTestResult.Artifacts.Find(A => A.Id == Artifact);
2471         Если ArtifactEntry != null
2473           Объявляет — DateTime EventTime = ConvertUETimeStringToDateTime(InTestEntry.Timestamp);
2474           Объявляет — Logging.LogLevel LogLevel = EventTypeToLogLevel(InTestEntry.Event.Type);
2475           Объявляет — string EntryName = ArtifactEntry.Name;
2476           Если ArtifactEntry.Type == "Comparison"
2478             Объявляет — ImageComparisonFiles ComparisonFiles = new ImageComparisonFiles(EntryName, ArtifactEntry.Files, InReportPath, true);
2479             Объявляет — string Format = InTestEntry.Event.Message.Replace(EntryName, $"{{{ComparisonFiles.Token}}}");
2480             Вызывает Stream.AddImageComparison(EventTime, LogLevel, Format, ComparisonFiles)
2484           Иначе
2485             Объявляет — ArtifactFiles Files = new ArtifactFiles(ArtifactEntry.Type, EntryName, ArtifactEntry.Files, InReportPath);
2486             Объявляет — string Format = InTestEntry.Event.Message.Replace(EntryName, $"{{{Files.Token}}}");
2487             Вызывает Stream.AddArtifact(EventTime, LogLevel, Format, Files)
2489           Переходит к следующей итерации — continue;
2492       Вызывает Stream.AddEvent(InTestEntry.AsLogEvent())
2493       Записывает в hasCriticalFailure значение hasCriticalFailure || InTestEntry.Event.IsCriticalFailure
2495     Если hasCriticalFailure
2497       Вызывает Phase.SetOutcome(TestPhaseOutcome.Interrupted)
```

<a id="sym-6095"></a>

## TestDataCollection

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2519 · method

```
TestDataCollection()
```

Границы Ctags · строки 2519–2522

```
2521 Записывает в items значение new List<DataItem>()
```

<a id="sym-6096"></a>

## AddNewTestReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2524 · method

```
AddNewTestReport(object InData, string? InKey = null)
```

AST · строки 2524–2564

```
2526 Объявляет — Dictionary<string, object>? ExtraItems = null;
2527 Если InData is BaseHordeReport InHordeReport
2529   Вызывает InHordeReport.FinalizeReport()
2530   Записывает в ExtraItems значение InHordeReport.GetReportDependencies()
2531   Записывает в InKey значение InHordeReport.GetTestDataKey(InKey)
2532   Записывает в InData значение InHordeReport.GetTestData()
2534 Объявляет — DataItem NewDataItem = new DataItem() { key = InKey, data = InData, };
2540 Объявляет — var FoundItemIndex = items.FindIndex(I => I.key == InKey);
2541 Если FoundItemIndex == -1
2543   Вызывает items.Add(NewDataItem)
2546 Иначе
2547   Записывает в items[FoundItemIndex] значение NewDataItem
2550 Если ExtraItems != null && ExtraItems.Count() > 0
2552   Перебор — foreach (string Key in ExtraItems.Keys)
2554     Объявляет — DataItem ExtraDataItem = new DataItem() { key = Key, data = ExtraItems[Key] };
2559     Вызывает items.Add(ExtraDataItem)
2563 Возвращает NewDataItem
```

<a id="sym-6097"></a>

## WriteToJson

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2573 · method

```
WriteToJson(string OutputTestDataFilePath, bool bIncrementNameIfFileExists = false)
```

AST · строки 2573–2602

```
2575 Объявляет — string OutputTestDataDir = Path.GetDirectoryName(OutputTestDataFilePath)!;
2576 Если !Directory.Exists(OutputTestDataDir)
2578   Вызывает Directory.CreateDirectory(OutputTestDataDir)
2580 Если File.Exists(OutputTestDataFilePath) && bIncrementNameIfFileExists
2583   Объявляет — string Ext = Path.GetExtension(OutputTestDataFilePath);
2584   Объявляет — string Filename = OutputTestDataFilePath.Replace(Ext, "");
2585   Объявляет — int Incr = 0;
2586   Тело цикла — do
2588     Операция — Incr++
2589     Записывает в OutputTestDataFilePath значение string.Format("{0}{1}{2}", Filename, Incr, Ext)
2586   Условие продолжения — File.Exists(OutputTestDataFilePath)
2593 Вызывает Log.Verbose("Writing Test Data Collection for Horde at {0}", OutputTestDataFilePath)
2594 Защищённый блок — try
2596   Вызывает File.WriteAllText(OutputTestDataFilePath, JsonSerializer.Serialize(this, GetDefaultJsonOptions()))
2598   Обработчик исключения — catch (Exception Ex)
2600     Вызывает Log.Error("Failed to save Test Data Collection for Horde. {0}", Ex)
```

<a id="sym-6098"></a>

## GetDefaultJsonOptions

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2604 · method

```
GetDefaultJsonOptions()
```

AST · строки 2604–2613

```
2606 Возвращает new JsonSerializerOptions { // Pretty print when running locally WriteIndented = !CommandUtils.IsBuildMachine, // Keep file size small by ignoring null value DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull }
```

<a id="sym-6099"></a>

## ValidateKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 2621 · method

```
ValidateKey(string InKey)
```

AST · строки 2621–2640

```
2623 Если string.IsNullOrEmpty(InKey)
2625   Выбрасывает исключение — throw new AutomationException("Key must not be empty.");
2627 Если InKey.StartsWith("$")
2629   Выбрасывает исключение — throw new AutomationException("Key must not start with the '$' character.");
2631 Если InKey.Contains(".")
2633   Выбрасывает исключение — throw new AutomationException("Key must not contain '.' characters.");
2635 Если InKey.Length > 1024
2637   Выбрасывает исключение — throw new AutomationException("Key must not have more than 1024 characters.");
2639 Возвращает InKey
```

<a id="sym-6100"></a>

## ResetToDefaults

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 30 · method

```
ResetToDefaults()
```

AST · строки 30–37

```
32 Записывает в CellColumnWidth значение 1
33 Записывает в BackgroundColor значение "#ffffff"
34 Записывает в BorderType значение "border:1px solid black;"
35 Записывает в CenterAlign значение true
36 Записывает в WithBorder значение true
```

<a id="sym-6101"></a>

## ApplyToString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 49 · method

```
ApplyToString(string TextToAlter)
```

AST · строки 49–69

```
51 Объявляет — string OutString = TextToAlter;
52 Если Italics
54   Записывает в OutString значение string.Format("<i>{0}</i>", OutString)
56 Если Bold
58   Записывает в OutString значение string.Format("<b>{0}</b>", OutString)
60 Если !string.IsNullOrEmpty(TextColorOverride)
62   Записывает в OutString значение string.Format("<font color=\"{0}\">{1}</font>", TextColorOverride, OutString)
64 Если !string.IsNullOrEmpty(Hyperlink)
66   Записывает в OutString значение string.Format("<a href=\"{0}\">{1}</a>", Hyperlink, OutString)
68 Возвращает OutString
```

<a id="sym-6102"></a>

## HtmlBuilder

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 73 · method

```
HtmlBuilder()
```

Границы Ctags · строки 73–76

```
75 Записывает в SB значение new StringBuilder()
```

<a id="sym-6103"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 83 · method

```
ToString()
```

AST · строки 83–86

```
85 Возвращает SB.ToString()
```

<a id="sym-6104"></a>

## EnsureEndsWithNewLine

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 100 · method

```
EnsureEndsWithNewLine()
```

AST · строки 100–107

```
102 Если SB.Length > 0 && !EndsWithNewLine
104   Вызывает NewLine()
106 Возвращает this
```

<a id="sym-6105"></a>

## EnsureEndsWithRowClose

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 121 · method

```
EnsureEndsWithRowClose()
```

AST · строки 121–128

```
123 Если SB.Length > 0 && !EndsWithRowClose
125   Вызывает SB.Append("</tr>")
127 Возвращает this
```

<a id="sym-6106"></a>

## StartBuildingTable

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 134 · method

```
StartBuildingTable()
```

AST · строки 134–143

```
136 Если !CurrentlyBuildingTable
138   Вызывает EnsureEndsWithNewLine()
139   Вызывает SB.Append("<table style=\"border: 0px; padding: 0px;\">")
140   Записывает в CurrentlyBuildingTable значение true
142 Возвращает this
```

<a id="sym-6107"></a>

## StartRow

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 149 · method

```
StartRow()
```

AST · строки 149–154

```
151 Вызывает EnsureEndsWithRowClose()
152 Вызывает SB.Append("<tr>")
153 Возвращает this
```

<a id="sym-6108"></a>

## EndRow

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 159 · method

```
EndRow()
```

AST · строки 159–163

```
161 Вызывает SB.Append("</tr>")
162 Возвращает this
```

<a id="sym-6109"></a>

## CreateCell

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 165 · method

```
CreateCell(string TableContents, TableCellInfo CellInfo)
```

AST · строки 165–174

```
168 Возвращает string.Format("<td bgcolor=\'{0}\' colspan=\'{1}\' {2} {3}> {4}</td>", CellInfo.BackgroundColor, CellInfo.CellColumnWidth, CellInfo.CenterAlign ? "align=center" : "", CellInfo.WithBorder ? string.Format(" style=\"{0}\"", CellInfo.BorderType) : "", TableContents)
```

<a id="sym-6110"></a>

## AddNewCell

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 181 · method

```
AddNewCell(string TableContents, TableCellInfo CellInfo = null)
```

AST · строки 181–185

```
183 Вызывает SB.Append(CreateCell(TableContents, CellInfo != null ? CellInfo : new TableCellInfo()))
184 Возвращает this
```

<a id="sym-6111"></a>

## FinalizeTable

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 191 · method

```
FinalizeTable()
```

AST · строки 191–200

```
193 Если CurrentlyBuildingTable
195   Вызывает EnsureEndsWithRowClose()
196   Вызывает SB.Append("</table><br>")
197   Записывает в CurrentlyBuildingTable значение false
199 Возвращает this
```

<a id="sym-6112"></a>

## NewLine

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 202 · method

```
NewLine()
```

AST · строки 202–206

```
204 Вызывает SB.Append("<br>")
205 Возвращает this
```

<a id="sym-6113"></a>

## Hyperlink

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 214 · method

```
Hyperlink(string URL, string Text)
```

AST · строки 214–218

```
216 Вызывает SB.AppendFormat("<a href=\"{0}\">{1}</a>", URL, Text)
217 Возвращает this
```

<a id="sym-6114"></a>

## H1

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 225 · method

```
H1(string Text)
```

AST · строки 225–230

```
227 Вызывает EnsureEndsWithNewLine()
228 Вызывает SB.AppendFormat("<h1>{0}</h1>", Text)
229 Возвращает this
```

<a id="sym-6115"></a>

## H2

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 237 · method

```
H2(string Text)
```

AST · строки 237–242

```
239 Вызывает EnsureEndsWithNewLine()
240 Вызывает SB.AppendFormat("<h2>{0}</h2>", Text)
241 Возвращает this
```

<a id="sym-6116"></a>

## H3

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 249 · method

```
H3(string Text)
```

AST · строки 249–254

```
251 Вызывает EnsureEndsWithNewLine()
252 Вызывает SB.AppendFormat("<h3>{0}</h3>", Text)
253 Возвращает this
```

<a id="sym-6117"></a>

## H4

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 261 · method

```
H4(string Text)
```

AST · строки 261–266

```
263 Вызывает EnsureEndsWithNewLine()
264 Вызывает SB.AppendFormat("<h4>{0}</h4>", Text)
265 Возвращает this
```

<a id="sym-6118"></a>

## H5

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 272 · method

```
H5(string Text)
```

AST · строки 272–277

```
274 Вызывает EnsureEndsWithNewLine()
275 Вызывает SB.AppendFormat("<h5>{0}</h5>", Text)
276 Возвращает this
```

<a id="sym-6119"></a>

## OrderedList

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 284 · method

```
OrderedList(IEnumerable<string> Items)
```

AST · строки 284–297

```
286 Вызывает EnsureEndsWithNewLine()
287 Вызывает SB.Append("<ol type=\"1\">")
288 Перебор — foreach (string Item in Items)
290   Вызывает SB.AppendFormat("<li>{0}</li>", Item)
291   Вызывает SB.AppendLine()
293 Вызывает SB.Append("</ol>")
294 Вызывает NewLine()
296 Возвращает this
```

<a id="sym-6120"></a>

## UnorderedList

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 304 · method

```
UnorderedList(IEnumerable<string> Items)
```

AST · строки 304–317

```
306 Вызывает EnsureEndsWithNewLine()
307 Вызывает SB.Append("<ul style=\"list-style-type:disc\">")
308 Перебор — foreach (string Item in Items)
310   Вызывает SB.AppendFormat("<li>{0}</li>", Item)
311   Вызывает SB.AppendLine()
313 Вызывает SB.Append("</ul>")
314 Вызывает NewLine()
316 Возвращает this
```

<a id="sym-6121"></a>

## Append

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 324 · method

```
Append(HtmlBuilder RHS)
```

AST · строки 324–328

```
326 Вызывает SB.Append(RHS.ToString())
327 Возвращает this
```

<a id="sym-6122"></a>

## Append

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 335 · method

```
Append(string RHS)
```

AST · строки 335–339

```
337 Вызывает SB.Append(RHS)
338 Возвращает this
```

<a id="sym-6123"></a>

## AppendFormatted

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HtmlBuilder.cs, строка 349 · method

```
AppendFormatted(string RHS, TextOptions InOptions)
```

AST · строки 349–360

```
351 Если InOptions == null
353   Вызывает SB.Append(RHS)
356 Иначе
357   Вызывает SB.Append(InOptions.ApplyToString(RHS))
359 Возвращает this
```

<a id="sym-6124"></a>

## Authentication

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HttpRequest.cs, строка 15 · method

```
Authentication(string Target, string Token)
```

AST · строки 15–18

```
17 Возвращает new AuthenticationHeaderValue(Target, Token)
```

<a id="sym-6125"></a>

## Connection

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HttpRequest.cs, строка 22 · method

```
Connection(string Server, AuthenticationHeaderValue Auth)
```

Границы Ctags · строки 22–31

```
24 Записывает в Client значение new HttpClient()
25 Записывает в Client.BaseAddress значение new Uri(Server)
26 Если Auth == null
28   Выбрасывает исключение — throw new AutomationException(string.Format("Missing Authorization Header for {0}", Server));
30 Записывает в Client.DefaultRequestHeaders.Authorization значение Auth
```

<a id="sym-6126"></a>

## PostJson

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HttpRequest.cs, строка 32 · method

```
PostJson(string Path, string JsonString)
```

AST · строки 32–41

```
35 Объявляет — HttpRequestMessage Request = new HttpRequestMessage(HttpMethod.Post, Path);
36 Записывает в Request.Content значение new StringContent(JsonString, Encoding.UTF8, "application/json")
37 Область использования — using (HttpResponseMessage Response = Client.SendAsync(Request).Result)
39   Возвращает new HttpResponse(Response.StatusCode, Response.Content.ReadAsStringAsync().Result)
```

<a id="sym-6127"></a>

## HttpResponse

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HttpRequest.cs, строка 47 · method

```
HttpResponse(HttpStatusCode InCode, string InContent)
```

Границы Ctags · строки 47–51

```
49 Записывает в StatusCode значение InCode
50 Записывает в Content значение InContent
```

<a id="sym-6128"></a>

## GetDeviceIPAddressAsync

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IMegazordService.cs, строка 27 · method

```
GetDeviceIPAddressAsync(string DeviceUUID)
```

Комментарий исходника

```
<summary>
Query the IP address of a device from the Megazord API using its UUID or serial number.
</summary>
<param name="DeviceUUID">Device UUID or serial number</param>
<returns>IP address string if found, null otherwise</returns>
```

<a id="sym-6129"></a>

## IgnoredIssueConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 35 · method

```
IgnoredIssueConfig()
```

Границы Ctags · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-6130"></a>

## LoadFromFile

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 58 · method

```
LoadFromFile(string InPath)
```

AST · строки 58–71

```
60 Защищённый блок — try
62   Записывает в IgnoredIssues значение JsonConvert.DeserializeObject<IgnoredTestIssues[]>(File.ReadAllText(InPath))
64   Обработчик исключения — catch (Exception Ex)
66     Вызывает Log.Warning("Failed to load issue definition from {0}. {1}", InPath, Ex.Message)
67     Возвращает false
70 Возвращает true
```

<a id="sym-6131"></a>

## IsEnsureIgnored

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 79 · method

```
IsEnsureIgnored(string InTestName, string InEnsureMsg)
```

AST · строки 79–84

```
81 Объявляет — IEnumerable<IgnoredTestIssues> TestDefinitions = IgnoredIssues.Where(I => I.TestName == "*" || I.TestName.Equals(InTestName, StringComparison.OrdinalIgnoreCase));
82 Возвращает TestDefinitions.Any(D => D.IgnoredEnsures.Any(Ex => InEnsureMsg.IndexOf(Ex, StringComparison.OrdinalIgnoreCase) >= 0))
```

<a id="sym-6132"></a>

## IsWarningIgnored

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 92 · method

```
IsWarningIgnored(string InTestName, string InWarning)
```

AST · строки 92–97

```
94 Объявляет — IEnumerable<IgnoredTestIssues> TestDefinitions = IgnoredIssues.Where(I => I.TestName == "*" || I.TestName.Equals(InTestName, StringComparison.OrdinalIgnoreCase));
95 Возвращает TestDefinitions.Any(D => D.IgnoredWarnings.Any( Ex => InWarning.IndexOf(Ex, StringComparison.OrdinalIgnoreCase) >= 0))
```

<a id="sym-6133"></a>

## IsErrorIgnored

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 105 · method

```
IsErrorIgnored(string InTestName, string InError)
```

AST · строки 105–109

```
107 Объявляет — IEnumerable<IgnoredTestIssues> TestDefinitions = IgnoredIssues.Where(I => I.TestName.Equals(InTestName, StringComparison.OrdinalIgnoreCase));
108 Возвращает TestDefinitions.Any(D => D.IgnoredErrors.Any(Ex => InError.IndexOf(Ex, StringComparison.OrdinalIgnoreCase) >= 0))
```

<a id="sym-6134"></a>

## IsLogEntryIgnored

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IgnoredIssueConfig.cs, строка 117 · method

```
IsLogEntryIgnored(string InTestName, UnrealLog.LogEntry InEntry)
```

AST · строки 117–128

```
119 Если InEntry.Level == UnrealLog.LogLevel.Warning
121   Возвращает IsWarningIgnored(InTestName, InEntry.Message)
123 Иначе
123   Если InEntry.Level == UnrealLog.LogLevel.Error
125     Возвращает IsErrorIgnored(InTestName, InEntry.Message)
127 Возвращает false
```

<a id="sym-6135"></a>

## GetConfigHierarchy

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IniConfigUtil.cs, строка 21 · method

```
GetConfigHierarchy(UnrealTestContext TestContext, ConfigHierarchyType ConfigType = ConfigHierarchyType.Game, UnrealTargetRole TargetRole = UnrealTargetRole.Client)
```

AST · строки 21–31

```
23 Объявляет — string ProjectPath = Path.Combine(Environment.CurrentDirectory, TestContext.BuildInfo.ProjectName);
24 Записывает в ProjectPath значение !Directory.Exists(ProjectPath) ? TestContext.BuildInfo.ProjectPath.Directory.FullName : ProjectPath
25 Если !Directory.Exists(ProjectPath)
27   Вызывает Log.Warning(string.Format("Directory does not exist at {0}! Returned ConfigHierarchy will not contain any config values. Make sure to sync the config directory for the project you are trying to run.", ProjectPath))
30 Возвращает ConfigCache.ReadHierarchy(ConfigType, new DirectoryReference(ProjectPath), TestContext.GetRoleContext(TargetRole).Platform)
```

<a id="sym-6136"></a>

## ParseListFromConfigString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IniConfigUtil.cs, строка 51 · method

```
ParseListFromConfigString(string ConfigString, char ElementSeparator = ',')
```

AST · строки 51–98

```
53 Объявляет — string ObjectConfigString = ConfigString;
54 Если (ObjectConfigString.StartsWith("(") && ObjectConfigString.EndsWith(")")) || (ObjectConfigString.StartsWith("\"") && ObjectConfigString.EndsWith("\""))
56   Записывает в ObjectConfigString значение ObjectConfigString.Substring(1).Substring(0, ObjectConfigString.Length - 2)
59 Объявляет — List<string> FoundElements = new List<string>();
60 Объявляет — string TempElement = string.Empty;
61 Объявляет — Stack<char> SubstringEndChars = new Stack<char>();
62 Цикл — for (int StringIndex = 0; StringIndex < ObjectConfigString.Length; StringIndex++)
64   Объявляет — char CurrentChar = ObjectConfigString.ElementAt(StringIndex);
65   Если SubstringEndChars.Count > 0 && CurrentChar == SubstringEndChars.Peek()
67     Вызывает SubstringEndChars.Pop()
69   Иначе
69     Если CurrentChar == '"'
72       Вызывает SubstringEndChars.Push('"')
74     Иначе
74       Если CurrentChar == '('
76         Вызывает SubstringEndChars.Push(')')
78       Иначе
78         Если SubstringEndChars.Count == 0 && CurrentChar == ElementSeparator
80           Вызывает FoundElements.Add(TempElement.Trim())
81           Записывает в TempElement значение string.Empty
82           Переходит к следующей итерации — continue;
84   Обновляет TempElement операцией += с CurrentChar
87 Если SubstringEndChars.Count > 0
89   Вызывает Log.Warning(string.Format("Improperly formatted config value string! Returning partial results. Missing characters: {0} Config string: {1}", string.Join("", SubstringEndChars), ConfigString))
91 Иначе
91   Если TempElement.Length > 0
93     Вызывает FoundElements.Add(TempElement.Trim())
94     Записывает в TempElement значение string.Empty
97 Возвращает FoundElements
```

<a id="sym-6137"></a>

## ParseDictionaryFromConfigString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.IniConfigUtil.cs, строка 119 · method

```
ParseDictionaryFromConfigString(string ConfigString, char KeyValueSeparator = '=')
```

AST · строки 119–138

```
121 Объявляет — Dictionary<string, string> KeyValuePairs = new Dictionary<string, string>(StringComparer.CurrentCultureIgnoreCase);
122 Объявляет — List<string> RawPairs = ParseListFromConfigString(ConfigString);
124 Перебор — foreach (string RawPair in RawPairs)
126   Объявляет — int SeparatorIndex = RawPair.IndexOf(KeyValueSeparator);
127   Если RawPair.Length <= SeparatorIndex + 1
129     Вызывает Log.Warning(string.Format("Found an element in a config string that was not a KeyValuePair! Skipping this value: {0} From this config string: {1}", RawPair, ConfigString))
130     Переходит к следующей итерации — continue;
132   Объявляет — string KeyString = RawPair.Substring(0, SeparatorIndex).Trim();
133   Объявляет — string ValueString = RawPair.Substring(SeparatorIndex + 1).Trim();
134   Вызывает KeyValuePairs.Add(KeyString, ValueString)
137 Возвращает KeyValuePairs
```

<a id="sym-6138"></a>

## FKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 15 · method

```
FKey(string InName)
```

Границы Ctags · строки 15–18

```
17 Записывает в this.KeyName значение InName
```

<a id="sym-6139"></a>

## FKeyDetails

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 76 · method

```
FKeyDetails(FKey InKey, string InLongDisplayName, string InShortDisplayName = "", int InKeyFlags = 0)
```

Границы Ctags · строки 76–109

```
78 Записывает в this.Key значение InKey
79 Записывает в this.LongDisplayName значение InLongDisplayName
80 Записывает в this.ShortDisplayName значение InShortDisplayName
82 Записывает в this.bIsGamepadKey значение (InKeyFlags & (int)EKeyFlags.GamepadKey) != 0 ? 1 : 0
83 Записывает в this.bIsModifierKey значение (InKeyFlags & (int)EKeyFlags.ModifierKey) != 0 ? 1 : 0
84 Записывает в this.bIsTouch значение (InKeyFlags & (int)EKeyFlags.Touch) != 0 ? 1 : 0
85 Записывает в this.bIsMouseButton значение (InKeyFlags & (int)EKeyFlags.MouseButton) != 0 ? 1 : 0
86 Записывает в this.bIsBindableInBlueprints значение (~InKeyFlags & (int)EKeyFlags.NotBlueprintBindableKey) != 0 && (~InKeyFlags & (int)EKeyFlags.Deprecated) != 0 ? 1 : 0
87 Записывает в this.bShouldUpdateAxisWithoutSamples значение (InKeyFlags & (int)EKeyFlags.UpdateAxisWithoutSamples) != 0 ? 1 : 0
88 Записывает в this.bIsbindableToActions значение (~InKeyFlags & (int)EKeyFlags.NotActionBindableKey) != 0 && (~InKeyFlags & (int)EKeyFlags.Deprecated) != 0 ? 1 : 0
89 Записывает в this.bIsDeprecated значение (InKeyFlags & (int)EKeyFlags.Deprecated) != 0 ? 1 : 0
90 Записывает в this.bIsGesture значение (InKeyFlags & (int)EKeyFlags.Gesture) != 0 ? 1 : 0
93 Если bIsGamepadKey == 1
95   Записывает в this.MenuCategory значение "Gamepad"
97 Иначе
97   Если bIsMouseButton == 1
99     Записывает в this.MenuCategory значение "Mouse"
102   Иначе
103     Записывает в this.MenuCategory значение "Keyboard"
107 Записывает в PairedAxisKey значение null
108 Записывает в AxisType значение 0
```

<a id="sym-6140"></a>

## GetKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 111 · method

```
GetKey()
```

AST · строки 111–114

```
113 Возвращает this.Key
```

<a id="sym-6141"></a>

## GetLongDisplayName

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 116 · method

```
GetLongDisplayName()
```

AST · строки 116–119

```
118 Возвращает this.LongDisplayName
```

<a id="sym-6142"></a>

## GetShortDisplayName

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 121 · method

```
GetShortDisplayName()
```

AST · строки 121–124

```
123 Возвращает this.ShortDisplayName
```

<a id="sym-6143"></a>

## IsGamepadKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 126 · method

```
IsGamepadKey()
```

AST · строки 126–129

```
128 Возвращает this.bIsGamepadKey == 1
```

<a id="sym-6144"></a>

## IsModifierKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 131 · method

```
IsModifierKey()
```

AST · строки 131–134

```
133 Возвращает this.bIsModifierKey == 1
```

<a id="sym-6145"></a>

## IsTouch

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 136 · method

```
IsTouch()
```

AST · строки 136–139

```
138 Возвращает this.bIsTouch == 1
```

<a id="sym-6146"></a>

## IsMouseButton

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 141 · method

```
IsMouseButton()
```

AST · строки 141–144

```
143 Возвращает this.bIsMouseButton == 1
```

<a id="sym-6147"></a>

## IsGesture

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 146 · method

```
IsGesture()
```

AST · строки 146–149

```
148 Возвращает this.bIsGesture == 1
```

<a id="sym-6148"></a>

## GetMenuCategory

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 151 · method

```
GetMenuCategory()
```

AST · строки 151–154

```
153 Возвращает this.MenuCategory
```

<a id="sym-6149"></a>

## GetPairedAxis

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 156 · method

```
GetPairedAxis()
```

AST · строки 156–159

```
158 Возвращает this.PairedAxis
```

<a id="sym-6150"></a>

## GetPairedAxisKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 161 · method

```
GetPairedAxisKey()
```

AST · строки 161–164

```
163 Возвращает this.PairedAxisKey
```

<a id="sym-6151"></a>

## GetAxisType

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 166 · method

```
GetAxisType()
```

AST · строки 166–169

```
168 Возвращает this.AxisType
```

<a id="sym-6152"></a>

## EKeys

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 539 · method

```
EKeys()
```

Границы Ctags · строки 539–548

```
541 Вызывает UnrealTargetPlatform.TryParse(Globals.Params.ParseValue("Platform", "Win64"), out UnrealTargetPlatform Platform)
542 Если Platform == UnrealTargetPlatform.Mac
544   Записывает в BackSpace значение new FKey("Delete")
545   Записывает в Delete значение new FKey("ForwardDelete")
```

<a id="sym-6153"></a>

## InputAction

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.InputActions.cs, строка 564 · method

```
InputAction(FKey InKey, EInputEvent InInputEvent, double InXDelta = 0, double InYDelta = 0, bool InTapped = false)
```

Границы Ctags с фрагментами · строки 564–607

```
566 Вложенное определение — [JsonPropertyName("inputkey")]
```

<a id="sym-6154"></a>

## MarkdownBuilder

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 18 · method

```
MarkdownBuilder()
```

Границы Ctags · строки 18–21

```
20 Записывает в SB значение new StringBuilder()
```

<a id="sym-6155"></a>

## MarkdownBuilder

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 23 · method

```
MarkdownBuilder(string Contents)
```

Границы Ctags · строки 23–26

```
25 Записывает в SB значение new StringBuilder(Contents)
```

<a id="sym-6156"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 32 · method

```
ToString()
```

AST · строки 32–35

```
34 Возвращает SB.ToString()
```

<a id="sym-6157"></a>

## EnsureEndsWithNewLine

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 49 · method

```
EnsureEndsWithNewLine()
```

AST · строки 49–57

```
51 Если SB.Length > 0 && !EndsWithNewLine
53   Вызывает NewLine()
56 Возвращает this
```

<a id="sym-6158"></a>

## H1

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 65 · method

```
H1(string Text)
```

AST · строки 65–70

```
67 Вызывает EnsureEndsWithNewLine()
68 Вызывает SB.AppendFormat("# {0}", Text)
69 Возвращает this
```

<a id="sym-6159"></a>

## H2

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 77 · method

```
H2(string Text)
```

AST · строки 77–82

```
79 Вызывает EnsureEndsWithNewLine()
80 Вызывает SB.AppendFormat("## {0}", Text)
81 Возвращает this
```

<a id="sym-6160"></a>

## H3

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 89 · method

```
H3(string Text)
```

AST · строки 89–94

```
91 Вызывает EnsureEndsWithNewLine()
92 Вызывает SB.AppendFormat("### {0}", Text)
93 Возвращает this
```

<a id="sym-6161"></a>

## H4

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 101 · method

```
H4(string Text)
```

AST · строки 101–106

```
103 Вызывает EnsureEndsWithNewLine()
104 Вызывает SB.AppendFormat("##### {0}", Text)
105 Возвращает this
```

<a id="sym-6162"></a>

## H5

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 113 · method

```
H5(string Text)
```

AST · строки 113–118

```
115 Вызывает EnsureEndsWithNewLine()
116 Вызывает SB.AppendFormat("###### {0}\n", Text)
117 Возвращает this
```

<a id="sym-6163"></a>

## NewLine

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 124 · method

```
NewLine()
```

AST · строки 124–128

```
126 Вызывает SB.AppendLine()
127 Возвращает this
```

<a id="sym-6164"></a>

## HorizontalLine

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 135 · method

```
HorizontalLine(int Count=80)
```

AST · строки 135–144

```
137 Вызывает EnsureEndsWithNewLine()
138 Цикл — for (int i = 0; i < Count; i++)
140   Вызывает SB.Append("-")
142 Вызывает SB.AppendLine()
143 Возвращает this
```

<a id="sym-6165"></a>

## Paragraph

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 151 · method

```
Paragraph(string Text)
```

AST · строки 151–158

```
153 Вызывает EnsureEndsWithNewLine()
154 Вызывает SB.Append(Text)
155 Вызывает NewLine()
156 Вызывает NewLine()
157 Возвращает this
```

<a id="sym-6166"></a>

## OrderedList

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 165 · method

```
OrderedList(IEnumerable<string> Items)
```

AST · строки 165–178

```
167 Вызывает EnsureEndsWithNewLine()
168 Объявляет — int Index = 1;
170 Перебор — foreach (string Item in Items)
172   Вызывает SB.AppendFormat("{0}. {1}", Index++, Item)
173   Вызывает SB.AppendLine()
175 Вызывает NewLine()
177 Возвращает this
```

<a id="sym-6167"></a>

## UnorderedList

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 185 · method

```
UnorderedList(IEnumerable<string> Items)
```

AST · строки 185–199

```
187 Вызывает EnsureEndsWithNewLine()
188 Перебор — foreach (string Item in Items)
190   Если Item != null
192     Вызывает SB.AppendFormat("* {0}", Item)
193     Вызывает SB.AppendLine()
196 Вызывает NewLine()
198 Возвращает this
```

<a id="sym-6168"></a>

## Append

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 206 · method

```
Append(MarkdownBuilder RHS)
```

AST · строки 206–211

```
208 Вызывает EnsureEndsWithNewLine()
209 Вызывает SB.Append(RHS.ToString())
210 Возвращает this
```

<a id="sym-6169"></a>

## Append

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MarkdownBuilder.cs, строка 218 · method

```
Append(string RHS)
```

AST · строки 218–223

```
220 Вызывает EnsureEndsWithNewLine()
221 Вызывает SB.Append(RHS)
222 Возвращает this
```

<a id="sym-6170"></a>

## PopulateTestPhasesReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 14 · method

```
PopulateTestPhasesReport(AutomatedTestSessionData TestReport)
```

Явное объявление · строки 14–14

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-6171"></a>

## MinimalHordeReportGenerator

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 32 · method

```
MinimalHordeReportGenerator(RoleReportData InRoleReportData)
```

Границы Ctags · строки 32–40

```
34 Записывает в RoleReportData значение InRoleReportData
36 Если RoleReportData.SessionStartTime == DateTime.MinValue
38   Записывает в RoleReportData.SessionStartTime значение DateTime.Now
```

<a id="sym-6172"></a>

## SetReportMetadata

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 42 · method

```
SetReportMetadata(ITestReport Report)
```

AST · строки 42–67

```
44 Вызывает Report.SetMetadata("Platform", RoleReportData.Platform.ToString())
45 Вызывает Report.SetMetadata("BuildTarget", RoleReportData.RoleType)
46 Вызывает Report.SetMetadata("Configuration", RoleReportData.Configuration.ToString())
48 Если !string.IsNullOrEmpty(RoleReportData.ProjectName)
50   Вызывает Report.SetMetadata("Project", RoleReportData.ProjectName)
53 Объявляет — var TagFilter = Globals.Params.ParseValue("TagFilter", string.Empty);
54 Если !string.IsNullOrEmpty(TagFilter)
56   Вызывает Report.SetMetadata("TagFilter", TagFilter)
59 Перебор — foreach (var Meta in Globals.Params.ParseValues("Metadata"))
61   Объявляет — var Entry = Meta.Split(":", 2);
62   Если Entry.Count() > 1
64     Вызывает Report.SetMetadata(Entry[0], Entry[1])
```

<a id="sym-6173"></a>

## PopulateClosurePhase

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 69 · method

```
PopulateClosurePhase(AutomatedTestSessionData TestReport, ITestNode TestNode, string PhaseName = "Closure", DateTime? SessionTime = null, float TimeElapseSeconds = 0)
```

AST · строки 69–105

```
71 Объявляет — var ClosurePhase = TestReport.AddPhase(PhaseName);
72 Вызывает ClosurePhase.SetTiming(SessionTime ?? DateTime.UtcNow, TimeElapseSeconds)
73 Записывает в ClosurePhase.deviceKeys значение TestReport.GetDevices().Select(D => D.key).ToHashSet()
75 Объявляет — var MainStream = ClosurePhase.GetStream();
76 Объявляет — TestResult Result = TestNode.GetTestResult();
78 Если TestNode.GetTestResult() == TestResult.Passed
80   Вызывает ClosurePhase.SetOutcome(TestPhaseOutcome.Success)
82 Иначе
82   Если TestNode.GetTestResult() == TestResult.Cancelled
84     Вызывает ClosurePhase.SetOutcome(TestPhaseOutcome.NotRun)
86   Иначе
86     Если TestNode.GetTestStatus() == TestStatus.NotStarted
88       Вызывает ClosurePhase.SetOutcome(TestPhaseOutcome.Skipped)
90     Иначе
90       Если TestNode.GetTestResult() == TestResult.Failed || TestNode.GetTestResult() == TestResult.TimedOut || TestNode.GetTestResult() == TestResult.Invalid || TestNode.GetTestResult() == TestResult.OperationalException
95         Вызывает ClosurePhase.SetOutcome(TestPhaseOutcome.Failed)
98 Если RoleReportData.ClosureEvents != null
100   Перебор — foreach (var ClosureEvent in RoleReportData.ClosureEvents)
102     Вызывает ClosurePhase.GetStream().AddEvent(ClosureEvent)
```

<a id="sym-6174"></a>

## AddDeviceToSessionReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 106 · method

```
AddDeviceToSessionReport(AutomatedTestSessionData TestReport)
```

AST · строки 106–115

```
108 Объявляет — string DeviceName = RoleReportData.TargetDevice.Platform == BuildHostPlatform.Current.Platform ? Environment.MachineName : RoleReportData.TargetDevice.Name;
109 Объявляет — string DeviceKey = RoleReportData.TargetDevice.Name.Replace(".", "-");
110 Объявляет — TestDevice ReportDevice = TestReport.AddDevice(DeviceName, DeviceKey);
111 Вызывает ReportDevice.metadata.Add("Platform", RoleReportData.Platform.ToString())
112 Вызывает ReportDevice.metadata.Add("Role", RoleReportData.RoleType)
114 Возвращает ReportDevice
```

<a id="sym-6175"></a>

## GenerateReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 120 · method

```
GenerateReport(string TestKey, ITestNode TestNode, PopulateTestPhasesReport OnPopulateTestPhases)
```

AST · строки 120–123

```
122 Возвращает GenerateReport(TestKey, TestNode, string.Empty, OnPopulateTestPhases)
```

<a id="sym-6176"></a>

## GenerateReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 128 · method

```
GenerateReport(string TestKey, ITestNode TestNode, string JsonReportPath, PopulateTestPhasesReport OnPopulateTestPhases)
```

AST · строки 128–186

```
130 Объявляет — AutomatedTestSessionData TestReport = new AutomatedTestSessionData(TestKey, TestNode.Name);
131 Вызывает TestReport.SetOutputArtifactPath(string.IsNullOrEmpty(RoleReportData.HordeArtifactsDir) ? DefaultArtifactsDir : RoleReportData.HordeArtifactsDir)
133 Объявляет — DateTime SessionTime = RoleReportData.SessionStartTime.ToUniversalTime();
134 Объявляет — float TimeElapse = (float)(DateTime.Now - RoleReportData.SessionStartTime).TotalSeconds;
135 Вызывает TestReport.SetSessionTiming(SessionTime, TimeElapse)
137 Объявляет — var InitPhase = TestReport.AddPhase("Initialization", "Initialization");
139 Если RoleReportData.InitializationEvents != null
141   Перебор — foreach (var InitEvent in RoleReportData.InitializationEvents)
143     Вызывает InitPhase.GetStream().AddEvent(InitEvent)
147 Вызывает InitPhase.SetTiming(SessionTime, 0)
149 Если TestNode.GetTestResult() == TestResult.Passed
151   Вызывает InitPhase.SetOutcome(TestPhaseOutcome.Success)
153 Иначе
153   Если TestNode.GetTestResult() == TestResult.Cancelled
155     Вызывает InitPhase.SetOutcome(TestPhaseOutcome.Interrupted)
157   Иначе
157     Если TestNode.GetTestStatus() == TestStatus.NotStarted
159       Вызывает InitPhase.SetOutcome(TestPhaseOutcome.NotRun)
162 Объявляет — var ReportDevice = AddDeviceToSessionReport(TestReport);
163 Вызывает InitPhase.deviceKeys.Add(ReportDevice.key)
165 Если !string.IsNullOrEmpty(JsonReportPath) && File.Exists(JsonReportPath)
167   Вызывает Log.Verbose("Reading json test data report from {Path}", JsonReportPath)
168   Объявляет — UnrealAutomatedTestPassResults JsonTestPassResults = UnrealAutomatedTestPassResults.LoadFromJson(JsonReportPath);
169   Вызывает TestReport.PopulateFromUnrealAutomatedTests(JsonTestPassResults, DefaultTestDataDir)
172 Если OnPopulateTestPhases != null
175   Вызывает OnPopulateTestPhases(TestReport)
176   Вызывает PopulateClosurePhase(TestReport, TestNode, "Closure", SessionTime, TimeElapse)
179 Иначе
180   Вызывает PopulateClosurePhase(TestReport, TestNode, "Main", SessionTime, TimeElapse)
183 Вызывает SetReportMetadata(TestReport)
185 Возвращает TestReport
```

<a id="sym-6177"></a>

## SubmitToHorde

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.MinimalReportGenerator.cs, строка 188 · method

```
SubmitToHorde(ITestReport Report, string ArtifactName, string HordeTestDataPath, string HordeTestDataKey)
```

AST · строки 188–199

```
191 Объявляет — string FileName = FileUtils.SanitizeFilename(ArtifactName);
192 Объявляет — string HordeTestDataFilePath = Path.Combine( string.IsNullOrEmpty(HordeTestDataPath) ? DefaultTestDataDir : HordeTestDataPath, FileName + ".TestData.json" );
196 Объявляет — TestDataCollection HordeTestDataCollection = new TestDataCollection();
197 Вызывает HordeTestDataCollection.AddNewTestReport(Report, HordeTestDataKey)
198 Вызывает HordeTestDataCollection.WriteToJson(HordeTestDataFilePath, !AutomationTool.Automation.IsBuildMachine)
```

<a id="sym-6178"></a>

## MakeLongPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 16 · method

```
MakeLongPath(string InPath)
```

AST · строки 16–24

```
18 Объявляет — string LongPathPrefix = @"\\?\";
19 Если !InPath.StartsWith(LongPathPrefix)
21   Записывает в InPath значение LongPathPrefix + InPath
23 Возвращает InPath
```

<a id="sym-6179"></a>

## CombineLongPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 31 · method

```
CombineLongPath(params string[] Paths)
```

AST · строки 31–34

```
33 Возвращает MakeLongPath(Path.Combine(Paths))
```

<a id="sym-6180"></a>

## FindRelevantPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 42 · method

```
FindRelevantPath(string BasePath, params string[] PathNodes)
```

AST · строки 42–51

```
44 Объявляет — string[] TotalPathNodes = new string[PathNodes.Length + 1];
45 Записывает в TotalPathNodes[0] значение BasePath
46 Цикл — for (int i = 0; i < PathNodes.Length; i++)
48   Записывает в TotalPathNodes[i + 1] значение PathNodes[i]
50 Возвращает FindRelevantPath(TotalPathNodes)
```

<a id="sym-6181"></a>

## FindRelevantPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 58 · method

```
FindRelevantPath(params string[] PathNodes)
```

AST · строки 58–100

```
60 Если PathNodes.Length < 2
62   Вызывает Gauntlet.Log.Warning("This function requires two or more directory names (path nodes) to search for a path.")
63   Возвращает string.Empty
66 Если !Directory.Exists(PathNodes[0])
68   Вызывает Gauntlet.Log.Warning("The first parameter in this function must be an existing directory path.")
69   Возвращает string.Empty
72 Объявляет — List<string> FoundPathNodes = new List<string>() { PathNodes[0] };
73 Объявляет — string FoundPath = PathNodes[0];
75 Цикл — for (int NodeIndex = 1; NodeIndex < PathNodes.Length; NodeIndex++)
78   Если NodeIndex == PathNodes.Length - 1 && Path.HasExtension(PathNodes[NodeIndex])
80     Вызывает FoundPathNodes.Add(PathNodes[NodeIndex])
81     Записывает в FoundPath значение Path.Combine(FoundPathNodes.ToArray())
82     Выходит из ближайшего цикла или switch — break;
85   Объявляет — string FoundSubdirectory = FindRelevantSubdirectory(FoundPath, PathNodes[NodeIndex]);
87   Если string.IsNullOrEmpty(FoundSubdirectory)
89     Вызывает Gauntlet.Log.Info("Could not find complete relevant path. One or more path nodes could not be found among: " + string.Join(" \\ ", PathNodes))
90     Вызывает Gauntlet.Log.Info("Partially found relevant path: " + FoundPath)
91     Возвращает string.Empty
94   Записывает в FoundSubdirectory значение Path.GetRelativePath(FoundPath, FoundSubdirectory)
95   Вызывает FoundPathNodes.Add(FoundSubdirectory)
96   Записывает в FoundPath значение Path.Combine(FoundPathNodes.ToArray())
99 Возвращает FoundPath
```

<a id="sym-6182"></a>

## FindRelevantSubdirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 102 · method

```
FindRelevantSubdirectory(string ParentDirectoryPath, string SubdirectoryName, bool bSearchWideFirst = true)
```

AST · строки 102–160

```
104 Защищённый блок — try
106   Объявляет — string RelevantSubdirectory = MatchChildDirectory(ParentDirectoryPath, SubdirectoryName);
107   Если string.IsNullOrEmpty(RelevantSubdirectory)
109     Объявляет — string[] Subdirectories = Directory.GetDirectories(ParentDirectoryPath);
112     Если bSearchWideFirst
114       Вызывает Gauntlet.Log.Info("Did not find child directory named \"{0}\" within {1}. Searching next level down.", SubdirectoryName, ParentDirectoryPath)
116       Перебор — foreach (string Subdirectory in Subdirectories)
118         Если string.IsNullOrEmpty(RelevantSubdirectory)
120           Записывает в RelevantSubdirectory значение MatchChildDirectory(Subdirectory, SubdirectoryName)
123         Иначе
124           Объявляет — string AdditionalRelevantSubdirectory = MatchChildDirectory(Subdirectory, SubdirectoryName);
125           Если !string.IsNullOrEmpty(AdditionalRelevantSubdirectory)
127             Вызывает Gauntlet.Log.Info("Found additional match for \"{0}\" within {1}! Ignoring this match ({2}) in favor of {3}", SubdirectoryName, ParentDirectoryPath, AdditionalRelevantSubdirectory, RelevantSubdirectory)
133       Если !string.IsNullOrEmpty(RelevantSubdirectory)
135         Возвращает RelevantSubdirectory
138       Вызывает Gauntlet.Log.Info("Did not find child directory named \"{0}\" one level below {1}. Searching recursively through all subdirectories.", SubdirectoryName, ParentDirectoryPath)
142     Перебор — foreach (string Subdirectory in Subdirectories)
144       Объявляет — string FoundDirectory = FindRelevantSubdirectory(Subdirectory, SubdirectoryName, false);
145       Если !string.IsNullOrEmpty(FoundDirectory)
148         Возвращает FoundDirectory
153   Возвращает RelevantSubdirectory
155   Обработчик исключения — catch (Exception Ex)
157     Вызывает Gauntlet.Log.Error(Ex.ToString())
158     Возвращает string.Empty
```

<a id="sym-6183"></a>

## MatchChildDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.PathUtils.cs, строка 162 · method

```
MatchChildDirectory(string ParentDirectoryPath, string ChildDirectoryName)
```

AST · строки 162–195

```
164 Защищённый блок — try
166   Объявляет — string[] Subdirectories = Directory.GetDirectories(ParentDirectoryPath);
167   Объявляет — string[] MatchingDirectories = Subdirectories.Where(directory => new DirectoryInfo(directory).Name.Equals(ChildDirectoryName, StringComparison.InvariantCultureIgnoreCase)).ToArray();
170   Если MatchingDirectories.Any()
172     Если MatchingDirectories.Count() > 1
175       Записывает в MatchingDirectories значение MatchingDirectories.Where(directory => new DirectoryInfo(directory).Name.Equals(ChildDirectoryName, StringComparison.InvariantCulture)).ToArray()
178       Если MatchingDirectories.Count() != 1
180         Вызывает Gauntlet.Log.Warning("Target directory name \"{0}\" is ambiguously capitalized for a match within directory {1}", ChildDirectoryName, ParentDirectoryPath)
181         Возвращает string.Empty
185     Возвращает MatchingDirectories.First()
188   Обработчик исключения — catch (Exception Ex)
190     Вызывает Gauntlet.Log.Error(Ex.ToString())
191     Возвращает string.Empty
194 Возвращает string.Empty
```

<a id="sym-6184"></a>

## ReportGenUtils

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 35 · method

```
ReportGenUtils()
```

Границы Ctags · строки 35–62

```
37 Если BuildHostPlatform.Current.Platform.IsInGroup("Windows")
39   Записывает в DotnetPathLocation значение "dotnet.exe"
40   Записывает в BasePythonLocation значение @"Engine\Binaries\ThirdParty\Python3\Win64\python.exe"
43 Иначе
44   Записывает в BasePythonLocation значение @"Engine/Binaries/ThirdParty/Python3/Mac/bin/python3"
46   Если CommandUtils.IsBuildMachine
48     Записывает в DotnetPathLocation значение "/usr/local/bin/dotnet"
49     Завершает вызов без значения
52   Иначе
53     Записывает в BasePythonLocation значение @"Engine/Binaries/ThirdParty/Python3/Mac/bin/python3"
56 Записывает в DotnetPathLocation значение UnrealBuildBase.Unreal.DotnetPath.FullName
58 Если string.IsNullOrEmpty(DotnetPathLocation)
60   Вызывает Log.Verbose("Could not locate dotnet directory from PATH! Running ReportGenUtils commands with .net dlls will throw exceptions.")
```

<a id="sym-6185"></a>

## RunPerfReportTool

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 64 · method

```
RunPerfReportTool(string Args, string ReportXmlBaseDir)
```

AST · строки 64–69

```
66 Объявляет — string PerfReportToolPath = GetCsvToolPath("PerfReportTool");
67 Объявляет — string AllArgs = Args + " -reportxmlbasedir " + Quotify(ReportXmlBaseDir);
68 Возвращает ReportGenUtils.RunCommandlineTool(PerfReportToolPath, AllArgs)
```

<a id="sym-6186"></a>

## DirCopy

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 71 · method

```
DirCopy(string SourceDir, string TargetDir, bool bSkipExisting = false, string SearchPattern = "*.*")
```

AST · строки 71–92

```
73 Вызывает Log.Info(string.Format("Copying Directory {0} to {1}", SourceDir, TargetDir))
74 Перебор — foreach (string dirPath in Directory.GetDirectories(SourceDir, "*", SearchOption.AllDirectories))
76   Вызывает Directory.CreateDirectory(dirPath.Replace(SourceDir, TargetDir))
80 Перебор — foreach (string newPath in Directory.GetFiles(SourceDir, SearchPattern, SearchOption.AllDirectories))
82   Объявляет — string DestFilename = newPath.Replace(SourceDir, TargetDir);
83   Если bSkipExisting && File.Exists(DestFilename)
85     Вызывает Log.Info("File " + DestFilename + " already exists. Skipping!")
88   Иначе
89     Вызывает File.Copy(newPath, DestFilename, true)
```

<a id="sym-6187"></a>

## GetCsvToolPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 94 · method

```
GetCsvToolPath(string ToolName)
```

AST · строки 94–98

```
96 Объявляет — string Extension = BuildHostPlatform.Current.Platform.IsInGroup(UnrealPlatformGroup.Microsoft) ? ".exe" : ".dll";
97 Возвращает Path.Combine(CommandUtils.CmdEnv.LocalRoot, "Engine", "Binaries", "DotNET", "CsvTools", ToolName) + Extension
```

<a id="sym-6188"></a>

## RunPythonScript

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 100 · method

```
RunPythonScript(string ScriptPath, string Args)
```

AST · строки 100–109

```
102 Объявляет — Process NewProcess = RunPythonScriptAsync(ScriptPath, Args);
103 Вызывает NewProcess.WaitForExit()
104 Если NewProcess.ExitCode != 0
106   Вызывает Log.Error("Python script " + ScriptPath + " exited with error code " + NewProcess.ExitCode)
108 Возвращает NewProcess.ExitCode
```

<a id="sym-6189"></a>

## RunPythonScriptAsync

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 111 · method

```
RunPythonScriptAsync(string ScriptPath, string Args, bool bRedirectStdOut = false)
```

AST · строки 111–128

```
114 Если PythonExecutable == null
116   Если File.Exists(Path.Combine(CommandUtils.CmdEnv.LocalRoot, BasePythonLocation))
118     Вызывает Log.Info("Running Python from branch at" + Path.Combine(CommandUtils.CmdEnv.LocalRoot, BasePythonLocation))
119     Записывает в PythonExecutable значение Path.Combine(CommandUtils.CmdEnv.LocalRoot, BasePythonLocation)
122   Иначе
123     Вызывает Log.Info("Unable to find python at " + Path.Combine(CommandUtils.CmdEnv.LocalRoot, BasePythonLocation) + " - using path instead")
124     Записывает в PythonExecutable значение "python.exe"
127 Возвращает RunCommandlineToolAsync(PythonExecutable, ScriptPath + " " + Args, bRedirectStdOut)
```

<a id="sym-6190"></a>

## RunCommandlineTool

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 130 · method

```
RunCommandlineTool(string ToolPath, string Args)
```

AST · строки 130–139

```
132 Объявляет — Process ToolProcess = RunCommandlineToolAsync(ToolPath, Args, false);
133 Вызывает ToolProcess.WaitForExit()
134 Если ToolProcess.ExitCode != 0
136   Вызывает Log.Error(ToolPath + " exited with error code " + ToolProcess.ExitCode)
138 Возвращает ToolProcess.ExitCode
```

<a id="sym-6191"></a>

## RunCommandlineToolAsync

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 141 · method

```
RunCommandlineToolAsync(string ToolPath, string Args, bool bRedirectStdOut = false)
```

AST · строки 141–165

```
143 Объявляет — Process ToolProcess = new Process();
144 Если ToolPath.EndsWith(".dll")
146   Если string.IsNullOrEmpty(DotnetPathLocation)
148     Выбрасывает исключение — throw new AutomationException("Could not locate a dotnet executable in your PATH. Ensure it has been added to your environment variables.");
150   Записывает в ToolProcess.StartInfo.FileName значение DotnetPathLocation
151   Записывает в ToolProcess.StartInfo.Arguments значение ToolPath + ' ' + Args
154 Иначе
155   Записывает в ToolProcess.StartInfo.FileName значение ToolPath
156   Записывает в ToolProcess.StartInfo.Arguments значение Args
159 Записывает в ToolProcess.StartInfo.RedirectStandardOutput значение bRedirectStdOut
160 Записывает в ToolProcess.StartInfo.UseShellExecute значение false
162 Вызывает Log.Info("Running " + ToolProcess.StartInfo.FileName + " with args:\n" + ToolProcess.StartInfo.Arguments)
163 Вызывает ToolProcess.Start()
164 Возвращает ToolProcess
```

<a id="sym-6192"></a>

## ConvertCsvsToBinary

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 172 · method

```
ConvertCsvsToBinary(string CsvDirectory)
```

AST · строки 172–175

```
174 Возвращает ConvertCsvsToBinary(Directory.GetFiles(CsvDirectory, "*.csv", SearchOption.TopDirectoryOnly))
```

<a id="sym-6193"></a>

## ConvertCsvsToBinary

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 182 · method

```
ConvertCsvsToBinary(IEnumerable<string> CsvFilePaths)
```

AST · строки 182–221

```
184 Объявляет — List<FileInfo> ConvertedPaths = new List<FileInfo>();
185 Объявляет — string CsvConvertPath = GetCsvToolPath("CsvConvert");
187 Перебор — foreach (string CsvFilename in CsvFilePaths)
190   Если !File.Exists(CsvFilename) || ReadCsvMetadata(CsvFilename) == null
192     Вызывает Log.Info($"Skipping {CsvFilename} for binary conversion as it's missing metadata or doesn't exist on disk.")
193     Переходит к следующей итерации — continue;
196   Объявляет — string BinFilename = CsvFilename + ".bin";
197   Вызывает Log.Info("Converting CSV " + CsvFilename + " to binary")
198   Объявляет — int ExitCode = RunCommandlineTool(CsvConvertPath, " -in " + Quotify(CsvFilename) + " -out " + Quotify(BinFilename) + " -outFormat bin" + " -binCompress 2" + " -verify");
204   Если ExitCode != 0
206     Вызывает Log.Warning("Failed to convert csv " + CsvFilename + " to binary!")
208     Если File.Exists(BinFilename)
210       Вызывает File.Delete(BinFilename)
214   Иначе
216     Вызывает File.Delete(CsvFilename)
217     Вызывает ConvertedPaths.Add(new FileInfo(BinFilename))
220 Возвращает ConvertedPaths
```

<a id="sym-6194"></a>

## ConvertCsvsToBinary

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 228 · method

```
ConvertCsvsToBinary(IEnumerable<FileInfo> CsvFiles)
```

AST · строки 228–231

```
230 Возвращает ConvertCsvsToBinary(CsvFiles.Select(file => file.FullName))
```

<a id="sym-6195"></a>

## CollectAndConvertCsvFilesToBinary

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 240 · method

```
CollectAndConvertCsvFilesToBinary(string DirectoryPath, SearchOption Search = SearchOption.AllDirectories)
```

AST · строки 240–243

```
242 Возвращает ConvertCsvsToBinary(CollectValidCsvFiles(DirectoryPath, Search))
```

<a id="sym-6196"></a>

## CollectValidCsvFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 251 · method

```
CollectValidCsvFiles(string DirectoryPath, SearchOption Search = SearchOption.AllDirectories)
```

AST · строки 251–257

```
253 Объявляет — DirectoryInfo CSVDirectory = new DirectoryInfo(DirectoryPath);
254 Возвращает CSVDirectory.GetFiles("*.csv", Search) .Where(CsvFile => ReadCsvMetadata(CsvFile.FullName) != null) .ToList()
```

<a id="sym-6197"></a>

## CreatePerfReportServerImporter

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 268 · method

```
CreatePerfReportServerImporter(string DataSourceName, string BuildName, bool bIsBuildMachine, string ImportDirOverride = null, Dictionary<string, dynamic> CommonDataSourceFields = null)
```

AST · строки 268–287

```
270 Объявляет — Type ImporterType = Type.GetType("Gauntlet.PerfReportServerImporter", false);
271 Если ImporterType == null
273   Вызывает Log.Info("Couldn't find Gauntlet.PerfReportServerImporter in the assembly, skipping creation.")
274   Возвращает null
277 Объявляет — var ConstructorArgs = new object[] { DataSourceName, BuildName, CommonDataSourceFields, bIsBuildMachine, ImportDirOverride };
286 Возвращает Activator.CreateInstance(ImporterType, ConstructorArgs) as ICsvImporter
```

<a id="sym-6198"></a>

## IsTestingPreflightBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 294 · method

```
IsTestingPreflightBuild(string BuildName)
```

AST · строки 294–297

```
296 Возвращает BuildName.ToLower().Contains("-pf-")
```

<a id="sym-6199"></a>

## OrderFilenamesByDate

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 299 · method

```
OrderFilenamesByDate(string FilePrefix, string SearchPattern, string Dir)
```

AST · строки 299–310

```
301 Объявляет — FileInfo[] FilesOrdered = new DirectoryInfo(Dir).GetFiles(SearchPattern).OrderBy(f => f.CreationTime).ToArray();
303 Объявляет — int FileIndex = 1;
304 Перебор — foreach (FileInfo Info in FilesOrdered)
306   Объявляет — string NewFilename = Path.Combine(Dir, FilePrefix + "_" + FileIndex.ToString("D2") + Info.Extension);
307   Вызывает System.IO.File.Move(Info.FullName, NewFilename)
308   Операция — FileIndex++
```

<a id="sym-6200"></a>

## ReadCsvMetadataFromDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 313 · method

```
ReadCsvMetadataFromDirectory(string CsvDirectoryPath, bool bRecurse = false, string SearchPattern = null)
```

AST · строки 313–337

```
315 Объявляет — Dictionary<string, string> Metadata = null;
316 Объявляет — DirectoryInfo DirInfo = new DirectoryInfo(CsvDirectoryPath);
317 Объявляет — SearchOption SearchOption = bRecurse ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly;
318 Объявляет — List<FileInfo> Files;
319 Если SearchPattern != null
321   Записывает в Files значение DirInfo.GetFiles(SearchPattern, SearchOption).ToList()
324 Иначе
325   Записывает в Files значение DirInfo.GetFiles("*.csv", SearchOption).ToList()
326   Вызывает Files.AddRange(DirInfo.GetFiles("*.csv.bin", SearchOption))
328 Перебор — foreach (FileInfo File in Files)
330   Записывает в Metadata значение ReadCsvMetadata(File.FullName, false)
331   Если Metadata != null
333     Выходит из ближайшего цикла или switch — break;
336 Возвращает Metadata
```

<a id="sym-6201"></a>

## ReadCsvMetadata

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 340 · method

```
ReadCsvMetadata(string CsvFilename, bool bDoLogging = true)
```

AST · строки 340–368

```
342 Если bDoLogging
344   Вызывает Log.Info("Reading metadata from CSV: " + CsvFilename)
346 Объявляет — Dictionary<string, string> DictOut = null;
347 Объявляет — Process CsvInfoProcess = RunCommandlineToolAsync(ReportGenUtils.GetCsvToolPath("CsvInfo"), Quotify(CsvFilename), true);
348 Цикл с условием — while (!CsvInfoProcess.StandardOutput.EndOfStream)
350   Объявляет — string Line = CsvInfoProcess.StandardOutput.ReadLine();
351   Если DictOut != null
353     Объявляет — int Idx = Line.IndexOf(":");
354     Если Idx != -1
356       Объявляет — string Key = Line.Substring(0, Idx).Trim();
357       Объявляет — string Value = Line.Substring(Idx + 1).Trim();
358       Вызывает DictOut.Add(Key, Value)
361   Если Line == "Metadata:"
363     Записывает в DictOut значение new Dictionary<string, string>()
366 Вызывает CsvInfoProcess.WaitForExit()
367 Возвращает DictOut
```

<a id="sym-6202"></a>

## ReadCsvMetadataValue

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 370 · method

```
ReadCsvMetadataValue(string CsvFilename, string Key)
```

AST · строки 370–381

```
372 Объявляет — Dictionary<string, string> Dict = ReadCsvMetadata(CsvFilename);
373 Если Dict != null
375   Если Dict.TryGetValue(Key.ToLower(), out string ValueOut)
377     Возвращает ValueOut
380 Возвращает null
```

<a id="sym-6203"></a>

## Quotify

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 383 · method

```
Quotify(string inStr)
```

AST · строки 383–386

```
385 Возвращает "\"" + inStr + "\""
```

<a id="sym-6204"></a>

## BuildVersionValidationCheck

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 388 · method

```
BuildVersionValidationCheck(string InBuildVersion, string CsvDirectory, string SearchPattern = null)
```

AST · строки 388–392

```
390 Объявляет — Dictionary<string, string> Metadata = ReadCsvMetadataFromDirectory(CsvDirectory, false, SearchPattern);
391 Возвращает BuildVersionValidationCheck(InBuildVersion, Metadata)
```

<a id="sym-6205"></a>

## BuildVersionValidationCheckForCsv

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 394 · method

```
BuildVersionValidationCheckForCsv(string InBuildVersion, string CsvFilename)
```

AST · строки 394–398

```
396 Объявляет — Dictionary<string, string> Metadata = ReadCsvMetadata(CsvFilename);
397 Возвращает BuildVersionValidationCheck(InBuildVersion, Metadata)
```

<a id="sym-6206"></a>

## GetMetadataQueryForLastNDays

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 400 · method

```
GetMetadataQueryForLastNDays(int DurationInDays)
```

AST · строки 400–405

```
402 Объявляет — long CurrentTimestamp = DateTimeOffset.Now.ToUnixTimeSeconds();
403 Объявляет — long StartTimestamp = CurrentTimestamp - (long)DurationInDays * 60 * 60 * 24;
404 Возвращает "starttimestamp>=" + StartTimestamp.ToString()
```

<a id="sym-6207"></a>

## BuildVersionValidationCheck

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 407 · method

```
BuildVersionValidationCheck(string InBuildVersion, Dictionary<string, string> CsvMetadata)
```

AST · строки 407–423

```
409 Вызывает Gauntlet.Log.Info("Validating build version against CSV metadata")
410 Если CsvMetadata == null || !CsvMetadata.ContainsKey("buildversion")
412   Вызывает Gauntlet.Log.Error("No valid CSV metadata found!")
413   Возвращает false
416 Если InBuildVersion.Contains(CsvMetadata["buildversion"], StringComparison.OrdinalIgnoreCase)
418   Вызывает Gauntlet.Log.Info("Test build version matches CSV metadata: " + InBuildVersion)
419   Возвращает true
421 Вызывает Gauntlet.Log.Error("Test build version (" + InBuildVersion + ") doesn't match CSV metadata (" + CsvMetadata["buildversion"] + "). Gauntlet likely failed to deploy the build correctly. Please report to automation team")
422 Возвращает false
```

<a id="sym-6208"></a>

## OverwriteBuildVersionForCsvs

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 426 · method

```
OverwriteBuildVersionForCsvs(string CsvDirectory, string BuildVersion)
```

AST · строки 426–444

```
428 Объявляет — string CsvConvertPath = ReportGenUtils.GetCsvToolPath("CsvConvert");
429 Объявляет — DirectoryInfo DirInfo = new DirectoryInfo(CsvDirectory);
430 Объявляет — List<FileInfo> Files = DirInfo.GetFiles("*.csv", SearchOption.TopDirectoryOnly).ToList();
431 Вызывает Files.AddRange(DirInfo.GetFiles("*.csv.bin", SearchOption.TopDirectoryOnly))
432 Перебор — foreach (FileInfo File in Files)
434   Объявляет — int ExitCode = ReportGenUtils.RunCommandlineTool(CsvConvertPath, " -in " + Quotify(File.FullName) + " -setMetadata buildversion=" + BuildVersion + " -inplace");
439   Если ExitCode != 0
441     Выбрасывает исключение — throw new AutomationException("Setting metadata failed for file " + Quotify(File.FullName) + ". CsvConvert exitcode: " + ExitCode);
```

<a id="sym-6209"></a>

## GetSummaryTableData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ReportGenUtils.cs, строка 447 · method

```
GetSummaryTableData(List<FileReference> CsvFiles, out List<SummaryTableData> SummaryTables, out string Error)
```

AST · строки 447–526

```
449 Записывает в Error значение string.Empty
450 Записывает в SummaryTables значение new List<SummaryTableData>()
452 Если CsvFiles?.Count == 0
454   Записывает в Error значение "Could not get summary table data for an empty or null list of csv files"
455   Возвращает false
459 Объявляет — string PrtResultDirectory = Path.Combine(Globals.TempDir, "PrtResults");
460 Объявляет — string SummaryTableJson = Path.Combine(PrtResultDirectory, "SummaryTable.json");
461 Защищённый блок — try
463   Если CommandUtils.DirectoryExists(PrtResultDirectory)
465     Вызывает CommandUtils.DeleteDirectory(PrtResultDirectory)
467   Вызывает CommandUtils.CreateDirectory(PrtResultDirectory)
469   Обработчик исключения — catch (Exception Ex)
471     Записывает в Error значение $"Encountered an {Ex.GetType().Name} while trying to clean temp PRT directory: {Ex.Message}"
472     Возвращает false
476 Объявляет — string ReportToolCmdLine = string.Format("-csvdir {0} -o {1} -summaryTableToJson {2}", CsvFiles[0].Directory.FullName, PrtResultDirectory, SummaryTableJson);
477 Объявляет — int PrtExitCode = RunCommandlineTool(GetCsvToolPath("PerfReportTool"), ReportToolCmdLine);
478 Если PrtExitCode != 0
480   Записывает в Error значение "PerfReportTool exited with code {PrtExitCode}. See above for details"
481   Возвращает false
484 Перебор — foreach (FileReference CsvFile in CsvFiles)
486   Объявляет — string CsvId = ReadCsvMetadataValue(CsvFile.FullName, "csvid");
487   Если string.IsNullOrEmpty(CsvId)
489     Записывает в Error значение string.Format("Failed to locate CsvId for {0}", CsvFile.FullName)
490     Возвращает false
493   Объявляет — string DeviceProfile = ReadCsvMetadataValue(CsvFile.FullName, "deviceprofile");
494   Если string.IsNullOrEmpty(DeviceProfile)
496     Записывает в Error значение string.Format("Failed to locate CsvId for {0}", CsvFile.FullName)
497     Возвращает false
500   Защищённый блок — try
502     Объявляет — JsonDocument CsvJson = JsonDocument.Parse(File.ReadAllText(SummaryTableJson), new JsonDocumentOptions { AllowTrailingCommas = true });
503     Объявляет — JsonElement IdElement = CsvJson.RootElement.GetProperty(CsvId);
505     Объявляет — SummaryTableData SummaryTable = new SummaryTableData() { CsvId = CsvId, DeviceProfile = DeviceProfile, CsvStatAverage = IdElement.GetProperty("CsvStatAverage").Deserialize<Dictionary<string, double>>(), CsvMetadata = IdElement.GetProperty("CsvMetadata").Deserialize<Dictionary<string, JsonElement>>().ToDictionary(KVP => KVP.Key, KVP => KVP.Value.ToString()), SummaryTableMetric = IdElement.GetProperty("SummaryTableMetric").Deserialize<Dictionary<string, double>>(), ToolMetadata = IdElement.GetProperty("ToolMetadata").Deserialize<Dictionary<string, JsonElement>>().ToDictionary(KVP => KVP.Key, KVP => KVP.Value.ToString()) };
516     Вызывает SummaryTables.Add(SummaryTable)
518     Обработчик исключения — catch (Exception Ex)
520       Записывает в Error значение $"Failed to parse {CsvFile.FullName} for relevant summary table information. {Ex.Message}"
521       Возвращает false
525 Возвращает true
```

<a id="sym-6210"></a>

## ScreenshotComparisonResult

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 40 · method

```
ScreenshotComparisonResult( ScreenshotComparisonStatus InStatus, double InSimilarityPercent = 0, int InDifferentPixels = 0, int InTotalPixels = 0, string InActualPath = null, string InExpectedPath = null, string InErrorMessage = null)
```

Границы Ctags · строки 40–56

```
49 Записывает в Status значение InStatus
50 Записывает в SimilarityPercent значение InSimilarityPercent
51 Записывает в DifferentPixels значение InDifferentPixels
52 Записывает в TotalPixels значение InTotalPixels
53 Записывает в ActualPath значение InActualPath
54 Записывает в ExpectedPath значение InExpectedPath
55 Записывает в ErrorMessage значение InErrorMessage
```

<a id="sym-6211"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 58 · method

```
ToString()
```

AST · строки 58–73

```
60 Выбор ветви — switch (Status)
61   Операция — { case ScreenshotComparisonStatus.Match: return string.Format("MATCH: {0:F2}% similar", SimilarityPercent); case ScreenshotComparisonStatus.NoMatch: return string.Format("NO MATCH: {0:F2}% similar, {1} different pixels", SimilarityPercent, DifferentPixels); case ScreenshotComparisonStatus.GroundTruthMissing: return string.Format("GROUND TRUTH MISSING: Candidate saved to {0}", ActualPath); case ScreenshotComparisonStatus.Error: return string.Format("ERROR: {0}", ErrorMessage); default: return Status.ToString(); }
```

<a id="sym-6212"></a>

## Match

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 75 · method

```
Match( double InSimilarity, int InTotal, string InActualPath, string InExpectedPath)
```

AST · строки 75–85

```
78 Возвращает new ScreenshotComparisonResult( ScreenshotComparisonStatus.Match, InSimilarity, 0, InTotal, InActualPath, InExpectedPath)
```

<a id="sym-6213"></a>

## NoMatch

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 87 · method

```
NoMatch( double InSimilarity, int InDifferent, int InTotal, string InActualPath, string InExpectedPath)
```

AST · строки 87–98

```
91 Возвращает new ScreenshotComparisonResult( ScreenshotComparisonStatus.NoMatch, InSimilarity, InDifferent, InTotal, InActualPath, InExpectedPath)
```

<a id="sym-6214"></a>

## GroundTruthMissing

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 100 · method

```
GroundTruthMissing( string InCandidatePath, string InExpectedGroundTruthPath)
```

AST · строки 100–107

```
103 Возвращает new ScreenshotComparisonResult( ScreenshotComparisonStatus.GroundTruthMissing, InActualPath: InCandidatePath, InExpectedPath: InExpectedGroundTruthPath)
```

<a id="sym-6215"></a>

## Error

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 109 · method

```
Error(string InMessage)
```

AST · строки 109–114

```
111 Возвращает new ScreenshotComparisonResult( ScreenshotComparisonStatus.Error, InErrorMessage: InMessage)
```

<a id="sym-6216"></a>

## Compare

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 122 · method

```
Compare( string InActualPath, string InExpectedPath, ScreenshotComparisonOptions InOptions = null)
```

AST · строки 122–143

```
127 Записывает в InOptions значение InOptions ?? ScreenshotComparisonOptions.Default
129 Вызывает Log.Verbose("ScreenshotCompare: Actual={0}, Expected={1}", InActualPath, InExpectedPath)
131 Защищённый блок — try
133   Объявляет — RawImage ActualImage = PngReader.Read(InActualPath);
134   Объявляет — RawImage ExpectedImage = PngReader.Read(InExpectedPath);
136   Возвращает ComparePixels(ActualImage, ExpectedImage, InActualPath, InExpectedPath, InOptions)
138   Обработчик исключения — catch (Exception Ex)
140     Вызывает Log.Error("ScreenshotCompare: Comparison failed: {0}", Ex.Message)
141     Возвращает ScreenshotComparisonResult.Error(Ex.Message)
```

<a id="sym-6217"></a>

## ComparePixels

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 145 · method

```
ComparePixels( RawImage InActual, RawImage InExpected, string InActualPath, string InExpectedPath, ScreenshotComparisonOptions InOptions)
```

AST · строки 145–188

```
152 Если InActual.Width != InExpected.Width || InActual.Height != InExpected.Height
154   Вызывает Log.Verbose("ScreenshotCompare: Size mismatch (Actual={0}x{1}, Expected={2}x{3}). Resizing actual to match.", InActual.Width, InActual.Height, InExpected.Width, InExpected.Height)
156   Записывает в InActual значение InActual.Resize(InExpected.Width, InExpected.Height)
159 Объявляет — int Width = InExpected.Width;
160 Объявляет — int Height = InExpected.Height;
161 Объявляет — int TotalPixels = Width * Height;
162 Объявляет — int DifferentPixels = 0;
164 Цикл — for (int Y = 0; Y < Height; Y++)
166   Цикл — for (int X = 0; X < Width; X++)
168     Объявляет — Pixel ActualPixel = InActual.GetPixel(X, Y);
169     Объявляет — Pixel ExpectedPixel = InExpected.GetPixel(X, Y);
171     Если !AreColorsWithinTolerance(ActualPixel, ExpectedPixel, InOptions.ColorTolerance)
173       Операция — DifferentPixels++
178 Объявляет — double Similarity = (1.0 - (double)DifferentPixels / TotalPixels) * 100;
179 Объявляет — bool bIsMatch = Similarity >= InOptions.Threshold;
181 Вызывает Log.Info("ScreenshotCompare: {0:F2}% similar ({1} different pixels out of {2}), Match={3}", Similarity, DifferentPixels, TotalPixels, bIsMatch)
184 Возвращает bIsMatch ? ScreenshotComparisonResult.Match(Similarity, TotalPixels, InActualPath, InExpectedPath) : ScreenshotComparisonResult.NoMatch( Similarity, DifferentPixels, TotalPixels, InActualPath, InExpectedPath)
```

<a id="sym-6218"></a>

## AreColorsWithinTolerance

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 190 · method

```
AreColorsWithinTolerance(Pixel InA, Pixel InB, int InTolerance)
```

AST · строки 190–196

```
192 Возвращает Math.Abs(InA.R - InB.R) <= InTolerance && Math.Abs(InA.G - InB.G) <= InTolerance && Math.Abs(InA.B - InB.B) <= InTolerance && Math.Abs(InA.A - InB.A) <= InTolerance
```

<a id="sym-6219"></a>

## Read

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 206 · method

```
Read(string InPath)
```

AST · строки 206–210

```
208 Объявляет — byte[] FileBytes = File.ReadAllBytes(InPath);
209 Возвращает Parse(FileBytes)
```

<a id="sym-6220"></a>

## Parse

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 212 · method

```
Parse(byte[] InData)
```

AST · строки 212–261

```
214 Цикл — for (int i = 0; i < 8; i++)
216   Если InData[i] != PngSignature[i]
218     Выбрасывает исключение — throw new InvalidDataException("Not a valid PNG file");
222 Объявляет — int Width = 0, Height = 0;
223 Объявляет — int BitDepth = 0, ColorType = 0;
224 Объявляет — using var CompressedData = new MemoryStream();
226 Объявляет — int Offset = 8;
227 Цикл с условием — while (Offset < InData.Length)
229   Объявляет — int ChunkLength = ReadInt32BigEndian(InData, Offset);
230   Объявляет — string ChunkType = System.Text.Encoding.ASCII.GetString(InData, Offset + 4, 4);
232   Если ChunkType == "IHDR"
234     Записывает в Width значение ReadInt32BigEndian(InData, Offset + 8)
235     Записывает в Height значение ReadInt32BigEndian(InData, Offset + 12)
236     Записывает в BitDepth значение InData[Offset + 16]
237     Записывает в ColorType значение InData[Offset + 17]
239   Иначе
239     Если ChunkType == "IDAT"
241       Вызывает CompressedData.Write(InData, Offset + 8, ChunkLength)
243     Иначе
243       Если ChunkType == "IEND"
245         Выходит из ближайшего цикла или switch — break;
248   Обновляет Offset операцией += с 12 + ChunkLength
251 Записывает в CompressedData.Position значение 2
252 Объявляет — byte[] Pixels;
253 Область использования — using (var Deflate = new DeflateStream(CompressedData, CompressionMode.Decompress))
254   Область использования — using (var Output = new MemoryStream())
256     Вызывает Deflate.CopyTo(Output)
257     Записывает в Pixels значение Output.ToArray()
260 Возвращает new RawImage(Width, Height, Pixels, ColorType)
```

<a id="sym-6221"></a>

## ReadInt32BigEndian

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 263 · method

```
ReadInt32BigEndian(byte[] InData, int InOffset)
```

AST · строки 263–267

```
265 Возвращает (InData[InOffset] << 24) | (InData[InOffset + 1] << 16) | (InData[InOffset + 2] << 8) | InData[InOffset + 3]
```

<a id="sym-6222"></a>

## RawImage

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 278 · method

```
RawImage(int InWidth, int InHeight, byte[] InPixels, int InColorType)
```

Границы Ctags · строки 278–295

```
280 Записывает в Width значение InWidth
281 Записывает в Height значение InHeight
282 Записывает в Pixels значение InPixels
284 Записывает в BytesPerPixel значение InColorType switch { 0 => 1, // Grayscale 2 => 3, // RGB 3 => 1, // Indexed 4 => 2, // Grayscale + Alpha 6 => 4, // RGBA _ => 4 }
294 Записывает в Stride значение 1 + (InWidth * BytesPerPixel)
```

<a id="sym-6223"></a>

## GetPixel

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 297 · method

```
GetPixel(int InX, int InY)
```

AST · строки 297–317

```
299 Объявляет — int RowStart = InY * Stride + 1;
300 Объявляет — int PixelStart = RowStart + (InX * BytesPerPixel);
302 Если PixelStart + BytesPerPixel > Pixels.Length
304   Возвращает new Pixel(0, 0, 0, 0)
307 Возвращает BytesPerPixel switch { 4 => new Pixel(Pixels[PixelStart], Pixels[PixelStart + 1], Pixels[PixelStart + 2], Pixels[PixelStart + 3]), 3 => new Pixel(Pixels[PixelStart], Pixels[PixelStart + 1], Pixels[PixelStart + 2], 255), 1 => new Pixel(Pixels[PixelStart], Pixels[PixelStart], Pixels[PixelStart], 255), _ => new Pixel(0, 0, 0, 255) }
```

<a id="sym-6224"></a>

## GetPixelClamped

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 319 · method

```
GetPixelClamped(int InX, int InY)
```

AST · строки 319–324

```
321 Записывает в InX значение Math.Clamp(InX, 0, Width - 1)
322 Записывает в InY значение Math.Clamp(InY, 0, Height - 1)
323 Возвращает GetPixel(InX, InY)
```

<a id="sym-6225"></a>

## Resize

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 326 · method

```
Resize(int InTargetWidth, int InTargetHeight)
```

AST · строки 326–372

```
328 Объявляет — int TargetBytesPerPixel = 4;
329 Объявляет — int TargetStride = 1 + (InTargetWidth * TargetBytesPerPixel);
330 Объявляет — byte[] TargetPixels = new byte[TargetStride * InTargetHeight];
332 Объявляет — double ScaleX = (double)Width / InTargetWidth;
333 Объявляет — double ScaleY = (double)Height / InTargetHeight;
335 Цикл — for (int TY = 0; TY < InTargetHeight; TY++)
337   Объявляет — int RowStart = TY * TargetStride;
338   Записывает в TargetPixels[RowStart] значение 0
340   Цикл — for (int TX = 0; TX < InTargetWidth; TX++)
342     Объявляет — double SrcX = (TX + 0.5) * ScaleX - 0.5;
343     Объявляет — double SrcY = (TY + 0.5) * ScaleY - 0.5;
345     Объявляет — int X0 = (int)Math.Floor(SrcX);
346     Объявляет — int Y0 = (int)Math.Floor(SrcY);
347     Объявляет — int X1 = X0 + 1;
348     Объявляет — int Y1 = Y0 + 1;
350     Объявляет — double FracX = SrcX - X0;
351     Объявляет — double FracY = SrcY - Y0;
353     Объявляет — Pixel P00 = GetPixelClamped(X0, Y0);
354     Объявляет — Pixel P10 = GetPixelClamped(X1, Y0);
355     Объявляет — Pixel P01 = GetPixelClamped(X0, Y1);
356     Объявляет — Pixel P11 = GetPixelClamped(X1, Y1);
358     Объявляет — double R = Bilerp(P00.R, P10.R, P01.R, P11.R, FracX, FracY);
359     Объявляет — double G = Bilerp(P00.G, P10.G, P01.G, P11.G, FracX, FracY);
360     Объявляет — double B = Bilerp(P00.B, P10.B, P01.B, P11.B, FracX, FracY);
361     Объявляет — double A = Bilerp(P00.A, P10.A, P01.A, P11.A, FracX, FracY);
363     Объявляет — int PixelOffset = RowStart + 1 + (TX * TargetBytesPerPixel);
364     Записывает в TargetPixels[PixelOffset] значение (byte)Math.Clamp((int)Math.Round(R), 0, 255)
365     Записывает в TargetPixels[PixelOffset + 1] значение (byte)Math.Clamp((int)Math.Round(G), 0, 255)
366     Записывает в TargetPixels[PixelOffset + 2] значение (byte)Math.Clamp((int)Math.Round(B), 0, 255)
367     Записывает в TargetPixels[PixelOffset + 3] значение (byte)Math.Clamp((int)Math.Round(A), 0, 255)
371 Возвращает new RawImage(InTargetWidth, InTargetHeight, TargetPixels, 6)
```

<a id="sym-6226"></a>

## Bilerp

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 374 · method

```
Bilerp(double V00, double V10, double V01, double V11, double Fx, double Fy)
```

AST · строки 374–379

```
376 Объявляет — double Top = V00 + (V10 - V00) * Fx;
377 Объявляет — double Bottom = V01 + (V11 - V01) * Fx;
378 Возвращает Top + (Bottom - Top) * Fy
```

<a id="sym-6227"></a>

## Pixel

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.ScreenshotCompare.cs, строка 389 · method

```
Pixel(byte InR, byte InG, byte InB, byte InA)
```

Границы Ctags · строки 389–392

```
391 Записывает в R значение InR
391 Записывает в G значение InG
391 Записывает в B значение InB
391 Записывает в A значение InA
```

<a id="sym-6228"></a>

## AndroidBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 45 · method

```
AndroidBuild(UnrealTargetConfiguration InConfig, string InAndroidPackageName, string InApkPath, Dictionary<string, string> InFilesToInstall, BuildFlags InFlags, bool InIs32Bit, bool bInUsesExternalFilesDir, bool bInUsesPublicLogs, bool bInUseAFSWithoutToken = false, string InParsedAFSToken = null)
```

Границы Ctags · строки 45–57

```
47 Записывает в Configuration значение InConfig
48 Записывает в AndroidPackageName значение InAndroidPackageName
49 Записывает в SourceApkPath значение InApkPath
50 Записывает в FilesToInstall значение InFilesToInstall
51 Записывает в Flags значение InFlags
52 Записывает в Is32Bit значение InIs32Bit
53 Записывает в UsesExternalFilesDir значение bInUsesExternalFilesDir
54 Записывает в UsesPublicLogs значение bInUsesPublicLogs
55 Записывает в UseAFSWithoutToken значение bInUseAFSWithoutToken
56 Записывает в ParsedAFSToken значение InParsedAFSToken
```

<a id="sym-6229"></a>

## CanSupportRole

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 59 · method

```
CanSupportRole(UnrealTargetRole RoleType)
```

AST · строки 59–67

```
61 Если RoleType.IsClient()
63   Возвращает true
66 Возвращает false
```

<a id="sym-6230"></a>

## CreateFromPath

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 69 · method

```
CreateFromPath(string InProjectName, string InPath)
```

AST · строки 69–201

```
71 Объявляет — string BuildPath = InPath;
73 Объявляет — List<AndroidBuild> DiscoveredBuilds = new List<AndroidBuild>();
75 Объявляет — DirectoryInfo Di = new DirectoryInfo(BuildPath);
79 Объявляет — FileInfo[] InstallFiles = Di.GetFiles("Install_*");
81 Перебор — foreach (FileInfo Fi in InstallFiles)
83   Объявляет — bool PackageIs32Bit = Fi.FullName.Contains("armv7");
85   Объявляет — UnrealTargetConfiguration UnrealConfig = UnrealHelpers.GetConfigurationFromExecutableName(InProjectName, Fi.FullName);
86   Объявляет — UnrealTargetRole UnrealRole = UnrealHelpers.GetRoleFromExecutableName(InProjectName, Fi.FullName);
88   Если UnrealConfig == UnrealTargetConfiguration.Unknown
90     Вызывает Log.Info("Skipping unrecognized build {0}", Fi.FullName)
91     Переходит к следующей итерации — continue;
94   Объявляет — bool TestInstall = Fi.Name.EndsWith("_TEST.bat", StringComparison.OrdinalIgnoreCase);
95   Объявляет — bool PatchInstall = Fi.Name.EndsWith("_Patch.bat", StringComparison.OrdinalIgnoreCase);
99   Если TestInstall || PatchInstall
101     Если TestInstall || PatchInstall
103       Вызывает Log.Verbose("Ignoring {0} installation batch file {1}", TestInstall ? "test" : "patch", Fi.Name)
106     Переходит к следующей итерации — continue;
109   Вызывает Log.Verbose("Pulling install data from {0}", Fi.FullName)
111   Объявляет — string AbsPath = Fi.Directory.FullName;
114   Объявляет — string BatContents = File.ReadAllText(Fi.FullName).Replace(Environment.NewLine, "\n");
117   Объявляет — var SourceApkMatch = Regex.Match(BatContents, @" install\s+(.+\.apk)");
118   Если SourceApkMatch.Groups.Count <= 0
120     Вызывает Log.Warning(KnownLogEvents.Gauntlet_BuildDropEvent, "Could not parse install command from {File}", Fi.FullName)
121     Переходит к следующей итерации — continue;
123   Объявляет — string SourceApkPath = Path.Combine(AbsPath,SourceApkMatch.Groups[1].ToString());
125   Объявляет — bool bUsesExternalFilesDir = false;
126   Объявляет — bool bUsesPublicLogs = false;
129   Вызывает AndroidPlatform.GetPackageInfo(SourceApkPath, false)
131   Объявляет — string ApkUsesExternalFilesDir = AndroidPlatform.GetMetadataValue("bUseExternalFilesDir");
132   Объявляет — string ApkUsesPublicLogs = AndroidPlatform.GetMetadataValue("bPublicLogFiles");
133   Записывает в bUsesExternalFilesDir значение ApkUsesExternalFilesDir != null ? ApkUsesExternalFilesDir.Contains("1") : false
134   Записывает в bUsesPublicLogs значение ApkUsesPublicLogs != null ? ApkUsesPublicLogs.Contains("1") : false
138   Объявляет — string AndroidPackageName = Regex.Match(BatContents, @"uninstall\s+(com\..+)").Groups[1].ToString();
141   Объявляет — var OBBMatches = Regex.Matches(BatContents, @"push\s+(.+?)\s+(.+)");
144   Объявляет — Dictionary<string, string> FilesToInstall = OBBMatches.Cast<Match>().ToDictionary(M => Path.Combine(AbsPath, M.Groups[1].ToString()), M => M.Groups[2].ToString());
146   Если string.IsNullOrEmpty(SourceApkPath)
148     Вызывает Log.Warning(KnownLogEvents.Gauntlet_BuildDropEvent, "No APK found for build at {File}", Fi.FullName)
149     Переходит к следующей итерации — continue;
152   Если !File.Exists(SourceApkPath)
154     Вызывает Log.Warning(KnownLogEvents.Gauntlet_BuildDropEvent, "Resolved APK name but it doesn't exist {File}", SourceApkPath)
155     Переходит к следующей итерации — continue;
158   Если string.IsNullOrEmpty(AndroidPackageName)
160     Вызывает Log.Warning(KnownLogEvents.Gauntlet_BuildDropEvent, "No product name found for build at {File}", Fi.FullName)
161     Переходит к следующей итерации — continue;
165   Объявляет — BuildFlags Flags = BuildFlags.Packaged | BuildFlags.CanReplaceCommandLine | BuildFlags.CanReplaceExecutable;
166   Если AbsPath.Contains("Bulk")
168     Обновляет Flags операцией |= с BuildFlags.Bulk
171   Иначе
172     Обновляет Flags операцией |= с BuildFlags.NotBulk
176   Объявляет — string ParsedAFSToken = null;
177   Если Path.GetFileName(SourceApkPath).StartsWith("AFS_")
179     Объявляет — var AFSTokenMatch = Regex.Match(BatContents, @"-k\s+([A-Fa-f0-9]{32})");
180     Если AFSTokenMatch.Success
182       Записывает в ParsedAFSToken значение AFSTokenMatch.Groups[1].ToString()
183       Вызывает Log.Info("Detected AFS build with token at {0}", AbsPath)
187   Объявляет — AndroidBuild NewBuild = new AndroidBuild(UnrealConfig, AndroidPackageName, SourceApkPath, FilesToInstall, Flags, PackageIs32Bit, bUsesExternalFilesDir, bUsesPublicLogs, InParsedAFSToken: ParsedAFSToken);
189   Вызывает DiscoveredBuilds.Add(NewBuild)
191   Вызывает Log.Verbose("Found {0} {1} build at {2}", UnrealConfig, ((Flags & BuildFlags.Bulk) == BuildFlags.Bulk) ? "(bulk)" : "(not bulk)", AbsPath)
195 Если DiscoveredBuilds.Where(B => B.Is32Bit == false).Any()
197   Записывает в DiscoveredBuilds значение DiscoveredBuilds.Where(B => !B.Is32Bit).ToList()
200 Возвращает DiscoveredBuilds
```

<a id="sym-6231"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 208 · method

```
CanSupportPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 208–211

```
210 Возвращает InPlatform == UnrealTargetPlatform.Android
```

<a id="sym-6232"></a>

## AndroidBuildSource

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 215 · method

```
AndroidBuildSource()
```

Границы Ctags · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-6233"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidBuildSource.cs, строка 219 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

AST · строки 219–276

```
222 Объявляет — List<DirectoryInfo> AllDirs = new List<DirectoryInfo>();
225 Объявляет — List<IBuild> Builds = new List<IBuild>();
228 Объявляет — DirectoryInfo PathDI = new DirectoryInfo(InPath);
230 Если PathDI.Exists
232   Если PathDI.Name.IndexOf("Android", StringComparison.OrdinalIgnoreCase) >= 0
234     Вызывает AllDirs.Add(PathDI)
238   Объявляет — DirectoryInfo[] AndroidDirs = PathDI.GetDirectories("Android*", SearchOption.TopDirectoryOnly);
240   Вызывает AllDirs.AddRange(AndroidDirs)
242   Объявляет — List<DirectoryInfo> DirsToRecurse = AllDirs;
245   Цикл с условием — while (MaxRecursion-- > 0)
247     Объявляет — List<DirectoryInfo> DiscoveredDirs = new List<DirectoryInfo>();
249     Вызывает DirsToRecurse.ToList().ForEach((D) => { DiscoveredDirs.AddRange(D.GetDirectories("*", SearchOption.TopDirectoryOnly)); })
254     Вызывает AllDirs.AddRange(DiscoveredDirs)
255     Записывает в DirsToRecurse значение DiscoveredDirs
258   Объявляет — string AndroidBuildFilter = Globals.Params.ParseValue("AndroidBuildFilter", "");
259   Перебор — foreach (DirectoryInfo Di in AllDirs)
261     Объявляет — IEnumerable<AndroidBuild> FoundBuilds = AndroidBuild.CreateFromPath(InProjectName, Di.FullName);
263     Если FoundBuilds != null
265       Если !string.IsNullOrEmpty(AndroidBuildFilter)
268         Записывает в FoundBuilds значение FoundBuilds.Where(B => B.SourceApkPath.IndexOf(AndroidBuildFilter, StringComparison.OrdinalIgnoreCase) >= 0)
270       Вызывает Builds.AddRange(FoundBuilds)
275 Возвращает Builds
```

<a id="sym-6234"></a>

## AndroidPGOPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidPGO.cs, строка 23 · method

```
AndroidPGOPlatform()
```

Границы Ctags · строки 23–33

```
25 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
27   Записывает в AndroidLlvmProfdataPath значение Path.Combine(Environment.ExpandEnvironmentVariables("%NDKROOT%"), @"toolchains\llvm\prebuilt\windows-x86_64\bin\llvm-profdata.exe")
30 Иначе
31   Записывает в AndroidLlvmProfdataPath значение Path.Combine(Environment.ExpandEnvironmentVariables("%NDKROOT%"), "toolchains/llvm/prebuilt/darwin-x86_64/bin/llvm-profdata")
```

<a id="sym-6235"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidPGO.cs, строка 35 · method

```
GetPlatform()
```

AST · строки 35–38

```
37 Возвращает UnrealTargetPlatform.Android
```

<a id="sym-6236"></a>

## GatherResults

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidPGO.cs, строка 40 · method

```
GatherResults(string ArtifactPath)
```

AST · строки 40–71

```
42 Объявляет — var ProfRawFiles = Directory.GetFiles(ArtifactPath, "*.profraw");
43 Если ProfRawFiles.Length == 0
45   Выбрасывает исключение — throw new AutomationException(string.Format("Process exited cleanly but no .profraw PGO files were found in the output directory \"{0}\".", ArtifactPath));
49 Если File.Exists(LocalProfDataFile)
51   Записывает в new FileInfo(LocalProfDataFile).IsReadOnly значение false
54 Объявляет — StringBuilder MergeCommandBuilder = new StringBuilder();
55 Перебор — foreach (var ProfRawFile in ProfRawFiles)
57   Вызывает MergeCommandBuilder.AppendFormat(" \"{0}\"", ProfRawFile)
60 Объявляет — int ReturnCode = UnrealBuildTool.Utils.RunLocalProcessAndLogOutput(new ProcessStartInfo(AndroidLlvmProfdataPath, string.Format("merge{0} -o \"{1}\"", MergeCommandBuilder, LocalProfDataFile)), EpicGames.Core.Log.Logger);
61 Если ReturnCode != 0
63   Выбрасывает исключение — throw new AutomationException(string.Format("{0} failed to merge profraw data. Error code {1}. ({2} {3})", Path.GetFileName(AndroidLlvmProfdataPath), ReturnCode, MergeCommandBuilder, LocalProfDataFile));
67 Если !File.Exists(LocalProfDataFile)
69   Выбрасывает исключение — throw new AutomationException(string.Format("Profraw data merging completed, but the profdata output file (\"{0}\") was not found.", LocalProfDataFile));
```

<a id="sym-6237"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidPGO.cs, строка 73 · method

```
ApplyConfiguration(PGOConfig Config)
```

AST · строки 73–87

```
75 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
80 Если !File.Exists(AndroidLlvmProfdataPath)
82   Выбрасывает исключение — throw new AutomationException(string.Format("No llvm-profdata at \"{0}\".", AndroidLlvmProfdataPath));
85 Записывает в LocalOutputDirectory значение Config.ProfileOutputDirectory
86 Записывает в LocalProfDataFile значение Path.Combine(LocalOutputDirectory, "profile.profdata")
```

<a id="sym-6238"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.AndroidPGO.cs, строка 89 · method

```
TakeScreenshot(ITargetDevice Device, string ScreenshotDirectory, out string ImageFilename)
```

AST · строки 89–100

```
91 Объявляет — TargetDeviceAndroid AndroidDevice = Device as TargetDeviceAndroid;
92 Записывает в ImageFilename значение @"fortpgoscreen.png"
93 Объявляет — string RemoteScreenshotPath = string.Format("{0}/{1}",AndroidDevice.DeviceExternalStorageSavedPath, ImageFilename);
94 Объявляет — string LocalScreenshotPath = Path.Combine(ScreenshotDirectory, ImageFilename);
96 Вызывает AndroidDevice.RunAdbDeviceCommand(string.Format("shell screencap {0}", RemoteScreenshotPath), true, false, true)
97 Вызывает AndroidDevice.RunAdbDeviceCommand(string.Format("pull {0} {1}", RemoteScreenshotPath, LocalScreenshotPath), true, false, true)
98 Вызывает AndroidDevice.RunAdbDeviceCommand(string.Format("shell rm {0}", RemoteScreenshotPath), true, false, true)
99 Возвращает true
```

<a id="sym-6239"></a>

## TargetDeviceAndroid

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 130 · method

```
TargetDeviceAndroid(string InDeviceName = "", AndroidDeviceData DeviceData = null, string InCachePath = null)
```

Границы Ctags · строки 130–229

```
132 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
134 Вызывает AdbCredentialCache.AddInstance(DeviceData)
137 Если string.IsNullOrEmpty(InDeviceName) || InDeviceName.Equals("default", StringComparison.OrdinalIgnoreCase)
139   Объявляет — var DefaultDevices = GetAllAvailableDevices();
141   Если DefaultDevices.Count() == 0
143     Если GetAllConnectedDevices().Count > 0
145       Выбрасывает исключение — throw new AutomationException("No default device available. One or more devices are connected but unauthorized or offline. See 'adb devices'");
148     Иначе
149       Выбрасывает исключение — throw new AutomationException("No default device available. See 'adb devices'");
153   Записывает в DeviceName значение DefaultDevices.First()
156 Иначе
157   Записывает в DeviceName значение InDeviceName
160 Если Log.IsVerbose
162   Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit
165 Иначе
166   Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.NoLoggingOfRunCommand
170 Объявляет — var ConnectedDevices = GetAllConnectedDevices();
172 Записывает в IsExistingDevice значение ConnectedDevices.Keys.Contains(DeviceName)
173 Если !IsExistingDevice && !DeviceName.Contains(":")
176   Обновляет DeviceName операцией += с ":5555"
177   Записывает в IsExistingDevice значение ConnectedDevices.Keys.Contains(DeviceName)
179 Если !IsExistingDevice
181   Под блокировкой — lock (Globals.MainLock)
183     Область использования — using (var PauseEC = new ScopedSuspendECErrorParsing())
185       Объявляет — IProcessResult AdbResult = RunAdbGlobalCommand(string.Format("connect {0}", DeviceName));
187       Если AdbResult.ExitCode != 0
189         Выбрасывает исключение — throw new DeviceException("adb failed to connect to {0}. {1}", DeviceName, AdbResult.Output);
193     Вызывает Log.Info("Connecting to {0}", DeviceName)
196     Вызывает Thread.Sleep(5000)
199   Записывает в ConnectedDevices значение GetAllConnectedDevices()
202   Если !ConnectedDevices.Keys.Contains(DeviceName)
204     Выбрасывает исключение — throw new DeviceException("Failed to find new device {0} in connection list", DeviceName);
208 Если ConnectedDevices[DeviceName] != "device"
210   Вызывает Dispose()
211   Выбрасывает исключение — throw new DeviceException("Device {0} is '{1}'.", DeviceName, ConnectedDevices[DeviceName]);
215 Объявляет — IProcessResult StorageQueryResult = RunAdbDeviceCommand(AndroidPlatform.GetStorageQueryCommand());
216 Если StorageQueryResult.ExitCode != 0
218   Выбрасывает исключение — throw new DeviceException("Failed to query external storage setup on {0}", DeviceName);
220 Записывает в StoragePath значение StorageQueryResult.Output.Trim()
222 Записывает в LocalDirectoryMappings значение new Dictionary<EIntendedBaseCopyDirectory, string>()
225 Записывает в Name значение DeviceName.Replace(":", "_")
228 Записывает в LocalCachePath значение InCachePath ?? Path.Combine(Globals.TempDir, "AndroidDevice_" + Name)
```

<a id="sym-6240"></a>

## ~TargetDeviceAndroid

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 231 · method

```
~TargetDeviceAndroid()
```

Границы Ctags · строки 231–234

```
233 Вызывает Dispose(false)
```

<a id="sym-6241"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 239 · method

```
Dispose(bool disposing)
```

AST · строки 239–278

```
241 Если !DisposedValue
243   Защищённый блок — try
245     Если !string.IsNullOrEmpty(NoPlayProtectSetting)
247       Вызывает Log.Verbose("Restoring play protect for this session...")
248       Вызывает RunAdbDeviceCommand($"shell settings put global package_verifier_user_consent {NoPlayProtectSetting}")
251     Если !IsExistingDevice
254       Вызывает RunAdbGlobalCommand(string.Format("disconnect {0}", DeviceName), true, false, true)
256       Вызывает Log.Info("Disconnected {0}", DeviceName)
259     Если ScreenshotThread != null
261       Вызывает ScreenshotTrigger.Set()
262       Вызывает ScreenshotThread.Join()
263       Записывает в ScreenshotThread значение null
264       Записывает в ScreenshotTrigger значение null
267     Обработчик исключения — catch (Exception Ex)
269       Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "TargetDeviceAndroid.Dispose() threw: {Exception}", Ex.Message)
271   finally
273     Записывает в DisposedValue значение true
274     Вызывает AdbCredentialCache.RemoveInstance()
```

<a id="sym-6242"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 281 · method

```
Dispose()
```

AST · строки 281–287

```
284 Вызывает Dispose(true)
```

<a id="sym-6243"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 301 · method

```
Connect()
```

AST · строки 301–305

```
303 Вызывает AllowDeviceSleepState(true)
304 Возвращает true
```

<a id="sym-6244"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 307 · method

```
Disconnect(bool bForce = false)
```

AST · строки 307–311

```
309 Вызывает AllowDeviceSleepState(false)
310 Возвращает true
```

<a id="sym-6245"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 313 · method

```
PowerOn()
```

AST · строки 313–319

```
315 Вызывает Log.Verbose("{0}: Powering on", ToString())
316 Объявляет — string CommandLine = "shell \"input keyevent KEYCODE_WAKEUP && input keyevent KEYCODE_MENU\"";
317 Объявляет — IProcessResult PowerOnQuery = RunAdbDeviceCommand(CommandLine, bPauseErrorParsing: true);
318 Возвращает !PowerOnQuery.Output.Contains("error")
```

<a id="sym-6246"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 320 · method

```
PowerOff()
```

AST · строки 320–326

```
322 Вызывает Log.Verbose("{0}: Powering off", ToString())
323 Объявляет — string CommandLine = "shell \"input keyevent KEYCODE_SLEEP\"";
324 Объявляет — IProcessResult PowerOffQuery = RunAdbDeviceCommand(CommandLine, bPauseErrorParsing: true);
325 Возвращает !PowerOffQuery.Output.Contains("error")
```

<a id="sym-6247"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 328 · method

```
Reboot()
```

AST · строки 328–331

```
330 Возвращает true
```

<a id="sym-6248"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 333 · method

```
GetPlatformDirectoryMappings()
```

AST · строки 333–336

```
335 Возвращает LocalDirectoryMappings
```

<a id="sym-6249"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 338 · method

```
ToString()
```

AST · строки 338–346

```
341 Если Name == DeviceName
343   Возвращает Name
345 Возвращает string.Format("{0} ({1})", Name, DeviceName)
```

<a id="sym-6250"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 348 · method

```
FullClean()
```

AST · строки 348–372

```
350 Объявляет — string StorageLocation = RunAdbDeviceCommand(AndroidPlatform.GetStorageQueryCommand()).Output.Trim();
353 Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/UnrealGame/*", StorageLocation))
354 Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Download/*", StorageLocation))
355 Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/gdeps/*", StorageLocation))
358 Объявляет — string PackageOutput = RunAdbDeviceCommandAndGetOutput("shell pm list packages -3");
361 Объявляет — Regex PackageRegex = new Regex("(package:)(.*)(\\r\\n)");
362 Объявляет — IEnumerable<string> Packages = PackageRegex.Matches(PackageOutput).Select(Match => Match.Groups[2].Value);
364 Перебор — foreach (string Package in Packages)
366   Вызывает Log.Info("Uninstalling {PackageName}...", Package)
367   Вызывает RunAdbDeviceCommand(string.Format("uninstall {0}", Package))
369   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Android/data/{1}", StorageLocation, Package))
370   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Android/obb/{1}", StorageLocation, Package))
```

<a id="sym-6251"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 374 · method

```
CleanArtifacts(UnrealAppConfig AppConfig = null)
```

AST · строки 374–411

```
376 Если AppConfig == null
378   Вызывает Log.Warning("{Platform} expects an non-null AppConfig value to reliably determine which artifact path to clear! Skipping clean", Platform)
379   Завершает вызов без значения
382 Если AppConfig.Build is not AndroidBuild Build
384   Завершает вызов без значения
387 Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
388 Записывает в ParsedAFSToken значение Build.ParsedAFSToken
390 Вызывает Log.Info("Cleaning up artifacts for {PackageName}...", Build.AndroidPackageName)
392 Объявляет — string PackageOutput = RunAdbDeviceCommandAndGetOutput("shell pm list packages -3");
394 Объявляет — bool bIsPackageInstalled = PackageOutput.Contains($"package:{Build.AndroidPackageName}");
396 Если bIsPackageInstalled && UsingAndroidFileServer(AppConfig.ProjectFile, AppConfig.Configuration, out _, out string AFSToken, out _, out _, out _, bUseAFSWithoutToken, ParsedAFSToken)
398   Вызывает RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" rmdir -r \"^saved/\"", Build.AndroidPackageName, AFSToken))
401 Иначе
402   Объявляет — string ExternalStoragePath = StoragePath + "/UnrealGame/" + AppConfig.ProjectName;
403   Объявляет — string ExternalFilesPath = StoragePath + "/Android/data/" + Build.AndroidPackageName + "/files/UnrealGame/" + AppConfig.ProjectName;
405   Объявляет — string ExternalAppStorage = string.Format("{0}/{1}/Saved", ExternalStoragePath, AppConfig.ProjectName);
406   Объявляет — string ExternalAppFiles = string.Format("{0}/{1}/Saved", ExternalFilesPath, AppConfig.ProjectName);
408   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/*", ExternalAppStorage))
409   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/*", ExternalAppFiles))
```

<a id="sym-6252"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 413 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 413–441

```
415 Объявляет — AndroidBuild Build = AppConfig.Build as AndroidBuild;
416 Если Build == null
418   Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for Android!", AppConfig.Build.GetType());
421 Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
422 Записывает в ParsedAFSToken значение Build.ParsedAFSToken
424 Объявляет — string Package = Build.AndroidPackageName;
425 Вызывает KillRunningProcess(Package)
428 Объявляет — string APK = Globals.IsRunningDev && AppConfig.OverlayExecutable.GetOverlay(Build.SourceApkPath, out string OverlayAPK) ? OverlayAPK : Build.SourceApkPath;
431 Вызывает CopyFileToDevice(Package, APK, string.Empty)
433 Вызывает EnablePermissions(Package)
436 Объявляет — bool bSkipOBBInstall = Globals.Params.ParseParam("SkipOBBCopy");
437 Если Build.FilesToInstall != null && Build.FilesToInstall.Any() && !bSkipOBBInstall
439   Вызывает CopyOBBFiles(AppConfig, Build.FilesToInstall, Package)
```

<a id="sym-6253"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 443 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 443–466

```
445 Если AppConfig.Build is not AndroidBuild Build
447   Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for Android!", AppConfig.Build.GetType());
450 Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
451 Записывает в ParsedAFSToken значение Build.ParsedAFSToken
453 Объявляет — string ExternalStoragePath = StoragePath + "/UnrealGame/" + AppConfig.ProjectName;
454 Объявляет — string ExternalFilesPath = StoragePath + "/Android/data/" + Build.AndroidPackageName + "/files/UnrealGame/" + AppConfig.ProjectName;
456 Записывает в DeviceExternalStorageSavedPath значение string.Format("{0}/{1}/Saved", ExternalStoragePath, AppConfig.ProjectName)
457 Записывает в DeviceExternalFilesSavedPath значение string.Format("{0}/{1}/Saved", ExternalFilesPath, AppConfig.ProjectName)
458 Записывает в DeviceLogPath значение string.Format("{0}/Logs/{1}.log", Build.UsesPublicLogs ? DeviceExternalFilesSavedPath : DeviceExternalStorageSavedPath, AppConfig.ProjectName)
459 Записывает в DeviceArtifactPath значение Build.UsesExternalFilesDir ? DeviceExternalFilesSavedPath : DeviceExternalStorageSavedPath
461 Вызывает PopulateDirectoryMappings(AppConfig)
463 Записывает в InstallCache значение new AndroidAppInstall(AppConfig, this, AppConfig.ProjectName, Build.AndroidPackageName, AppConfig.CommandLine, AppConfig.ProjectFile, AppConfig.Build.Configuration)
465 Возвращает InstallCache
```

<a id="sym-6254"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 468 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

AST · строки 468–493

```
470 Перебор — foreach (UnrealFileToCopy FileToCopy in FilesToCopy)
472   Объявляет — string DestinationFile = string.Format("{0}/{1}", LocalDirectoryMappings[FileToCopy.TargetBaseDirectory], FileToCopy.TargetRelativeLocation);
473   Если File.Exists(FileToCopy.SourceFileLocation)
475     Объявляет — FileInfo SourceFile = new FileInfo(FileToCopy.SourceFileLocation);
476     Записывает в SourceFile.IsReadOnly значение false
479     Если InstallCache != null
481       Вызывает CopyFileToDevice(InstallCache.AndroidPackageName, SourceFile.FullName, DestinationFile, InstallCache.ProjectFile, InstallCache.Configuration)
484     Иначе
485       Вызывает CopyFileToDevice(null, SourceFile.FullName, DestinationFile)
489   Иначе
490     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "File to copy {File} not found", FileToCopy)
```

<a id="sym-6255"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 495 · method

```
Run(IAppInstall App)
```

AST · строки 495–606

```
497 Если App is not AndroidAppInstall Install
499   Выбрасывает исключение — throw new AutomationException("AppInstall is of incorrect type {0}! Must be of type AndroidAppInstall", App.GetType().Name);
502 Если !IsOn
504   Вызывает PowerOn()
508 Объявляет — bool bUseExternalFileDirectory = (Install.AppConfig.Build as AndroidBuild)?.UsesExternalFilesDir ?? false;
509 Записывает в bUseAFSWithoutToken значение (Install.AppConfig.Build as AndroidBuild)?.UseAFSWithoutToken ?? false
510 Записывает в ParsedAFSToken значение (Install.AppConfig.Build as AndroidBuild)?.ParsedAFSToken
511 Вызывает CopyCommandlineFile(Install.AppConfig, Install.AppConfig.CommandLine, Install.AndroidPackageName, Install.AppConfig.ProjectName, bUseExternalFileDirectory)
514 Вызывает KillRunningProcess(Install.AndroidPackageName)
516 Объявляет — string LaunchActivity = AndroidPlatform.GetLaunchableActivityName(Install.ApkPath);
518 Вызывает Log.Info("Launching {0} on '{1}' ", Install.AndroidPackageName + "/" + LaunchActivity, ToString())
519 Вызывает Log.Verbose("\t{0}", Install.CommandLine)
522 Вызывает RunAdbDeviceCommand("logcat --clear")
525 Если UsingAndroidFileServer(Install.ProjectFile, Install.Configuration, out _, out string AFSToken, out _, out _, out _, bUseAFSWithoutToken, ParsedAFSToken)
527   Вызывает RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" mkdir \"^saved\"", Install.AndroidPackageName, AFSToken))
530 Иначе
531   Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}/", DeviceExternalStorageSavedPath))
532   Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}/", DeviceExternalFilesSavedPath))
535 Если !Globals.Params.ParseParam("NoAndroidScreenshots")
537   Записывает в ScreenshotThread значение new Thread(StartScreenshotLoop)
538   Вызывает ScreenshotThread.Start()
541 Если !Globals.IsRunningDev && UseAFS(Install.AppConfig)
543   Объявляет — AndroidBuild Build = Install.AppConfig.Build as AndroidBuild;
544   Если Path.GetFileName(Build.SourceApkPath).StartsWith("AFS_")
546     Вызывает Log.Info("Installing non-AFS apk before Launching the {0}", Build.AndroidPackageName)
548     Объявляет — string QuotedSourcePath = Build.SourceApkPath.Replace("AFS_", "");
549     Если QuotedSourcePath.Contains(" ")
551       Записывает в QuotedSourcePath значение '"' + QuotedSourcePath + '"'
554     Объявляет — IProcessResult AdbResult = RunAdbDeviceCommand(string.Format("install -r {0}", QuotedSourcePath));
555     Если AdbResult.ExitCode != 0
557       Выбрасывает исключение — throw new DeviceException("Failed to install non-AFS APK {0}. Error {1}", QuotedSourcePath, AdbResult.Output);
565 Если Globals.Params.ParseParam("enableSamsungGOS")
567   Объявляет — IProcessResult AdbResult = RunAdbDeviceCommand("shell pm enable --user 0 com.samsung.android.game.gos", true, true);
568   Если AdbResult.ExitCode != 0
570     Вызывает Log.Info("Failed to enable Samsung GOS")
574 Иначе
575   Объявляет — IProcessResult AdbResult = RunAdbDeviceCommand("shell pm disable-user --user 0 com.samsung.android.game.gos", true, true);
576   Если AdbResult.ExitCode != 0
578     Вызывает Log.Info("Failed to disable Samsung GOS")
584 Если Globals.Params.ParseParam("disableAndroidGMS")
586   Объявляет — IProcessResult AdbResult = RunAdbDeviceCommand("shell pm disable-user --user 0 com.google.android.gms", true, true);
587   Если AdbResult.ExitCode != 0
589     Вызывает Log.Info("Failed to disable Google Mobile Services")
593 Иначе
594   Объявляет — IProcessResult AdbResult = RunAdbDeviceCommand("shell pm enable --user 0 com.google.android.gms", true, true);
595   Если AdbResult.ExitCode != 0
597     Вызывает Log.Info("Failed to enable Google Mobile Services")
602 Объявляет — string CommandLine = "shell am start -W -S -n " + Install.AndroidPackageName + "/" + LaunchActivity;
603 Объявляет — IProcessResult Process = RunAdbDeviceCommand(CommandLine, false, true);
605 Возвращает new AndroidAppInstance(this, Install, Process)
```

<a id="sym-6256"></a>

## PopulateDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 609 · method

```
PopulateDirectoryMappings(UnrealAppConfig AppConfig)
```

AST · строки 609–642

```
611 Вызывает LocalDirectoryMappings.Clear()
613 Если UseAFS(AppConfig)
615   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Build, "^build")
616   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Binaries, "^binaries")
617   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Config, "^saved/Config")
618   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Content, "^content")
619   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Demos, "^saved/Demos")
620   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.PersistentDownloadDir, "^saved/PersistentDownloadDir")
621   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Profiling, "^saved/Profiling")
622   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Saved, "^saved")
625 Иначе
626   Объявляет — string ProjectDir = Path.GetDirectoryName(DeviceArtifactPath);
627   Записывает в ProjectDir значение ProjectDir.Replace('\\', '/')
628   Если !ProjectDir.EndsWith('/')
630     Обновляет ProjectDir операцией += с '/'
633   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Build, ProjectDir + "Build")
634   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Binaries, ProjectDir + "Binaries")
635   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Config, ProjectDir + "Saved/Config")
636   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Content, ProjectDir + "Content")
637   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Demos, ProjectDir + "Saved/Demos")
638   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.PersistentDownloadDir, ProjectDir + "Saved/PersistentDownloadDir")
639   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Profiling, ProjectDir + "Saved/Profiling")
640   Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Saved, ProjectDir + "Saved")
```

<a id="sym-6257"></a>

## UsingAndroidFileServer

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 644 · method

```
UsingAndroidFileServer(FileReference RawProjectPath, UnrealTargetConfiguration TargetConfiguration, out bool bEnablePlugin, out string AFSToken, out bool bIsShipping, out bool bIncludeInShipping, out bool bAllowExternalStartInShipping, bool bUseAFSWithoutToken = false, string ParsedAFSToken = null)
```

AST · строки 644–700

```
646 Если bUseAFSWithoutToken
648   Записывает в bEnablePlugin значение true
649   Записывает в AFSToken значение ""
650   Записывает в bIsShipping значение false
651   Записывает в bIncludeInShipping значение false
652   Записывает в bAllowExternalStartInShipping значение false
653   Возвращает true
655 Если !string.IsNullOrEmpty(ParsedAFSToken)
657   Записывает в bEnablePlugin значение true
658   Записывает в AFSToken значение ParsedAFSToken
659   Записывает в bIsShipping значение false
660   Записывает в bIncludeInShipping значение false
661   Записывает в bAllowExternalStartInShipping значение false
662   Возвращает true
664 Если RawProjectPath == null || !FileReference.Exists(RawProjectPath) || TargetConfiguration == UnrealTargetConfiguration.Unknown
666   Записывает в bEnablePlugin значение false
667   Записывает в AFSToken значение string.Empty
668   Записывает в bIsShipping значение false
669   Записывает в bIncludeInShipping значение false
670   Записывает в bAllowExternalStartInShipping значение false
671   Возвращает false
674 Объявляет — UnrealTargetPlatform TargetPlatform = UnrealTargetPlatform.Android;
675 Записывает в bIsShipping значение TargetConfiguration == UnrealTargetConfiguration.Shipping
677 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, DirectoryReference.FromFile(RawProjectPath), TargetPlatform);
678 Если !Ini.GetBool("/Script/AndroidFileServerEditor.AndroidFileServerRuntimeSettings", "bEnablePlugin", out bEnablePlugin)
680   Записывает в bEnablePlugin значение true
682 Если !Ini.GetString("/Script/AndroidFileServerEditor.AndroidFileServerRuntimeSettings", "SecurityToken", out AFSToken)
684   Записывает в AFSToken значение ""
686 Если !Ini.GetBool("/Script/AndroidFileServerEditor.AndroidFileServerRuntimeSettings", "bIncludeInShipping", out bIncludeInShipping)
688   Записывает в bIncludeInShipping значение false
690 Если !Ini.GetBool("/Script/AndroidFileServerEditor.AndroidFileServerRuntimeSettings", "bAllowExternalStartInShipping", out bAllowExternalStartInShipping)
692   Записывает в bAllowExternalStartInShipping значение false
695 Если bIsShipping && !(bIncludeInShipping && bAllowExternalStartInShipping)
697   Возвращает false
699 Возвращает bEnablePlugin
```

<a id="sym-6258"></a>

## UseAFS

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 702 · method

```
UseAFS(UnrealAppConfig AppConfig)
```

AST · строки 702–714

```
704 Объявляет — AndroidBuild Build = AppConfig.Build as AndroidBuild;
705 Если Build == null
707   Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for Android!", AppConfig.Build.GetType());
710 Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
711 Записывает в ParsedAFSToken значение Build.ParsedAFSToken
713 Возвращает UsingAndroidFileServer(AppConfig.ProjectFile, Build.Configuration, out _, out _, out _, out _, out _, bUseAFSWithoutToken, ParsedAFSToken)
```

<a id="sym-6259"></a>

## RunAdbDeviceCommand

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 725 · method

```
RunAdbDeviceCommand(string Args, bool Wait = true, bool bShouldLogCommand = false, bool bPauseErrorParsing = false, int TimeoutSec = 60 * 15)
```

AST · строки 725–733

```
727 Если string.IsNullOrEmpty(DeviceName) == false
729   Записывает в Args значение string.Format("-s {0} {1}", DeviceName, Args)
732 Возвращает RunAdbGlobalCommand(Args, Wait, bShouldLogCommand, bPauseErrorParsing, TimeoutSec)
```

<a id="sym-6260"></a>

## RunAFSDeviceCommand

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 735 · method

```
RunAFSDeviceCommand(string Args, bool Wait = true, bool bShouldLogCommand = false, bool bPauseErrorParsing = false, int TimeoutSec = 60 * 15)
```

AST · строки 735–743

```
737 Если string.IsNullOrEmpty(DeviceName) == false
739   Записывает в Args значение string.Format("-s {0} {1}", DeviceName, Args)
742 Возвращает RunAFSGlobalCommand(Args, Wait, bShouldLogCommand, bPauseErrorParsing, TimeoutSec)
```

<a id="sym-6261"></a>

## RunAdbDeviceCommandAndGetOutput

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 751 · method

```
RunAdbDeviceCommandAndGetOutput(string Args)
```

AST · строки 751–766

```
753 Если string.IsNullOrEmpty(DeviceName) == false
755   Записывает в Args значение string.Format("-s {0} {1}", DeviceName, Args)
758 Объявляет — IProcessResult Result = RunAdbGlobalCommand(Args);
760 Если Result.ExitCode != 0
762   Выбрасывает исключение — throw new DeviceException("adb command {0} failed. {1}", Args, Result.Output);
765 Возвращает Result.Output
```

<a id="sym-6262"></a>

## RunAdbGlobalCommand

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 776 · method

```
RunAdbGlobalCommand(string Args, bool Wait = true, bool bShouldLogCommand = false, bool bPauseErrorParsing = false, int TimeoutSec = 60 * 15)
```

AST · строки 776–807

```
778 Объявляет — CommandUtils.ERunOptions RunOptions = CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.SpewIsVerbose;
779 Обновляет RunOptions операцией |= с Log.IsVeryVerbose ? ERunOptions.AllowSpew : ERunOptions.NoLoggingOfRunCommand
781 Если bShouldLogCommand
783   Вызывает Log.Verbose("Running ADB Command: adb {0}", Args)
786 Объявляет — IProcessResult Process;
788 Область использования — using (bPauseErrorParsing ? new ScopedSuspendECErrorParsing() : null)
790   Записывает в Process значение AndroidPlatform.RunAdbCommand(null, null, Args, null, RunOptions)
792   Если Wait
794     Вызывает Process.ProcessObject.WaitForExit(TimeoutSec * 1000)
796     Если !Process.HasExited
798       Вызывает Log.Info("ADB Command 'adb {Args}' timed out after {Timeout} sec.", Args, TimeoutSec)
800       Вызывает Process.ProcessObject?.Kill()
801       Вызывает Process.ProcessObject?.WaitForExit(15000)
806 Возвращает Process
```

<a id="sym-6263"></a>

## RunAdbCommandNoWait

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 814 · method

```
RunAdbCommandNoWait(string Args, string LocalCache)
```

AST · строки 814–825

```
816 Если string.IsNullOrEmpty(DeviceName) == false
818   Записывает в Args значение string.Format("-s {0} {1}", DeviceName, Args)
820 Объявляет — CommandUtils.ERunOptions RunOptions = CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.SpewIsVerbose;
821 Обновляет RunOptions операцией |= с Log.IsVeryVerbose ? ERunOptions.AllowSpew : ERunOptions.NoLoggingOfRunCommand
823 Объявляет — string AdbCommand = Environment.ExpandEnvironmentVariables("%ANDROID_HOME%/platform-tools/adb" + (OperatingSystem.IsWindows() ? ".exe" : ""));
824 Возвращает new LongProcessResult(AdbCommand, Args, RunOptions, LocalCache: LocalCache)
```

<a id="sym-6264"></a>

## RunAFSGlobalCommand

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 827 · method

```
RunAFSGlobalCommand(string Args, bool Wait = true, bool bShouldLogCommand = false, bool bPauseErrorParsing = false, int TimeoutSec = 60 * 15)
```

AST · строки 827–866

```
829 Объявляет — CommandUtils.ERunOptions RunOptions = CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.SpewIsVerbose;
831 Если Log.IsVeryVerbose
833   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.AllowSpew
836 Иначе
837   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.NoLoggingOfRunCommand
840 Если bShouldLogCommand
842   Вызывает Log.Verbose("Running AFS Command: UnrealAndroidFileTool {0}", Args)
845 Объявляет — IProcessResult Process;
847 Область использования — using (bPauseErrorParsing ? new ScopedSuspendECErrorParsing() : null)
849   Записывает в Process значение AndroidPlatform.RunAFSCommand(null, null, Args, null, RunOptions)
851   Если Wait
853     Вызывает Process.ProcessObject.WaitForExit(TimeoutSec * 1000)
855     Если !Process.HasExited
857       Вызывает Log.Info("AFS Command 'UnrealAndroidFileTool {Args}' timed out after {Timeout} sec.", Args, TimeoutSec)
859       Вызывает Process.ProcessObject?.Kill()
860       Вызывает Process.ProcessObject?.WaitForExit(15000)
865 Возвращает Process
```

<a id="sym-6265"></a>

## GetDefaultDevices

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 869 · method

```
GetDefaultDevices()
```

AST · строки 869–872

```
871 Возвращает GetAllAvailableDevices().Select(Device => new TargetDeviceAndroid(Device)).ToArray()
```

<a id="sym-6266"></a>

## PostRunCleanup

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 874 · method

```
PostRunCleanup(UnrealAppConfig AppConfig, string Package)
```

AST · строки 874–890

```
878 Если string.IsNullOrEmpty(CommandLineFilePath) == false
880   Вызывает Log.Verbose("Removing {0}", CommandLineFilePath)
881   Если UseAFS(AppConfig)
883     Вызывает DeleteFileFromDevice(Package, "^commandfile", AppConfig.ProjectFile, AppConfig.Configuration)
886   Иначе
887     Вызывает DeleteFileFromDevice(Package, CommandLineFilePath)
```

<a id="sym-6267"></a>

## AFSGetFileInfo

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 892 · method

```
AFSGetFileInfo(string PackageName, string AFSToken, string FileName)
```

AST · строки 892–951

```
894 Объявляет — IProcessResult result;
895 Если FileName.StartsWith("^")
898   Объявляет — string ActualFileName = "";
899   Записывает в result значение RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" query", PackageName, AFSToken))
900   Объявляет — string[] mappings = result.Output.Split(new[] { "\r\n" }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
901   Перебор — foreach (string mapping in mappings)
903     Объявляет — string[] FromTo = mapping.Split(new[] { " " }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
904     Если FromTo.Length != 2
906       Переходит к следующей итерации — continue;
908     Если FromTo[0] == FileName
910       Записывает в ActualFileName значение Path.GetFileName(FromTo[1])
911       Выходит из ближайшего цикла или switch — break;
915   Если string.IsNullOrEmpty(ActualFileName)
917     Возвращает ""
922   Записывает в result значение RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" ls -ls \"^obb\"", PackageName, AFSToken))
923   Объявляет — string[] ObbFiles = result.Output.Split(new[] { "\r\n" }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
924   Перебор — foreach (string file in ObbFiles)
926     Если file.Contains(ActualFileName)
928       Возвращает file
933   Записывает в result значение RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" ls -ls \"^project\"", PackageName, AFSToken))
934   Объявляет — string[] ProjectFiles = result.Output.Split(new[] { "\r\n" }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
935   Перебор — foreach (string file in ProjectFiles)
937     Если file.Contains(ActualFileName)
939       Возвращает file
944   Возвращает ""
947 Иначе
949   Возвращает ""
```

<a id="sym-6268"></a>

## CopyFileToDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 953 · method

```
CopyFileToDevice(string PackageName, string SourcePath, string DestPath, FileReference ProjectFile = null, UnrealTargetConfiguration Configuration = UnrealTargetConfiguration.Unknown, bool IgnoreDependencies = false)
```

AST · строки 953–1152

```
956 Объявляет — string AFSToken;
957 Объявляет — bool UseAFS = UsingAndroidFileServer(ProjectFile, Configuration, out _, out AFSToken, out _, out _, out _, bUseAFSWithoutToken, ParsedAFSToken);
958 Объявляет — bool IsAPK = string.Equals(Path.GetExtension(SourcePath), ".apk", StringComparison.OrdinalIgnoreCase);
963 Объявляет — DateTime LocalModifiedTime = File.GetLastWriteTime(SourcePath);
966 Если !Globals.IsRunningDev && IsAPK && !UseAFS
968   Если Path.GetFileName(SourcePath).StartsWith("AFS_")
970     Записывает в SourcePath значение SourcePath.Replace("AFS_", "")
974 Объявляет — string QuotedSourcePath = SourcePath;
975 Если SourcePath.Contains(" ")
977   Записывает в QuotedSourcePath значение '"' + SourcePath + '"'
981 Объявляет — string DestHash = ContentHash.MD5(DestPath).ToString();
982 Объявляет — string DependencyCacheDir = "/sdcard/gdeps";
983 Объявляет — string DepFile = string.Format("{0}/{1}", DependencyCacheDir, DestHash);
985 Объявляет — IProcessResult AdbResult = null;
989 Объявляет — string CurrentFileInfo = null;
991 Если IsAPK
994   Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell dumpsys package {0} | grep lastUpdateTime", PackageName))
996   Если AdbResult.ExitCode == 0
998     Записывает в CurrentFileInfo значение AdbResult.Output.ToString().Trim()
1002 Иначе
1004   Если UseAFS
1006     Записывает в CurrentFileInfo значение AFSGetFileInfo(PackageName, AFSToken, DestPath)
1009   Иначе
1010     Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell ls -l {0}", DestPath))
1011     Если AdbResult.ExitCode == 0
1013       Записывает в CurrentFileInfo значение AdbResult.Output.ToString().Trim()
1019 Объявляет — bool SkipInstall = false;
1022 Если string.IsNullOrEmpty(CurrentFileInfo) == false
1025   Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell cat {0}", DepFile))
1027   Если AdbResult.ExitCode == 0
1030     Объявляет — string[] DepLines = AdbResult.Output.ToString().Split(new[] { "###" }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
1032     Если DepLines.Length >= 2
1034       Объявляет — string InstalledSourceModifiedTime = DepLines[0];
1035       Объявляет — string InstalledFileInfo = DepLines[1];
1037       Если InstalledSourceModifiedTime == LocalModifiedTime.ToString() && CurrentFileInfo == InstalledFileInfo
1040         Записывает в SkipInstall значение true
1046 Если SkipInstall && IgnoreDependencies == false
1048   Вызывает Log.Info("Skipping install of {0} - remote file up to date", Path.GetFileName(SourcePath))
1051 Иначе
1052   Если IsAPK
1055     Объявляет — string AdbCommand = string.Format("uninstall {0}", PackageName);
1056     Записывает в AdbResult значение RunAdbDeviceCommand(AdbCommand)
1058     Вызывает Log.Info("Installing {0} to {1}", SourcePath, Name)
1060     Записывает в AdbCommand значение string.Format("install {0}", QuotedSourcePath)
1061     Записывает в AdbResult значение RunAdbDeviceCommand(AdbCommand)
1063     Если AdbResult.ExitCode != 0
1065       Выбрасывает исключение — throw new DeviceException("Failed to install {0}. Error {1}", SourcePath, AdbResult.Output);
1069     Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell dumpsys package {0} | grep lastUpdateTime", PackageName))
1070     Записывает в CurrentFileInfo значение AdbResult.Output.ToString().Trim()
1073   Иначе
1074     Объявляет — string FileDirectory = Path.GetDirectoryName(DestPath).Replace('\\', '/');
1076     Если UseAFS
1078       Вызывает Log.Info("Copying {0} to {1} via AFS", QuotedSourcePath, DestPath)
1079       Записывает в AdbResult значение RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" push \"{2}\" \"{3}\"", PackageName, AFSToken, SourcePath, DestPath), TimeoutSec: MaxInstallTime)
1082     Иначе
1083       Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}/", FileDirectory))
1085       Вызывает Log.Info("Copying {0} to {1} via adb push", QuotedSourcePath, DestPath)
1086       Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("push {0} {1}", QuotedSourcePath, DestPath), TimeoutSec: MaxInstallTime)
1091     Если AdbResult.ExitCode != 0
1093       Если (AdbResult.Output.Contains("couldn't read from device") || AdbResult.Output.Contains("offline")) && !IsConnected
1095         Вызывает Log.Info("Lost connection with device '{Name}'.", Name)
1098         Если Connect()
1100           Если UseAFS
1102             Вызывает Log.Info("Retrying to copy via AFS...")
1103             Записывает в AdbResult значение RunAFSDeviceCommand(string.Format("-p {0} -k {1} push \"{2}\" \"{3}\"", PackageName, AFSToken, SourcePath, DestPath), TimeoutSec: MaxInstallTime)
1106           Иначе
1107             Вызывает Log.Info("Retrying to copy via adb push...")
1108             Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("push {0} {1}", QuotedSourcePath, DestPath), TimeoutSec: MaxInstallTime)
1110           Если AdbResult.ExitCode != 0
1112             Выбрасывает исключение — throw new DeviceException("Failed to push {0} to device. Error {1}", SourcePath, AdbResult.Output);
1116         Иначе
1117           Выбрасывает исключение — throw new DeviceException("Failed to reconnect {0}", Name);
1121       Иначе
1122         Выбрасывает исключение — throw new DeviceException("Failed to push {0} to device. Error {1}", SourcePath, AdbResult.Output);
1127     Если UseAFS
1129       Записывает в CurrentFileInfo значение AFSGetFileInfo(PackageName, AFSToken, DestPath)
1132     Иначе
1133       Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell ls -l {0}", DestPath))
1134       Записывает в CurrentFileInfo значение AdbResult.Output.ToString().Trim()
1139   Объявляет — string DepContents = LocalModifiedTime + "###" + CurrentFileInfo;
1142   Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}", DependencyCacheDir))
1143   Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell echo \"{0}\" > {1}", DepContents, DepFile))
1145   Если AdbResult.ExitCode != 0
1147     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to write dependency file {File}", DepFile)
1151 Возвращает true
```

<a id="sym-6269"></a>

## AllowDeviceSleepState

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1154 · method

```
AllowDeviceSleepState(bool bAllowSleep)
```

AST · строки 1154–1158

```
1156 Объявляет — string CommandLine = "shell svc power stayon " + (bAllowSleep ? "false" : "usb");
1157 Вызывает RunAdbDeviceCommand(CommandLine, true, false, true)
```

<a id="sym-6270"></a>

## EnablePermissions

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1162 · method

```
EnablePermissions(string AndroidPackageName)
```

AST · строки 1162–1173

```
1164 Объявляет — List<string> Permissions = new List<string> { "POST_NOTIFICATIONS", "WRITE_EXTERNAL_STORAGE", "READ_EXTERNAL_STORAGE", "GET_ACCOUNTS", "RECORD_AUDIO" };
1165 Вызывает Permissions.ForEach(Permission => { string CommandLine = string.Format("shell pm grant {0} android.permission.{1}", AndroidPackageName, Permission); Log.Verbose(string.Format("Enabling permission: {0} {1}", AndroidPackageName, Permission)); RunAdbDeviceCommand(CommandLine, true, false, true); })
1171 Вызывает Log.Verbose($"Enabling permission: {AndroidPackageName} MANAGE_EXTERNAL_STORAGE")
1172 Вызывает RunAdbDeviceCommand($"shell appops set {AndroidPackageName} MANAGE_EXTERNAL_STORAGE allow")
```

<a id="sym-6271"></a>

## KillRunningProcess

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1175 · method

```
KillRunningProcess(string AndroidPackageName)
```

AST · строки 1175–1180

```
1177 Вызывает Log.Verbose("{0}: Killing process '{1}' ", ToString(), AndroidPackageName)
1178 Объявляет — string KillProcessCommand = string.Format("shell am force-stop {0}", AndroidPackageName);
1179 Вызывает RunAdbDeviceCommand(KillProcessCommand)
```

<a id="sym-6272"></a>

## CopyOBBFiles

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1182 · method

```
CopyOBBFiles(UnrealAppConfig AppConfig, Dictionary<string, string> OBBFiles, string Package)
```

AST · строки 1182–1271

```
1184 Объявляет — bool bAFSEnablePlugin;
1185 Объявляет — string AFSToken = "";
1186 Объявляет — bool bIsShipping;
1187 Объявляет — bool bAFSIncludeInShipping;
1188 Объявляет — bool bAFSAllowExternalStartInShipping;
1189 Объявляет — bool useADB = true;
1190 Если AppConfig != null
1192   Объявляет — AndroidBuild Build = AppConfig.Build as AndroidBuild;
1193   Если Build == null
1195     Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for Android!", AppConfig.Build.GetType());
1198   Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
1199   Записывает в ParsedAFSToken значение Build.ParsedAFSToken
1201   Если UsingAndroidFileServer(AppConfig.ProjectFile, Build.Configuration, out bAFSEnablePlugin, out AFSToken, out bIsShipping, out bAFSIncludeInShipping, out bAFSAllowExternalStartInShipping, bUseAFSWithoutToken, ParsedAFSToken)
1203     Записывает в useADB значение false
1207 Если useADB
1209   Объявляет — string OBBRemoteDestination = string.Format("{0}/Android/obb/{1}", StoragePath, Package);
1212   Вызывает RunAdbDeviceCommand(string.Format("shell rm {0}", OBBRemoteDestination))
1213   Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}", OBBRemoteDestination))
1216 Иначе
1217   Вызывает RunAFSDeviceCommand(string.Format("-p {0} -k {1} rm {2}", Package, AFSToken, "^mainobb"))
1218   Вызывает RunAFSDeviceCommand(string.Format("-p {0} -k {1} rm {2}", Package, AFSToken, "^patchobb"))
1219   Цикл — for (int i = 1; i <= 32; i++)
1221     Объявляет — string overflowobb = string.Format("^overflow{0}obb", i);
1222     Вызывает RunAFSDeviceCommand(string.Format("-p {0} -k {1} rm {2}", Package, AFSToken, overflowobb))
1228 Объявляет — string PackageInfo = RunAdbDeviceCommand(string.Format("shell dumpsys package {0} | grep versionCode", Package)).Output;
1229 Объявляет — var Match = Regex.Match(PackageInfo, @"versionCode=([\d\.]+)\s");
1230 Если Match.Success == false
1232   Выбрасывает исключение — throw new AutomationException("Failed to find version info for APK!");
1234 Объявляет — string PackageVersion = Match.Groups[1].ToString();
1236 Перебор — foreach (KeyValuePair<string, string> Pair in OBBFiles)
1238   Объявляет — string SourceFile = Pair.Key;
1239   Объявляет — string DestinationFile = Pair.Value;
1241   Если useADB
1244     Объявляет — Match OBBMatch = Regex.Match(SourceFile, @"\.(\d+)\.com.*\.obb");
1245     Если OBBMatch.Success
1247       Объявляет — string StrippedObb = Path.GetFileName(SourceFile.Replace(".Client.obb", ".obb").Replace(OBBMatch.Groups[1].ToString(), PackageVersion));
1248       Записывает в DestinationFile значение StoragePath + "/Android/obb/" + Package + "/" + StrippedObb
1251     Записывает в DestinationFile значение Regex.Replace(DestinationFile, "%STORAGE%", StoragePath, RegexOptions.IgnoreCase)
1252     Вызывает CopyFileToDevice(null, SourceFile, DestinationFile, AppConfig.ProjectFile, AppConfig.Configuration)
1255   Иначе
1256     Объявляет — string Filename = Path.GetFileName(SourceFile);
1257     Объявляет — string[] parts = Filename.Split(new[] { "." }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
1259     Если parts[parts.Length - 1] == "obb"
1261       Объявляет — string obbname = string.Format("^{0}obb", parts[0]);
1262       Вызывает CopyFileToDevice(Package, SourceFile, obbname, AppConfig.ProjectFile, AppConfig.Configuration)
1265     Иначе
1266       Записывает в DestinationFile значение Regex.Replace(DestinationFile, "%STORAGE%", StoragePath, RegexOptions.IgnoreCase)
1267       Вызывает CopyFileToDevice(Package, SourceFile, DestinationFile, AppConfig.ProjectFile, AppConfig.Configuration)
```

<a id="sym-6273"></a>

## CopyCommandlineFile

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1273 · method

```
CopyCommandlineFile(UnrealAppConfig AppConfig, string Commandline, string Package, string Project, bool bUseExternalFileDirectory)
```

AST · строки 1273–1298

```
1275 Объявляет — string ExternalStoragePath = StoragePath + "/UnrealGame/" + Project;
1276 Объявляет — string ExternalFilesPath = StoragePath + "/Android/data/" + Package + "/files/UnrealGame/" + Project;
1277 Объявляет — string DeviceBaseDir = bUseExternalFileDirectory ? ExternalFilesPath : ExternalStoragePath;
1278 Записывает в CommandLineFilePath значение string.Format("{0}/UECommandLine.txt", DeviceBaseDir)
1280 Вызывает PostRunCleanup(AppConfig, Package)
1283 Объявляет — string CommandLineTmpFile = Path.GetTempFileName();
1286 Вызывает File.WriteAllText(CommandLineTmpFile, Commandline + "    ")
1288 Если UseAFS(AppConfig)
1290   Вызывает CopyFileToDevice(Package, CommandLineTmpFile, "^commandfile", AppConfig.ProjectFile, AppConfig.Configuration)
1293 Иначе
1294   Вызывает CopyFileToDevice(Package, CommandLineTmpFile, CommandLineFilePath)
1297 Вызывает File.Delete(CommandLineTmpFile)
```

<a id="sym-6274"></a>

## DeleteFileFromDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1300 · method

```
DeleteFileFromDevice(string Package, string DestPath, FileReference ProjectFile = null, UnrealTargetConfiguration Configuration = UnrealTargetConfiguration.Unknown)
```

AST · строки 1300–1316

```
1303 Объявляет — string AFSToken;
1304 Объявляет — bool UseAFS = UsingAndroidFileServer(ProjectFile, Configuration, out _, out AFSToken, out _, out _, out _, bUseAFSWithoutToken, ParsedAFSToken);
1306 Объявляет — IProcessResult AdbResult;
1307 Если UseAFS
1309   Записывает в AdbResult значение RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" rm \"{2}\"", Package, AFSToken, DestPath))
1312 Иначе
1313   Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell rm -f {0}", DestPath))
1315 Возвращает AdbResult.ExitCode == 0
```

<a id="sym-6275"></a>

## GetAllConnectedDevices

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1322 · method

```
GetAllConnectedDevices()
```

AST · строки 1322–1334

```
1324 Объявляет — var Result = RunAdbGlobalCommand("devices");
1326 Объявляет — MatchCollection DeviceMatches = Regex.Matches(Result.Output, @"^([\d\w\.\:\-]{6,32})\s+(\w+)", RegexOptions.Multiline);
1328 Объявляет — var DeviceList = DeviceMatches.Cast<Match>().ToDictionary( M => M.Groups[1].ToString(), M => M.Groups[2].ToString().ToLower() );
1333 Возвращает DeviceList
```

<a id="sym-6276"></a>

## GetAllAvailableDevices

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1336 · method

```
GetAllAvailableDevices()
```

AST · строки 1336–1340

```
1338 Объявляет — var AllDevices = GetAllConnectedDevices();
1339 Возвращает AllDevices.Keys.Where(D => AllDevices[D] == "device")
```

<a id="sym-6277"></a>

## StartScreenshotLoop

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1342 · method

```
StartScreenshotLoop()
```

AST · строки 1342–1351

```
1344 Объявляет — TimeSpan Period = TimeSpan.FromSeconds(30);
1345 Записывает в ScreenshotTrigger значение new AutoResetEvent(false)
1347 Цикл с условием — while (!ScreenshotTrigger.WaitOne(Period))
1349   Вызывает TakeScreenshot(string.Empty)
```

<a id="sym-6278"></a>

## StopScreenshotLoop

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1356 · method

```
StopScreenshotLoop(string OutputDirectory = "")
```

AST · строки 1356–1394

```
1358 Если ScreenshotThread == null || ScreenshotTrigger == null
1360   Вызывает Log.Verbose("Attempted to end the screenshot loop before it started. Ignoring.")
1361   Завершает вызов без значения
1364 Вызывает ScreenshotTrigger.Set()
1365 Вызывает ScreenshotThread.Join()
1366 Записывает в ScreenshotThread значение null
1367 Записывает в ScreenshotTrigger значение null
1369 Если !string.IsNullOrEmpty(OutputDirectory)
1371   Защищённый блок — try
1373     Если !DirectoryExists(OutputDirectory)
1375       Вызывает CreateDirectory(OutputDirectory)
1378     Вызывает RunAdbDeviceCommand(string.Format($"pull /sdcard/Screenshots {OutputDirectory}"))
1379     Объявляет — var files = Directory.GetFiles(OutputDirectory);
1380     Перебор — foreach (var file in files)
1382       Вызывает Log.Info("{0}", file)
1384     Вызывает Log.Info("Pulling Screenshots from phone to {OutputDirectory}", OutputDirectory)
1385     Вызывает RunAdbDeviceCommand("shell rm -r /sdcard/Screenshots")
1388     Обработчик исключения — catch (Exception Ex)
1390       Вызывает Log.Info("Encountered an {ExceptionType} when trying to copy screenshots to requested output directory. " + "Screenshots will not be available: {ExceptionMessage}", Ex.GetType().Name, Ex.Message)
```

<a id="sym-6279"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1398 · method

```
TakeScreenshot(string ScreenshotName)
```

AST · строки 1398–1415

```
1400 Если string.IsNullOrEmpty(ScreenshotName)
1402   Записывает в ScreenshotName значение $"{DateTime.Now.ToString("yy-MM-dd-HH-mm-ss-ff")}.png"
1404 Защищённый блок — try
1406   Вызывает RunAdbDeviceCommand("shell mkdir -p /sdcard/Screenshots/")
1407   Вызывает RunAdbDeviceCommand(string.Format($"shell screencap -p /sdcard/Screenshots/{ScreenshotName}"))
1409   Вызывает Log.Verbose("Saved screenshot: {ScreenshotFile}", ScreenshotName)
1411   Обработчик исключения — catch (Exception Ex)
1413     Вызывает Log.Info("Encountered an {ExceptionType} when trying to capture a screenshot: {ExceptionMessage}", Ex.GetType().Name, Ex.Message)
```

<a id="sym-6280"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1418 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 1418–1684

```
1421 Объявляет — AndroidBuild Build = AppConfig.Build as AndroidBuild;
1424 Если Build == null
1426   Выбрасывает исключение — throw new AutomationException("Invalid build for Android!");
1429 Объявляет — bool bAFSEnablePlugin;
1430 Объявляет — string AFSToken = "";
1431 Объявляет — bool bIsShipping;
1432 Объявляет — bool bAFSIncludeInShipping;
1433 Объявляет — bool bAFSAllowExternalStartInShipping;
1434 Объявляет — bool useADB = true;
1436 Записывает в bUseAFSWithoutToken значение Build.UseAFSWithoutToken
1437 Записывает в ParsedAFSToken значение Build.ParsedAFSToken
1438 Если AppConfig != null
1440   Если UsingAndroidFileServer(AppConfig.ProjectFile, Build.Configuration, out bAFSEnablePlugin, out AFSToken, out bIsShipping, out bAFSIncludeInShipping, out bAFSAllowExternalStartInShipping, bUseAFSWithoutToken, ParsedAFSToken)
1442     Записывает в useADB значение false
1447 Вызывает KillRunningProcess(Build.AndroidPackageName)
1451 Объявляет — string ExternalStoragePath = StoragePath + "/UnrealGame/" + AppConfig.ProjectName;
1452 Объявляет — string ExternalFilesPath = StoragePath + "/Android/data/" + Build.AndroidPackageName + "/files/UnrealGame/" + AppConfig.ProjectName;
1453 Объявляет — string DeviceBaseDir = Build.UsesExternalFilesDir ? ExternalFilesPath : ExternalStoragePath;
1456 Объявляет — string ApkPath = Build.SourceApkPath;
1459 Записывает в DeviceExternalStorageSavedPath значение string.Format("{0}/{1}/Saved", ExternalStoragePath, AppConfig.ProjectName)
1460 Записывает в DeviceExternalFilesSavedPath значение string.Format("{0}/{1}/Saved", ExternalFilesPath, AppConfig.ProjectName)
1461 Записывает в DeviceLogPath значение string.Format("{0}/Logs/{1}.log", Build.UsesPublicLogs ? DeviceExternalFilesSavedPath : DeviceExternalStorageSavedPath, AppConfig.ProjectName)
1462 Записывает в DeviceArtifactPath значение Build.UsesExternalFilesDir ? DeviceExternalFilesSavedPath : DeviceExternalStorageSavedPath
1465 Объявляет — string OBBRemoteDestination = string.Format("{0}/Android/obb/{1}", StoragePath, Build.AndroidPackageName);
1467 Вызывает Log.Info("DeviceBaseDir: " + DeviceBaseDir)
1468 Вызывает Log.Info("DeviceExternalStorageSavedPath: " + DeviceExternalStorageSavedPath)
1469 Вызывает Log.Info("DeviceExternalFilesSavedPath: " + DeviceExternalFilesSavedPath)
1470 Вызывает Log.Info("DeviceLogPath: " + DeviceLogPath)
1471 Вызывает Log.Info("DeviceArtifactPath: " + DeviceArtifactPath)
1474 Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}", DeviceExternalStorageSavedPath))
1475 Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}", DeviceExternalFilesSavedPath))
1477 Если AppConfig.FullClean
1479   Вызывает Log.Info("Fully cleaning console before install...")
1480   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/UnrealGame/*", StoragePath))
1481   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Android/data/{1}/files/*", StoragePath, Build.AndroidPackageName))
1482   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/obb/{1}/*", StoragePath, Build.AndroidPackageName))
1483   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Android/obb/{1}/*", StoragePath, Build.AndroidPackageName))
1484   Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}/Download/*", StoragePath))
1487 Если !AppConfig.SkipInstall
1489   Если Globals.Params.ParseParam("cleandevice") || AppConfig.FullClean
1492     Вызывает Log.Info("Cleaning previous builds due to presence of -cleandevice")
1495     Вызывает Log.Info("Uninstalling {0}", Build.AndroidPackageName)
1496     Вызывает RunAdbDeviceCommand(string.Format("uninstall {0}", Build.AndroidPackageName))
1499     Вызывает Log.Info("Removing {0}", DeviceExternalStorageSavedPath)
1500     Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}", DeviceExternalStorageSavedPath))
1502     Вызывает Log.Info("Removing {0}", OBBRemoteDestination)
1503     Вызывает RunAdbDeviceCommand(string.Format("shell rm -r {0}", OBBRemoteDestination))
1507   Если Globals.Params.ParseParam("dev")
1511     Объявляет — string ApkFileName2 = UnrealHelpers.GetExecutableName(AppConfig.ProjectName, UnrealTargetPlatform.Android, AppConfig.Configuration, AppConfig.ProcessType, "apk");
1513     Объявляет — string LocalAPK = Path.Combine(Environment.CurrentDirectory, AppConfig.ProjectName, "Binaries/Android", ApkFileName2);
1515     Объявляет — bool LocalFileExists = File.Exists(LocalAPK);
1516     Объявляет — bool LocalFileNewer = LocalFileExists && File.GetLastWriteTime(LocalAPK) > File.GetLastWriteTime(ApkPath);
1518     Вызывает Log.Verbose("Checking for newer binary at {0}", LocalAPK)
1519     Вызывает Log.Verbose("LocalFile exists: {0}. Newer: {1}", LocalFileExists, LocalFileNewer)
1521     Если LocalFileExists && LocalFileNewer
1523       Записывает в ApkPath значение LocalAPK
1527   Объявляет — bool NoPlayProtect = Globals.Params.ParseParam("no-play-protect");
1528   Если NoPlayProtect
1530     Записывает в NoPlayProtectSetting значение RunAdbDeviceCommandAndGetOutput("shell settings get global package_verifier_user_consent")
1531     Если NoPlayProtectSetting != "-1"
1533       Вызывает Log.Verbose("Removing play protect for this session...")
1534       Вызывает RunAdbDeviceCommand("shell settings put global package_verifier_user_consent -1")
1539   Вызывает CopyFileToDevice(Build.AndroidPackageName, ApkPath, string.Empty, AppConfig.ProjectFile, AppConfig.Configuration)
1542   Если useADB
1544     Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}/", DeviceExternalStorageSavedPath))
1545     Вызывает RunAdbDeviceCommand(string.Format("shell mkdir -p {0}/", DeviceExternalFilesSavedPath))
1548   Иначе
1549     Вызывает RunAFSDeviceCommand(string.Format("-p {0} -k {1} mkdir \"^saved\"", Build.AndroidPackageName, AFSToken))
1554 Объявляет — Dictionary<string, string> FilesToInstall = new Dictionary<string, string>();
1556 Вызывает Console.WriteLine("trying to copy files over.")
1557 Если AppConfig.FilesToCopy != null
1559   Если LocalDirectoryMappings.Count == 0
1561     Вызывает Console.WriteLine("Populating Directory")
1562     Вызывает PopulateDirectoryMappings(AppConfig)
1564   Перебор — foreach (UnrealFileToCopy FileToCopy in AppConfig.FilesToCopy)
1566     Объявляет — string PathToCopyTo = Path.Combine(LocalDirectoryMappings[FileToCopy.TargetBaseDirectory], FileToCopy.TargetRelativeLocation);
1567     Если File.Exists(FileToCopy.SourceFileLocation)
1569       Объявляет — FileInfo SrcInfo = new FileInfo(FileToCopy.SourceFileLocation);
1570       Записывает в SrcInfo.IsReadOnly значение false
1571       Вызывает FilesToInstall.Add(FileToCopy.SourceFileLocation, PathToCopyTo.Replace("\\", "/"))
1575     Иначе
1576       Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "File to copy {File} not found", FileToCopy)
1581 Если !AppConfig.SkipInstall
1585   Объявляет — string PackageInfo = RunAdbDeviceCommand(string.Format("shell dumpsys package {0} | grep versionCode", Build.AndroidPackageName)).Output;
1586   Объявляет — var Match = Regex.Match(PackageInfo, @"versionCode=([\d\.]+)\s");
1587   Если Match.Success == false
1589     Выбрасывает исключение — throw new AutomationException("Failed to find version info for APK!");
1591   Объявляет — string PackageVersion = Match.Groups[1].ToString();
1593   Вызывает Build.FilesToInstall.Keys.ToList().ForEach(K => { string SrcPath = K; string SrcFile = Path.GetFileName(SrcPath); string DestPath = Build.FilesToInstall[K]; string DestFile = Path.GetFileName(DestPath); // If we installed a new APK we need to change the package version Match OBBMatch = Regex.Match(SrcFile, @"\.(\d+)\.com.*\.obb"); if (OBBMatch.Success) { DestPath = StoragePath + "/Android/obb/" + Build.AndroidPackageName + "/" + SrcFile.Replace(".Client.obb", ".obb").Replace(OBBMatch.Groups[1].ToString(), PackageVersion); } DestPath = Regex.Replace(DestPath, "%STORAGE%", StoragePath, RegexOptions.IgnoreCase); FilesToInstall.Add(SrcPath, DestPath); })
1614   Объявляет — IProcessResult AdbResult;
1615   Записывает в AdbResult значение RunAdbDeviceCommand(string.Format("shell ls {0}", OBBRemoteDestination))
1618   Если AdbResult.ExitCode == 0
1620     Объявляет — string[] Delimiters = { "\r\n", "\n" };
1621     Объявляет — string[] CurrentRemoteFileList = AdbResult.Output.Split(Delimiters, StringSplitOptions.RemoveEmptyEntries);
1622     Цикл — for (int i = 0; i < CurrentRemoteFileList.Length; ++i)
1624       Записывает в CurrentRemoteFileList[i] значение CurrentRemoteFileList[i].Trim()
1627     Объявляет — IEnumerable<string> NewRemoteFileList = FilesToInstall.Values.Select(F => Path.GetFileName(F));
1630     Перебор — foreach (string FileName in CurrentRemoteFileList)
1632       Если FileName.StartsWith(".") || FileName.Length == 0
1634         Переходит к следующей итерации — continue;
1637       Если NewRemoteFileList.Contains(FileName) == false
1639         Вызывает RunAdbDeviceCommand(string.Format("shell rm {0}/{1}", OBBRemoteDestination, FileName))
1644   Вызывает EnablePermissions(Build.AndroidPackageName)
1647   Перебор — foreach (var KV in FilesToInstall)
1649     Объявляет — string LocalFile = KV.Key;
1650     Объявляет — string RemoteFile = KV.Value;
1652     Вызывает Console.WriteLine("Copying {0} to {1}", LocalFile, RemoteFile)
1653     Если useADB
1655       Вызывает CopyFileToDevice(Build.AndroidPackageName, LocalFile, RemoteFile, AppConfig.ProjectFile, AppConfig.Configuration)
1658     Иначе
1659       Объявляет — string Filename = Path.GetFileName(LocalFile);
1660       Объявляет — string[] parts = Filename.ToString().Split(new[] { "." }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()).ToArray();
1662       Если parts[parts.Length - 1] == "obb"
1664         Объявляет — string obbname = string.Format("^{0}obb", parts[0]);
1665         Вызывает CopyFileToDevice(Build.AndroidPackageName, LocalFile, obbname, AppConfig.ProjectFile, AppConfig.Configuration)
1668       Иначе
1669         Вызывает CopyFileToDevice(Build.AndroidPackageName, LocalFile, RemoteFile, AppConfig.ProjectFile, AppConfig.Configuration)
1675 Иначе
1676   Вызывает Log.Info("Skipping install of {0} (-skipdeploy)", Build.AndroidPackageName)
1679 Вызывает CopyCommandlineFile(AppConfig, AppConfig.CommandLine, Build.AndroidPackageName, AppConfig.ProjectName, Build.UsesExternalFilesDir)
1681 Объявляет — AndroidAppInstall AppInstall = new AndroidAppInstall(AppConfig, this, InApkPath: ApkPath, AppConfig.ProjectName, Build.AndroidPackageName, AppConfig.CommandLine, AppConfig.ProjectFile, Build.Configuration);
1683 Возвращает AppInstall
```

<a id="sym-6281"></a>

## AndroidAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1710 · method

```
AndroidAppInstall(UnrealAppConfig InAppConfig, TargetDeviceAndroid InDevice, string InName, string InAndroidPackageName, string InCommandLine, FileReference InProjectFile, UnrealTargetConfiguration InConfiguration, string InAppTag = "UE")
```

Границы Ctags · строки 1710–1720

```
1712 Записывает в AppConfig значение InAppConfig
1713 Записывает в AndroidDevice значение InDevice
1714 Записывает в Name значение InName
1715 Записывает в AndroidPackageName значение InAndroidPackageName
1716 Записывает в CommandLine значение InCommandLine
1717 Записывает в AppTag значение InAppTag
1718 Записывает в ProjectFile значение InProjectFile
1719 Записывает в Configuration значение InConfiguration
```

<a id="sym-6282"></a>

## AndroidAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1722 · method

```
AndroidAppInstall(UnrealAppConfig InAppConfig, TargetDeviceAndroid InDevice, string InApkPath, string InName, string InAndroidPackageName, string InCommandLine, FileReference InProjectFile, UnrealTargetConfiguration InConfiguration, string InAppTag = "UE")
```

Границы Ctags · строки 1722–1733

```
1724 Записывает в AppConfig значение InAppConfig
1725 Записывает в AndroidDevice значение InDevice
1726 Записывает в ApkPath значение InApkPath
1727 Записывает в Name значение InName
1728 Записывает в AndroidPackageName значение InAndroidPackageName
1729 Записывает в CommandLine значение InCommandLine
1730 Записывает в AppTag значение InAppTag
1731 Записывает в ProjectFile значение InProjectFile
1732 Записывает в Configuration значение InConfiguration
```

<a id="sym-6283"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1735 · method

```
Run()
```

AST · строки 1735–1738

```
1737 Возвращает AndroidDevice.Run(this)
```

<a id="sym-6284"></a>

## GetDefaultDevices

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1748 · method

```
GetDefaultDevices()
```

AST · строки 1748–1751

```
1750 Возвращает TargetDeviceAndroid.GetDefaultDevices()
```

<a id="sym-6285"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1800 · method

```
GetLogReader()
```

AST · строки 1800–1804

```
1802 Вызывает CheckGeneratedCrashLog()
1803 Возвращает LogProcess.GetLogReader()
```

<a id="sym-6286"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1806 · method

```
GetLogBufferReader()
```

AST · строки 1806–1806

```
1806 Результат выражения — LogProcess.GetLogBufferReader()
```

<a id="sym-6287"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1808 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 1808–1808

```
1808 Результат выражения — LogProcess.WriteOutputToFile(FilePath) != null
```

<a id="sym-6288"></a>

## AndroidAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1836 · method

```
AndroidAppInstance(TargetDeviceAndroid InDevice, AndroidAppInstall InInstall, IProcessResult InProcess)
```

Границы Ctags · строки 1836–1853

```
1838 Записывает в AndroidDevice значение InDevice
1839 Записывает в Install значение InInstall
1840 Записывает в LaunchProcess значение InProcess
1841 Записывает в LogProcess значение AndroidDevice.RunAdbCommandNoWait($"logcat -s {Install.AppTag} debug Debug DEBUG -v raw", Install.Device.LocalCachePath)
1843 Если Globals.Params.ParseParam("screenrecord")
1845   Вызывает StartRecording()
1849 Если Globals.Params.ParseParam("androiddiagnostics")
1851   Записывает в DiagnosticPingTimer значение new Timer(PingGoogle, null, TimeSpan.FromSeconds(5), TimeSpan.FromSeconds(5))
```

<a id="sym-6289"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1855 · method

```
WaitForExit()
```

AST · строки 1855–1864

```
1857 Если !HasExited
1859   Вызывает LaunchProcess.WaitForExit()
1860   Вызывает LogProcess.StopProcess()
1863 Возвращает ExitCode
```

<a id="sym-6290"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1866 · method

```
Kill(bool GenerateDump)
```

AST · строки 1866–1881

```
1868 Если !HasExited && !AndroidDevice.Disposed
1870   Записывает в WasKilled значение true
1871   Вызывает Install.AndroidDevice.KillRunningProcess(Install.AndroidPackageName)
1872   Вызывает LogProcess.StopProcess()
1873   Вызывает StopRecording()
1875   Если DiagnosticPingTimer != null
1877     Вызывает DiagnosticPingTimer.Dispose()
1878     Записывает в DiagnosticPingTimer значение null
```

<a id="sym-6291"></a>

## StartRecording

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1882 · method

```
StartRecording()
```

AST · строки 1882–1897

```
1884 Объявляет — bool bAlwaysUseAFS = (Install.AppConfig.Build as AndroidBuild)?.UseAFSWithoutToken ?? false;
1885 Объявляет — string RecordingParsedAFSToken = (Install.AppConfig.Build as AndroidBuild)?.ParsedAFSToken;
1887 Если TargetDeviceAndroid.UsingAndroidFileServer(Install.ProjectFile, Install.Configuration, out _, out string AFSToken, out _, out _, out _, bAlwaysUseAFS, RecordingParsedAFSToken)
1889   Вызывает Install.AndroidDevice.RunAFSDeviceCommand(string.Format("-p \"{0}\" -k \"{1}\" mkdir \"^saved/Logs\"", Install.AndroidPackageName, AFSToken))
1892 Иначе
1893   Вызывает Install.AndroidDevice.RunAdbDeviceCommand($"shell mkdir -p {Install.AndroidDevice.DeviceArtifactPath}/Logs/")
1895 Записывает в Recorder значение new AdbScreenRecorder()
1896 Вызывает Recorder.StartRecording(Install.AndroidDevice.DeviceName, $"{Install.AndroidDevice.DeviceArtifactPath}/Logs/screen_recording.mp4")
```

<a id="sym-6292"></a>

## StopRecording

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1899 · method

```
StopRecording()
```

AST · строки 1899–1907

```
1901 Если Recorder != null
1903   Вызывает Recorder.StopRecording()
1904   Вызывает Recorder.Dispose()
1905   Записывает в Recorder значение null
```

<a id="sym-6293"></a>

## SaveArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1909 · method

```
SaveArtifacts()
```

AST · строки 1909–1944

```
1911 Вызывает StopRecording()
1913 Если DiagnosticPingTimer != null
1915   Вызывает DiagnosticPingTimer.Dispose()
1916   Записывает в DiagnosticPingTimer значение null
1920 Объявляет — string ArtifactPullCommand = string.Format("pull {0} \"{1}\"", Install.AndroidDevice.DeviceArtifactPath, Install.AndroidDevice.LocalCachePath);
1921 Объявляет — IProcessResult PullCmd = Install.AndroidDevice.RunAdbDeviceCommand(ArtifactPullCommand, bShouldLogCommand: Log.IsVerbose);
1923 Если PullCmd.ExitCode != 0
1925   Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to retrieve artifacts. {Output}", PullCmd.Output)
1929 Объявляет — IProcessResult LogcatResult = Install.AndroidDevice.RunAdbDeviceCommand("logcat -d", bShouldLogCommand: Log.IsVerbose);
1931 Объявляет — string SavedDirectory = Path.Combine(Install.AndroidDevice.LocalCachePath, "Saved");
1932 Объявляет — string LogcatFilename = "Logcat.log";
1934 Если !Directory.Exists(SavedDirectory)
1936   Вызывает Directory.CreateDirectory(SavedDirectory)
1938 Вызывает File.WriteAllText(Path.Combine(SavedDirectory, LogcatFilename), LogcatResult.Output)
1939 Записывает в bHaveSavedArtifacts значение true
1940 Если !Globals.Params.ParseParam("NoAndroidScreenshots")
1942   Вызывает AndroidDevice.StopScreenshotLoop(SavedDirectory)
```

<a id="sym-6294"></a>

## CheckGeneratedCrashLog

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1946 · method

```
CheckGeneratedCrashLog()
```

AST · строки 1946–1958

```
1949 Если HasExited && !bWasCheckedForCrash
1951   Записывает в bWasCheckedForCrash значение true
1952   Объявляет — string CrashLog = AndroidCrashParser.GenerateCrashLog(LogProcess.GetLogReader());
1953   Если !string.IsNullOrEmpty(CrashLog)
1955     Вызывает LogProcess.AppendToOutput(CrashLog, false)
```

<a id="sym-6295"></a>

## IsActivityRunning

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1963 · method

```
IsActivityRunning()
```

AST · строки 1963–1990

```
1965 Если ActivityExited || AndroidDevice.Disposed
1967   Возвращает false
1971 Объявляет — IProcessResult ActivityQuery = AndroidDevice.RunAdbDeviceCommand("shell dumpsys activity -p " + Install.AndroidPackageName + " a");
1974 Объявляет — bool bActivityPresent = ActivityQuery.Output.Contains(Install.AndroidPackageName);
1975 Объявляет — bool bActivityInForeground = ActivityQuery.Output.Contains("ResumedActivity");
1976 Объявляет — bool bHasExited = !bActivityPresent || !bActivityInForeground;
1977 Если bHasExited
1979   Записывает в ActivityExited значение true
1980   Если !LogProcess.HasExited
1983     Вызывает Thread.Sleep(5000)
1984     Вызывает LogProcess.StopProcess()
1986   Вызывает Log.VeryVerbose("{0}: process exited, Activity running={1}, Activity in foreground={2} ", ToString(), bActivityPresent.ToString(), bActivityInForeground.ToString())
1989 Возвращает !bHasExited
```

<a id="sym-6296"></a>

## PingGoogle

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 1991 · method

```
PingGoogle(object State)
```

AST · строки 1991–2020

```
1993 Защищённый блок — try
1995   Объявляет — IProcessResult PingResult = AndroidDevice.RunAdbDeviceCommand("shell ping -c 1 -W 3 www.google.com", bShouldLogCommand: false);
1996   Если PingResult.ExitCode == 0 && !string.IsNullOrWhiteSpace(PingResult.Output)
1998     Объявляет — int TimeIndex = PingResult.Output.IndexOf("time=", StringComparison.Ordinal);
1999     Если TimeIndex >= 0
2001       Объявляет — string AfterTime = PingResult.Output.Substring(TimeIndex + 5);
2002       Объявляет — int EndIndex = AfterTime.IndexOf(' ');
2003       Объявляет — string Rtt = EndIndex >= 0 ? AfterTime.Substring(0, EndIndex) : AfterTime.Trim();
2004       Вызывает Log.Info("Android Diagnostics: Ping google.com: {0}ms", Rtt)
2007     Иначе
2008       Вызывает Log.Info("Android Diagnostics: Ping google.com: no response")
2012   Иначе
2013     Вызывает Log.Info("Android Diagnostics: Ping google.com: FAILED (exit={0})", PingResult.ExitCode)
2016   Обработчик исключения — catch (Exception Ex)
2018     Вызывает Log.Verbose("Android Diagnostics: Exception in ping: {0}", Ex.Message)
```

<a id="sym-6297"></a>

## GenerateCrashLog

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2031 · method

```
GenerateCrashLog(ILogStreamReader LogReader)
```

AST · строки 2031–2055

```
2033 Защищённый блок — try
2035   Объявляет — string SignalInfo;
2036   Объявляет — List<string> Callstack = ParseTombstone(LogReader, out SignalInfo);
2037   Если Callstack == null || Callstack.Count == 0
2039     Возвращает null
2042   Объявляет — StringBuilder CrashLog = new StringBuilder();
2043   Вызывает CrashLog.Append(string.Format("LogCore: Error: === Fatal Error: ===\n"))
2044   Вызывает CrashLog.Append(string.Format("LogCore: Error: {0}\n", SignalInfo))
2045   Вызывает CrashLog.Append(string.Join("\n", Callstack))
2047   Возвращает CrashLog.ToString()
2049   Обработчик исключения — catch (Exception Ex)
2051     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Exception parsing Android crash tombstone {Exception}", Ex.Message)
2054 Возвращает null
```

<a id="sym-6298"></a>

## ParseTombstone

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2057 · method

```
ParseTombstone(ILogStreamReader LogReader, out string SignalInfo)
```

AST · строки 2057–2135

```
2059 Записывает в SignalInfo значение "Android Native Crash"
2061 Объявляет — Regex TombstonePattern = new Regex(@"\*\*\* \*\*\* \*\*\* \*\*\* \*\*\* \*\*\* \*\*\* \*\*\*");
2062 Объявляет — Regex SignalPattern = new Regex(@"signal (\d+) \((\w+)\)");
2063 Объявляет — Regex BacktraceStartPattern = new Regex(@"^\s*backtrace:\s*$", RegexOptions.IgnoreCase);
2064 Объявляет — Regex BacktraceLinePattern = new Regex(@"^\s*#(\d+)\s+pc\s+([0-9a-fA-F]+)\s+(.+?)(?:\s+\((.+?)\))?(?:\s+\(BuildId:\s*([0-9a-fA-F]+)\))?$");
2066 Объявляет — List<string> Callstack = null;
2067 Объявляет — bool InCrash = false;
2068 Объявляет — bool InBacktrace = false;
2070 Вызывает LogReader.SetLineIndex(0)
2071 Перебор — foreach (string Line in LogReader.EnumerateNextLines())
2074   Если !InCrash && TombstonePattern.IsMatch(Line)
2076     Записывает в InCrash значение true
2077     Записывает в Callstack значение new List<string>()
2078     Переходит к следующей итерации — continue;
2081   Если !InCrash
2081     Переходит к следующей итерации — continue;
2084   Если !InBacktrace
2086     Объявляет — Match SignalMatch = SignalPattern.Match(Line);
2087     Если SignalMatch.Success
2089       Объявляет — string SignalNumber = SignalMatch.Groups[1].Value;
2090       Объявляет — string SignalName = SignalMatch.Groups[2].Value;
2091       Записывает в SignalInfo значение string.Format("Android Native Crash: signal {0} ({1})", SignalNumber, SignalName)
2095     Если BacktraceStartPattern.IsMatch(Line)
2097       Записывает в InBacktrace значение true
2101   Иначе
2103     Объявляет — Match BacktraceMatch = BacktraceLinePattern.Match(Line);
2104     Если BacktraceMatch.Success
2106       Объявляет — string Address = BacktraceMatch.Groups[2].Value;
2107       Объявляет — string Path = BacktraceMatch.Groups[3].Value;
2108       Объявляет — string Function = BacktraceMatch.Groups[4].Success ? BacktraceMatch.Groups[4].Value : "";
2111       Объявляет — string Module = System.IO.Path.GetFileName(Path.Split('!')[0].Trim());
2114       Объявляет — string FormattedFrame;
2115       Если !string.IsNullOrEmpty(Function)
2117         Записывает в FormattedFrame значение string.Format("LogCore: Error: [Callstack] 0x{0} {1}!{2} [{3}]", Address, Module, Function, Path)
2120       Иначе
2121         Записывает в FormattedFrame значение string.Format("LogCore: Error: [Callstack] 0x{0} {1} [{2}]", Address, Module, Path)
2124       Вызывает Callstack.Add(FormattedFrame)
2126     Иначе
2126       Если !string.IsNullOrWhiteSpace(Line) && !Line.StartsWith(" ") && !Line.StartsWith("\t")
2129         Выходит из ближайшего цикла или switch — break;
2134 Возвращает Callstack
```

<a id="sym-6299"></a>

## StartRecording

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2143 · method

```
StartRecording(string Device, string OutputFilePath)
```

AST · строки 2143–2166

```
2145 Если ADBProcess != null && !ADBProcess.HasExited
2147   Выбрасывает исключение — throw new InvalidOperationException("A screen recording session is already in progress.");
2150 Объявляет — string AdbCommand = Environment.ExpandEnvironmentVariables("%ANDROID_HOME%/platform-tools/adb" + (OperatingSystem.IsWindows() ? ".exe" : ""));
2152 Записывает в ADBProcess значение new Process { StartInfo = new ProcessStartInfo { FileName = AdbCommand, Arguments = $"-s {Device} shell screenrecord {OutputFilePath}", RedirectStandardOutput = true, RedirectStandardInput = true, UseShellExecute = false, CreateNoWindow = true } }
2165 Вызывает ADBProcess.Start()
```

<a id="sym-6300"></a>

## StopRecording

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2167 · method

```
StopRecording(int timeout = 500)
```

AST · строки 2167–2186

```
2169 Если ADBProcess != null && !ADBProcess.HasExited
2171   Защищённый блок — try
2173     Вызывает ADBProcess.StandardInput.WriteLine("\x03")
2174     Если !ADBProcess.WaitForExit(timeout)
2177       Вызывает KillAdbProcess()
2180     Обработчик исключения — catch (InvalidOperationException)
2183       Вызывает KillAdbProcess()
```

<a id="sym-6301"></a>

## KillAdbProcess

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2187 · method

```
KillAdbProcess()
```

AST · строки 2187–2200

```
2189 Защищённый блок — try
2191   Если ADBProcess != null && !ADBProcess.HasExited
2193     Вызывает ADBProcess.Kill()
2196   Обработчик исключения — catch (InvalidOperationException)
```

<a id="sym-6302"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2202 · method

```
Dispose()
```

AST · строки 2202–2206

```
2204 Вызывает Dispose(true)
2205 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-6303"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2208 · method

```
Dispose(bool disposing)
```

AST · строки 2208–2227

```
2210 Если !Disposed
2212   Если disposing
2215     Вызывает StopRecording()
2219   Если ADBProcess != null
2221     Вызывает ADBProcess.Dispose()
2222     Записывает в ADBProcess значение null
2225   Записывает в Disposed значение true
```

<a id="sym-6304"></a>

## ~AdbScreenRecorder

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2229 · method

```
~AdbScreenRecorder()
```

Границы Ctags · строки 2229–2232

```
2231 Вызывает Dispose(false)
```

<a id="sym-6305"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2261 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 2261–2271

```
2263 Объявляет — AndroidDeviceData DeviceData = null;
2265 Если !string.IsNullOrEmpty(InParam)
2267   Записывает в DeviceData значение fastJSON.JSON.Instance.ToObject<AndroidDeviceData>(InParam)
2270 Возвращает new TargetDeviceAndroid(InRef, DeviceData, InCachePath)
```

<a id="sym-6306"></a>

## AdbCredentialCache

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2287 · method

```
AdbCredentialCache()
```

Границы Ctags · строки 2287–2290

```
2289 Вызывает Reset()
```

<a id="sym-6307"></a>

## RemoveInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2292 · method

```
RemoveInstance()
```

AST · строки 2292–2316

```
2294 Под блокировкой — lock (Globals.MainLock)
2296   Операция — InstanceCount--
2298   Если InstanceCount == 0 && bUsingCustomKeys
2300     Вызывает Reset()
2301     Вызывает KillAdbServer()
2304     Объявляет — IEnumerable<Process> ADBProcesses = Process.GetProcesses().Where(p => p.ProcessName.Equals("adb"));
2305     Если ADBProcesses.Count() > 0
2307       Вызывает Log.Info("Terminating {0} ADB Process(es)", ADBProcesses.Count())
2308       Перебор — foreach (Process ADBProcess in ADBProcesses)
2310         Вызывает Log.Info("Killing ADB process {0}", ADBProcess.Id)
2311         Вызывает ADBProcess.Kill()
```

<a id="sym-6308"></a>

## RestoreBackupKeys

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2318 · method

```
RestoreBackupKeys()
```

AST · строки 2318–2352

```
2320 Объявляет — string LocalKeyPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".android");
2321 Объявляет — string LocalKeyFile = Path.Combine(LocalKeyPath, "adbkey");
2322 Объявляет — string LocalPubKeyFile = Path.Combine(LocalKeyPath, "adbkey.pub");
2323 Объявляет — string BackupSentry = Path.Combine(LocalKeyPath, "gauntlet.inuse");
2325 Если File.Exists(BackupSentry)
2327   Вызывает Log.Info("Restoring original adb keys")
2329   Если File.Exists(LocalKeyFile + KeyBackupExt)
2331     Вызывает File.Copy(LocalKeyFile + KeyBackupExt, LocalKeyFile, true)
2332     Вызывает File.Delete(LocalKeyFile + KeyBackupExt)
2335   Иначе
2336     Вызывает File.Delete(LocalKeyFile)
2339   Если File.Exists(LocalPubKeyFile + KeyBackupExt)
2341     Вызывает File.Copy(LocalPubKeyFile + KeyBackupExt, LocalPubKeyFile, true)
2342     Вызывает File.Delete(LocalPubKeyFile + KeyBackupExt)
2345   Иначе
2346     Вызывает File.Delete(LocalPubKeyFile)
2349   Вызывает File.Delete(BackupSentry)
```

<a id="sym-6309"></a>

## AddInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2354 · method

```
AddInstance(AndroidDeviceData DeviceData = null)
```

AST · строки 2354–2458

```
2356 Под блокировкой — lock (Globals.MainLock)
2358   Объявляет — string KeyPath = Globals.Params.ParseValue("adbkeys", null);
2361   Если string.IsNullOrEmpty(KeyPath) && DeviceData != null
2364     Если !string.IsNullOrEmpty(PrivateKey)
2366       Если PrivateKey != DeviceData.PrivateKey
2368         Выбрасывает исключение — throw new AutomationException("ADB device private keys must match");
2372     Если !string.IsNullOrEmpty(PublicKey)
2374       Если PublicKey != DeviceData.PublicKey
2376         Выбрасывает исключение — throw new AutomationException("ADB device public keys must match");
2380     Записывает в PrivateKey значение DeviceData.PrivateKey
2381     Записывает в PublicKey значение DeviceData.PublicKey
2383     Если string.IsNullOrEmpty(PublicKey) || string.IsNullOrEmpty(PrivateKey)
2385       Выбрасывает исключение — throw new AutomationException("Invalid key in device data");
2388     Записывает в KeyPath значение Path.Combine(Globals.TempDir, "AndroidADBKeys")
2390     Если !Directory.Exists(KeyPath)
2392       Вызывает Directory.CreateDirectory(KeyPath)
2395     Если InstanceCount == 0
2397       Объявляет — byte[] data = Convert.FromBase64String(PrivateKey);
2398       Вызывает File.WriteAllText(KeyPath + "/adbkey", Encoding.UTF8.GetString(data))
2400       Записывает в data значение Convert.FromBase64String(PublicKey)
2401       Вызывает File.WriteAllText(KeyPath + "/adbkey.pub", Encoding.UTF8.GetString(data))
2406   Если InstanceCount == 0 && !System.String.IsNullOrEmpty(KeyPath)
2409     Вызывает Log.Info("Using adb keys at {0}", KeyPath)
2411     Объявляет — string LocalKeyPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".android");
2412     Если !Directory.Exists(LocalKeyPath)
2414       Вызывает Directory.CreateDirectory(LocalKeyPath)
2417     Объявляет — string RemoteKeyFile = Path.Combine(KeyPath, "adbkey");
2418     Объявляет — string RemotePubKeyFile = Path.Combine(KeyPath, "adbkey.pub");
2419     Объявляет — string LocalKeyFile = Path.Combine(LocalKeyPath, "adbkey");
2420     Объявляет — string LocalPubKeyFile = Path.Combine(LocalKeyPath, "adbkey.pub");
2421     Объявляет — string BackupSentry = Path.Combine(LocalKeyPath, "gauntlet.inuse");
2423     Если File.Exists(RemoteKeyFile) == false
2425       Выбрасывает исключение — throw new AutomationException("adbkey at {0} does not exist", KeyPath);
2428     Если File.Exists(RemotePubKeyFile) == false
2430       Выбрасывает исключение — throw new AutomationException("adbkey.pub at {0} does not exist", KeyPath);
2433     Если File.Exists(BackupSentry) == false
2435       Если File.Exists(LocalKeyFile)
2437         Вызывает File.Copy(LocalKeyFile, LocalKeyFile + KeyBackupExt, true)
2440       Если File.Exists(LocalPubKeyFile)
2442         Вызывает File.Copy(LocalPubKeyFile, LocalPubKeyFile + KeyBackupExt, true)
2444       Вызывает File.WriteAllText(BackupSentry, "placeholder")
2447     Вызывает File.Copy(RemoteKeyFile, LocalKeyFile, true)
2448     Вызывает File.Copy(RemotePubKeyFile, LocalPubKeyFile, true)
2450     Записывает в bUsingCustomKeys значение true
2452     Вызывает KillAdbServer()
2455   Операция — InstanceCount++
```

<a id="sym-6310"></a>

## Reset

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2460 · method

```
Reset()
```

AST · строки 2460–2471

```
2462 Если InstanceCount != 0
2464   Выбрасывает исключение — throw new AutomationException("AdbCredentialCache.Reset() called with outstanding instances");
2467 Записывает в PrivateKey значение PublicKey = string.Empty
2468 Записывает в bUsingCustomKeys значение false
2470 Вызывает RestoreBackupKeys()
```

<a id="sym-6311"></a>

## KillAdbServer

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2473 · method

```
KillAdbServer()
```

AST · строки 2473–2484

```
2475 Область использования — using (new ScopedSuspendECErrorParsing())
2477   Вызывает Log.Info("Running adb kill-server to refresh credentials")
2478   Вызывает TargetDeviceAndroid.RunAdbGlobalCommand("kill-server")
2481   Объявляет — int SleepTime = CommandUtils.IsBuildMachine ? 15000 : 5000;
2482   Вызывает Thread.Sleep(SleepTime)
```

<a id="sym-6312"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Platform/Android/Gauntlet.TargetDeviceAndroid.cs, строка 2490 · method

```
IsHostMountingSupported()
```

AST · строки 2490–2490

```
2490 Результат выражения — false
```

<a id="sym-6313"></a>

## GetDeviceLockdownKeyAsync

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IMegazordService.cs, строка 19 · method

```
GetDeviceLockdownKeyAsync(string Serial)
```

Комментарий исходника

```
<summary>
Get the base64-encoded lockdown pair record plist for an iOS device by its UUID/serial.
Returns null if the device is not found or has no lockdown key.
</summary>
<param name="Serial">iOS device UDID</param>
```

<a id="sym-6314"></a>

## GetDeviceSystemConfigAsync

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IMegazordService.cs, строка 27 · method

```
GetDeviceSystemConfigAsync(string Serial)
```

Комментарий исходника

```
<summary>
Get the base64-encoded SystemConfiguration plist for the host that paired the iOS device.
Decoded contents are written to <c>/var/db/lockdown/SystemConfiguration.plist</c>.
Returns null if the device is not found or has no system_config recorded.
</summary>
<param name="Serial">iOS device UDID</param>
```

<a id="sym-6315"></a>

## GetCapabilities

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 94 · method

```
GetCapabilities(string UUID, string PackageName)
```

AST · строки 94–115

```
96 Объявляет — AppiumOptions Capabilities = new AppiumOptions();
97 Записывает в Capabilities.PlatformName значение "iOS"
98 Записывает в Capabilities.AutomationName значение AutomationName
99 Вызывает Capabilities.AddAdditionalAppiumOption("udid", UUID)
100 Вызывает Capabilities.AddAdditionalAppiumOption("bundleId", PackageName)
101 Вызывает Capabilities.AddAdditionalAppiumOption("autoAcceptAlerts", true)
102 Вызывает Capabilities.AddAdditionalAppiumOption("xcodeOrgId", OrgId)
103 Вызывает Capabilities.AddAdditionalAppiumOption("xcodeSigningId", SigningId)
104 Вызывает Capabilities.AddAdditionalAppiumOption("autoLaunch", false)
105 Вызывает Capabilities.AddAdditionalAppiumOption("usePreinstalledWDA", true)
106 Вызывает Capabilities.AddAdditionalAppiumOption("updatedWDABundleId", WdaBundleId)
107 Вызывает Capabilities.AddAdditionalAppiumOption("wdaLaunchTimeout", WdaLaunchTimeoutMs)
109 Если Log.Level == LogLevel.Verbose
111   Вызывает Capabilities.AddAdditionalAppiumOption("showXcodeLog", true)
114 Возвращает Capabilities
```

<a id="sym-6316"></a>

## AppiumContainer

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 170 · method

```
AppiumContainer()
```

Границы Ctags · строки 170–195

```
172 Если !Globals.Params.ParseParam("UseAppium")
174   Завершает вызов без значения
177 Объявляет — string ConfigEnvVar = Environment.GetEnvironmentVariable(AppiumConfigEnvVar);
178 Если !string.IsNullOrEmpty(ConfigEnvVar)
180   Записывает в AppiumConfigPath значение ConfigEnvVar
182 Записывает в AppiumConfigPath значение Globals.Params.ParseValue(AppiumConfigArg, AppiumConfigPath)
184 Если FileExists(AppiumConfigPath)
186   Защищённый блок — try
188     Записывает в AppiumConfig значение JsonConvert.DeserializeObject<Config>(ReadAllText(AppiumConfigPath))
190     Обработчик исключения — catch (Exception Ex)
192       Выбрасывает исключение — throw new AutomationException(Ex, "Failed to derserialize AppiumConfig at {0}", AppiumConfigPath);
```

<a id="sym-6317"></a>

## AppiumContainer

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 197 · method

```
AppiumContainer(string UUID)
```

Границы Ctags · строки 197–201

```
199 Записывает в this.UUID значение UUID
200 Вызывает ConfigureDrivers()
```

<a id="sym-6318"></a>

## ~AppiumContainer

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 205 · method

```
~AppiumContainer()
```

Границы Ctags · строки 205–208

```
207 Вызывает Dispose(false)
```

<a id="sym-6319"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 209 · method

```
Dispose()
```

AST · строки 209–213

```
211 Вызывает Dispose(true)
212 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-6320"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 215 · method

```
Dispose(bool bDisposing)
```

AST · строки 215–234

```
217 Если !Disposed
219   Если bDisposing
223   Вызывает Stop()
226   Если MonitorThread != null
228     Вызывает Log.Verbose("Stopping monitor thread during disposal (screenshots will not be saved)")
229     Вызывает StopMonitorLoop()
232   Записывает в Disposed значение true
```

<a id="sym-6321"></a>

## Start

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 237 · method

```
Start(string PackageName)
```

AST · строки 237–369

```
239 Вызывает Stop()
241 Записывает в this.PackageName значение PackageName
244 Защищённый блок — try
246   Вызывает Log.Info("Installing WebDriverAgent ({0}) on device {1}...", AppiumConfig.WdaBundleId, UUID)
247   Объявляет — IProcessResult InstallResult;
248   Область использования — using (ScopedSuspendECErrorParsing ErrorSuspension = new())
250     Если TargetDeviceIOS.UseDeviceCtl
252       Записывает в InstallResult значение TargetDeviceIOS.ExecuteDevicectlCommand( string.Format("device install app \"{0}\" -v", AppiumConfig.WdaAppPath), UUID, 60, AdditionalOptions: ERunOptions.NoStdOutRedirect)
256     Иначе
257       Записывает в InstallResult значение TargetDeviceIOS.ExecuteIOSDeployCommand( string.Format("-b \"{0}\"", AppiumConfig.WdaAppPath), UUID, 60, AdditionalOptions: ERunOptions.NoStdOutRedirect)
261   Если InstallResult.ExitCode != 0
263     Выбрасывает исключение — throw new AutomationException("Failed to install WDA app ({0}): {1}", InstallResult.ExitCode, InstallResult.Output);
265   Вызывает Log.Info("WebDriverAgent installed successfully on device {0}", UUID)
267   Обработчик исключения — catch (Exception Ex)
269     Выбрасывает исключение — throw new AutomationException($"Exception during WDA Install {Ex.Message}");
272 Под блокировкой — lock (Mutex)
276   Объявляет — const int MaxRetries = 3;
277   Объявляет — int attemptCount = 0;
278   Объявляет — Exception lastException = null;
280   Цикл с условием — while (attemptCount < MaxRetries)
282     Операция — attemptCount++
284     Защищённый блок — try
287       Если Server != null
289         Вызывает Log.Verbose("Disposing previous server instance before retry")
290         Защищённый блок — try
292           Вызывает Server.Dispose()
294           Обработчик исключения — catch (Exception ex)
296             Вызывает Log.Verbose("Error disposing previous server: {0}", ex.Message)
298         Записывает в Server значение null
303       Если TargetDeviceIOS.UseDeviceCtl
305         Защищённый блок — try
307           Вызывает Log.Info("Refreshing device tunnel for {0} before Appium server starts...", UUID)
308           Объявляет — IProcessResult pairResult = TargetDeviceIOS.ExecuteDevicectlCommand("manage pair", UUID, 30, AdditionalOptions: ERunOptions.NoLoggingOfRunCommand);
309           Вызывает Log.Verbose("Waiting 5 seconds for device tunnel to stabilize...")
310           Вызывает Thread.Sleep(5000)
312           Обработчик исключения — catch (Exception ex)
314             Вызывает Log.Verbose("Device pair refresh warning: {0}", ex.Message)
319       Вызывает Log.Info("Starting Appium server for device {0} (attempt {1}/{2})", UUID, attemptCount, MaxRetries)
320       Объявляет — AppiumServiceBuilder ServerBuilder = new AppiumServiceBuilder() .UsingAnyFreePort() .WithIPAddress("127.0.0.1");
324       Если !string.IsNullOrEmpty(AppiumConfig.AppiumLocation) && FileExists(AppiumConfig.AppiumLocation)
326         Вызывает ServerBuilder.WithAppiumJS(new System.IO.FileInfo(AppiumConfig.AppiumLocation))
329       Записывает в Server значение ServerBuilder.Build()
330       Вызывает Server.Start()
331       Вызывает Log.Verbose("Appium server started successfully")
334       Вызывает Log.Info("Creating WebDriver for device {0} (attempt {1}/{2})", UUID, attemptCount, MaxRetries)
335       Записывает в Driver значение new IOSDriver(Server, AppiumConfig.GetCapabilities(UUID, PackageName))
336       Вызывает Log.Info("Successfully created WebDriver for device {0}", UUID)
337       Выходит из ближайшего цикла или switch — break;
339       Обработчик исключения — catch (Exception Ex)
341         Записывает в lastException значение Ex
342         Вызывает Log.Warning("Appium start attempt {0} failed: {1}", attemptCount, Ex.Message)
345         Если Server != null
347           Защищённый блок — try
349             Вызывает Server.Dispose()
351             Обработчик исключения — catch
352           Записывает в Server значение null
355         Если attemptCount < MaxRetries
357           Объявляет — int waitSeconds = attemptCount * 5;
358           Вызывает Log.Info("Waiting {0} seconds before retry...", waitSeconds)
359           Вызывает Thread.Sleep(waitSeconds * 1000)
364   Если Driver == null || Server == null
366     Выбрасывает исключение — throw new DeviceException($"Failed to start Appium and create WebDriver after {MaxRetries} attempts: {lastException?.Message}");
```

<a id="sym-6322"></a>

## StartMonitorThread

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 375 · method

```
StartMonitorThread()
```

AST · строки 375–382

```
377 Если !Globals.Params.ParseParam("NoAppiumScreenshots") && AppiumConfig.ScreenshotPeriod > 0
379   Записывает в MonitorThread значение new Thread(StartMonitorLoop)
380   Вызывает MonitorThread.Start()
```

<a id="sym-6323"></a>

## Stop

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 384 · method

```
Stop()
```

AST · строки 384–402

```
386 Если Driver != null
388   Вызывает Driver.Dispose()
389   Записывает в Driver значение null
392 Если Server != null
394   Вызывает Server.Dispose()
395   Записывает в Server значение null
```

<a id="sym-6324"></a>

## CheckIfWdaInstalled

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 410 · method

```
CheckIfWdaInstalled(string deviceUUID, string bundleId)
```

AST · строки 410–445

```
412 Защищённый блок — try
414   Объявляет — IProcessResult checkResult;
416   Если TargetDeviceIOS.UseDeviceCtl
419     Записывает в checkResult значение TargetDeviceIOS.ExecuteDevicectlCommand("device info apps", deviceUUID, 30)
422   Иначе
424     Записывает в checkResult значение TargetDeviceIOS.ExecuteIOSDeployCommand("--list_bundle_id", deviceUUID, 30)
427   Если checkResult.ExitCode == 0
431     Объявляет — bool isInstalled = checkResult.Output.Contains(bundleId) || checkResult.Output.Contains(bundleId + ".xctrunner");
433     Вызывает Log.Verbose("Checked for {0} (or .xctrunner variant) on device {1}: {2}", bundleId, deviceUUID, isInstalled ? "found" : "not found")
434     Возвращает isInstalled
437   Вызывает Log.Verbose("Failed to check installed apps on device {0}, assuming WDA not installed", deviceUUID)
438   Возвращает false
440   Обработчик исключения — catch (Exception ex)
442     Вызывает Log.Verbose("Exception checking for installed WDA: {0}. Assuming not installed.", ex.Message)
443     Возвращает false
```

<a id="sym-6325"></a>

## ConfigureDrivers

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 447 · method

```
ConfigureDrivers()
```

AST · строки 447–485

```
450 Объявляет — IProcessResult Result = Run("appium", "driver list");
451 Если Result.ExitCode != 0
453   Выбрасывает исключение — throw new AutomationException("Failed to query appium driver list ({0}): {1}", Result.ExitCode, Result.Output);
457 Объявляет — string SanitizedOutput = Regex.Replace(Result.Output, "\\x1B\\[[0-9;]*[a-zA-Z]", string.Empty);
460 Объявляет — bool bFoundDriver = false;
461 Объявляет — Regex DriverMatch = new Regex("(- )(.*?)(@)(\\d+((\\.\\d+)+)?)", RegexOptions.IgnoreCase | RegexOptions.Multiline);
462 Перебор — foreach (Match Match in DriverMatch.Matches(SanitizedOutput))
464   Объявляет — string Driver = Match.Groups[2].Value;
465   Объявляет — string Version = Match.Groups[4].Value;
467   Если Driver.Equals(AppiumConfig.AutomationName, StringComparison.OrdinalIgnoreCase)
469     Записывает в bFoundDriver значение true
470     Вызывает Log.Verbose("Using {AppiumDriverName} appium driver version {AppiumDriverVersion}", Driver, Version)
471     Выходит из ближайшего цикла или switch — break;
476 Если !bFoundDriver
478   Вызывает Log.Info("Could not find appium driver {AppiumDriverName}. Attempting to install...", AppiumConfig.AutomationName)
479   Записывает в Result значение Run("appium", $"driver install {AppiumConfig.AutomationName.ToLower()}")
480   Если Result.ExitCode != 0
482     Выбрасывает исключение — throw new AutomationException("Failed to install {0} appium driver. ({1}): {2}", AppiumConfig.AutomationName, Result.ExitCode, Result.Output);
```

<a id="sym-6326"></a>

## VerifyAppInForeground

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 487 · method

```
VerifyAppInForeground(string packageName, int retries = 5)
```

AST · строки 487–506

```
490 Объявляет — bool IsAppInForeground = false;
491 Цикл с условием — while (!IsAppInForeground && retries > 0)
493   Записывает в IsAppInForeground значение CheckAppInForeground(packageName)
494   Если !IsAppInForeground
496     Вызывает Log.Info("{0} in background, trying to foreground Retries remaining:{1}", packageName, retries)
497     Вызывает ForegroundApp(packageName)
498     Вызывает Thread.Sleep(500)
499     Операция — retries--
502 Если retries == 0
504   Выбрасывает исключение — throw new DeviceException("Unable to foreground {0} after {1} attempts", packageName, retries);
```

<a id="sym-6327"></a>

## CheckAppInForeground

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 508 · method

```
CheckAppInForeground(string appID, int retries = 5)
```

AST · строки 508–531

```
510 Объявляет — bool bInForeground = false;
511 Объявляет — var appState = Driver.GetAppState(appID);
513 Выбор ветви — switch (appState)
514   Операция — { case AppState.RunningInForeground: bInForeground = true; Log.Verbose("{0} app in Foreground", appID); break; case AppState.RunningInBackground: Log.Verbose("{0} app in Background", appID); break; case AppState.RunningInBackgroundOrSuspended: Log.Verbose("{0} app in Background or Suspended", appID); break; case AppState.NotRunning: Log.Verbose("{0} app not running", appID); break; }
530 Возвращает bInForeground
```

<a id="sym-6328"></a>

## ForegroundApp

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 533 · method

```
ForegroundApp(string appID)
```

AST · строки 533–536

```
535 Вызывает Driver.ActivateApp(appID)
```

<a id="sym-6329"></a>

## CheckAndDismissAlert

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 543 · method

```
CheckAndDismissAlert(string ScreenshotDirectory)
```

AST · строки 543–639

```
545 Объявляет — var WebDriverWait = new WebDriverWait(new SystemClock(), Driver, TimeSpan.FromMilliseconds(5000), TimeSpan.FromMilliseconds(250));
547 Защищённый блок — try
549   Объявляет — var alert = WebDriverWait.Until(drv => { try { return drv.SwitchTo().Alert(); } catch (NoAlertPresentException) { return null; } catch (Exception ex) { Log.Verbose("Alert switch attempt failed: {0}", ex.GetType().Name); return null; // Return null to keep polling } });
566   Если alert != null
568     Вызывает Log.Info("Found Alert, trying to dismiss")
571     Защищённый блок — try
573       Если !string.IsNullOrEmpty(ScreenshotDirectory)
575         Если !DirectoryExists(ScreenshotDirectory)
577           Вызывает CreateDirectory(ScreenshotDirectory)
580         Объявляет — string FileName = $"alert-{DateTime.Now.ToString("yy-MM-dd-HH-mm-ss-ff")}.png";
581         Объявляет — string FilePath = Path.Combine(ScreenshotDirectory, FileName);
582         Вызывает (Driver as ITakesScreenshot).GetScreenshot().SaveAsFile(FilePath)
583         Вызывает Log.Info("Saved alert screenshot to: {0}", FilePath)
586       Обработчик исключения — catch (Exception Ex)
588         Вызывает Log.Verbose("Failed to capture alert screenshot: {0}", Ex.Message)
593     Объявляет — bool clicked = false;
594     Цикл — for (int attempt = 0; attempt < 3 && !clicked; attempt++)
596       Защищённый блок — try
598         Объявляет — var cancelButton = Driver.FindElement(By.XPath("//XCUIElementTypeButton[@name='Cancel']"));
599         Вызывает Log.Info("Found Cancel Button, clicking (attempt {0})", attempt + 1)
600         Вызывает cancelButton.Click()
601         Записывает в clicked значение true
602         Вызывает Log.Info("Successfully clicked Cancel button")
604         Обработчик исключения — catch (NoSuchElementException)
606           Вызывает Log.Info("Cancel button not found on attempt {0}", attempt + 1)
607           Выходит из ближайшего цикла или switch — break;
609         Обработчик исключения — catch (StaleElementReferenceException)
611           Вызывает Log.Verbose("Button became stale on attempt {0}, retrying...", attempt + 1)
612           Вызывает Thread.Sleep(100)
616     Если clicked
618       Вызывает Log.Info("Monitor thread dismissed an alert.")
619       Если !string.IsNullOrEmpty(PackageName)
621         Вызывает Thread.Sleep(300)
622         Вызывает Driver.ActivateApp(PackageName)
627   Обработчик исключения — catch (WebDriverTimeoutException)
631   Обработчик исключения — catch (UnhandledAlertException)
635   Обработчик исключения — catch (Exception ex)
637     Вызывает Log.Info("Alert check exception: {0}", ex.Message)
```

<a id="sym-6330"></a>

## CheckAndDismissViewPopup

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 645 · method

```
CheckAndDismissViewPopup(string ScreenshotDirectory)
```

AST · строки 645–711

```
647 Защищённый блок — try
652   Объявляет — var popupButtons = Driver.FindElements(By.XPath( "//XCUIElementTypeButton[@name='Cancel' or @name='Try Again' or @name='Close' or @name='Dismiss']" ));
656   Если popupButtons.Count >= 2
658     Вызывает Log.Info("Found view-based popup with {0} buttons", popupButtons.Count)
661     Защищённый блок — try
663       Если !string.IsNullOrEmpty(ScreenshotDirectory) && DirectoryExists(ScreenshotDirectory)
665         Объявляет — string FileName = $"popup-{DateTime.Now.ToString("yy-MM-dd-HH-mm-ss-ff")}.png";
666         Объявляет — string FilePath = Path.Combine(ScreenshotDirectory, FileName);
667         Вызывает (Driver as ITakesScreenshot).GetScreenshot().SaveAsFile(FilePath)
668         Вызывает Log.Info("Saved popup screenshot to: {0}", FilePath)
671       Обработчик исключения — catch (Exception Ex)
673         Вызывает Log.Verbose("Failed to capture popup screenshot: {0}", Ex.Message)
677     Перебор — foreach (var button in popupButtons)
679       Объявляет — string buttonName = button.GetAttribute("name");
681       Если !string.IsNullOrEmpty(buttonName)
683         Объявляет — string trimmedName = buttonName.Trim();
684         Если trimmedName.Equals("Cancel", StringComparison.OrdinalIgnoreCase) || trimmedName.Equals("Dismiss", StringComparison.OrdinalIgnoreCase) || trimmedName.Equals("Close", StringComparison.OrdinalIgnoreCase)
688           Вызывает Log.Info("Clicking dismiss button on popup: {0}", buttonName)
689           Вызывает button.Click()
690           Если !string.IsNullOrEmpty(PackageName)
692             Вызывает Thread.Sleep(300)
693             Вызывает Driver.ActivateApp(PackageName)
695           Возвращает true
701     Вызывает Log.Warning("Found popup with {0} buttons but no Cancel/Dismiss/Close button. Not clicking to avoid confirming dialog.", popupButtons.Count)
702     Возвращает false
705   Обработчик исключения — catch (Exception ex)
707     Вызывает Log.Verbose("View popup check failed: {0}", ex.Message)
710 Возвращает false
```

<a id="sym-6331"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 718 · method

```
TakeScreenshot(string OutputDirectory, string ScreenshotName)
```

AST · строки 718–761

```
720 Если string.IsNullOrEmpty(ScreenshotName)
722   Записывает в ScreenshotName значение $"{DateTime.Now.ToString("yy-MM-dd-HH-mm-ss-ff")}.png"
725 Если string.IsNullOrEmpty(OutputDirectory)
727   Выбрасывает исключение — throw new AutomationException("Screenshot output directory must not be null or empty!");
730 Если !DirectoryExists(OutputDirectory)
732   Вызывает CreateDirectory(OutputDirectory)
735 Объявляет — string FilePath = Path.Combine(OutputDirectory, ScreenshotName);
738 Объявляет — const int maxRetries = 3;
739 Цикл — for (int attempt = 0; attempt < maxRetries; attempt++)
741   Защищённый блок — try
743     Вызывает (Driver as ITakesScreenshot).GetScreenshot().SaveAsFile(FilePath)
744     Вызывает Log.Verbose("Saved screenshot to: {ScreenshotFile}", FilePath)
745     Выходит из ближайшего цикла или switch — break;
747     Обработчик исключения — catch (Exception Ex)
749       Если Ex.Message.Contains("socket hang up") && attempt < maxRetries - 1
751         Вызывает Log.Verbose("Screenshot attempt {0} failed with socket hang up, retrying...", attempt + 1)
752         Вызывает Thread.Sleep(1000)
755       Иначе
756         Вызывает Log.Info("Encountered an {ExceptionType} when trying to capture a screenshot: {ExceptionMessage}", Ex.GetType().Name, Ex.Message)
757         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-6332"></a>

## StartMonitorLoop

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 763 · method

```
StartMonitorLoop()
```

AST · строки 763–815

```
766 Объявляет — TimeSpan AlertCheckPeriod = TimeSpan.FromSeconds(10);
771 Объявляет — int screenshotCheckCount = (int)Math.Max(1, AppiumConfig.ScreenshotPeriod / AlertCheckPeriod.TotalSeconds);
772 Объявляет — int iterationCounter = 0;
774 Записывает в MonitorTrigger значение new AutoResetEvent(false)
775 Объявляет — string ScreenshotDirectory = GetScreenshotDirectory();
777 Если DirectoryExists(ScreenshotDirectory)
779   Вызывает DeleteDirectory_NoExceptions(ScreenshotDirectory)
782 Вызывает Log.Verbose("Monitor loop: Alert checks every {0}s, Screenshots every {1}s ({2} iterations)", AlertCheckPeriod.TotalSeconds, AppiumConfig.ScreenshotPeriod, screenshotCheckCount)
785 Цикл с условием — while (!MonitorTrigger.WaitOne(AlertCheckPeriod))
788   Защищённый блок — try
790     Вызывает CheckAndDismissAlert(ScreenshotDirectory)
792     Обработчик исключения — catch (Exception Ex)
794       Вызывает Log.Verbose("Alert check failed: {0}", Ex.Message)
798   Защищённый блок — try
800     Вызывает CheckAndDismissViewPopup(ScreenshotDirectory)
802     Обработчик исключения — catch (Exception Ex)
804       Вызывает Log.Verbose("Popup check failed: {0}", Ex.Message)
808   Операция — iterationCounter++
809   Если iterationCounter >= screenshotCheckCount
811     Вызывает TakeScreenshot(ScreenshotDirectory, string.Empty)
812     Записывает в iterationCounter значение 0
```

<a id="sym-6333"></a>

## StopMonitorLoop

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 821 · method

```
StopMonitorLoop(string OutputDirectory = "")
```

AST · строки 821–854

```
823 Если MonitorThread == null || MonitorTrigger == null
825   Вызывает Log.Verbose("Attempted to end the monitor loop before it started. Ignoring.")
826   Завершает вызов без значения
829 Вызывает MonitorTrigger.Set()
830 Вызывает MonitorThread.Join()
831 Записывает в MonitorThread значение null
832 Записывает в MonitorTrigger значение null
834 Если !string.IsNullOrEmpty(OutputDirectory)
836   Защищённый блок — try
838     Если !DirectoryExists(OutputDirectory)
840       Вызывает CreateDirectory(OutputDirectory)
843     Объявляет — string ScreenshotDirectory = GetScreenshotDirectory();
845     Вызывает Log.Verbose("Copying {SourceScreenshotDirectory} to {DestinationScreenshotDirectory}...", ScreenshotDirectory, OutputDirectory)
846     Вызывает CopyDirectory_NoExceptions(ScreenshotDirectory, OutputDirectory)
848     Обработчик исключения — catch (Exception Ex)
850       Вызывает Log.Info("Encountered an {ExceptionType} when trying to copy screenshots to requested output directory. " + "Screenshots will not be available: {ExceptionMessage}", Ex.GetType().Name, Ex.Message)
```

<a id="sym-6334"></a>

## GetScreenshotDirectory

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSAppium.cs, строка 856 · method

```
GetScreenshotDirectory()
```

AST · строки 856–864

```
858 Объявляет — string ScreenshotDirectory = AppiumConfig.ScreenshotDirectory;
859 Если string.IsNullOrEmpty(ScreenshotDirectory)
861   Записывает в ScreenshotDirectory значение Path.Combine(Unreal.RootDirectory.FullName, "GauntletTemp", "IOSScreenshots")
863 Возвращает ScreenshotDirectory
```

<a id="sym-6335"></a>

## AppleBuild

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 39 · method

```
AppleBuild(UnrealTargetConfiguration InConfig, string InPackageName, string InSourcePath, BuildFlags InFlags, Dictionary<string, string> InBulkContents = null)
```

Границы Ctags · строки 39–48

```
41 Записывает в Configuration значение InConfig
42 Записывает в PackageName значение InPackageName
43 Записывает в SourcePath значение InSourcePath
44 Записывает в Flags значение InFlags
45 Записывает в SupportsAdditionalFileCopy значение true
46 Записывает в IsIPAFile значение Path.GetExtension(InSourcePath).Equals(".ipa", StringComparison.OrdinalIgnoreCase)
47 Записывает в BulkContents значение InBulkContents
```

<a id="sym-6336"></a>

## CanSupportRole

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 50 · method

```
CanSupportRole(UnrealTargetRole RoleType)
```

AST · строки 50–58

```
52 Если RoleType.IsClient()
54   Возвращает true
57 Возвращает false
```

<a id="sym-6337"></a>

## ExecuteCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 60 · method

```
ExecuteCommand(String Command, String Arguments)
```

AST · строки 60–78

```
62 Объявляет — CommandUtils.ERunOptions RunOptions = CommandUtils.ERunOptions.AppMustExist;
64 Если Log.IsVeryVerbose
66   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.AllowSpew
69 Иначе
70   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.NoLoggingOfRunCommand
73 Вызывает Log.Verbose("Executing '{0} {1}'", Command, Arguments)
75 Объявляет — IProcessResult Result = CommandUtils.Run(Command, Arguments, Options: RunOptions);
77 Возвращает Result
```

<a id="sym-6338"></a>

## ExecuteIPAZipCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 80 · method

```
ExecuteIPAZipCommand(String Arguments, out String Output, String ShouldExist = "")
```

AST · строки 80–103

```
82 Область использования — using (new ScopedSuspendECErrorParsing())
84   Объявляет — IProcessResult Result = ExecuteCommand("unzip", Arguments);
85   Записывает в Output значение Result.Output
87   Если Result.ExitCode != 0
89     Если !String.IsNullOrEmpty(ShouldExist)
91       Если !File.Exists(ShouldExist) && !Directory.Exists(ShouldExist)
93         Вызывает Log.Error(KnownLogEvents.Gauntlet_BuildDropEvent, "unzip encountered an error or warning procesing IPA, possibly due to Zip64 issue, {File} missing", ShouldExist)
94         Возвращает false
98     Вызывает Log.Info("unzip encountered an issue procesing IPA, possibly due to Zip64. Future steps may fail.")
102 Возвращает true
```

<a id="sym-6339"></a>

## ExecuteIPADittoCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 106 · method

```
ExecuteIPADittoCommand(String Arguments, out String Output, String ShouldExist = "")
```

AST · строки 106–131

```
108 Область использования — using (new ScopedSuspendECErrorParsing())
110   Объявляет — IProcessResult Result = ExecuteCommand("ditto", Arguments);
111   Записывает в Output значение Result.Output
113   Если Result.ExitCode != 0
115     Если !string.IsNullOrEmpty(ShouldExist)
117       Если !File.Exists(ShouldExist) && !Directory.Exists(ShouldExist)
119         Вызывает Log.Error("ditto encountered an error or warning procesing IPA, {ShouldExist} missing", ShouldExist)
120         Возвращает false
124     Вызывает Log.Error("ditto encountered an issue procesing IPA")
125     Возвращает false
130 Возвращает true
```

<a id="sym-6340"></a>

## GetPlistInfo

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 133 · method

```
GetPlistInfo(string Source)
```

AST · строки 133–173

```
135 Объявляет — bool IsIPAFile = Path.GetExtension(Source).Equals(".ipa", StringComparison.OrdinalIgnoreCase);
136 Если IsIPAFile
139   Если !ExecuteIPAZipCommand(string.Format("-Z1 {0}", Source), out string Output)
141     Вызывает Log.Info("Unable to list files for IPA {IPAPath}", Source)
142     Возвращает null
145   Объявляет — string[] Filenames = Regex.Split(Output, "\r\n|\r|\n");
146   Объявляет — string PListFile = Filenames.Where(F => Regex.IsMatch(F.ToLower().Trim(), @"(payload\/)([^\/]+)(\/info\.plist)")).FirstOrDefault();
147   Если string.IsNullOrEmpty(PListFile)
149     Вызывает Log.Info("Unable to find plist for IPA {IPAPath}", Source)
150     Возвращает null
154   Если !ExecuteIPAZipCommand(string.Format("-p '{0}' '{1}'", Source, PListFile), out Output)
156     Вызывает Log.Info("Unable to extract plist data for IPA {IPAPath}", Source)
157     Возвращает null
160   Возвращает new PlistInfo(Output)
163 Иначе
164   Объявляет — string PlistFile = Path.Combine(Source, "Info.plist");
165   Если !File.Exists(PlistFile)
167     Вызывает Log.Info("Unable to find plist from {IPAPath}. Skipping.", Source)
168     Возвращает null
171   Возвращает new PlistInfo(File.ReadAllText(PlistFile))
```

<a id="sym-6341"></a>

## PlistInfo

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 179 · method

```
PlistInfo(string InContent)
```

Границы Ctags · строки 179–191

```
181 Защищённый блок — try
183   Записывает в Document значение XDocument.Parse(InContent)
185   Обработчик исключения — catch (Exception Ex)
188     Вызывает Log.Warning(KnownLogEvents.Gauntlet_BuildDropEvent, "Fail to parse PlistInfo:\n{Exception}", Ex)
189     Записывает в Document значение new XDocument()
```

<a id="sym-6342"></a>

## GetFirstValue

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 198 · method

```
GetFirstValue(string Key)
```

AST · строки 198–220

```
200 Перебор — foreach (XElement element in Document.Descendants("key"))
202   Если element.Value == Key
204     Объявляет — XElement NextElement = element.ElementsAfterSelf().FirstOrDefault();
205     Если NextElement != null
207       Если NextElement.Name == "string"
209         Возвращает NextElement.Value
211       Иначе
211         Если NextElement.Name == "array"
213           Возвращает NextElement.Descendants("string").Select(e => e.Value).FirstOrDefault()
219 Возвращает null
```

<a id="sym-6343"></a>

## GetAllValues

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 227 · method

```
GetAllValues(string Key)
```

AST · строки 227–249

```
229 Перебор — foreach (XElement element in Document.Descendants("key"))
231   Если element.Value == Key
233     Объявляет — XElement NextElement = element.ElementsAfterSelf().FirstOrDefault();
234     Если NextElement != null
236       Если NextElement.Name == "array"
238         Возвращает NextElement.Descendants("string").Select(e => e.Value)
240       Иначе
240         Если NextElement.Name == "string"
242           Возвращает new List<string> { NextElement.Value }
248 Возвращает null
```

<a id="sym-6344"></a>

## AppleBuildSource

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 457 · method

```
AppleBuildSource()
```

Границы Ctags · строки 457–460

```
459 Записывает в BuildFilter значение Globals.Params.ParseValue(Platform.ToString() + "BuildFilter", null)
```

<a id="sym-6345"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 462 · method

```
CanSupportPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 462–465

```
464 Возвращает InPlatform == Platform
```

<a id="sym-6346"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 467 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

AST · строки 467–520

```
470 Объявляет — List<IBuild> Builds = new List<IBuild>();
471 Если BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Mac
473   Возвращает new List<IBuild>()
478 Записывает в MaxRecursion значение MaxRecursion > 7 ? MaxRecursion : 7
480 Объявляет — DirectoryInfo BuildDirectory = new DirectoryInfo(InPath);
481 Если BuildDirectory.Exists
483   Объявляет — List<DirectoryInfo> SearchDirs = new List<DirectoryInfo>();
486   Объявляет — DirectoryInfo[] SubDirectories = BuildDirectory.Name.Contains(Platform.ToString(), StringComparison.OrdinalIgnoreCase) ? new[] { BuildDirectory } : BuildDirectory.GetDirectories(Platform.ToString() + '*', SearchOption.TopDirectoryOnly).ToArray();
492   Объявляет — List<FileSystemInfo> Apps = new();
493   Цикл с условием — while (MaxRecursion-- > 0)
495     Объявляет — IEnumerable<DirectoryInfo> ValidApps = SubDirectories .Where(Directory => Directory.Extension.Equals(".app", StringComparison.OrdinalIgnoreCase) || Directory.Extension.Equals(".ipa", StringComparison.OrdinalIgnoreCase)) .Where(Directory => string.IsNullOrEmpty(BuildFilter) || Directory.FullName.Contains(BuildFilter, StringComparison.OrdinalIgnoreCase));
499     Объявляет — IEnumerable<FileInfo> ValidIPAs = SubDirectories .SelectMany(Directory => Directory.GetFiles("*.ipa", SearchOption.TopDirectoryOnly)) .Where(File => string.IsNullOrEmpty(BuildFilter) || File.FullName.Contains(BuildFilter, StringComparison.OrdinalIgnoreCase));
503     Вызывает Apps.AddRange(ValidApps)
504     Вызывает Apps.AddRange(ValidIPAs)
505     Записывает в SubDirectories значение SubDirectories.SelectMany(Directory => Directory.GetDirectories("*", SearchOption.TopDirectoryOnly)).ToArray()
509   Перебор — foreach (FileSystemInfo App in Apps)
511     Объявляет — AppleBuild Build = AppleBuild.CreateFromPath(InProjectName, InPath, App.FullName, this);
512     Если Build != null
514       Вызывает Builds.Add(Build)
519 Возвращает Builds
```

<a id="sym-6347"></a>

## IOSBuild

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 525 · method

```
IOSBuild(UnrealTargetConfiguration InConfig, string InPackageName, string InSourcePath, BuildFlags InFlags, Dictionary<string, string> InBulkContents = null)
```

Границы Ctags · строки 525–527

```
527 Пустое тело функции.
```

<a id="sym-6348"></a>

## TVOSBuild

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSBuildSource.cs, строка 540 · method

```
TVOSBuild(UnrealTargetConfiguration InConfig, string InPackageName, string InSourcePath, BuildFlags InFlags, Dictionary<string, string> InBulkContents = null)
```

Границы Ctags · строки 540–542

```
542 Пустое тело функции.
```

<a id="sym-6349"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSPGO.cs, строка 19 · method

```
GetPlatform()
```

AST · строки 19–19

```
19 Результат выражения — UnrealTargetPlatform.IOS
```

<a id="sym-6350"></a>

## GatherResults

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSPGO.cs, строка 21 · method

```
GatherResults(string ArtifactPath)
```

AST · строки 21–51

```
23 Объявляет — var ProfRawFiles = Directory.GetFiles(ArtifactPath, "*.profraw");
24 Если ProfRawFiles.Length == 0
26   Выбрасывает исключение — throw new AutomationException(string.Format("Process exited cleanly but no .profraw PGO files were found in the output directory \"{0}\".", ArtifactPath));
29 Если File.Exists(LocalProfDataFile)
31   Записывает в new FileInfo(LocalProfDataFile).IsReadOnly значение false
34 Объявляет — StringBuilder MergeCommandBuilder = new StringBuilder();
35 Перебор — foreach (var ProfRawFile in ProfRawFiles)
37   Вызывает MergeCommandBuilder.AppendFormat(" \"{0}\"", ProfRawFile)
40 Объявляет — int ReturnCode = UnrealBuildTool.Utils.RunLocalProcessAndLogOutput(new ProcessStartInfo("xcrun", string.Format("llvm-profdata merge{0} -o \"{1}\"", MergeCommandBuilder, LocalProfDataFile)), EpicGames.Core.Log.Logger);
41 Если ReturnCode != 0
43   Выбрасывает исключение — throw new AutomationException(string.Format("llvm-profdata failed to merge profraw data. Error code {0}. ({1} {2})", ReturnCode, MergeCommandBuilder, LocalProfDataFile));
47 Если !File.Exists(LocalProfDataFile)
49   Выбрасывает исключение — throw new AutomationException(string.Format("Profraw data merging completed, but the profdata output file (\"{0}\") was not found.", LocalProfDataFile));
```

<a id="sym-6351"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSPGO.cs, строка 53 · method

```
ApplyConfiguration(PGOConfig Config)
```

AST · строки 53–59

```
55 Записывает в LocalOutputDirectory значение Config.ProfileOutputDirectory
56 Записывает в LocalProfDataFile значение Path.Combine(LocalOutputDirectory, "profile.profdata")
58 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
```

<a id="sym-6352"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.IOSPGO.cs, строка 61 · method

```
TakeScreenshot(ITargetDevice Device, string ScreenshotDirectory, out string ImageFilename)
```

AST · строки 61–65

```
63 Записывает в ImageFilename значение string.Empty
64 Возвращает false
```

<a id="sym-6353"></a>

## ConnectedDevice

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 64 · method

```
ConnectedDevice(string UUID, int IOSMajorVersion, bool bConnected, string IPAddress = null)
```

Границы Ctags · строки 64–70

```
66 Записывает в this.UUID значение UUID
67 Записывает в this.IOSMajorVersion значение IOSMajorVersion
68 Записывает в this.bConnected значение bConnected
69 Записывает в this.IPAddress значение IPAddress
```

<a id="sym-6354"></a>

## TargetDeviceIOS

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 160 · method

```
TargetDeviceIOS(string InName, string InCachePath = null)
```

Границы Ctags · строки 160–270

```
162 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
164 Если BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Mac
166   Выбрасывает исключение — throw new AutomationException("Creation of an iOS target device is only supported on Mac at this time.");
169 Вызывает InitializeDevices()
171 Записывает в IsDefaultDevice значение string.IsNullOrEmpty(InName) || InName.Equals("default", StringComparison.OrdinalIgnoreCase)
172 Записывает в Name значение IsDefaultDevice ? "default" : InName
174 Если IsDefaultDevice
176   Объявляет — IEnumerable<ConnectedDevice> AvailableDevices = ConnectedDevices.Values.Where(Device => !Device.IsAssigned);
177   Если !AvailableDevices.Any()
179     Выбрасывает исключение — throw new AutomationException("Ran out of unassigned default devices. Ensure all devices are properly connected to the host.");
182   Если !AvailableDevices.Where(Device => Device.bConnected).Any()
185     Записывает в UUID значение AvailableDevices.First().UUID
187     Вызывает Log.Info("Attempting to connect to {0}", UUID)
188     Если !Connect()
190       Выбрасывает исключение — throw new DeviceException("Failed to connect to {0}. Ensure the device is properly connected to the host.", UUID);
194   Иначе
196     Записывает в UUID значение AvailableDevices.Where(Device => Device.bConnected).First().UUID
200   Вызывает Log.Verbose("Selected device {DeviceName} as default device", UUID)
203 Иначе
204   Записывает в UUID значение Name
205   Если !ConnectedDevices.ContainsKey(Name)
207     Если !ConnectedDevices.ContainsKey(Name)
209       Выбрасывает исключение — throw new DeviceException("Device with UUID {0} not found in device list", UUID);
214   Вызывает Log.Info("Attempting to connect to {0}", Name)
215   Если !Connect()
217     Выбрасывает исключение — throw new DeviceException("Failed to connect to {0}", UUID);
221 Записывает в ConnectedDevices[UUID].AssignedDevice значение this
222 Записывает в IPAddress значение ConnectedDevices[UUID].IPAddress
225 Если string.IsNullOrEmpty(IPAddress) && UseDeviceCtl
227   Вызывает Log.Info("Attempting to query device {0} for WiFi IP address...", UUID)
228   Записывает в IPAddress значение QueryDeviceIPAddress(UUID)
229   Если !string.IsNullOrEmpty(IPAddress)
231     Вызывает Log.Info("Found WiFi IP address for device {0}: {1}", UUID, IPAddress)
232     Записывает в ConnectedDevices[UUID].IPAddress значение IPAddress
235   Иначе
236     Вызывает Log.Verbose("Could not determine WiFi IP address for device {0}", UUID)
240 Если XCodeMajorVersion < 15
242   Записывает в UseDeviceCtl значение false
244 Иначе
244   Если XCodeMajorVersion == 15
246     Если ConnectedDevices[UUID].IOSMajorVersion < 17
248       Записывает в UseDeviceCtl значение false
251     Иначе
252       Объявляет — string Message = "As of XCode 15, Apple has removed DeveloperDiskImages for iOS 17 and beyond. " + "Because of this, ios-deploy cannot be used to run and monitor apps within Gauntlet. " + "Instead, DeviceCtl replaces this functionality which is fully available as of XCode 16. " + "Update to XCode 16 to prevent this error.";
256       Выбрасывает исключение — throw new AutomationException(Message);
260   Иначе
261     Записывает в UseDeviceCtl значение true
264 Если AppiumContainer.Enabled
266   Записывает в AppiumContainer значение new AppiumContainer(UUID)
269 Записывает в LocalCachePath значение InCachePath ?? Path.Combine(Globals.TempDir, "IOSDevice_" + UUID)
```

<a id="sym-6355"></a>

## ~TargetDeviceIOS

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 274 · method

```
~TargetDeviceIOS()
```

Границы Ctags · строки 274–277

```
276 Вызывает Dispose(false)
```

<a id="sym-6356"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 279 · method

```
Dispose(bool disposing)
```

AST · строки 279–292

```
281 Если !DisposedValue
283   Если AppiumContainer != null
285     Вызывает AppiumContainer.Dispose()
288   Вызывает CleanupLockdownPairRecord()
290   Записывает в DisposedValue значение true
```

<a id="sym-6357"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 294 · method

```
Dispose()
```

AST · строки 294–298

```
296 Вызывает Dispose(true)
297 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-6358"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 302 · method

```
Connect()
```

AST · строки 302–441

```
304 Если UseDeviceCtl
306   Если ConnectedDevices.ContainsKey(UUID) && ConnectedDevices[UUID].bConnected
308     Возвращает true
311   Вызывает WriteLockdownPairRecord()
313   Объявляет — IProcessResult ConnectResult = ExecuteDevicectlCommand("manage pair");
314   Вызывает ConnectResult.WaitForExit()
315   Если ConnectResult.ExitCode != 0
317     Вызывает Log.Info("Connecting to {DeviceName} exited with code {ExitCode}:\n{Output}", UUID, ConnectResult.ExitCode, ConnectResult.Output)
318     Возвращает false
322   Вызывает Log.Verbose("Waiting 20 seconds after pair for device tunnel to establish...")
323   Вызывает Thread.Sleep(20000)
327   Объявляет — JsonObject JsonDevice = null;
328   Объявляет — const int MaxRetries = 2;
329   Цикл — for (int attempt = 1; attempt <= MaxRetries; attempt++)
331     Объявляет — string DetailsFile = Path.GetTempFileName();
332     Объявляет — string DetailsCommand = string.Format("device info details -j {0}", DetailsFile);
333     Объявляет — IProcessResult DetailResult = ExecuteDevicectlCommand(DetailsCommand, 180);
334     Вызывает DetailResult.WaitForExit()
336     Если DetailResult.ExitCode != 0
338       Вызывает Log.Warning("Detailing {DeviceName} attempt {Attempt} exited with code {ExitCode}:\n{Output}", UUID, attempt, DetailResult.ExitCode, DetailResult.Output)
341       Если attempt < MaxRetries
343         Вызывает Log.Info("Retrying device info details after 10 second wait...")
344         Вызывает Thread.Sleep(10000)
345         Переходит к следующей итерации — continue;
348       Иначе
349         Вызывает Log.Warning("Device info details failed after {0} attempts", MaxRetries)
350         Возвращает false
355     Если !File.Exists(DetailsFile)
357       Вызывает Log.Warning("Device info details file not found at {0} (attempt {1})", DetailsFile, attempt)
358       Если attempt < MaxRetries
360         Вызывает Thread.Sleep(10000)
361         Переходит к следующей итерации — continue;
363       Возвращает false
366     Объявляет — FileInfo fileInfo = new FileInfo(DetailsFile);
367     Если fileInfo.Length == 0
369       Вызывает Log.Warning("Device info details file is empty for {0} (attempt {1})", UUID, attempt)
370       Если attempt < MaxRetries
372         Вызывает Thread.Sleep(10000)
373         Переходит к следующей итерации — continue;
375       Возвращает false
379     Защищённый блок — try
381       Записывает в JsonDevice значение JsonObject.Parse(File.ReadAllText(DetailsFile)).GetObjectField("result")
382       Вызывает Log.Verbose("Successfully retrieved device details for {0} on attempt {1}", UUID, attempt)
385       Объявляет — bool bIsConnected = ValidateDeviceConnection(JsonDevice, true);
387       Если bIsConnected
389         Вызывает Log.Verbose("Device {0} connection validated successfully on attempt {1}", UUID, attempt)
390         Выходит из ближайшего цикла или switch — break;
393       Иначе
395         Если attempt < MaxRetries
397           Вызывает Log.Info("Device {0} not connected (attempt {1}), waiting 10s before retry...", UUID, attempt)
398           Вызывает Thread.Sleep(10000)
399           Переходит к следующей итерации — continue;
402         Иначе
403           Вызывает Log.Warning("Device {0} connection validation failed after {1} attempts", UUID, MaxRetries)
404           Возвращает false
408       Обработчик исключения — catch (Exception ex)
410         Вызывает Log.Warning("Failed to parse device details JSON for {0} (attempt {1}): {2}", UUID, attempt, ex.Message)
411         Если attempt < MaxRetries
413           Вызывает Thread.Sleep(10000)
414           Переходит к следующей итерации — continue;
416         Выбрасывает исключение — throw;
420   Если JsonDevice == null
422     Вызывает Log.Warning("Failed to retrieve valid device details for {0} after {1} attempts", UUID, MaxRetries)
423     Возвращает false
426   Если ConnectedDevices.ContainsKey(UUID)
428     Записывает в ConnectedDevices[UUID].bConnected значение true
431   Иначе
432     Объявляет — string OSVersionString = JsonDevice.GetObjectField("deviceProperties").GetStringField("osVersionNumber");
433     Объявляет — int IOSMajorVersion = int.Parse(OSVersionString.Substring(0, OSVersionString.IndexOf('.')));
435     Объявляет — ConnectedDevice Device = new ConnectedDevice(UUID, IOSMajorVersion, true);
436     Вызывает ConnectedDevices.Add(UUID, Device)
440 Возвращает true
```

<a id="sym-6359"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 443 · method

```
Disconnect(bool bForce = false)
```

AST · строки 443–448

```
447 Возвращает true
```

<a id="sym-6360"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 450 · method

```
PowerOn()
```

AST · строки 450–453

```
452 Возвращает true
```

<a id="sym-6361"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 455 · method

```
PowerOff()
```

AST · строки 455–458

```
457 Возвращает true
```

<a id="sym-6362"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 460 · method

```
Reboot()
```

AST · строки 460–464

```
463 Возвращает true
```

<a id="sym-6363"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 466 · method

```
GetPlatformDirectoryMappings()
```

AST · строки 466–469

```
468 Возвращает LocalDirectoryMappings
```

<a id="sym-6364"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 470 · method

```
ToString()
```

AST · строки 470–473

```
472 Возвращает Name
```

<a id="sym-6365"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 475 · method

```
TakeScreenshot(string ScreenshotName)
```

AST · строки 475–484

```
477 Если AppiumContainer is null
479   Вызывает Log.Warning(KnownLogEvents.Gauntlet_TestEvent, "Cannot perform screenshot, AppiumContainer is null")
480   Завершает вызов без значения
483 Вызывает AppiumContainer.TakeScreenshot(AppiumContainer.GetScreenshotDirectory(), ScreenshotName)
```

<a id="sym-6366"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 487 · method

```
FullClean()
```

AST · строки 487–557

```
490 Объявляет — List<string> AppAllowListPatterns = new List<string> { "WebDriverAgent.xctrunner", "deviceControl.xctrunner", "deviceControl" };
496 Объявляет — string AppOutput;
497 Если UseDeviceCtl
499   Объявляет — IProcessResult AppListResult = ExecuteDevicectlCommand("device info apps", 180);
500   Если AppListResult.ExitCode != 0
502     Выбрасывает исключение — throw new DeviceException("App list exited with code {0}: {1}", AppListResult.ExitCode, AppListResult.Output);
505   Записывает в AppOutput значение AppListResult.Output
508 Иначе
509   Объявляет — IProcessResult AppListResult = ExecuteIOSDeployCommand("-B");
510   Если AppListResult.ExitCode != 0
512     Выбрасывает исключение — throw new DeviceException("App list exited with code {0}: {1}", AppListResult.ExitCode, AppListResult.Output);
515   Записывает в AppOutput значение AppListResult.Output
519 Объявляет — Regex AppRegex = new Regex(@"(?:bundleID:\s*)?(com\.[^\s,\)]+)", RegexOptions.IgnoreCase);
520 Объявляет — var allApps = AppRegex.Matches(AppOutput) .Where(Match => Match.Success) .Select(Match => Match.Groups[1].Value) // Get the captured group (the bundle ID) .Where(Match => !Match.Contains("com.apple.", StringComparison.OrdinalIgnoreCase)) .ToList();
526 Объявляет — IEnumerable<string> AppList = allApps .Where(app => { bool isProtected = AppAllowListPatterns.Any(pattern => app.EndsWith(pattern, StringComparison.OrdinalIgnoreCase)); if (isProtected) { Log.Verbose("Skipping protected app: {0}", app); } return !isProtected; });
537 Перебор — foreach (string App in AppList)
539   Вызывает Log.Info("Uninstalling {App}...", App)
541   Объявляет — IProcessResult UninstallResult;
542   Если UseDeviceCtl
544     Записывает в UninstallResult значение ExecuteDevicectlCommand(string.Format("device uninstall app {0}", App))
547   Иначе
548     Записывает в UninstallResult значение ExecuteIOSDeployCommand(string.Format("--bundle_id {0} --uninstall_only", App))
551   Вызывает UninstallResult.WaitForExit()
552   Если UninstallResult.ExitCode != 0
554     Выбрасывает исключение — throw new DeviceException("Uninstalling {0} exited with code {1}: {2}", App, UninstallResult.ExitCode, UninstallResult.Output);
```

<a id="sym-6367"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 559 · method

```
CleanArtifacts(UnrealAppConfig AppConfig = null)
```

AST · строки 559–573

```
561 Если AppConfig == null
563   Вызывает Log.Warning("{Platform} expects an non-null AppConfig value to reliably determine which artifact path to clear! Skipping clean", Platform)
564   Завершает вызов без значения
567 Если AppConfig.Build is not IOSBuild Build
569   Завершает вызов без значения
572 Вызывает CleanArtifacts(Build.PackageName, AppConfig.ProjectName)
```

<a id="sym-6368"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 575 · method

```
CleanArtifacts(string BundleID, string ProjectName)
```

AST · строки 575–763

```
577 Если UseDeviceCtl
582   Объявляет — string DevicectlEngineSaved = "Documents/Engine/Saved";
583   Объявляет — string DevicectlProjectSaved = string.Format("Documents/{0}/Saved", ProjectName);
586   Объявляет — string TempCleanupPath = Path.Combine(LocalCachePath, "CleanupTemp");
587   Объявляет — string EmptyEngineSaved = Path.Combine(TempCleanupPath, "Engine", "Saved");
588   Объявляет — string EmptyProjectSaved = Path.Combine(TempCleanupPath, ProjectName, "Saved");
590   Защищённый блок — try
593     Если Directory.Exists(TempCleanupPath)
595       Вызывает Directory.Delete(TempCleanupPath, true)
600     Вызывает Directory.CreateDirectory(EmptyEngineSaved)
601     Вызывает Directory.CreateDirectory(EmptyProjectSaved)
602     Вызывает File.WriteAllText(Path.Combine(EmptyEngineSaved, ".cleanup"), "cleaned")
603     Вызывает File.WriteAllText(Path.Combine(EmptyProjectSaved, ".cleanup"), "cleaned")
606     Вызывает Log.Info("Cleaning Engine artifacts for {0}", BundleID)
607     Объявляет — string CleanEngineCommand = string.Format("device copy to --device {0} --source {1} --destination {2} --domain-type appDataContainer --domain-identifier {3}", UUID, EmptyEngineSaved, DevicectlEngineSaved, BundleID);
609     Объявляет — IProcessResult EngineResult = ExecuteDevicectlCommand(CleanEngineCommand, UseDeviceID: false, WaitTime: 120);
610     Вызывает EngineResult.WaitForExit()
612     Если EngineResult.ExitCode != 0
615       Если EngineResult.Output.Contains("ContainerLookupErrorDomain error -1")
617         Вызывает Log.Verbose("App container for {0} not found - no artifacts to clean", BundleID)
618         Завершает вызов без значения
620       Вызывает Log.Warning("Cleaning Engine artifacts for {0} exited with code {1}:\n{2}", BundleID, EngineResult.ExitCode, EngineResult.Output)
624     Вызывает Log.Info("Cleaning Project artifacts for {0}", BundleID)
625     Объявляет — string CleanProjectCommand = string.Format("device copy to --device {0} --source {1} --destination {2} --domain-type appDataContainer --domain-identifier {3}", UUID, EmptyProjectSaved, DevicectlProjectSaved, BundleID);
627     Объявляет — IProcessResult ProjectResult = ExecuteDevicectlCommand(CleanProjectCommand, UseDeviceID: false, WaitTime: 120);
628     Вызывает ProjectResult.WaitForExit()
630     Если ProjectResult.ExitCode != 0
633       Если ProjectResult.Output.Contains("ContainerLookupErrorDomain error -1")
635         Вызывает Log.Verbose("App container for {0} not found - no artifacts to clean", BundleID)
636         Завершает вызов без значения
638       Вызывает Log.Warning("Cleaning Project artifacts for {0} exited with code {1}:\n{2}", BundleID, ProjectResult.ExitCode, ProjectResult.Output)
642     Вызывает Log.Verbose("Verifying artifact cleanup for {0}", BundleID)
643     Объявляет — string VerifyPath = Path.Combine(TempCleanupPath, "Verify");
644     Если Directory.Exists(VerifyPath)
646       Вызывает Directory.Delete(VerifyPath, true)
648     Вызывает Directory.CreateDirectory(VerifyPath)
651     Объявляет — string VerifyEngineCommand = string.Format("device copy from --device {0} --source {1} --destination {2} --domain-type appDataContainer --domain-identifier {3}", UUID, DevicectlEngineSaved, VerifyPath, BundleID);
653     Объявляет — IProcessResult VerifyEngineResult = ExecuteDevicectlCommand(VerifyEngineCommand, UseDeviceID: false, WaitTime: 60, bQuiet: true);
654     Вызывает VerifyEngineResult.WaitForExit()
656     Если VerifyEngineResult.ExitCode == 0 && Directory.Exists(VerifyPath)
659       Объявляет — string[] engineFiles = Directory.GetFiles(VerifyPath, "*", SearchOption.AllDirectories);
660       Вызывает Log.Info("Engine/Saved contains {0} file(s) after cleanup", engineFiles.Length)
661       Если engineFiles.Length > 0 && Log.IsVeryVerbose
663         Перебор — foreach (string file in engineFiles)
665           Объявляет — string relativePath = file.Replace(VerifyPath, "").TrimStart(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
666           Вызывает Log.Verbose("  - {0}", relativePath)
671     Иначе
672       Вызывает Log.Verbose("Could not verify Engine/Saved cleanup (exit code {0})", VerifyEngineResult.ExitCode)
675   finally
678     Если Directory.Exists(TempCleanupPath)
680       Защищённый блок — try
682         Вызывает Directory.Delete(TempCleanupPath, true)
684         Обработчик исключения — catch (Exception Ex)
686           Вызывает Log.Verbose("Failed to delete temp cleanup directory: {0}", Ex.Message)
691   Завершает вызов без значения
695 Объявляет — string EngineSavedDirectory = "/Documents/Engine/Saved";
696 Объявляет — string ProjectSavedDirectory = string.Format("/Documents/{0}/Saved", ProjectName);
698 Объявляет — string ListEngineSaved = string.Format("--bundle_id {0} --list={1}", BundleID, EngineSavedDirectory);
699 Объявляет — string CleanEngineSaved = string.Format("--bundle_id {0} --rmtree {1}", BundleID, EngineSavedDirectory);
700 Объявляет — string MakeEngineSaved = string.Format("--bundle_id {0} --mkdir {1}", BundleID, EngineSavedDirectory);
706 Объявляет — IProcessResult Result = ExecuteIOSDeployCommand(ListEngineSaved);
707 Вызывает Result.WaitForExit()
709 Если Result.ExitCode == 253
711   Завершает вызов без значения
713 Иначе
713   Если Result.ExitCode != 0
715     Вызывает Log.Warning(String.Format("Listing Engine artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output))
718 Если Result.Output.Contains(EngineSavedDirectory)
720   Записывает в Result значение ExecuteIOSDeployCommand(CleanEngineSaved)
721   Вызывает Result.WaitForExit()
722   Если Result.ExitCode != 0
724     Вызывает Log.Warning(String.Format("Cleaning Engine artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output))
727   Записывает в Result значение ExecuteIOSDeployCommand(MakeEngineSaved)
728   Вызывает Result.WaitForExit()
729   Если Result.ExitCode != 0
731     Выбрасывает исключение — throw new DeviceException("Making empty Engine artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output);
735 Объявляет — string ListProjectSaved = string.Format("--bundle_id {0} --list={1}", BundleID, ProjectSavedDirectory);
736 Объявляет — string CleanProjectSaved = string.Format("--bundle_id {0} --rmtree {1}", BundleID, ProjectSavedDirectory);
737 Объявляет — string MakeProjectSaved = string.Format("--bundle_id {0} --mkdir {1}", BundleID, ProjectSavedDirectory);
739 Записывает в Result значение ExecuteIOSDeployCommand(ListProjectSaved)
740 Вызывает Result.WaitForExit()
741 Если Result.ExitCode != 0
743   Вызывает Log.Warning(String.Format("Listing Project artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output))
747 Если Result.Output.Contains(ProjectSavedDirectory)
749   Записывает в Result значение ExecuteIOSDeployCommand(CleanProjectSaved)
750   Вызывает Result.WaitForExit()
751   Если Result.ExitCode != 0
753     Вызывает Log.Warning(String.Format("Cleaning Project artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output))
756   Записывает в Result значение ExecuteIOSDeployCommand(MakeProjectSaved)
757   Вызывает Result.WaitForExit()
758   Если Result.ExitCode != 0
760     Выбрасывает исключение — throw new DeviceException("Making empty Project artifacts for {0} exited with code {1}:\n{2}", BundleID, Result.ExitCode, Result.Output);
```

<a id="sym-6369"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 765 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 765–924

```
767 Если AppConfig.Build is not IOSBuild Build
769   Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for iOS!", AppConfig.Build.GetType());
772 Объявляет — string BuildPath = Build.SourcePath;
773 Объявляет — string AppName = Path.GetFileName(Build.SourcePath);
774 Если Globals.IsRunningDev && AppConfig.OverlayExecutable.GetOverlay(BuildPath, out string OverlayExecutable)
776   Записывает в BuildPath значение OverlayExecutable
778 Иначе
778   Если Build.IsIPAFile
781     Объявляет — string BuildCache = Path.Combine(LocalCachePath, "TempBuildCache");
782     Объявляет — string PayloadDirectory = Path.Combine(BuildCache, "Payload");
784     Если Directory.Exists(PayloadDirectory)
786       Вызывает Directory.Delete(PayloadDirectory, true)
788     Вызывает Directory.CreateDirectory(BuildCache)
790     Объявляет — string IPACommand = string.Format("-x -k {0} {1}", BuildPath, BuildCache);
791     Если !AppleBuild.ExecuteIPADittoCommand(IPACommand, out string Output, PayloadDirectory)
793       Выбрасывает исключение — throw new AutomationException("Unable to extract IPA {0}:\n{1}", Build.SourcePath, Output);
796     Записывает в BuildPath значение Directory.EnumerateDirectories(PayloadDirectory, "*.app").FirstOrDefault()
797     Если BuildPath == null
799       Выбрасывает исключение — throw new AutomationException("Failed to find app within IPA payload directory!");
804 Объявляет — IProcessResult Result;
805 Если UseDeviceCtl
807   Записывает в Result значение ExecuteDevicectlCommand(string.Format("device uninstall app {0}", Build.PackageName))
810 Иначе
811   Записывает в Result значение ExecuteIOSDeployCommand(string.Format("--bundle_id {0} --uninstall_only", Build.PackageName))
814 Вызывает Result.WaitForExit()
815 Если Result.ExitCode != 0
817   Выбрасывает исключение — throw new DeviceException("Uninstall exited with code {0}:\n{1}", Result.ExitCode, Result.Output);
823 Объявляет — DateTime StartTime = DateTime.Now;
824 Область использования — using (ScopedSuspendECErrorParsing ErrorSuspension = new())
826   Если UseDeviceCtl
828     Записывает в Result значение ExecuteDevicectlCommand(string.Format("device install app {0} -v", BuildPath), MaxInstallTime, AdditionalOptions: ERunOptions.NoStdOutRedirect)
831   Иначе
832     Записывает в Result значение ExecuteIOSDeployCommand(string.Format("-b \"{0}\"", BuildPath), MaxInstallTime, AdditionalOptions: ERunOptions.NoStdOutRedirect)
836 Если Result.ExitCode != 0
838   Выбрасывает исключение — throw new DeviceException("Install exited with code {0}:\n{1}", Result.ExitCode, Result.Output);
841 Объявляет — double RemainingTime = MaxInstallTime - (StartTime - DateTime.Now).TotalSeconds;
843 Если Build.Flags.HasFlag(BuildFlags.Bulk)
845   Объявляет — string AppPath = Build.SourcePath;
850   Объявляет — string BuildVolume = GetVolumeName(Build.SourcePath);
851   Объявляет — string CurrentVolume = GetVolumeName(Environment.CurrentDirectory);
852   Если !BuildVolume.Equals(CurrentVolume, StringComparison.OrdinalIgnoreCase) && !IsBuildMachine
854     Объявляет — string TempBuildCache = Path.Combine(Globals.TempDir, "TempIOSBuildCache");
855     Объявляет — string SourceBulkPath = Path.GetFullPath(Path.Combine(Build.SourcePath, "..", ".."));
856     Объявляет — string SourceBulkContentsPath = Path.GetFullPath(Path.Combine(Build.SourcePath, "..", "..", "..", "BulkContents"));
858     Если !Directory.Exists(SourceBulkContentsPath)
860       Выбрасывает исключение — throw new AutomationException("Could not locate a bulk contents directory when attempting to install a bulk build. Is your bulk build configured correctly?");
863     Объявляет — string DestinationBulkPath = Path.Combine(TempBuildCache, Path.GetFileName(SourceBulkPath));
864     Объявляет — string DestinationBulkContentsPath = Path.Combine(TempBuildCache, Path.GetFileName(SourceBulkContentsPath));
866     Под блокировкой — lock (Mutex)
868       Если !HasCopiedNetworkBuild
870         Если Directory.Exists(TempBuildCache)
872           Вызывает Directory.Delete(TempBuildCache, true)
874         Вызывает Directory.CreateDirectory(TempBuildCache)
876         Вызывает Log.Info("Copying {Source} to {Dest}", SourceBulkPath, DestinationBulkPath)
877         Вызывает SystemHelpers.CopyDirectory(SourceBulkPath, DestinationBulkPath, SystemHelpers.CopyOptions.Copy)
879         Вызывает Log.Info("Copying {Source} to {Dest}", SourceBulkContentsPath, DestinationBulkContentsPath)
880         Вызывает SystemHelpers.CopyDirectory(SourceBulkContentsPath, DestinationBulkContentsPath, SystemHelpers.CopyOptions.Copy)
882         Вызывает Log.Info("Copy to host complete. Starting deploy to {DeviceName}", UUID)
885         Записывает в HasCopiedNetworkBuild значение true
888       Записывает в AppPath значение Path.Combine(DestinationBulkPath, AppPath.Replace(SourceBulkPath, string.Empty).Trim('\\').Trim('/'))
892   Объявляет — int CurrentFileIndex = 1;
893   Объявляет — int BulkContentFileCount = Build.BulkContents.Count;
894   Вызывает Log.Info("Starting installation of Bulk Content ({FileCount} files)...", BulkContentFileCount)
896   Перебор — foreach (KeyValuePair<string, string> ContentFile in Build.BulkContents)
898     Записывает в StartTime значение DateTime.Now
899     Объявляет — string FileName = Path.GetFileName(ContentFile.Key);
900     Вызывает Log.Info("({Current}/{Count}) Installing {FileName}...", CurrentFileIndex, BulkContentFileCount, FileName)
902     Объявляет — double RemainingTimePerFile = Math.Min(RemainingTime, MaxPerFileInstallTime);
903     Объявляет — string QualifiedSourcePath = Path.GetFullPath(Path.Combine(AppPath, ContentFile.Key));
904     Объявляет — IProcessResult ContentCopyResult = CopyFileToDevice(QualifiedSourcePath, ContentFile.Value, Build.PackageName, (int)RemainingTimePerFile, true);
906     Объявляет — double DeltaTime = (DateTime.Now - StartTime).TotalSeconds;
907     Обновляет RemainingTime операцией -= с DeltaTime
909     Если ContentCopyResult.ExitCode != 0
911       Если RemainingTimePerFile <= DeltaTime
913         Выбрасывает исключение — throw new DeviceException("Install timed out after {0} seconds", RemainingTimePerFile);
916       Иначе
917         Выбрасывает исключение — throw new DeviceException("Install of content file {0} failed with exit code {1}:\n{2}", FileName, ContentCopyResult.ExitCode, ContentCopyResult.Output);
921     Операция — ++CurrentFileIndex
```

<a id="sym-6370"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 926 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 926–951

```
928 Если AppConfig.Build is not IOSBuild Build
930   Выбрасывает исключение — throw new AutomationException("Unsupported build type {0} for iOS!", AppConfig.Build.GetType());
933 Объявляет — string ProjectDirectory = string.Format("/Documents/{0}", AppConfig.ProjectName);
934 Вызывает PopulateDirectoryMappings(ProjectDirectory)
936 Объявляет — string AppPath = null;
937 Если !UseDeviceCtl
939   Если Globals.IsRunningDev
941     Вызывает AppConfig.OverlayExecutable.GetOverlay(Build.SourcePath, out AppPath)
944   Иначе
945     Записывает в AppPath значение Build.SourcePath
949 Записывает в InstallCache значение new IOSAppInstall(AppConfig.Name, this, Build.PackageName, AppConfig.CommandLine, AppConfig.ProjectName, AppPath)
950 Возвращает InstallCache
```

<a id="sym-6371"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 953 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

AST · строки 953–962

```
955 Если InstallCache == null || string.IsNullOrEmpty(InstallCache.PackageName)
957   Выбрасывает исключение — throw new AutomationException("Could not deduce Bundle ID due to invalid installation cache. " + "Either specify the Bundle ID using this function's overload OR ensure CreateAppInstall has been called first.");
961 Вызывает CopyAdditionalFiles(FilesToCopy, InstallCache.PackageName)
```

<a id="sym-6372"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 964 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy, string BundleID)
```

AST · строки 964–997

```
966 Если FilesToCopy == null || !FilesToCopy.Any()
968   Завершает вызов без значения
971 Если !LocalDirectoryMappings.Any()
973   Выбрасывает исключение — throw new AutomationException("Attempted to copy additional files before LocalDirectoryMappings were populated." + "{0} must call PopulateDirectoryMappings before attempting to call CopyAdditionalFiles", this.GetType());
977 Перебор — foreach (UnrealFileToCopy FileToCopy in FilesToCopy)
979   Объявляет — FileInfo SourceFile = new FileInfo(FileToCopy.SourceFileLocation);
980   Объявляет — FileInfo DestinationFile = new FileInfo(string.Format("/{0}/{1}", LocalDirectoryMappings[FileToCopy.TargetBaseDirectory], FileToCopy.TargetRelativeLocation));
981   Если !SourceFile.Exists
983     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "File to copy {File} not found. Skipping copy.", FileToCopy)
984     Переходит к следующей итерации — continue;
986   Записывает в SourceFile.IsReadOnly значение false
988   Вызывает Log.Verbose("Copying {Source} to {Destination}", SourceFile, DestinationFile)
990   Объявляет — IProcessResult Result = CopyFileToDevice(SourceFile.FullName, DestinationFile.FullName, BundleID);
991   Если Result.ExitCode != 0
993     Выбрасывает исключение — throw new AutomationException("Copy of {0} to {1} exited with code {2}:\n{3}", SourceFile, DestinationFile, Result.ExitCode, Result.Output);
```

<a id="sym-6373"></a>

## CopyFileToDevice

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 999 · method

```
CopyFileToDevice(string Source, string Destination, string PackageName, int WaitTime = 60, bool bQuiet = false)
```

AST · строки 999–1029

```
1001 Объявляет — IProcessResult CopyResult;
1003 Если !Destination.StartsWith("/Documents", StringComparison.OrdinalIgnoreCase) && !Destination.StartsWith("Documents", StringComparison.OrdinalIgnoreCase)
1006   Записывает в Destination значение Destination.StartsWith('/') ? "/Documents" + Destination : "/Documents/" + Destination
1011 Если UseDeviceCtl && !UseIOSDeployForCopy
1013   Если Destination.StartsWith('/')
1015     Записывает в Destination значение Destination.Substring(1)
1018   Объявляет — string CopyCommand = FormatDeviceCopyCommand(UUID, Source, Destination, PackageName);
1019   Записывает в CopyResult значение ExecuteDevicectlCommand(CopyCommand, UseDeviceID: false, WaitTime: WaitTime, bQuiet: bQuiet)
1022 Иначе
1023   Объявляет — string CopyCommand = string.Format("--bundle_id {0} --upload={1} --to {2}", PackageName, Source, Destination);
1025   Записывает в CopyResult значение ExecuteIOSDeployCommand(CopyCommand, WaitTime, bQuiet: bQuiet)
1028 Возвращает CopyResult
```

<a id="sym-6374"></a>

## PopulateDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1031 · method

```
PopulateDirectoryMappings(string ProjectDirectory)
```

AST · строки 1031–1043

```
1033 Объявляет — string SavedDirectory = ProjectDirectory + "/Saved";
1035 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Build, ProjectDirectory + "/Build")
1036 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Binaries, ProjectDirectory + "/Binaries")
1037 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Config, SavedDirectory + "/Config")
1038 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Content, ProjectDirectory + "/Content")
1039 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Demos, SavedDirectory + "/Demos")
1040 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.PersistentDownloadDir, SavedDirectory + "/PersistentDownloadDir")
1041 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Profiling, SavedDirectory + "/Profiling")
1042 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Saved, SavedDirectory)
```

<a id="sym-6375"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1045 · method

```
Run(IAppInstall Install)
```

AST · строки 1045–1121

```
1047 Если Install is not IOSAppInstall IOSInstall
1049   Выбрасывает исключение — throw new AutomationException("AppInstance is of incorrect type!");
1053 Объявляет — string CommandLine = IOSInstall.CommandLine.Trim();
1054 Объявляет — string TempCommandLine = Path.GetTempFileName();
1055 Вызывает File.WriteAllText(TempCommandLine, CommandLine)
1057 Объявляет — IProcessResult CommandLineCopyResult;
1058 Если UseDeviceCtl
1060   Объявляет — string CopyCommand = FormatDeviceCopyCommand(UUID, TempCommandLine, Path.Combine("Documents", "uecommandline.txt"), IOSInstall.PackageName);
1061   Записывает в CommandLineCopyResult значение ExecuteDevicectlCommand(CopyCommand, UseDeviceID: false)
1064 Иначе
1065   Объявляет — string CopyCommand = string.Format("--bundle_id {0} --upload={1} --to {2}", IOSInstall.PackageName, TempCommandLine, Path.Combine("/Documents", "uecommandline.txt"));
1067   Записывает в CommandLineCopyResult значение ExecuteIOSDeployCommand(CopyCommand)
1070 Если CommandLineCopyResult.ExitCode != 0
1072   Выбрасывает исключение — throw new DeviceException("Failed to copy uecommandline file to device!");
1075 Если AppiumContainer != null
1077   Вызывает Log.Info("Appium Enabled: {0} on {1}", Install.Name, this)
1078   Вызывает AppiumContainer.Start(IOSInstall.PackageName)
1081 Вызывает Log.Info("Launching {0} on {1}", Install.Name, this)
1082 Вызывает Log.Verbose(IOSInstall.CommandLine)
1084 Объявляет — ILongProcessResult AppProcess;
1085 Если UseDeviceCtl
1091   Объявляет — string LaunchCommand = $"device process launch --terminate-existing --console --environment-variables {{\"OS_ACTIVITY_DT_MODE\":\"enable\"}} --device {UUID} {IOSInstall.PackageName}";
1092   Записывает в AppProcess значение ExecuteDevicectlCommandNoWait(LaunchCommand, AdditionalOptions: ERunOptions.SpewIsVerbose, LocalCache: IOSInstall.Device.LocalCachePath)
1095 Иначе
1096   Если IOSInstall.AppPath == null
1099     Выбрасывает исключение — throw new AutomationException("The provided install to run has a null app path, this likely means the install was designed " + "to run with devicectl instead of ios-deploy.");
1106   Объявляет — string LaunchCommand = string.Format("-m -I -b \"{0}\"", IOSInstall.AppPath);
1107   Записывает в AppProcess значение ExecuteIOSDeployCommandNoWait(LaunchCommand, LocalCache: IOSInstall.Device.LocalCachePath)
1110 Если AppProcess.HasExited
1112   Выбрасывает исключение — throw new DeviceException("Failed to launch on {0}. {1}", Name, AppProcess.Output);
1115 Если AppiumContainer != null
1117   Вызывает AppiumContainer.StartMonitorThread()
1120 Возвращает new IOSAppInstance(IOSInstall, AppProcess, IOSInstall.CommandLine)
```

<a id="sym-6376"></a>

## ExecuteIOSDeployCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1123 · method

```
ExecuteIOSDeployCommand(string CommandLine, string Device, int WaitTime = 60, bool WarnOnTimeout = true, ERunOptions AdditionalOptions = ERunOptions.None, bool bQuiet = false)
```

AST · строки 1123–1132

```
1125 Объявляет — string IOSDeploy = Path.Combine(Globals.UnrealRootDir, "Engine/Extras/ThirdPartyNotUE/ios-deploy/bin/ios-deploy");
1126 Если !string.IsNullOrEmpty(Device)
1128   Записывает в CommandLine значение string.Format("{0} -i {1}", CommandLine, Device)
1131 Возвращает ExecuteDeploymentCommand(IOSDeploy, CommandLine, WaitTime, WarnOnTimeout, null, AdditionalOptions, bQuiet)
```

<a id="sym-6377"></a>

## ExecuteIOSDeployCommandNoWait

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1134 · method

```
ExecuteIOSDeployCommandNoWait(string CommandLine, ERunOptions AdditionalOptions = ERunOptions.None, string LocalCache = null, bool bQuiet = false)
```

AST · строки 1134–1138

```
1136 Объявляет — string IOSDeploy = Path.Combine(Globals.UnrealRootDir, "Engine/Extras/ThirdPartyNotUE/ios-deploy/bin/ios-deploy");
1137 Возвращает ExecuteDeploymentCommandNoWait(IOSDeploy, CommandLine, null, AdditionalOptions, LocalCache, bQuiet)
```

<a id="sym-6378"></a>

## ExecuteIOSDeployCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1140 · method

```
ExecuteIOSDeployCommand(string CommandLine, int WaitTime = 60, bool WarnOnTimeout = true, bool UseDeviceID = true, ERunOptions AdditionalOptions = ERunOptions.None, bool bQuiet = false)
```

AST · строки 1140–1150

```
1142 Если UseDeviceID && !IsDefaultDevice
1144   Возвращает ExecuteIOSDeployCommand(CommandLine, UUID, WaitTime, WarnOnTimeout, AdditionalOptions, bQuiet)
1147 Иначе
1148   Возвращает ExecuteIOSDeployCommand(CommandLine, null, WaitTime, WarnOnTimeout, AdditionalOptions, bQuiet)
```

<a id="sym-6379"></a>

## ExecuteDevicectlCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1152 · method

```
ExecuteDevicectlCommand(string CommandLine, string Device, int WaitTime = 60, bool WarnOnTimeout = true, ERunOptions AdditionalOptions = ERunOptions.None, bool bQuiet = false)
```

AST · строки 1152–1163

```
1154 Записывает в CommandLine значение string.Format("devicectl {0}", CommandLine)
1156 Объявляет — string XCRun = "/usr/bin/xcrun";
1157 Если !string.IsNullOrEmpty(Device)
1159   Записывает в CommandLine значение string.Format("{0} --device {1}", CommandLine, Device)
1162 Возвращает ExecuteDeploymentCommand(XCRun, CommandLine, WaitTime, WarnOnTimeout, null, AdditionalOptions, bQuiet)
```

<a id="sym-6380"></a>

## ExecuteDevicectlCommandNoWait

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1165 · method

```
ExecuteDevicectlCommandNoWait(string CommandLine, ERunOptions AdditionalOptions = ERunOptions.None, string LocalCache = null, bool bQuiet = false)
```

AST · строки 1165–1170

```
1167 Записывает в CommandLine значение string.Format("devicectl {0}", CommandLine)
1168 Объявляет — string XCRun = "/usr/bin/xcrun";
1169 Возвращает ExecuteDeploymentCommandNoWait(XCRun, CommandLine, AdditionalOptions: AdditionalOptions, LocalCache: LocalCache, bQuiet: bQuiet)
```

<a id="sym-6381"></a>

## ExecuteDevicectlCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1172 · method

```
ExecuteDevicectlCommand(string CommandLine, int WaitTime = 60, bool WarnOnTimeout = true, bool UseDeviceID = true, ERunOptions AdditionalOptions = ERunOptions.None, bool bQuiet = false)
```

AST · строки 1172–1182

```
1174 Если UseDeviceID
1176   Возвращает ExecuteDevicectlCommand(CommandLine, UUID, WaitTime, WarnOnTimeout, AdditionalOptions, bQuiet)
1179 Иначе
1180   Возвращает ExecuteDevicectlCommand(CommandLine, null, WaitTime, WarnOnTimeout, AdditionalOptions, bQuiet)
```

<a id="sym-6382"></a>

## FormatDeviceCopyCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1184 · method

```
FormatDeviceCopyCommand(string UUID, string Source, string Destination, string PackageName)
```

AST · строки 1184–1191

```
1188 Объявляет — string CopyCommand = string.Format("device copy to --device {0} --source {1} --destination {2} --user mobile --domain-type appDataContainer --domain-identifier {3}", UUID, Source, Destination, PackageName);
1190 Возвращает CopyCommand
```

<a id="sym-6383"></a>

## ExecuteDeploymentCommand

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1193 · method

```
ExecuteDeploymentCommand(string Executable, string CommandLine, int WaitTime = 60, bool WarnOnTimeout = true, string WorkingDir = null, ERunOptions AdditionalOptions = ERunOptions.None, bool bQuiet = false)
```

AST · строки 1193–1249

```
1195 Если !AdditionalOptions.HasFlag(ERunOptions.UseShellExecute) && !File.Exists(Executable)
1197   Выбрасывает исключение — throw new AutomationException("Unable to find deployment binary at {0}", Executable);
1200 Если !bQuiet
1202   Вызывает Log.Info("{DeploymentExecutable} executing '{Command}'", Executable, CommandLine)
1205 Объявляет — ERunOptions RunOptions = ERunOptions.NoWaitForExit | AdditionalOptions;
1206 Обновляет RunOptions операцией |= с Log.IsVeryVerbose ? ERunOptions.AllowSpew : ERunOptions.NoLoggingOfRunCommand
1211 Объявляет — IProcessResult Result = null;
1212 Защищённый блок — try
1214   Записывает в Result значение CommandUtils.Run(Executable, CommandLine, Options: RunOptions, WorkingDir: WorkingDir)
1216   Если WaitTime > 0
1218     Объявляет — DateTime StartTime = DateTime.Now;
1220     Вызывает Result.ProcessObject.WaitForExit(WaitTime * 1000)
1222     Если Result.HasExited == false
1224       Если (DateTime.Now - StartTime).TotalSeconds >= WaitTime
1226         Объявляет — string Message = string.Format("{0} timeout after {1} secs: {2}, killing process", Executable, WaitTime, CommandLine);
1228         Если WarnOnTimeout
1230           Вызывает Log.Warning(Message)
1233         Иначе
1234           Вызывает Log.Info(Message)
1237         Вызывает Result.ProcessObject?.Kill()
1238         Вызывает Result.ProcessObject?.WaitForExit(15000)
1243   Обработчик исключения — catch (Exception Ex)
1245     Вызывает Log.Warning("Encountered an {ExceptionType} while running device command {Exception}", Ex.GetType().Name, Ex.Message)
1248 Возвращает Result
```

<a id="sym-6384"></a>

## ExecuteDeploymentCommandNoWait

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1251 · method

```
ExecuteDeploymentCommandNoWait(string Executable, string CommandLine, string WorkingDir = null, ERunOptions AdditionalOptions = ERunOptions.None, string LocalCache = null, bool bQuiet = false)
```

AST · строки 1251–1279

```
1253 Если !AdditionalOptions.HasFlag(ERunOptions.UseShellExecute) && !File.Exists(Executable)
1255   Выбрасывает исключение — throw new AutomationException("Unable to find deployment binary at {0}", Executable);
1258 Если !bQuiet
1260   Вызывает Log.Info("{DeploymentExecutable} executing '{Command}'", Executable, CommandLine)
1263 Объявляет — ERunOptions RunOptions = ERunOptions.NoWaitForExit | AdditionalOptions;
1264 Обновляет RunOptions операцией |= с Log.IsVeryVerbose ? ERunOptions.AllowSpew : ERunOptions.NoLoggingOfRunCommand
1268 Объявляет — ILongProcessResult Result = null;
1269 Защищённый блок — try
1271   Записывает в Result значение new LongProcessResult(Executable, CommandLine, Options: RunOptions, WorkingDir: WorkingDir, LocalCache: LocalCache)
1273   Обработчик исключения — catch (Exception Ex)
1275     Вызывает Log.Warning("Encountered an {ExceptionType} while running device command {Exception}", Ex.GetType().Name, Ex.Message)
1278 Возвращает Result
```

<a id="sym-6385"></a>

## InitializeDevices

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1281 · method

```
InitializeDevices()
```

AST · строки 1281–1331

```
1283 Под блокировкой — lock (Mutex)
1285   Если bStaticInitialized
1287     Если !ConnectedDevices.Any()
1289       Выбрасывает исключение — throw new AutomationException("No iOS device connections were detected! Verify the host's setup.");
1292     Завершает вызов без значения
1295   Записывает в bStaticInitialized значение true
1300   Объявляет — IProcessResult VersionResult = CommandUtils.Run("xcodebuild", "-version");
1301   Если VersionResult.ExitCode != 0
1303     Выбрасывает исключение — throw new AutomationException("XCode version query exited with code {0}. Do you have XCode installed?\n{1}", VersionResult.ExitCode, VersionResult.Output);
1306   Объявляет — Match VersionMatch = Regex.Match(VersionResult.Output, @"Xcode\ (?<Version>\d+)");
1307   Если !VersionMatch.Success
1309     Выбрасывает исключение — throw new AutomationException("Failed to match version output, has Apple changed output formatting?");
1312   Записывает в XCodeMajorVersion значение int.Parse(VersionMatch.Groups[1].Value)
1314   Записывает в UseDeviceCtl значение XCodeMajorVersion >= 15
1317   Вызывает AppleBuild.ExecuteCommand("killall", "xcrun").WaitForExit()
1318   Вызывает AppleBuild.ExecuteCommand("killall", "ios-deploy").WaitForExit()
1319   Вызывает AppleBuild.ExecuteCommand("killall", "lldb").WaitForExit()
1324   Записывает в ConnectedDevices значение GetConnectedDevices()
1326   Если !ConnectedDevices.Any()
1328     Выбрасывает исключение — throw new AutomationException("No iOS device connections were detected! Verify the host's setup.");
```

<a id="sym-6386"></a>

## GetConnectedDevices

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1333 · method

```
GetConnectedDevices()
```

AST · строки 1333–1352

```
1335 Объявляет — Dictionary<string, ConnectedDevice> Devices = GetConnectedDevicesInternal();
1337 Если (Devices == null || !Devices.Any())
1339   Записывает в Devices значение GetConnectedDevicesInternal()
1341   Если Devices == null || !Devices.Any()
1343     Вызывает Log.Warning("Still no devices found after retry.")
1346   Иначе
1347     Вызывает Log.Info("Found {0} device(s) after retry.", Devices.Count)
1351 Возвращает Devices
```

<a id="sym-6387"></a>

## GetConnectedDevicesInternal

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1354 · method

```
GetConnectedDevicesInternal()
```

AST · строки 1354–1475

```
1356 Объявляет — Dictionary<string, ConnectedDevice> Devices = new();
1358 Если UseDeviceCtl
1360   Объявляет — const int MaxRetries = 3;
1361   Объявляет — int attemptCount = 0;
1362   Объявляет — bool success = false;
1364   Цикл с условием — while (attemptCount < MaxRetries && !success)
1366     Операция — attemptCount++
1367     Если attemptCount > 1
1369       Вызывает Log.Warning("Retrying devicectl list devices (attempt {0}/{1})...", attemptCount, MaxRetries)
1370       Вызывает Thread.Sleep(3000)
1373     Объявляет — string ListFile = Path.GetTempFileName();
1374     Объявляет — string ListCommand = string.Format("list devices -j {0}", ListFile);
1376     Объявляет — IProcessResult ListResult = ExecuteDevicectlCommand(ListCommand, null);
1377     Если ListResult.ExitCode != 0
1379       Вызывает Log.Warning("List devices attempt {0} exited with code {1}:\n{2}", attemptCount, ListResult.ExitCode, ListResult.Output)
1380       Если attemptCount >= MaxRetries
1382         Вызывает Log.Warning("List devices failed after {0} attempts", MaxRetries)
1383         Возвращает null
1385       Переходит к следующей итерации — continue;
1388     Если !File.Exists(ListFile)
1390       Вызывает Log.Warning("List device output file not found at {0} (attempt {1})", ListFile, attemptCount)
1391       Если attemptCount >= MaxRetries
1393         Вызывает Log.Warning("Could not find list device output file after {0} attempts", MaxRetries)
1394         Возвращает null
1396       Переходит к следующей итерации — continue;
1399     Объявляет — JsonObject[] JsonDevices = JsonObject.Parse(File.ReadAllText(ListFile)) .GetObjectField("result") .GetObjectArrayField("devices");
1403     Перебор — foreach (JsonObject JsonDevice in JsonDevices)
1405       Объявляет — ConnectedDevice IOSDevice = new ConnectedDevice(string.Empty, -1, false);
1407       Если JsonDevice.TryGetObjectField("hardwareProperties", out JsonObject HardwareProperties)
1409         Вызывает HardwareProperties.TryGetStringField("udid", out IOSDevice.UUID)
1412       Если JsonDevice.TryGetObjectField("deviceProperties", out JsonObject DeviceProperties) && DeviceProperties.TryGetStringField("osVersionNumber", out string OSVersionString) && !string.IsNullOrWhiteSpace(OSVersionString)
1416         Записывает в IOSDevice.IOSMajorVersion значение int.Parse(OSVersionString.Substring(0, OSVersionString.IndexOf('.')))
1419       Если !string.IsNullOrWhiteSpace(IOSDevice.UUID) && IOSDevice.IOSMajorVersion != -1
1421         Записывает в IOSDevice.bConnected значение ValidateDeviceConnection(JsonDevice)
1422         Вызывает Devices.Add(IOSDevice.UUID, IOSDevice)
1427     Если Devices.Count == 0
1429       Вызывает Log.Warning("devicectl list devices returned 0 devices (attempt {0}/{1})", attemptCount, MaxRetries)
1430       Если attemptCount >= MaxRetries
1432         Вызывает Log.Warning("No devices found after {0} attempts", MaxRetries)
1433         Возвращает null
1435       Вызывает Devices.Clear()
1436       Переходит к следующей итерации — continue;
1440     Записывает в success значение true
1443     Вызывает Log.Info("Found {0} device(s) from devicectl (attempt {1}):", Devices.Count, attemptCount)
1444     Перебор — foreach (var device in Devices.Values)
1446       Вызывает Log.Info("  - {0}: iOS {1}, Connected={2}", device.UUID, device.IOSMajorVersion, device.bConnected)
1451 Иначе
1452   Объявляет — IProcessResult DetectResult = ExecuteIOSDeployCommand("--detect", null);
1453   Если DetectResult.ExitCode != 0
1455     Вызывает Log.Warning("Detect devices exited with code {0}:\n{1}", DetectResult.ExitCode, DetectResult.Output)
1456     Возвращает null
1459   Объявляет — IEnumerable<Match> DeviceMatches = Regex .Matches(DetectResult.Output, @"(.?)Found\ ([a-z0-9]{40}|[A-Z0-9]{8}-[A-Z0-9]{16})(.*?)(\d+\.)") .Where(Match => Match.Success);
1463   Перебор — foreach (Match Match in DeviceMatches)
1465     Объявляет — string UUID = Match.Groups[2].ToString();
1466     Объявляет — string OSVersionString = Match.Groups[4].ToString();
1467     Объявляет — int IOSMajorVersion = int.Parse(OSVersionString.Substring(0, OSVersionString.IndexOf('.')));
1469     Объявляет — ConnectedDevice Device = new ConnectedDevice(UUID, IOSMajorVersion, true);
1470     Вызывает Devices.Add(UUID, Device)
1474 Возвращает Devices
```

<a id="sym-6388"></a>

## GetVolumeName

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1477 · method

```
GetVolumeName(string InPath)
```

AST · строки 1477–1487

```
1479 Объявляет — Match M = Regex.Match(InPath, @"/Volumes/(.+?)/");
1481 Если M.Success
1483   Возвращает M.Groups[1].ToString()
1486 Возвращает string.Empty
```

<a id="sym-6389"></a>

## ValidateDeviceConnection

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1489 · method

```
ValidateDeviceConnection(JsonObject JsonDevice, bool LogFailure = false)
```

AST · строки 1489–1510

```
1491 Объявляет — JsonObject HardwareProperites = JsonDevice.GetObjectField("hardwareProperties");
1492 Объявляет — bool bParseUUID = HardwareProperites.TryGetStringField("udid", out string UUID);
1494 Объявляет — JsonObject ConnectionProperties = JsonDevice.GetObjectField("connectionProperties");
1496 Объявляет — bool bParsePairStatus = ConnectionProperties.TryGetStringField("pairingState", out string PairStatus);
1497 Объявляет — bool bParseTunnelState = ConnectionProperties.TryGetStringField("tunnelState", out string TunnelState);
1499 Объявляет — bool bParseSuccessful = bParseUUID && bParsePairStatus && bParseTunnelState;
1500 Объявляет — bool bIsConnected = bParseSuccessful && PairStatus.Equals("paired", StringComparison.OrdinalIgnoreCase) && TunnelState.Equals("connected", StringComparison.OrdinalIgnoreCase);
1504 Если !bIsConnected && LogFailure
1506   Вызывает Log.Info("{DeviceName} is still not connected to host. Skipping connection. \n Pair Status: {PairStatus} \n Tunnel State: {TunnelState}", UUID, PairStatus, TunnelState)
1509 Возвращает bIsConnected
```

<a id="sym-6390"></a>

## WriteLockdownPairRecord

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1512 · method

```
WriteLockdownPairRecord()
```

AST · строки 1512–1614

```
1514 Защищённый блок — try
1516   Если MegazordService is null
1518     Вызывает Log.Verbose("IMegazordService implementation not available, skipping lockdown plist setup")
1519     Завершает вызов без значения
1522   Объявляет — Task<string> LockdownTask = MegazordService.GetDeviceLockdownKeyAsync(UUID);
1523   Вызывает LockdownTask.Wait()
1524   Объявляет — string LockdownKey = LockdownTask.Result;
1526   Если string.IsNullOrEmpty(LockdownKey)
1528     Вызывает Log.Verbose("No lockdown key available from Megazord for device {0}, skipping lockdown plist setup", UUID)
1529     Завершает вызов без значения
1532   Объявляет — const string LockdownDir = "/var/db/lockdown";
1533   Объявляет — const string LockdownOwner = "_usbmuxd";
1534   Объявляет — const string LockdownGroup = "_usbmuxd";
1537   Объявляет — byte[] PlistBytes = Convert.FromBase64String(LockdownKey);
1538   Объявляет — string TempPlistPath = Path.GetTempFileName();
1539   Объявляет — string LockdownPlistPath = $"{LockdownDir}/{UUID}.plist";
1541   Защищённый блок — try
1543     Вызывает File.WriteAllBytes(TempPlistPath, PlistBytes)
1544     Вызывает Log.Info("Writing lockdown pair record to {0}...", LockdownPlistPath)
1546     Объявляет — IProcessResult CopyResult = ExecuteDeploymentCommand("/usr/bin/sudo", $"cp \"{TempPlistPath}\" \"{LockdownPlistPath}\"");
1547     Если CopyResult.ExitCode != 0
1549       Вызывает Log.Warning("Failed to write lockdown plist (exit code {0}): {1}", CopyResult.ExitCode, CopyResult.Output)
1550       Завершает вызов без значения
1553     Вызывает ExecuteDeploymentCommand("/usr/bin/sudo", $"chown {LockdownOwner}:{LockdownGroup} \"{LockdownPlistPath}\"")
1554     Вызывает ExecuteDeploymentCommand("/usr/bin/sudo", $"chmod 0644 \"{LockdownPlistPath}\"")
1556     Вызывает LockdownPlistPaths.Add(LockdownPlistPath)
1557     Вызывает Log.Info("Lockdown pair record written for device {0}", UUID)
1559   finally
1561     Вызывает File.Delete(TempPlistPath)
1565   Объявляет — Task<string> SystemConfigTask = MegazordService.GetDeviceSystemConfigAsync(UUID);
1566   Вызывает SystemConfigTask.Wait()
1567   Объявляет — string SystemConfigKey = SystemConfigTask.Result;
1569   Если string.IsNullOrEmpty(SystemConfigKey)
1571     Вызывает Log.Verbose("No system_config available from Megazord for device {0}, skipping SystemConfiguration.plist setup", UUID)
1574   Иначе
1575     Объявляет — byte[] SystemConfigBytes = Convert.FromBase64String(SystemConfigKey);
1576     Объявляет — string SystemConfigPath = $"{LockdownDir}/SystemConfiguration.plist";
1577     Объявляет — string TempSysConfigPath = Path.GetTempFileName();
1578     Защищённый блок — try
1580       Вызывает File.WriteAllBytes(TempSysConfigPath, SystemConfigBytes)
1581       Вызывает Log.Info("Writing SystemConfiguration.plist to {0}...", SystemConfigPath)
1583       Объявляет — IProcessResult SysConfigCopyResult = ExecuteDeploymentCommand("/usr/bin/sudo", $"cp \"{TempSysConfigPath}\" \"{SystemConfigPath}\"");
1584       Если SysConfigCopyResult.ExitCode == 0
1586         Вызывает ExecuteDeploymentCommand("/usr/bin/sudo", $"chown {LockdownOwner}:{LockdownGroup} \"{SystemConfigPath}\"")
1587         Вызывает ExecuteDeploymentCommand("/usr/bin/sudo", $"chmod 0644 \"{SystemConfigPath}\"")
1588         Вызывает LockdownPlistPaths.Add(SystemConfigPath)
1589         Вызывает Log.Info("SystemConfiguration.plist written for device {0}", UUID)
1592       Иначе
1593         Вызывает Log.Warning("Failed to write SystemConfiguration.plist (exit code {0}): {1}", SysConfigCopyResult.ExitCode, SysConfigCopyResult.Output)
1596     finally
1598       Вызывает File.Delete(TempSysConfigPath)
1603   Вызывает Log.Info("Restarting usbmuxd to load lockdown pair record for device {0}...", UUID)
1604   Вызывает ExecuteDeploymentCommand("/usr/bin/sudo", "launchctl kickstart -k system/com.apple.usbmuxd")
1606   Обработчик исключения — catch (AggregateException Ex)
1608     Вызывает Log.Warning("Failed to write lockdown pair record for {0}: {1}", UUID, Ex.InnerException?.Message ?? Ex.Message)
1610   Обработчик исключения — catch (Exception Ex)
1612     Вызывает Log.Warning("Failed to write lockdown pair record for {0}: {1}", UUID, Ex.Message)
```

<a id="sym-6391"></a>

## CleanupLockdownPairRecord

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1616 · method

```
CleanupLockdownPairRecord()
```

AST · строки 1616–1639

```
1618 Если LockdownPlistPaths.Count == 0
1620   Завершает вызов без значения
1623 Вызывает Log.Info("Cleaning up lockdown plist file(s) for device {0}...", UUID)
1625 Перебор — foreach (string PlistPath in LockdownPlistPaths)
1627   Объявляет — IProcessResult RemoveResult = ExecuteDeploymentCommand("/usr/bin/sudo", $"rm -f \"{PlistPath}\"");
1628   Если RemoveResult.ExitCode != 0
1630     Вызывает Log.Verbose("Failed to remove lockdown plist {0}: {1}", PlistPath, RemoveResult.Output)
1633   Иначе
1634     Вызывает Log.Verbose("Removed lockdown plist: {0}", PlistPath)
1638 Вызывает LockdownPlistPaths.Clear()
```

<a id="sym-6392"></a>

## QueryDeviceIPAddress

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1646 · method

```
QueryDeviceIPAddress(string DeviceUUID)
```

AST · строки 1646–1670

```
1648 Защищённый блок — try
1650   Если MegazordService is null
1652     Вызывает Log.Verbose("IMegazordService implementation not available, cannot query device IP address")
1653     Возвращает null
1656   Объявляет — Task<string> IpAddressTask = MegazordService.GetDeviceIPAddressAsync(DeviceUUID);
1657   Вызывает IpAddressTask.Wait()
1658   Возвращает IpAddressTask.Result
1660   Обработчик исключения — catch (AggregateException Ex)
1662     Вызывает Log.Verbose("Failed to query Megazord for device IP address: {0}", Ex.InnerException?.Message ?? Ex.Message)
1663     Возвращает null
1665   Обработчик исключения — catch (Exception Ex)
1667     Вызывает Log.Verbose("Failed to query Megazord for device IP address: {0}", Ex.Message)
1668     Возвращает null
```

<a id="sym-6393"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1673 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 1673–1677

```
1675 Вызывает InstallBuild(AppConfig)
1676 Возвращает CreateAppInstall(AppConfig)
```

<a id="sym-6394"></a>

## IOSAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1696 · method

```
IOSAppInstall(string InName, TargetDeviceIOS InDevice, string InPackageName, string InCommandLine, string InProjectName, string InAppPath = null)
```

Границы Ctags · строки 1696–1705

```
1699 Записывает в Name значение InName
1700 Записывает в AppPath значение InAppPath
1701 Записывает в IOSDevice значение InDevice
1702 Записывает в CommandLine значение InCommandLine
1703 Записывает в PackageName значение InPackageName
1704 Записывает в ProjectName значение InProjectName
```

<a id="sym-6395"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1707 · method

```
Run()
```

AST · строки 1707–1710

```
1709 Возвращает Device.Run(this)
```

<a id="sym-6396"></a>

## CheckGeneratedCrashLog

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1748 · method

```
CheckGeneratedCrashLog()
```

AST · строки 1748–1762

```
1753 Если HasExited && !bWasCheckedForCrash
1755   Записывает в bWasCheckedForCrash значение true
1756   Объявляет — string CrashLog = LLDBCrashParser.GenerateCrashLog(LaunchProcess.GetLogReader());
1757   Если !string.IsNullOrEmpty(CrashLog)
1759     Вызывает LaunchProcess.AppendToOutput(CrashLog, false)
```

<a id="sym-6397"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1764 · method

```
GetLogReader()
```

AST · строки 1764–1768

```
1766 Вызывает CheckGeneratedCrashLog()
1767 Возвращает LaunchProcess.GetLogReader()
```

<a id="sym-6398"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1770 · method

```
GetLogBufferReader()
```

AST · строки 1770–1770

```
1770 Результат выражения — LaunchProcess.GetLogBufferReader()
```

<a id="sym-6399"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1772 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 1772–1772

```
1772 Результат выражения — LaunchProcess.WriteOutputToFile(FilePath) != null
```

<a id="sym-6400"></a>

## IOSAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1779 · method

```
IOSAppInstance(IOSAppInstall InInstall, ILongProcessResult InProcess, string InCommandLine)
```

Границы Ctags · строки 1779–1784

```
1781 Записывает в Install значение InInstall
1782 Записывает в this.CommandLine значение InCommandLine
1783 Записывает в this.LaunchProcess значение InProcess
```

<a id="sym-6401"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1786 · method

```
WaitForExit()
```

AST · строки 1786–1794

```
1788 Если !HasExited
1790   Вызывает LaunchProcess.WaitForExit()
1793 Возвращает ExitCode
```

<a id="sym-6402"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1796 · method

```
Kill(bool bGenerateDump = false)
```

AST · строки 1796–1803

```
1798 Если !HasExited
1800   Записывает в WasKilled значение true
1801   Вызывает LaunchProcess.ProcessObject.Kill(true)
```

<a id="sym-6403"></a>

## SaveArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1805 · method

```
SaveArtifacts()
```

AST · строки 1805–1922

```
1807 Объявляет — IProcessResult DownloadResult = null;
1808 Объявляет — string SourceArtifactPath = IOSDevice.GetPlatformDirectoryMappings()[EIntendedBaseCopyDirectory.Saved];
1809 Объявляет — string DestinationArtifactPath = Path.Combine(IOSDevice.LocalCachePath, "Saved");
1811 Если Directory.Exists(DestinationArtifactPath)
1813   Вызывает Directory.Delete(DestinationArtifactPath, true)
1818 Объявляет — string TempPath = Path.Combine(IOSDevice.LocalCachePath, "Temp");
1819 Если Directory.Exists(TempPath)
1821   Вызывает Directory.Delete(TempPath, true)
1823 Вызывает Directory.CreateDirectory(TempPath)
1825 Если TargetDeviceIOS.UseDeviceCtl && !IOSDevice.UseIOSDeployForCopy
1829   Объявляет — string DevicectlSource = SourceArtifactPath.TrimStart('/');
1831   Объявляет — string CopyCommand = string.Format("device copy from --device {0} --source {1} --destination {2} --domain-type appDataContainer --domain-identifier {3}", IOSDevice.UUID, DevicectlSource, TempPath, Install.PackageName);
1834   Объявляет — const int MaxRetries = 3;
1835   Цикл — for (int attempt = 1; attempt <= MaxRetries; attempt++)
1837     Записывает в DownloadResult значение IOSDevice.ExecuteDevicectlCommand(CopyCommand, UseDeviceID: false, WaitTime: 180)
1839     Если DownloadResult.ExitCode == 0
1841       Вызывает Log.Verbose("Successfully copied artifacts from device on attempt {0}", attempt)
1842       Выходит из ближайшего цикла или switch — break;
1845     Иначе
1846       Вызывает Log.Warning("Copying artifacts from device attempt {0} failed with exit code {1}:\n{2}", attempt, DownloadResult.ExitCode, DownloadResult.Output)
1849       Если attempt < MaxRetries
1851         Вызывает Log.Info("Retrying artifact copy after 5 second wait...")
1852         Вызывает Thread.Sleep(5000)
1855       Иначе
1856         Вызывает Log.Warning("Artifact copy failed after {0} attempts", MaxRetries)
1862 Иначе
1864   Объявляет — string CopyCommand = string.Format("--bundle_id {0} --download={1} --to {2}", Install.PackageName, SourceArtifactPath, TempPath);
1866   Записывает в DownloadResult значение IOSDevice.ExecuteIOSDeployCommand(CopyCommand, 180)
1869 Если DownloadResult != null && DownloadResult.ExitCode != 0
1871   Объявляет — string Error = string.Format("Copying artifacts from device failed with code {0}:\n{1}\nArtifacts will not be saved.", DownloadResult.ExitCode, DownloadResult.Output);
1873   Вызывает Log.Error(KnownLogEvents.Gauntlet_DeviceEvent, Error)
1876 Защищённый блок — try
1879   Объявляет — string DocumentsPath = Path.Combine(TempPath, "Documents");
1880   Если Directory.Exists(DocumentsPath)
1883     Вызывает Log.Verbose("Moving artifacts from {0} to {1}", DocumentsPath, DestinationArtifactPath)
1884     Вызывает Directory.Move(DocumentsPath, DestinationArtifactPath)
1886   Иначе
1886     Если Directory.Exists(TempPath) && Directory.GetFileSystemEntries(TempPath).Length > 0
1889       Вызывает Log.Verbose("Moving artifacts from {0} to {1}", TempPath, DestinationArtifactPath)
1890       Вызывает Directory.Move(TempPath, DestinationArtifactPath)
1893     Иначе
1894       Вызывает Log.Warning("No artifacts found in {0} to move", TempPath)
1898   Если Directory.Exists(TempPath)
1900     Вызывает Directory.Delete(TempPath, true)
1903   Обработчик исключения — catch (Exception Ex)
1905     Вызывает Log.Error(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to move artifacts out of temp directory:\n{Exception}", Ex.Message)
1909 Если IOSDevice.AppiumContainer != null && AppiumContainer.Enabled
1911   Защищённый блок — try
1913     Объявляет — string ScreenshotsDir = Path.Combine(DestinationArtifactPath, "Screenshots");
1914     Вызывает Log.Info("Copying Appium screenshots to artifact directory: {0}", ScreenshotsDir)
1915     Вызывает IOSDevice.AppiumContainer.StopMonitorLoop(ScreenshotsDir)
1917     Обработчик исключения — catch (Exception Ex)
1919       Вызывает Log.Warning("Failed to copy Appium screenshots to artifact directory: {0}", Ex.Message)
```

<a id="sym-6404"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1940 · method

```
ToString()
```

AST · строки 1940–1950

```
1943 Если !string.IsNullOrEmpty(Source)
1945   Возвращает string.Format("Error: [Callstack] 0x{0} {1}!{2} [{3}{4}]", Address, Module, Symbol.Replace(" ", "^"), Source, string.IsNullOrEmpty(Line) ? "" : ":" + Line)
1949 Возвращает string.Format("Error: [Callstack] 0x{0} {1}!{2} [???]", Address, Module, Symbol.Replace(" ", "^"))
```

<a id="sym-6405"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1962 · method

```
ToString()
```

AST · строки 1962–1965

```
1964 Возвращает string.Format("{0}{1}{2}\n{3}", Num, string.IsNullOrEmpty(Status) ? "" : " " + Status + " ", Current ? " (Current)" : "", string.Join("\n", Frames))
```

<a id="sym-6406"></a>

## GenerateCrashLog

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1971 · method

```
GenerateCrashLog(ILogStreamReader LogReader)
```

AST · строки 1971–1997

```
1973 Защищённый блок — try
1975   Объявляет — DateTime TimeStamp;
1976   Объявляет — int Frame;
1977   Объявляет — ThreadInfo Thread = ParseCallstack(LogReader, out TimeStamp, out Frame);
1978   Если Thread == null
1980     Возвращает null
1983   Объявляет — StringBuilder CrashLog = new StringBuilder();
1984   Вызывает CrashLog.Append(string.Format("[{0}:000][{1}]LogCore: === Fatal Error: ===\n", TimeStamp.ToString("yyyy.mm.dd - H.mm.ss"), Frame))
1985   Вызывает CrashLog.Append(string.Format("Error: Thread #{0} {1}\n", Thread.Num, Thread.Status))
1986   Вызывает CrashLog.Append(string.Join("\n", Thread.Frames))
1988   Возвращает CrashLog.ToString()
1990   Обработчик исключения — catch (Exception Ex)
1992     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Exception parsing LLDB callstack {Exception}", Ex.Message)
1995 Возвращает null
```

<a id="sym-6407"></a>

## ParseCallstack

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 1999 · method

```
ParseCallstack(ILogStreamReader LogReader, out DateTime Timestamp, out int FrameNum)
```

AST · строки 1999–2140

```
2001 Записывает в Timestamp значение DateTime.UtcNow
2002 Записывает в FrameNum значение 0
2004 Объявляет — Regex LogLineRegex = new Regex(@"(?<timestamp>\s\[\d.+\]\[\s*\d+\])(?<log>.*)");
2005 Объявляет — Regex TimeRegex = new Regex(@"\[(?<year>\d+)\.(?<month>\d+)\.(?<day>\d+)-(?<hour>\d+)\.(?<minute>\d+)\.(?<second>\d+):(?<millisecond>\d+)\]\[(?<frame>\s*\d+)\]", RegexOptions.IgnoreCase);
2006 Объявляет — Regex ThreadRegex = new Regex(@"(thread\s#)(?<threadnum>\d+),?(?<status>.+)");
2007 Объявляет — Regex SymbolicatedFrameRegex = new Regex(@"\*?\s#(?<framenum>\d+):\s0x(?<address>[\da-f]+)\s(?<module>.+)\`(?<symbol>.+)(\sat\s)(?<source>.+)\s\[opt\]");
2008 Объявляет — Regex UnsymbolicatedFrameRegex = new Regex(@"\*?frame\s#(?<framenum>\d+):\s0x(?<address>[\da-f]+)\s(?<module>.+)\`(?<symbol>.+)(\s\+\s(?<offset>\d+))?");
2010 Объявляет — List<ThreadInfo> Threads = new List<ThreadInfo>();
2011 Объявляет — ThreadInfo Thread = null;
2013 Перебор — foreach (string Line in LogReader.EnumerateNextLines())
2016   Если Line.Contains("**** TEST COMPLETE. EXIT CODE: 0 ****")
2018     Возвращает null
2022   Если LogLineRegex.IsMatch(Line)
2024     Объявляет — GroupCollection LogGroups = LogLineRegex.Match(Line).Groups;
2025     Если TimeRegex.IsMatch(LogGroups["timestamp"].Value)
2027       Объявляет — GroupCollection TimeGroups = TimeRegex.Match(LogGroups["timestamp"].Value).Groups;
2028       Объявляет — int Year = int.Parse(TimeGroups["year"].Value);
2029       Объявляет — int Month = int.Parse(TimeGroups["month"].Value);
2030       Объявляет — int Day = int.Parse(TimeGroups["day"].Value);
2031       Объявляет — int Hour = int.Parse(TimeGroups["hour"].Value);
2032       Объявляет — int Minute = int.Parse(TimeGroups["minute"].Value);
2033       Объявляет — int Second = int.Parse(TimeGroups["second"].Value);
2034       Записывает в FrameNum значение int.Parse(TimeGroups["frame"].Value)
2035       Записывает в Timestamp значение new DateTime(Year, Month, Day, Hour, Minute, Second)
2038     Переходит к следующей итерации — continue;
2041   Если Thread != null
2043     Объявляет — FrameInfo Frame = null;
2044     Объявляет — GroupCollection FrameGroups = null;
2047     Если SymbolicatedFrameRegex.IsMatch(Line)
2049       Записывает в FrameGroups значение SymbolicatedFrameRegex.Match(Line).Groups
2051       Записывает в Frame значение new FrameInfo() { Address = FrameGroups["address"].Value, Module = FrameGroups["module"].Value, Symbol = FrameGroups["symbol"].Value, }
2058       Записывает в Frame.Source значение FrameGroups["source"].Value
2059       Если Frame.Source.Contains(":")
2061         Записывает в Frame.Source значение FrameGroups["source"].Value.Split(':')[0]
2062         Записывает в Frame.Line значение FrameGroups["source"].Value.Split(':')[1]
2067     Если UnsymbolicatedFrameRegex.IsMatch(Line)
2069       Записывает в FrameGroups значение UnsymbolicatedFrameRegex.Match(Line).Groups
2071       Записывает в Frame значение new FrameInfo() { Address = FrameGroups["address"].Value, Offset = FrameGroups["offset"].Value, Module = FrameGroups["module"].Value, Symbol = FrameGroups["symbol"].Value }
2080     Если Frame != null
2082       Вызывает Thread.Frames.Add(Frame)
2085     Иначе
2086       Записывает в Thread значение null
2092   Если ThreadRegex.IsMatch(Line)
2095     Объявляет — GroupCollection ThreadGroups = ThreadRegex.Match(Line).Groups;
2096     Объявляет — int Num = int.Parse(ThreadGroups["threadnum"].Value);
2097     Объявляет — string Status = ThreadGroups["status"].Value.Trim();
2099     Записывает в Thread значение Threads.SingleOrDefault(T => T.Num == Num)
2101     Если Thread == null
2103       Записывает в Thread значение new ThreadInfo() { Num = Num, Status = Status }
2109       Если Line.Trim().StartsWith("*")
2111         Записывает в Thread.Current значение true
2114       Вызывает Threads.Add(Thread)
2120 Если Threads.Count(T => T.Current == true) > 1
2122   Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "LLDB debug parsed more than one current thread")
2125 Записывает в Thread значение Threads.FirstOrDefault(T => T.Current == true)
2127 Если Threads.Count > 0 && Thread == null
2129   Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to parse full crash callstack")
2134 Если Thread != null && Thread.Frames.FirstOrDefault(F => F.Symbol.Contains("::RequestExit")) != null
2136   Записывает в Thread значение null
2139 Возвращает Thread
```

<a id="sym-6408"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 2150 · method

```
CreateDevice(string InRef, string InCachePath, string InParam)
```

AST · строки 2150–2153

```
2152 Возвращает new TargetDeviceIOS(InRef, InCachePath)
```

<a id="sym-6409"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Platform/IOS/Gauntlet.TargetDeviceIOS.cs, строка 2165 · method

```
IsHostMountingSupported()
```

AST · строки 2165–2165

```
2165 Результат выражения — false
```

<a id="sym-6410"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.LinuxPGO.cs, строка 13 · method

```
GetPlatform()
```

AST · строки 13–16

```
15 Возвращает UnrealTargetPlatform.Linux
```

<a id="sym-6411"></a>

## GatherResults

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.LinuxPGO.cs, строка 18 · method

```
GatherResults(string ArtifactPath)
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-6412"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.LinuxPGO.cs, строка 23 · method

```
ApplyConfiguration(PGOConfig Config)
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-6413"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.LinuxPGO.cs, строка 28 · method

```
TakeScreenshot(ITargetDevice Device, string ScreenshotDirectory, out string ImageFilename)
```

AST · строки 28–32

```
30 Записывает в ImageFilename значение string.Empty
31 Возвращает false
```

<a id="sym-6414"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.SelfTest.TestTargetDeviceLinux.cs, строка 18 · method

```
TickTest()
```

AST · строки 18–27

```
20 Объявляет — string TempDir = Path.Combine(Environment.CurrentDirectory, "GauntletTemp");
22 Объявляет — TargetDeviceLinux Device = new TargetDeviceLinux("Local Linux", Globals.TempDir);
24 Вызывает CheckEssentialFunctions(Device)
26 Вызывает MarkComplete()
```

<a id="sym-6415"></a>

## TestUnrealInstallAndRunLinux

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.SelfTest.TestUnrealInstallAndRunLinux.cs, строка 9 · method

```
TestUnrealInstallAndRunLinux()
```

Границы Ctags · строки 9–12

```
11 Записывает в Platform значение UnrealTargetPlatform.Linux
```

<a id="sym-6416"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 18 · method

```
IsHostMountingSupported()
```

AST · строки 18–18

```
18 Результат выражения — true
```

<a id="sym-6417"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 19 · method

```
GetHostMountedPath(string Path)
```

AST · строки 19–19

```
19 Результат выражения — Path
```

<a id="sym-6418"></a>

## TargetDeviceLinux

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 29 · method

```
TargetDeviceLinux(string InName, string InCacheDir)
```

Границы Ctags · строки 29–34

```
32 Записывает в Platform значение UnrealTargetPlatform.Linux
33 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.NoLoggingOfRunCommand
```

<a id="sym-6419"></a>

## TargetDeviceLinux

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 36 · method

```
TargetDeviceLinux(string InName, string InCacheDir, bool InIsArm64)
```

Границы Ctags · строки 36–42

```
39 Записывает в IsArm64 значение InIsArm64
40 Записывает в Platform значение InIsArm64 ? UnrealTargetPlatform.LinuxArm64 : UnrealTargetPlatform.Linux
41 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.NoLoggingOfRunCommand
```

<a id="sym-6420"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 44 · method

```
Run(IAppInstall App)
```

AST · строки 44–88

```
46 Объявляет — LinuxAppInstall LinuxApp = App as LinuxAppInstall;
48 Если LinuxApp == null
50   Выбрасывает исключение — throw new AutomationException("AppInstance is of incorrect type!");
53 Если File.Exists(LinuxApp.ExecutablePath) == false
55   Выбрасывает исключение — throw new AutomationException("Specified path {0} not found!", LinuxApp.ExecutablePath);
58 Объявляет — string CmdLine = LinuxApp.CommandArguments;
59 Вызывает Log.Info("Launching {0} on {1}", App.Name, ToString())
60 Вызывает Log.Verbose("\t{0}", CmdLine)
62 Объявляет — bool bAppContainerized = LinuxApp is IContainerized;
65 Если bAppContainerized
67   Объявляет — ContainerInfo Container = ((IContainerized)LinuxApp).ContainerInfo;
68   Объявляет — string ContainerApp = Container.WorkingDir + "/" + Path.GetRelativePath(Globals.UnrealRootDir, LinuxApp.ExecutablePath).Replace('\\', '/');
69   Записывает в CmdLine значение $"run --name {Container.ContainerName} {Container.ImageName} {Container.RunCommandPrepend} {ContainerApp} {CmdLine}"
72 Объявляет — ILongProcessResult Result = new LongProcessResult( bAppContainerized ? "docker" : LinuxApp.ExecutablePath, CmdLine, LinuxApp.RunOptions, OutputCallback: LinuxApp.FilterLoggingDelegate, WorkingDir: LinuxApp.WorkingDirectory, LocalCache: LinuxApp.Device.LocalCachePath );
81 Если Result.HasExited && Result.ExitCode != 0
83   Выбрасывает исключение — throw new AutomationException("Failed to launch {0}. Error {1}", LinuxApp.ExecutablePath, Result.ExitCode);
87 Возвращает new LinuxAppInstance(LinuxApp, Result, LinuxApp.LogFile)
```

<a id="sym-6421"></a>

## CreateNativeStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 90 · method

```
CreateNativeStagedInstall(UnrealAppConfig AppConfig, NativeStagedBuild Build)
```

AST · строки 90–107

```
92 Объявляет — LinuxAppInstall LinuxApp;
93 Если AppConfig.ContainerInfo != null
95   Записывает в LinuxApp значение new LinuxAppContainerInstall(AppConfig.Name, AppConfig.ProjectName, AppConfig.ContainerInfo, this)
98 Иначе
99   Записывает в LinuxApp значение new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this)
102 Записывает в LinuxApp.ExecutablePath значение Path.Combine(Build.BuildPath, Build.ExecutablePath)
103 Записывает в LinuxApp.WorkingDirectory значение Build.BuildPath
104 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, Build.BuildPath)
106 Возвращает LinuxApp
```

<a id="sym-6422"></a>

## CreateStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 109 · method

```
CreateStagedInstall(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 109–127

```
111 Объявляет — string BuildDir = GetStagedBuildDirectory(AppConfig, Build);
113 Вызывает PopulateDirectoryMappings(Path.Combine(BuildDir, AppConfig.ProjectName))
115 Объявляет — string ExecutablePath = Path.IsPathRooted(Build.ExecutablePath) ? Build.ExecutablePath : Path.Combine(BuildDir, Build.ExecutablePath);
119 Объявляет — LinuxAppInstall LinuxApp = new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = ExecutablePath, WorkingDirectory = Path.GetDirectoryName(ExecutablePath) };
124 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildDir)
126 Возвращает LinuxApp
```

<a id="sym-6423"></a>

## CreateEditorInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 129 · method

```
CreateEditorInstall(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 129–141

```
131 Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
133 Объявляет — LinuxAppInstall LinuxApp = new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = Build.ExecutablePath, WorkingDirectory = Path.GetDirectoryName(Build.ExecutablePath) };
138 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, LinuxApp.WorkingDirectory)
140 Возвращает LinuxApp
```

<a id="sym-6424"></a>

## InstallNativeStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 145 · method

```
InstallNativeStagedBuild(UnrealAppConfig AppConfig, NativeStagedBuild InBuild)
```

AST · строки 145–164

```
147 Объявляет — LinuxAppInstall LinuxApp;
148 Если AppConfig.ContainerInfo != null
150   Записывает в LinuxApp значение new LinuxAppContainerInstall(AppConfig.Name, AppConfig.ProjectName, AppConfig.ContainerInfo, this)
153 Иначе
154   Записывает в LinuxApp значение new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this)
156 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, InBuild.BuildPath)
158 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
160 Записывает в LinuxApp.ExecutablePath значение Path.Combine(InBuild.BuildPath, InBuild.ExecutablePath)
161 Записывает в LinuxApp.WorkingDirectory значение InBuild.BuildPath
163 Возвращает LinuxApp
```

<a id="sym-6425"></a>

## InstallStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 166 · method

```
InstallStagedBuild(UnrealAppConfig AppConfig, StagedBuild InBuild)
```

AST · строки 166–233

```
168 Объявляет — string BuildDir = InBuild.BuildPath;
170 Если Utils.SystemHelpers.IsNetworkPath(BuildDir)
172   Объявляет — string SubDir = string.IsNullOrEmpty(AppConfig.Sandbox) ? AppConfig.ProjectName : AppConfig.Sandbox;
173   Объявляет — string InstallDir = Path.Combine(InstallRoot, SubDir, AppConfig.ProcessType.ToString());
175   Если !AppConfig.SkipInstall
177     Записывает в InstallDir значение StagedBuild.InstallBuildParallel(AppConfig, InBuild, BuildDir, InstallDir, ToString())
180   Иначе
181     Вызывает Log.Info("Skipping install of {0} (-SkipInstall)", BuildDir)
184   Записывает в BuildDir значение InstallDir
185   Вызывает Utils.SystemHelpers.MarkDirectoryForCleanup(InstallDir)
188 Объявляет — LinuxAppInstall LinuxApp = new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
189 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildDir)
191 Если LocalDirectoryMappings.Count == 0
193   Вызывает PopulateDirectoryMappings(Path.Combine(BuildDir, AppConfig.ProjectName))
196 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
198 Если Path.IsPathRooted(InBuild.ExecutablePath)
200   Записывает в LinuxApp.ExecutablePath значение InBuild.ExecutablePath
203 Иначе
205   Объявляет — string BinaryPath = Path.Combine(BuildDir, InBuild.ExecutablePath);
208   Если Globals.Params.ParseParam("dev") && AppConfig.ProcessType.UsesEditor() == false
210     Объявляет — string LocalBinary = Path.Combine(Environment.CurrentDirectory, InBuild.ExecutablePath);
212     Объявляет — bool LocalFileExists = File.Exists(LocalBinary);
213     Объявляет — bool LocalFileNewer = LocalFileExists && File.GetLastWriteTime(LocalBinary) > File.GetLastWriteTime(BinaryPath);
215     Вызывает Log.Verbose("Checking for newer binary at {0}", LocalBinary)
216     Вызывает Log.Verbose("LocalFile exists: {0}. Newer: {1}", LocalFileExists, LocalFileNewer)
218     Если LocalFileExists && LocalFileNewer
221       Обновляет LinuxApp.CommandArguments операцией += с string.Format(" -basedir={0}", Path.GetDirectoryName(BinaryPath))
223       Записывает в BinaryPath значение LocalBinary
227   Записывает в LinuxApp.ExecutablePath значение BinaryPath
230 Записывает в LinuxApp.WorkingDirectory значение Path.GetDirectoryName(LinuxApp.ExecutablePath)
232 Возвращает LinuxApp
```

<a id="sym-6426"></a>

## InstallEditorBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 235 · method

```
InstallEditorBuild(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 235–251

```
237 Объявляет — LinuxAppInstall LinuxApp = new LinuxAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
239 Записывает в LinuxApp.WorkingDirectory значение Path.GetDirectoryName(Build.ExecutablePath)
240 Вызывает LinuxApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, LinuxApp.WorkingDirectory)
241 Записывает в LinuxApp.ExecutablePath значение Build.ExecutablePath
243 Если LocalDirectoryMappings.Count == 0
245   Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
248 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
250 Возвращает LinuxApp
```

<a id="sym-6427"></a>

## LinuxAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 260 · method

```
LinuxAppInstall(string InName, string InProjectName, TargetDeviceLinux InDevice)
```

Границы Ctags · строки 260–262

```
262 Пустое тело функции.
```

<a id="sym-6428"></a>

## LinuxAppContainerInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 269 · method

```
LinuxAppContainerInstall(string InName, string InProjectName, ContainerInfo InContainerInfo, TargetDeviceLinux InDevice)
```

Границы Ctags · строки 269–273

```
272 Записывает в ContainerInfo значение InContainerInfo
```

<a id="sym-6429"></a>

## LinuxAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 278 · method

```
LinuxAppInstance(LinuxAppInstall InInstall, ILongProcessResult InProcess, string InProcessLogFile = null)
```

Границы Ctags · строки 278–280

```
280 Пустое тело функции.
```

<a id="sym-6430"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 290 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 290–293

```
292 Возвращает new TargetDeviceLinux(InRef, InCachePath)
```

<a id="sym-6431"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Linux/Gauntlet.TargetDeviceLinux.cs, строка 303 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 303–306

```
305 Возвращает new TargetDeviceLinux(InRef, InCachePath, true)
```

<a id="sym-6432"></a>

## IsAppBundleUsable

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 18 · method

```
IsAppBundleUsable(string AppPath, string ProjectName)
```

AST · строки 18–45

```
20 Объявляет — string MacOSDir = Path.Combine(AppPath, "Contents", "MacOS");
23 Если Directory.Exists(MacOSDir) && Directory.Exists(Path.Combine(AppPath, "Contents", "UE"))
27   Если ProjectName == null
29     Возвращает true
33   Объявляет — string ShortName = Regex.Replace(ProjectName, "Game", "", RegexOptions.IgnoreCase);
34   Объявляет — FileInfo Executable = new DirectoryInfo(MacOSDir).GetFiles().Where(Fi => Fi.Name.StartsWith(ShortName, StringComparison.OrdinalIgnoreCase)).FirstOrDefault();
37   Если Executable != null
39     Возвращает true
44 Возвращает false
```

<a id="sym-6433"></a>

## MacStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 50 · method

```
MacStagedBuild(UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfig, UnrealTargetRole InRole, string InBuildPath, string InExecutablePath, string InFlavor = "")
```

Границы Ctags · строки 50–53

```
52 Пустое тело функции.
```

<a id="sym-6434"></a>

## ShouldMakeBuildAvailable

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 70 · method

```
ShouldMakeBuildAvailable(string AppPath)
```

AST · строки 70–73

```
72 Возвращает MacAppChecker.IsAppBundleUsable(AppPath, null)
```

<a id="sym-6435"></a>

## MacPackagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 82 · method

```
MacPackagedBuild(UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfig, UnrealTargetRole InRole, string InBuildPath, BuildFlags InFlags)
```

Границы Ctags · строки 82–85

```
84 Пустое тело функции.
```

<a id="sym-6436"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 99 · method

```
CanSupportPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 99–102

```
101 Возвращает InPlatform == UnrealTargetPlatform.Mac
```

<a id="sym-6437"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.MacBuildSource.cs, строка 104 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

AST · строки 104–176

```
106 Объявляет — List<IBuild> Builds = new List<IBuild>();
109 Объявляет — DirectoryInfo RootDir = new DirectoryInfo(InPath);
111 Если RootDir.Exists == false
113   Вызывает Log.Warning("No such path {0} to search for builds", InPath)
114   Возвращает Builds
117 Объявляет — List<DirectoryInfo> SearchDirs = new List<DirectoryInfo>();
120 Если RootDir.Name.StartsWith(PlatformFolderPrefix)
122   Вызывает SearchDirs.Add(RootDir)
125 Иначе
127   Записывает в SearchDirs значение RootDir.GetDirectories().Where(D => D.Name.StartsWith(PlatformFolderPrefix)).ToList()
131 Объявляет — IEnumerable<DirectoryInfo> DirsToRecurse = new List<DirectoryInfo>(SearchDirs);
133 Объявляет — List<DirectoryInfo> AllPackages = new List<DirectoryInfo>();
136 Цикл с условием — while (MaxRecursion-- > 0)
138   Объявляет — IEnumerable<DirectoryInfo> DiscoveredDirs = DirsToRecurse.SelectMany(D => D.GetDirectories("*", SearchOption.TopDirectoryOnly));
141   Объявляет — IEnumerable<DirectoryInfo> Packages = DiscoveredDirs.Where(D => Path.GetExtension(D.Name).Equals(".app", StringComparison.OrdinalIgnoreCase));
143   Вызывает AllPackages.AddRange(Packages)
146   Записывает в DirsToRecurse значение DiscoveredDirs.Except(Packages)
150 Перебор — foreach (DirectoryInfo Di in AllPackages)
154   Объявляет — UnrealTargetConfiguration Config = UnrealHelpers.GetConfigurationFromExecutableName(InProjectName, Di.Name);
156   Объявляет — UnrealTargetRole Role = UnrealHelpers.GetRoleFromExecutableName(InProjectName, Di.Name);
158   Если Config != UnrealTargetConfiguration.Unknown
160     Если MacAppChecker.IsAppBundleUsable(Di.FullName, InProjectName)
163       Объявляет — MacPackagedBuild Build = new MacPackagedBuild( UnrealTargetPlatform.Mac, Config, Role, Di.FullName, BuildFlags.Packaged | BuildFlags.CanReplaceCommandLine | BuildFlags.CanReplaceExecutable);
170       Вызывает Builds.Add(Build)
175 Возвращает Builds
```

<a id="sym-6438"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.SelfTest.TestTargetDeviceMac.cs, строка 18 · method

```
TickTest()
```

AST · строки 18–27

```
20 Объявляет — string TempDir = Path.Combine(Environment.CurrentDirectory, "GauntletTemp");
22 Объявляет — TargetDeviceMac Device = new TargetDeviceMac("LocalMac", Globals.TempDir);
24 Вызывает CheckEssentialFunctions(Device)
26 Вызывает MarkComplete()
```

<a id="sym-6439"></a>

## TestUnrealInstallAndRunMac

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.SelfTest.TestUnrealInstallAndRunMac.cs, строка 9 · method

```
TestUnrealInstallAndRunMac()
```

Границы Ctags · строки 9–12

```
11 Записывает в Platform значение UnrealTargetPlatform.Mac
```

<a id="sym-6440"></a>

## TargetDeviceMac

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 18 · method

```
TargetDeviceMac(string InName, string InCachePath)
```

Границы Ctags · строки 18–23

```
21 Записывает в Platform значение UnrealTargetPlatform.Mac
22 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit
```

<a id="sym-6441"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 25 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 25–70

```
27 Объявляет — IBuild Build = AppConfig.Build;
28 Выбор ветви — switch (Build)
29   Операция — { case NativeStagedBuild: case EditorBuild: { Log.Info("Skipping installation of {BuildType}", Build.GetType().Name); break; } case StagedBuild: case MacPackagedBuild: { string BuildDir; if (Build is StagedBuild) { BuildDir = (Build as StagedBuild).BuildPath; } else { BuildDir = (Build as MacPackagedBuild).BuildPath; } // If the build already exists on this drive, we can skip installation string BuildVolume = GetVolumeName(BuildDir); string LocalRoot = GetVolumeName(Environment.CurrentDirectory); if (!string.IsNullOrEmpty(BuildVolume) && BuildVolume.Equals(LocalRoot, StringComparison.OrdinalIgnoreCase)) { Log.Info("Build exists on desired volume, skipping installation"); return; } // Otherwise, determine the desired installation directory and install the build string InstallDir = GetTargetBuildDirectory(BuildDir, AppConfig.Sandbox, AppConfig.ProjectName, AppConfig.ProcessType.ToString()); SystemHelpers.CopyDirectory(BuildDir, InstallDir, SystemHelpers.CopyOptions.Mirror); break; } default: throw new AutomationException("{0} is not a valid build type for {1}", Build.GetType().Name, Platform); }
```

<a id="sym-6442"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 72 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 72–96

```
74 Объявляет — IAppInstall Install;
75 Объявляет — IBuild Build = AppConfig.Build;
77 Выбор ветви — switch (AppConfig.Build)
78   Операция — { case NativeStagedBuild: Install = CreateNativeStagedInstall(AppConfig, Build as NativeStagedBuild); break; case StagedBuild: Install = CreateStagedInstall(AppConfig, Build as StagedBuild); break; case EditorBuild: Install = CreateEditorInstall(AppConfig, Build as EditorBuild); break; case MacPackagedBuild: Install = CreatePackagedInstall(AppConfig, Build as MacPackagedBuild); break; default: throw new AutomationException("{0} is an invalid build type for {1}!", Build.GetType().Name, Platform); }
95 Возвращает Install
```

<a id="sym-6443"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 98 · method

```
Run(IAppInstall App)
```

AST · строки 98–125

```
100 Объявляет — MacAppInstall MacInstall = App as MacAppInstall;
102 Если MacInstall == null
104   Выбрасывает исключение — throw new AutomationException("Invalid install type!");
107 Вызывает Log.Info("Launching {0} on {1}", App.Name, ToString())
108 Вызывает Log.Verbose("\t{0}", MacInstall.CommandArguments)
110 Объявляет — ILongProcessResult Result = new LongProcessResult( GetExecutableIfBundle(MacInstall.ExecutablePath), MacInstall.CommandArguments, MacInstall.RunOptions, OutputCallback: MacInstall.FilterLoggingDelegate, WorkingDir: MacInstall.WorkingDirectory, LocalCache: MacInstall.Device.LocalCachePath );
119 Если Result.HasExited && Result.ExitCode != 0
121   Выбрасывает исключение — throw new AutomationException("Failed to launch {0}. Error {1}", MacInstall.ExecutablePath, Result.ExitCode);
124 Возвращает new MacAppInstance(MacInstall, Result, MacInstall.LogFile)
```

<a id="sym-6444"></a>

## CreateNativeStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 127 · method

```
CreateNativeStagedInstall(UnrealAppConfig AppConfig, NativeStagedBuild Build)
```

AST · строки 127–139

```
129 Вызывает PopulateDirectoryMappings(Build.BuildPath)
131 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = Path.Combine(Build.BuildPath, Build.ExecutablePath), WorkingDirectory = Build.BuildPath };
136 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, Build.BuildPath)
138 Возвращает MacApp
```

<a id="sym-6445"></a>

## CreateStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 141 · method

```
CreateStagedInstall(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 141–148

```
143 Объявляет — string BuildPath = GetTargetBuildDirectory(Build.BuildPath, AppConfig.Sandbox, AppConfig.ProjectName, AppConfig.ProcessType.ToString());
145 Объявляет — string BundlePath = Path.Combine(BuildPath, Build.ExecutablePath);
147 Возвращает CreateMacInstall(AppConfig, BuildPath, BundlePath)
```

<a id="sym-6446"></a>

## CreateEditorInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 150 · method

```
CreateEditorInstall(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 150–162

```
152 Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
154 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = GetExecutableIfBundle(Build.ExecutablePath), WorkingDirectory = Path.GetFullPath(Build.ExecutablePath) };
159 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, Build.ExecutablePath)
161 Возвращает MacApp
```

<a id="sym-6447"></a>

## CreatePackagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 164 · method

```
CreatePackagedInstall(UnrealAppConfig AppConfig, MacPackagedBuild Build)
```

AST · строки 164–171

```
166 Объявляет — string BuildDir = GetTargetBuildDirectory(Build.BuildPath, AppConfig.Sandbox, AppConfig.ProjectName, AppConfig.ProcessType.ToString());
170 Возвращает CreateMacInstall(AppConfig, BuildDir, BuildDir)
```

<a id="sym-6448"></a>

## CreateMacInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 174 · method

```
CreateMacInstall(UnrealAppConfig AppConfig, string BuildPath, string BundlePath)
```

AST · строки 174–187

```
176 Вызывает PopulateDirectoryMappings(BuildPath)
178 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = GetExecutableIfBundle(BundlePath), WorkingDirectory = BuildPath };
183 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildPath)
186 Возвращает MacApp
```

<a id="sym-6449"></a>

## GetVolumeName

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 189 · method

```
GetVolumeName(string InPath)
```

AST · строки 189–199

```
191 Объявляет — Match M = Regex.Match(InPath, @"/Volumes/(.+?)/");
193 Если M.Success
195   Возвращает M.Groups[1].ToString()
198 Возвращает ""
```

<a id="sym-6450"></a>

## GetExecutableIfBundle

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 206 · method

```
GetExecutableIfBundle(string InBundlePath)
```

AST · строки 206–216

```
208 Если Path.GetExtension(InBundlePath).Equals(".app", StringComparison.OrdinalIgnoreCase)
211   Объявляет — string BaseName = Path.GetFileNameWithoutExtension(InBundlePath);
212   Возвращает Path.Combine(InBundlePath, "Contents", "MacOS", BaseName)
215 Возвращает InBundlePath
```

<a id="sym-6451"></a>

## CopyBuildIfNecessary

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 225 · method

```
CopyBuildIfNecessary(UnrealAppConfig AppConfig, string InBuildPath)
```

AST · строки 225–252

```
227 Объявляет — string BuildDir = InBuildPath;
229 Объявляет — string BuildVolume = GetVolumeName(BuildDir);
230 Объявляет — string LocalRoot = GetVolumeName(Environment.CurrentDirectory);
233 Если !string.IsNullOrEmpty(BuildVolume) && BuildVolume.Equals(LocalRoot, StringComparison.OrdinalIgnoreCase) == false
235   Объявляет — string SubDir = string.IsNullOrEmpty(AppConfig.Sandbox) ? AppConfig.ProjectName : AppConfig.Sandbox;
236   Объявляет — string InstallDir = Path.Combine(InstallRoot, SubDir, AppConfig.ProcessType.ToString());
238   Если !AppConfig.SkipInstall
240     Вызывает SystemHelpers.CopyDirectory(BuildDir, InstallDir, SystemHelpers.CopyOptions.Mirror)
243   Иначе
244     Вызывает Log.Info("Skipping install of {0} (-SkipInstall)", BuildDir)
247   Записывает в BuildDir значение InstallDir
248   Вызывает SystemHelpers.MarkDirectoryForCleanup(InstallDir)
251 Возвращает BuildDir
```

<a id="sym-6452"></a>

## GetTargetBuildDirectory

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 254 · method

```
GetTargetBuildDirectory(string BasePath, string Sandbox, string Project, string ProcessType)
```

AST · строки 254–268

```
256 Объявляет — string TargetDir = BasePath;
258 Объявляет — string BuildVolume = GetVolumeName(TargetDir);
259 Объявляет — string LocalRoot = GetVolumeName(Environment.CurrentDirectory);
260 Если !string.IsNullOrEmpty(BuildVolume) && !BuildVolume.Equals(LocalRoot, StringComparison.OrdinalIgnoreCase)
262   Объявляет — string SubDir = string.IsNullOrEmpty(Sandbox) ? Project : Sandbox;
263   Объявляет — string InstallDir = Path.Combine(InstallRoot, SubDir, ProcessType);
264   Записывает в TargetDir значение InstallDir
267 Возвращает TargetDir
```

<a id="sym-6453"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 272 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 272–291

```
274 Выбор ветви — switch (AppConfig.Build)
275   Операция — { case NativeStagedBuild: return InstallNativeStagedBuild(AppConfig, AppConfig.Build as NativeStagedBuild); case StagedBuild: return InstallStagedBuild(AppConfig, AppConfig.Build as StagedBuild); case MacPackagedBuild: return InstallPackagedBuild(AppConfig, AppConfig.Build as MacPackagedBuild); case EditorBuild: return InstallEditorBuild(AppConfig, AppConfig.Build as EditorBuild); default: throw new AutomationException("{0} is an invalid build type!", AppConfig.Build.ToString()); }
```

<a id="sym-6454"></a>

## InstallNativeStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 293 · method

```
InstallNativeStagedBuild(UnrealAppConfig AppConfig, NativeStagedBuild InBuild)
```

AST · строки 293–303

```
295 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
296 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, InBuild.BuildPath)
297 Записывает в MacApp.WorkingDirectory значение InBuild.BuildPath
298 Записывает в MacApp.ExecutablePath значение Path.Combine(InBuild.BuildPath, InBuild.ExecutablePath)
300 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
302 Возвращает MacApp
```

<a id="sym-6455"></a>

## InstallEditorBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 305 · method

```
InstallEditorBuild(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 305–320

```
307 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
308 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, Build.ExecutablePath)
309 Записывает в MacApp.WorkingDirectory значение Path.GetFullPath(Build.ExecutablePath)
310 Записывает в MacApp.ExecutablePath значение GetExecutableIfBundle(Build.ExecutablePath)
312 Если LocalDirectoryMappings.Count == 0
314   Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
317 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
319 Возвращает MacApp
```

<a id="sym-6456"></a>

## InstallStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 322 · method

```
InstallStagedBuild(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 322–327

```
324 Объявляет — string BuildPath = CopyBuildIfNecessary(AppConfig, Build.BuildPath);
325 Объявляет — string BundlePath = Path.Combine(BuildPath, Build.ExecutablePath);
326 Возвращает InstallBuild(AppConfig, BuildPath, BundlePath)
```

<a id="sym-6457"></a>

## InstallPackagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 329 · method

```
InstallPackagedBuild(UnrealAppConfig AppConfig, MacPackagedBuild Build)
```

AST · строки 329–333

```
331 Объявляет — string BuildPath = CopyBuildIfNecessary(AppConfig, Build.BuildPath);
332 Возвращает InstallBuild(AppConfig, BuildPath, BuildPath)
```

<a id="sym-6458"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 335 · method

```
InstallBuild(UnrealAppConfig AppConfig, string BuildPath, string BundlePath)
```

AST · строки 335–380

```
337 Объявляет — MacAppInstall MacApp = new MacAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
338 Вызывает MacApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildPath)
339 Записывает в MacApp.WorkingDirectory значение BuildPath
340 Записывает в MacApp.ExecutablePath значение GetExecutableIfBundle(BundlePath)
342 Вызывает PopulateDirectoryMappings(BuildPath)
344 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
347 Если Globals.Params.ParseParam("dev") && AppConfig.ProcessType.UsesEditor() == false && AppConfig.ProjectFile != null
352   Объявляет — ProjectProperties Props = ProjectUtils.GetProjectProperties(AppConfig.ProjectFile, new List<UnrealTargetPlatform>(new[] { AppConfig.Platform.Value }), new List<UnrealTargetConfiguration>(new[] { AppConfig.Configuration }));
357   Объявляет — DirectoryReference WorkingDir = Props.bIsCodeBasedProject ? AppConfig.ProjectFile.Directory : Unreal.EngineDirectory;
361   Объявляет — string LocalProjectBundle = FileReference.Combine(WorkingDir, "Binaries", "Mac", Path.GetFileName(BundlePath)).FullName;
363   Объявляет — string LocalProjectBinary = GetExecutableIfBundle(LocalProjectBundle);
365   Объявляет — bool LocalFileExists = File.Exists(LocalProjectBinary);
366   Объявляет — bool LocalFileNewer = LocalFileExists && File.GetLastWriteTime(LocalProjectBinary) > File.GetLastWriteTime(MacApp.ExecutablePath);
368   Вызывает Log.Verbose("Checking for newer binary at {0}", LocalProjectBinary)
369   Вызывает Log.Verbose("LocalFile exists: {0}. Newer: {1}", LocalFileExists, LocalFileNewer)
371   Если LocalFileExists && LocalFileNewer
374     Обновляет MacApp.CommandArguments операцией += с string.Format(" -basedir={0}", Path.GetDirectoryName(BundlePath))
375     Записывает в MacApp.ExecutablePath значение LocalProjectBinary
379 Возвращает MacApp
```

<a id="sym-6459"></a>

## MacAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 393 · method

```
MacAppInstall(string InName, string InProjectName, TargetDeviceMac InDevice)
```

Границы Ctags · строки 393–395

```
395 Пустое тело функции.
```

<a id="sym-6460"></a>

## MacAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 400 · method

```
MacAppInstance(MacAppInstall InInstall, ILongProcessResult InProcess, string ProcessLogFile = null)
```

Границы Ctags · строки 400–402

```
402 Пустое тело функции.
```

<a id="sym-6461"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 412 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 412–415

```
414 Возвращает new TargetDeviceMac(InRef, InCachePath)
```

<a id="sym-6462"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 421 · method

```
IsHostMountingSupported()
```

AST · строки 421–421

```
421 Результат выражения — true
```

<a id="sym-6463"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Platform/Mac/Gauntlet.TargetDeviceMac.cs, строка 422 · method

```
GetHostMountedPath(string Path)
```

AST · строки 422–422

```
422 Результат выражения — Path
```

<a id="sym-6464"></a>

## GDKPackagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 68 · method

```
GDKPackagedBuild(UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfig, BuildFlags InFlags, string InPackageFilename, GDKGameConfigInfo InInfo)
```

Границы Ctags · строки 68–75

```
70 Записывает в Platform значение InPlatform
71 Записывает в Configuration значение InConfig
72 Записывает в Flags значение InFlags | BuildFlags.Packaged
73 Записывает в MetaData значение InInfo
74 Записывает в PackageFilename значение InPackageFilename
```

<a id="sym-6465"></a>

## CanSupportRole

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 82 · method

```
CanSupportRole(UnrealTargetRole Role)
```

AST · строки 82–85

```
84 Возвращает Role.IsClient()
```

<a id="sym-6466"></a>

## CreateFromPath

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 95 · method

```
CreateFromPath(UnrealTargetPlatform InPlatform, string InProjectName, string InPath, string InPackageFileRexEx)
```

AST · строки 95–98

```
97 Возвращает CreateFromPath<GDKPackagedBuild>(InPlatform, InProjectName, InPath, InPackageFileRexEx)
```

<a id="sym-6467"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 191 · method

```
CanSupportPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 191–194

```
193 Возвращает InPlatform == Platform
```

<a id="sym-6468"></a>

## GDKPackagedBuildSource

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 196 · method

```
GDKPackagedBuildSource( UnrealTargetPlatform InPlatform, string InPackageFileExtension, string InDirectorySearchPattern, string InBuildName, string InPackageSuffix = "")
```

Границы Ctags · строки 196–203

```
198 Записывает в Platform значение InPlatform
199 Записывает в PackageFileExtension значение InPackageFileExtension
200 Записывает в DirectorySearchPattern значение InDirectorySearchPattern
201 Записывает в BuildName значение InBuildName
202 Записывает в PackageSuffix значение InPackageSuffix
```

<a id="sym-6469"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Platform/Microsoft/Gauntlet.GDKBuildSource.cs, строка 212 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

AST · строки 212–216

```
214 Возвращает GetBuildsAtPath<GDKPackagedBuild>(InProjectName, InPath, MaxRecursion)
```

<a id="sym-6470"></a>

## NullAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 16 · method

```
NullAppInstance(ITargetDevice InDevice)
```

Границы Ctags · строки 16–20

```
18 Записывает в Device значение InDevice
19 Записывает в HasExited значение true
```

<a id="sym-6471"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 40 · method

```
GetLogReader()
```

AST · строки 40–40

```
40 Возвращает new DynamicStringReader(() => "")
```

<a id="sym-6472"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 42 · method

```
GetLogBufferReader()
```

AST · строки 42–42

```
42 Возвращает new DynamicStringReader(() => "")
```

<a id="sym-6473"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 44 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-6474"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 48 · method

```
Kill(bool GenerateDump)
```

AST · строки 48–55

```
50 Если !HasExited
52   Записывает в WasKilled значение true
53   Записывает в HasExited значение true
```

<a id="sym-6475"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 57 · method

```
WaitForExit()
```

AST · строки 57–61

```
59 Записывает в HasExited значение true
60 Возвращает 0
```

<a id="sym-6476"></a>

## NullAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 73 · method

```
NullAppInstall(string InName, TargetDeviceNull InDevice, string InCommandLine)
```

Границы Ctags · строки 73–78

```
75 Записывает в Name значение InName
76 Записывает в Device значение InDevice
77 Записывает в CommandLine значение InCommandLine
```

<a id="sym-6477"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 80 · method

```
Run()
```

AST · строки 80–83

```
82 Возвращает Device.Run(this)
```

<a id="sym-6478"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 93 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 93–96

```
95 Возвращает new TargetDeviceNull(InRef)
```

<a id="sym-6479"></a>

## TargetDeviceNull

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 108 · method

```
TargetDeviceNull(string InName)
```

Границы Ctags · строки 108–112

```
110 Записывает в Name значение InName
111 Записывает в LocalDirectoryMappings значение new Dictionary<EIntendedBaseCopyDirectory, string>()
```

<a id="sym-6480"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 117 · method

```
Dispose(bool disposing)
```

AST · строки 117–131

```
119 Если !disposedValue
121   Если disposing
129   Записывает в disposedValue значение true
```

<a id="sym-6481"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 134 · method

```
Dispose()
```

AST · строки 134–140

```
137 Вызывает Dispose(true)
```

<a id="sym-6482"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 145 · method

```
Run(IAppInstall App)
```

AST · строки 145–158

```
147 Объявляет — NullAppInstall NullApp = App as NullAppInstall;
149 Если NullApp == null
151   Выбрасывает исключение — throw new DeviceException("AppInstance is of incorrect type!");
154 Вызывает Log.Info("Launching {0} on {1}", App.Name, ToString())
155 Вызывает Log.Info("\t{0}", NullApp.CommandLine)
157 Возвращает new NullAppInstance(this)
```

<a id="sym-6483"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 160 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 160–163

```
162 Возвращает new NullAppInstall(AppConfig.Name, this, AppConfig.CommandLine)
```

<a id="sym-6484"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 165 · method

```
FullClean()
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-6485"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 170 · method

```
CleanArtifacts(UnrealAppConfig AppConfig = null)
```

AST · строки 170–173

```
171 Пустое тело функции.
```

<a id="sym-6486"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 177 · method

```
InstallBuild(UnrealAppConfig AppConfiguration)
```

AST · строки 177–180

```
178 Пустое тело функции.
```

<a id="sym-6487"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 182 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 182–185

```
184 Возвращает null
```

<a id="sym-6488"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 187 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

AST · строки 187–190

```
188 Пустое тело функции.
```

<a id="sym-6489"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 197 · method

```
PowerOn()
```

AST · строки 197–197

```
197 Возвращает true
```

<a id="sym-6490"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 198 · method

```
PowerOff()
```

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-6491"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 199 · method

```
Reboot()
```

AST · строки 199–199

```
199 Возвращает true
```

<a id="sym-6492"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 200 · method

```
Connect()
```

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-6493"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 201 · method

```
Disconnect(bool bForce = false)
```

AST · строки 201–201

```
201 Возвращает true
```

<a id="sym-6494"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 203 · method

```
ToString()
```

AST · строки 203–206

```
205 Возвращает Name
```

<a id="sym-6495"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/Null/Gauntlet.TargetDeviceNull.cs, строка 208 · method

```
GetPlatformDirectoryMappings()
```

AST · строки 208–215

```
210 Если LocalDirectoryMappings.Count == 0
212   Вызывает Log.Warning("Platform directory mappings have not been populated for this platform! This should be done within InstallApplication()")
214 Возвращает LocalDirectoryMappings
```

<a id="sym-6496"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.SelfTest.TestTargetDeviceWindows.cs, строка 18 · method

```
TickTest()
```

AST · строки 18–27

```
20 Объявляет — string TempDir = Path.Combine(Environment.CurrentDirectory, "GauntletTemp");
22 Объявляет — TargetDeviceWindows Device = new TargetDeviceWindows("Local PC", Globals.TempDir);
24 Вызывает CheckEssentialFunctions(Device)
26 Вызывает MarkComplete()
```

<a id="sym-6497"></a>

## TestUnrealInstallAndRunWindows

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.SelfTest.TestUnrealInstallAndRunWindows.cs, строка 9 · method

```
TestUnrealInstallAndRunWindows()
```

Границы Ctags · строки 9–12

```
11 Записывает в Platform значение UnrealTargetPlatform.Win64
```

<a id="sym-6498"></a>

## TargetDeviceRemoteWin

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 17 · method

```
TargetDeviceRemoteWin(string InName, string InCacheDir, UnrealTargetPlatform InPlatform)
```

Границы Ctags · строки 17–23

```
19 Записывает в Name значение InName
20 Записывает в Platform значение InPlatform
21 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.NoLoggingOfRunCommand
22 Записывает в LocalCachePath значение InCacheDir ?? Path.Combine(Globals.TempDir, $"Remote{Platform}_{Name}")
```

<a id="sym-6499"></a>

## ~TargetDeviceRemoteWin

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 28 · method

```
~TargetDeviceRemoteWin()
```

Границы Ctags · строки 28–31

```
30 Вызывает Dispose(false)
```

<a id="sym-6500"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 34 · method

```
Dispose()
```

AST · строки 34–38

```
37 Вызывает Dispose(true)
```

<a id="sym-6501"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 40 · method

```
Dispose(bool disposing)
```

AST · строки 40–56

```
42 Если !disposedValue
44   Если disposing
49   Если IsConnected
51     Вызывает Disconnect()
54   Записывает в disposedValue значение true
```

<a id="sym-6502"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 68 · method

```
CleanArtifacts(UnrealAppConfig AppConfig)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-6503"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 69 · method

```
Connect()
```

AST · строки 69–69

```
69 Результат выражения — true
```

<a id="sym-6504"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 70 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-6505"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 71 · method

```
Disconnect(bool bForce = false)
```

AST · строки 71–71

```
71 Результат выражения — true
```

<a id="sym-6506"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 72 · method

```
FullClean()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-6507"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 73 · method

```
PowerOff()
```

AST · строки 73–73

```
73 Результат выражения — true
```

<a id="sym-6508"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 74 · method

```
PowerOn()
```

AST · строки 74–74

```
74 Результат выражения — true
```

<a id="sym-6509"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 75 · method

```
Reboot()
```

AST · строки 75–75

```
75 Результат выражения — true
```

<a id="sym-6510"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 78 · method

```
GetPlatformDirectoryMappings()
```

AST · строки 78–78

```
78 Результат выражения — LocalDirectoryMappings
```

<a id="sym-6511"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 80 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 80–90

```
82 Выбор ветви — switch (AppConfig.Build)
83   Операция — { case StagedBuild: return CreateStagedInstall(AppConfig, AppConfig.Build as StagedBuild); default: throw new AutomationException("{0} is not supported for remote Windows devices", AppConfig.Build.GetType().Name); }
```

<a id="sym-6512"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 92 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 92–96

```
94 Вызывает InstallBuild(AppConfig)
95 Возвращает CreateAppInstall(AppConfig)
```

<a id="sym-6513"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 98 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 98–109

```
100 Выбор ветви — switch(AppConfig.Build)
101   Операция — { case StagedBuild: InstallStagedBuild(AppConfig, AppConfig.Build as StagedBuild); break; default: throw new AutomationException("{0} is not supported for remote Windows devices", AppConfig.Build.GetType().Name); }
```

<a id="sym-6514"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 111 · method

```
Run(IAppInstall App)
```

AST · строки 111–134

```
113 Объявляет — RemoteWinAppInstall WinApp = App as RemoteWinAppInstall;
114 Если WinApp == null
116   Выбрасывает исключение — throw new AutomationException("AppInstance is of incorrect type!");
119 Вызывает Log.Info("Launching {0} on {1}", WinApp.Name, ToString())
121 Объявляет — string ExtraCmdLine = "";
122 Объявляет — RemoteWinSupport.Placeholder_RemoteWinProcessMonitor ProcessMonitor = new(Name, EpicGames.Core.Log.Logger);
123 Если ProcessMonitor.IsAvailable
125   Обновляет ExtraCmdLine операцией += с $" -RemoteConsoleHost={ProcessMonitor.ServerAddress}"
128 Если !RemoteWinSupport.Run(Name, WinApp.ExecutablePath, WinApp.CommandLine + ExtraCmdLine)
130   Выбрасывает исключение — throw new AutomationException("Failed to launch {0}", WinApp.ExecutablePath);
133 Возвращает new RemoteWinAppInstance(this, WinApp, ProcessMonitor)
```

<a id="sym-6515"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 140 · method

```
ToString()
```

AST · строки 140–140

```
140 Результат выражения — Name
```

<a id="sym-6516"></a>

## CreateStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 142 · method

```
CreateStagedInstall(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 142–160

```
144 Объявляет — string RemoteExecutablePath = Build.ExecutablePath;
145 Если Path.IsPathRooted(RemoteExecutablePath)
147   Записывает в RemoteExecutablePath значение Path.GetRelativePath(Build.BuildPath, RemoteExecutablePath)
150 Объявляет — string RemoteRoot = GetRemoteRoot(AppConfig);
151 Записывает в RemoteExecutablePath значение Path.Combine(RemoteRoot, RemoteExecutablePath)
153 Объявляет — RemoteWinAppInstall AppInstall = new RemoteWinAppInstall(AppConfig.Name, this) { ExecutablePath = RemoteExecutablePath, CommandLine = AppConfig.CommandLine, };
159 Возвращает AppInstall
```

<a id="sym-6517"></a>

## InstallStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 162 · method

```
InstallStagedBuild(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 162–171

```
164 Объявляет — string RemoteRoot = GetRemoteRoot(AppConfig);
165 Если !RemoteWinSupport.Deploy(Name, Build.BuildPath, RemoteRoot)
167   Выбрасывает исключение — throw new AutomationException("Could not deploy {0} to {1}", Build.BuildPath, Name);
170 Возвращает CreateStagedInstall(AppConfig, Build)
```

<a id="sym-6518"></a>

## GetRemoteRoot

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 173 · method

```
GetRemoteRoot(UnrealAppConfig AppConfig)
```

AST · строки 173–176

```
175 Возвращает $"Gauntlet_{AppConfig.ProjectName}_{Platform}"
```

<a id="sym-6519"></a>

## RemoteWinAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 194 · method

```
RemoteWinAppInstance(TargetDeviceRemoteWin InTargetDevice, RemoteWinAppInstall WinApp, RemoteWinSupport.Placeholder_RemoteWinProcessMonitor InProcessMonitor)
```

Границы Ctags · строки 194–212

```
196 Записывает в CommandLine значение WinApp.CommandLine
197 Записывает в TargetDevice значение InTargetDevice
198 Записывает в ProcessMonitor значение InProcessMonitor
199 Записывает в LoggerSyncObject значение new object()
201 Если ProcessMonitor.IsAvailable
203   Объявляет — string LogFilename = ProcessUtils.GetLogFilePath(WinApp.Name, ProcessUtils.LocalLogsPath);
204   Если !string.IsNullOrEmpty(LogFilename)
206     Записывает в Logger значение new FileLogger(LogFilename, CommandLine)
209   Записывает в ProcessMonitor.OutputReceived значение OnOutputReceived
210   Вызывает ProcessMonitor.Start()
```

<a id="sym-6520"></a>

## OnOutputReceived

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 214 · method

```
OnOutputReceived(string Line)
```

AST · строки 214–217

```
216 Вызывает Logger?.AppendLine(Line)
```

<a id="sym-6521"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 219 · method

```
Kill(bool GenerateDumpOnKill = false)
```

AST · строки 219–227

```
221 Если !HasExited
223   Вызывает RemoteWinSupport.Kill(TargetDevice.Name)
224   Вызывает ProcessMonitor.Stop()
225   Записывает в WasKilled значение true
```

<a id="sym-6522"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 281 · method

```
GetLogBufferReader()
```

AST · строки 281–281

```
281 Результат выражения — Logger?.GetReader()
```

<a id="sym-6523"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 282 · method

```
GetLogReader()
```

AST · строки 282–282

```
282 Результат выражения — Logger?.GetReader()
```

<a id="sym-6524"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 283 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 283–287

```
285 Вызывает Logger?.CopyFile(FilePath)
286 Возвращает (Logger != null)
```

<a id="sym-6525"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 288 · method

```
WaitForExit()
```

AST · строки 288–297

```
290 Если ProcessMonitor.IsAvailable
292   Вызывает ProcessMonitor.WaitForExit()
293   Вызывает ProcessMonitor.Stop()
294   Вызывает Logger?.CloseStream()
296 Возвращает ExitCode
```

<a id="sym-6526"></a>

## RemoteWinAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 307 · method

```
RemoteWinAppInstall(string InName, TargetDeviceRemoteWin InTargetDevice)
```

Границы Ctags · строки 307–311

```
309 Записывает в Name значение InName
310 Записывает в TargetDevice значение InTargetDevice
```

<a id="sym-6527"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceRemoteWin.cs, строка 320 · method

```
Run()
```

AST · строки 320–323

```
322 Возвращает TargetDevice.Run(this)
```

<a id="sym-6528"></a>

## TargetDeviceWindows

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 30 · method

```
TargetDeviceWindows(string InName, string InCacheDir)
```

Границы Ctags · строки 30–35

```
33 Записывает в Platform значение UnrealTargetPlatform.Win64
34 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit | CommandUtils.ERunOptions.NoLoggingOfRunCommand
```

<a id="sym-6529"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 37 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 37–46

```
39 Если AppConfig.Build is IWindowsSelfInstallingBuild SelfInstallingBuild
41   Вызывает SelfInstallingBuild.Install(AppConfig)
42   Завершает вызов без значения
45 Вызывает base.InstallBuild(AppConfig)
```

<a id="sym-6530"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 48 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 48–72

```
50 Объявляет — IAppInstall Install;
51 Объявляет — IBuild Build = AppConfig.Build;
53 Выбор ветви — switch (AppConfig.Build)
54   Операция — { case NativeStagedBuild: Install = CreateNativeStagedInstall(AppConfig, Build as NativeStagedBuild); break; case StagedBuild: Install = CreateStagedInstall(AppConfig, Build as StagedBuild); break; case EditorBuild: Install = CreateEditorInstall(AppConfig, Build as EditorBuild); break; case IWindowsSelfInstallingBuild: Install = CreateSelfInstall(AppConfig, Build as IWindowsSelfInstallingBuild); break; default: throw new AutomationException("{0} is an invalid build type for {1}!", Build.GetType().Name, Platform); }
71 Возвращает Install
```

<a id="sym-6531"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 74 · method

```
Run(IAppInstall App)
```

AST · строки 74–107

```
76 Объявляет — WindowsAppInstall WinApp = App as WindowsAppInstall;
78 Если WinApp == null
80   Выбрасывает исключение — throw new AutomationException("AppInstance is of incorrect type!");
83 Если File.Exists(WinApp.ExecutablePath) == false
85   Выбрасывает исключение — throw new AutomationException("Specified path {0} not found!", WinApp.ExecutablePath);
88 Объявляет — string CmdLine = WinApp.CommandArguments;
89 Вызывает Log.Info("Launching {0} on {1}", App.Name, ToString())
90 Вызывает Log.Verbose("\t{0}", CmdLine)
92 Объявляет — ILongProcessResult Result = new LongProcessResult( WinApp.ExecutablePath, CmdLine, WinApp.RunOptions, OutputCallback: WinApp.FilterLoggingDelegate, WorkingDir: WinApp.WorkingDirectory, LocalCache: WinApp.Device.LocalCachePath );
101 Если Result.HasExited && Result.ExitCode != 0
103   Выбрасывает исключение — throw new AutomationException("Failed to launch {0}. Error {1}", WinApp.ExecutablePath, Result.ExitCode);
106 Возвращает new WindowsAppInstance(WinApp, Result, WinApp.LogFile)
```

<a id="sym-6532"></a>

## CreateNativeStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 109 · method

```
CreateNativeStagedInstall(UnrealAppConfig AppConfig, NativeStagedBuild Build)
```

AST · строки 109–121

```
111 Вызывает PopulateDirectoryMappings(Path.Combine(Build.BuildPath, AppConfig.ProjectName))
113 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = Path.Combine(Build.BuildPath, Build.ExecutablePath), WorkingDirectory = Build.BuildPath };
118 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, Build.BuildPath)
120 Возвращает WinApp
```

<a id="sym-6533"></a>

## CreateStagedInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 123 · method

```
CreateStagedInstall(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 123–141

```
125 Объявляет — string BuildDir = GetStagedBuildDirectory(AppConfig, Build);
127 Вызывает PopulateDirectoryMappings(Path.Combine(BuildDir, AppConfig.ProjectName))
129 Объявляет — string ExecutablePath = Path.IsPathRooted(Build.ExecutablePath) ? Build.ExecutablePath : Path.Combine(BuildDir, Build.ExecutablePath);
133 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = ExecutablePath, WorkingDirectory = Path.GetDirectoryName(ExecutablePath) };
138 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildDir)
140 Возвращает WinApp
```

<a id="sym-6534"></a>

## CreateEditorInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 143 · method

```
CreateEditorInstall(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 143–155

```
145 Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
147 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this) { ExecutablePath = Build.ExecutablePath, WorkingDirectory = Path.GetDirectoryName(Build.ExecutablePath) };
152 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, WinApp.WorkingDirectory)
154 Возвращает WinApp
```

<a id="sym-6535"></a>

## CreateSelfInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 157 · method

```
CreateSelfInstall(UnrealAppConfig AppConfig, IWindowsSelfInstallingBuild Build)
```

AST · строки 157–162

```
159 Объявляет — WindowsAppInstall WinApp = Build.CreateAppInstall(this, AppConfig, out string BasePath);
160 Вызывает PopulateDirectoryMappings(Path.Combine(BasePath, AppConfig.ProjectName))
161 Возвращает WinApp
```

<a id="sym-6536"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 165 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 165–184

```
167 Выбор ветви — switch (AppConfig.Build)
168   Операция — { case NativeStagedBuild: return InstallNativeStagedBuild(AppConfig, AppConfig.Build as NativeStagedBuild); case StagedBuild: return InstallStagedBuild(AppConfig, AppConfig.Build as StagedBuild); case EditorBuild: return InstallEditorBuild(AppConfig, AppConfig.Build as EditorBuild); case IWindowsSelfInstallingBuild: return InstallSelfInstallingBuild(AppConfig, AppConfig.Build as IWindowsSelfInstallingBuild); default: throw new AutomationException("{0} is an invalid build type!", AppConfig.Build.ToString()); }
```

<a id="sym-6537"></a>

## BootstrapInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 186 · method

```
BootstrapInstall(WindowsAppInstall Install)
```

AST · строки 186–207

```
188 Если string.IsNullOrEmpty(Bootstrap)
190   Завершает вызов без значения
193 Объявляет — string[] SearchPaths = [ Path.GetDirectoryName(Install.ExecutablePath), Path.Combine(Unreal.RootDirectory.FullName, "Engine", "Binaries", Platform.ToString()) ];
199 Если SearchPaths.Select(x => Path.Combine(x, Bootstrap)).FirstOrDefault(File.Exists) is not { } BootstrapCandidate
201   Вызывает Log.Error("Failed to find bootstrapper '{0}'", Bootstrap)
202   Завершает вызов без значения
205 Обновляет Install.CommandArguments операцией += с " -BootstrapTarget=\"" + Install.ExecutablePath + "\""
206 Записывает в Install.ExecutablePath значение BootstrapCandidate
```

<a id="sym-6538"></a>

## InstallNativeStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 209 · method

```
InstallNativeStagedBuild(UnrealAppConfig AppConfig, NativeStagedBuild InBuild)
```

AST · строки 209–221

```
211 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
212 Записывает в WinApp.WorkingDirectory значение InBuild.BuildPath
213 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, InBuild.BuildPath)
214 Записывает в WinApp.ExecutablePath значение Path.Combine(InBuild.BuildPath, InBuild.ExecutablePath)
216 Вызывает BootstrapInstall(WinApp)
218 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
220 Возвращает WinApp
```

<a id="sym-6539"></a>

## InstallStagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 223 · method

```
InstallStagedBuild(UnrealAppConfig AppConfig, StagedBuild InBuild)
```

AST · строки 223–292

```
225 Объявляет — string BuildDir = InBuild.BuildPath;
227 Если Utils.SystemHelpers.IsNetworkPath(BuildDir)
229   Объявляет — string SubDir = string.IsNullOrEmpty(AppConfig.Sandbox) ? AppConfig.ProjectName : AppConfig.Sandbox;
230   Объявляет — string InstallDir = Path.Combine(InstallRoot, SubDir, AppConfig.ProcessType.ToString());
232   Если !AppConfig.SkipInstall
234     Записывает в InstallDir значение StagedBuild.InstallBuildParallel(AppConfig, InBuild, BuildDir, InstallDir, ToString())
237   Иначе
238     Вызывает Log.Info("Skipping install of {0} (-SkipInstall)", BuildDir)
241   Записывает в BuildDir значение InstallDir
242   Вызывает Utils.SystemHelpers.MarkDirectoryForCleanup(InstallDir)
245 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
246 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, BuildDir)
248 Если LocalDirectoryMappings.Count == 0
250   Вызывает PopulateDirectoryMappings(Path.Combine(BuildDir, AppConfig.ProjectName))
253 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
255 Если Path.IsPathRooted(InBuild.ExecutablePath)
257   Записывает в WinApp.ExecutablePath значение InBuild.ExecutablePath
260 Иначе
262   Объявляет — string BinaryPath = Path.Combine(BuildDir, InBuild.ExecutablePath);
265   Если Globals.Params.ParseParam("dev") && AppConfig.ProcessType.UsesEditor() == false
267     Объявляет — string LocalBinary = Path.Combine(Environment.CurrentDirectory, InBuild.ExecutablePath);
269     Объявляет — bool LocalFileExists = File.Exists(LocalBinary);
270     Объявляет — bool LocalFileNewer = LocalFileExists && File.GetLastWriteTime(LocalBinary) > File.GetLastWriteTime(BinaryPath);
272     Вызывает Log.Verbose("Checking for newer binary at {0}", LocalBinary)
273     Вызывает Log.Verbose("LocalFile exists: {0}. Newer: {1}", LocalFileExists, LocalFileNewer)
275     Если LocalFileExists && LocalFileNewer
278       Обновляет WinApp.CommandArguments операцией += с $" -basedir=\"{Path.GetDirectoryName(BinaryPath)}\""
280       Записывает в BinaryPath значение LocalBinary
284   Записывает в WinApp.ExecutablePath значение BinaryPath
287 Записывает в WinApp.WorkingDirectory значение Path.GetDirectoryName(WinApp.ExecutablePath)
289 Вызывает BootstrapInstall(WinApp)
291 Возвращает WinApp
```

<a id="sym-6540"></a>

## InstallEditorBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 294 · method

```
InstallEditorBuild(UnrealAppConfig AppConfig, EditorBuild Build)
```

AST · строки 294–312

```
296 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, this);
298 Записывает в WinApp.WorkingDirectory значение Path.GetDirectoryName(Build.ExecutablePath)
299 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, RunOptions, WinApp.WorkingDirectory)
300 Записывает в WinApp.ExecutablePath значение Build.ExecutablePath
302 Если LocalDirectoryMappings.Count == 0
304   Вызывает PopulateDirectoryMappings(AppConfig.ProjectFile.Directory.FullName)
307 Вызывает BootstrapInstall(WinApp)
309 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
311 Возвращает WinApp
```

<a id="sym-6541"></a>

## InstallSelfInstallingBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 314 · method

```
InstallSelfInstallingBuild(UnrealAppConfig AppConfig, IWindowsSelfInstallingBuild Build)
```

AST · строки 314–326

```
316 Вызывает Build.Install(AppConfig)
318 Объявляет — WindowsAppInstall WinApp = Build.CreateAppInstall(this, AppConfig, out string BasePath);
320 Вызывает PopulateDirectoryMappings(Path.Combine(BasePath, AppConfig.ProjectName))
322 Вызывает BootstrapInstall(WinApp)
324 Вызывает CopyAdditionalFiles(AppConfig.FilesToCopy)
325 Возвращает WinApp
```

<a id="sym-6542"></a>

## WindowsAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 336 · method

```
WindowsAppInstall(string InName, string InProjectName, TargetDeviceWindows InDevice)
```

Границы Ctags · строки 336–338

```
338 Пустое тело функции.
```

<a id="sym-6543"></a>

## MiniDumpWriteDump

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 344 · method

```
MiniDumpWriteDump(SafeHandle hProcess, uint ProcessId, SafeHandle hFile, MINIDUMP_TYPE DumpType, IntPtr ExceptionParam, IntPtr UserStreamParam, IntPtr CallbackParam)
```

Явное объявление · строки 344–344

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-6544"></a>

## WindowsAppInstance

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 377 · method

```
WindowsAppInstance(WindowsAppInstall InInstall, ILongProcessResult InProcess, string InProcessLogFile = null)
```

Границы Ctags · строки 377–379

```
379 Пустое тело функции.
```

<a id="sym-6545"></a>

## GenerateDump

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 381 · method

```
GenerateDump()
```

AST · строки 381–443

```
383 Объявляет — string CrashDumpPath = Path.Combine(Install.DesktopDevice.UserDir, "Saved", "Crashes");
384 Объявляет — bool WroteDump = false;
385 Если !Directory.Exists(CrashDumpPath)
387   Вызывает Directory.CreateDirectory(CrashDumpPath)
390 Объявляет — string DumpName = Path.Combine(CrashDumpPath, Path.GetFileNameWithoutExtension(ProcessResult.ProcessObject.ProcessName) + ".dmp");
391 Область использования — using (FileStream CrashDumpStream = File.Create(DumpName))
393   Записывает в WroteDump значение MiniDumpWriteDump(ProcessResult.ProcessObject.SafeHandle, (uint)ProcessResult.ProcessObject.Id, CrashDumpStream.SafeFileHandle, MINIDUMP_TYPE.MiniDumpNormal, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero)
395   Если !WroteDump
397     Объявляет — Int32 Error = Marshal.GetLastWin32Error();
398     Объявляет — string ErrorMessage = new Win32Exception(Error).Message;
399     Вызывает Log.Error(KnownLogEvents.Gauntlet, "Failed to write minidump. Error: {Error} (GetLastError={LastError})", ErrorMessage, Error)
402 Если !WroteDump
404   Вызывает File.Delete(DumpName)
407 Иначе
408   Вызывает Log.Error(KnownLogEvents.Gauntlet_TestEvent, "Wrote minidump to {FileName}", DumpName)
410   Если CommandUtils.IsBuildMachine
413     Объявляет — FileReference CDB = GetCDBExe();
414     Если CDB != null
416       Объявляет — string Args = $"-z \"{DumpName}\" -c \"!analyze -v -hang; q\"";
417       Объявляет — string Output = UnrealBuildTool.Utils.RunLocalProcessAndReturnStdOut(CDB.FullName, Args);
418       Объявляет — List<string> Stack = new List<string>();
419       Объявляет — Match M = Regex.Match(Output, @"STACK_TEXT:.*", RegexOptions.IgnoreCase);
420       Если M.Success
422         Записывает в Output значение Output.Substring(M.Index + M.Length + 1)
423         Перебор — foreach (string Line in Output.Split('\n').Select(L => L.Trim()))
425           Если string.IsNullOrEmpty(Line)
425             Выходит из ближайшего цикла или switch — break;
429           Вызывает Stack.Add(Line.Substring(Line.Length > 115 ? 115 : 0))
432       Если Stack.Any()
434         Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Stack analysis produced with 'cdb {Args}':\n{StackTrace}", Args, string.Join('\n', Stack))
437       Иначе
438         Вызывает Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Could not find stack analysis from cdb command.")
```

<a id="sym-6546"></a>

## GetCDBExe

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 445 · method

```
GetCDBExe()
```

AST · строки 445–463

```
448 Объявляет — DirectoryReference HostAutoSdkDir = null;
449 Если UEBuildPlatformSDK.TryGetHostPlatformAutoSDKDir(out HostAutoSdkDir)
451   Объявляет — DirectoryReference WindowsKitsDebuggersDirAutoSdk = DirectoryReference.Combine(HostAutoSdkDir, "Win64", "Windows Kits", "Debuggers");
452   Если DirectoryReference.Exists(WindowsKitsDebuggersDirAutoSdk)
454     Объявляет — FileReference CDBExe64 = FileReference.Combine(WindowsKitsDebuggersDirAutoSdk, "x64", "cdb.exe");
455     Если FileReference.Exists(CDBExe64)
457       Возвращает CDBExe64
462 Возвращает null
```

<a id="sym-6547"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 473 · method

```
CreateDevice(string InRef, string InCachePath, string InParam = null)
```

AST · строки 473–481

```
475 Если RemoteWinSupport.IsRemoteDevice(InRef, UnrealTargetPlatform.Win64)
477   Возвращает new TargetDeviceRemoteWin(InRef, InCachePath, UnrealTargetPlatform.Win64)
480 Возвращает new TargetDeviceWindows(InRef, InCachePath)
```

<a id="sym-6548"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 487 · method

```
IsHostMountingSupported()
```

AST · строки 487–487

```
487 Результат выражения — true
```

<a id="sym-6549"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.TargetDeviceWindows.cs, строка 488 · method

```
GetHostMountedPath(string Path)
```

AST · строки 488–488

```
488 Результат выражения — Path
```

<a id="sym-6550"></a>

## Install

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsBuildSources.cs, строка 22 · method

```
Install(UnrealAppConfig AppConfiguration)
```

Явное объявление · строки 22–22

```
22 Объявляет член интерфейса IWindowsSelfInstallingBuild. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6551"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsBuildSources.cs, строка 23 · method

```
CreateAppInstall(TargetDeviceWindows TargetDevice, UnrealAppConfig AppConfig, out string BasePath)
```

Явное объявление · строки 23–23

```
23 Объявляет член интерфейса IWindowsSelfInstallingBuild. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6552"></a>

## GetFilteredFiles

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsBuildSources.cs, строка 30 · method

```
GetFilteredFiles(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 30–66

```
32 Объявляет — List<FileInfo> FilteredFiles = new List<FileInfo>();
35 Объявляет — string[] FilteredExtensions = [".exe", ".pdb", ".dll", ".lib", ".objpaths", ".map", ".exp"];
38 Объявляет — DirectoryInfo BuildDir = new DirectoryInfo(Build.BuildPath);
39 Перебор — foreach (FileInfo File in BuildDir.GetFiles("*", SearchOption.AllDirectories))
41   Объявляет — bool bFilter = false;
42   Объявляет — bool bFileHasFilterableExtension = FilteredExtensions.Contains(File.Extension, StringComparer.OrdinalIgnoreCase);
44   Если bFileHasFilterableExtension
47     Объявляет — UnrealHelpers.ConfigInfo FileConfig = UnrealHelpers.GetUnrealConfigFromFileName(AppConfig.ProjectName, File.Name);
48     Если FileConfig.Configuration != UnrealTargetConfiguration.Unknown
51       Если ShouldFilterFile(FileConfig, AppConfig, Build)
53         Записывает в bFilter значение true
54         Вызывает Log.Verbose("\tSkipping copy of {FileName}", File.FullName)
59   Если !bFilter
61     Вызывает FilteredFiles.Add(File)
65 Возвращает FilteredFiles
```

<a id="sym-6553"></a>

## ShouldFilterFile

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsBuildSources.cs, строка 68 · method

```
ShouldFilterFile(UnrealHelpers.ConfigInfo FileConfig, UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 68–72

```
71 Возвращает FileConfig.Configuration != AppConfig.Configuration || !FileConfig.Flavor.Equals(Build.Flavor, StringComparison.OrdinalIgnoreCase)
```

<a id="sym-6554"></a>

## WinBasePGOPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 24 · method

```
WinBasePGOPlatform(UnrealTargetPlatform InPlatform)
```

Границы Ctags · строки 24–27

```
26 Записывает в Platform значение InPlatform
```

<a id="sym-6555"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 29 · method

```
GetPlatform()
```

AST · строки 29–32

```
31 Возвращает Platform
```

<a id="sym-6556"></a>

## GatherResultsMSVC

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 34 · method

```
GatherResultsMSVC(string PathToPGOArtifacts)
```

AST · строки 34–74

```
37 Объявляет — string PGODir = PathToPGOArtifacts;
38 Объявляет — string[] PGCFiles = Directory.GetFiles(PGODir, "*.pgc");
39 Если PGCFiles.Length == 0
41   Вызывает Log.Error(KnownLogEvents.Gauntlet, "No .pgc files were generated. Make sure that you are using a build with PGO instrumentation.")
42   Выбрасывает исключение — throw new AutomationException("no .pgc files were found in {0}", PGODir );
44 Вызывает Log.Info("Found {0} .pgc files in \"{1}\"", PGCFiles.Length, PGODir)
47 Перебор — foreach (string SrcFilePath in PGCFiles)
49   Объявляет — string DstFileName = Path.GetFileName(SrcFilePath);
52   Если !string.IsNullOrWhiteSpace(PgcFilenamePrefix)
54     Объявляет — int FileIndex;
55     Объявляет — Match ParsedName = Regex.Match(DstFileName, @".*!([0-9]+)\.pgc");
56     Если ParsedName.Success && int.TryParse(ParsedName.Groups[1].Value, out FileIndex)
58       Объявляет — string NewDstFileName = string.Format("{0}!{1}.pgc", PgcFilenamePrefix, FileIndex);
59       Если NewDstFileName != DstFileName
61         Вызывает Log.Info("Overriding .pgc filename \"{0}\" to \"{1}\"", DstFileName, NewDstFileName)
62         Записывает в DstFileName значение NewDstFileName
67   Объявляет — string DstFilePath = Path.Combine(LocalOutputDirectory, DstFileName);
68   Если File.Exists(DstFilePath)
70     Вызывает InternalUtils.SafeDeleteFile(DstFilePath)
72   Вызывает File.Copy(SrcFilePath, DstFilePath)
```

<a id="sym-6557"></a>

## GatherResultsClang

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 76 · method

```
GatherResultsClang()
```

AST · строки 76–80

```
79 Вызывает Log.Info("Found expected .profraw file: {0}", ExpectedProfrawFileName)
```

<a id="sym-6558"></a>

## GatherResults

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 82 · method

```
GatherResults(string ArtifactPath)
```

AST · строки 82–102

```
84 Объявляет — string PGODir = Path.Combine(ArtifactPath, "PGO");
86 Если File.Exists(ExpectedProfrawFileName)
88   Объявляет — FileInfo Info = new FileInfo(ExpectedProfrawFileName);
89   Если Info.Length == 0
91     Выбрасывает исключение — throw new AutomationException($"file has zero length, probably crashed - {ExpectedProfrawFileName}");
94   Вызывает Log.Info("Clang format profiling files detected")
95   Вызывает GatherResultsClang()
98 Иначе
99   Вызывает Log.Info("MSVC format profiling files detected")
100   Вызывает GatherResultsMSVC(PGODir)
```

<a id="sym-6559"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 104 · method

```
ApplyConfiguration(PGOConfig Config)
```

AST · строки 104–118

```
106 Записывает в PgcFilenamePrefix значение Config.PgcFilenamePrefix
107 Записывает в LocalOutputDirectory значение Path.GetFullPath(Config.ProfileOutputDirectory)
108 Записывает в ExpectedProfrawFileName значение Environment.GetEnvironmentVariable("LLVM_PROFILE_FILE")
109 Если ExpectedProfrawFileName == null && !string.IsNullOrWhiteSpace(PgcFilenamePrefix)
111   Записывает в ExpectedProfrawFileName значение Path.Combine(LocalOutputDirectory, PgcFilenamePrefix + ".profraw")
112   Вызывает Environment.SetEnvironmentVariable("LLVM_PROFILE_FILE", ExpectedProfrawFileName)
115 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
116 Обновляет ClientRole.CommandLine операцией += с $" -PGOSweepToSaveDir"
117 Записывает в ClientRole.ConfigureDevice значение ConfigureDevice
```

<a id="sym-6560"></a>

## GetLocalCachePath

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 120 · method

```
GetLocalCachePath(ITargetDevice Device)
```

Явное объявление · строки 120–120

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6561"></a>

## ConfigureDevice

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 122 · method

```
ConfigureDevice(ITargetDevice Device)
```

AST · строки 122–131

```
125 Объявляет — string PGODir = Path.Combine(GetLocalCachePath(Device), "UserDir", "Saved", "PGO");
126 Если Directory.Exists(PGODir)
128   Вызывает Directory.Delete(PGODir, true)
130 Вызывает Directory.CreateDirectory(PGODir)
```

<a id="sym-6562"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 133 · method

```
TakeScreenshot(ITargetDevice Device, string ScreenshotDirectory, out string ImageFilename)
```

AST · строки 133–137

```
135 Записывает в ImageFilename значение string.Empty
136 Возвращает false
```

<a id="sym-6563"></a>

## WindowsPGOPlatform

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 142 · method

```
WindowsPGOPlatform()
```

Границы Ctags · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-6564"></a>

## GetLocalCachePath

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/Gauntlet.WindowsPGO.cs, строка 146 · method

```
GetLocalCachePath(ITargetDevice Device)
```

AST · строки 146–154

```
148 Область использования — using (TargetDeviceWindows WinDevice = Device as TargetDeviceWindows)
150   Возвращает WinDevice.LocalCachePath
153 Выбрасывает исключение — throw new AutomationException($"{Device} is a {Device.GetType()} - expecting TargetDeviceWindows");
```

<a id="sym-6565"></a>

## MSGameStorePackagedBuild

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 17 · method

```
MSGameStorePackagedBuild(UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfig, BuildFlags InFlags, string InPackageFilename, GDKGameConfigInfo InInfo)
```

Границы Ctags · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-6566"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 22 · method

```
CreateAppInstall(TargetDeviceWindows TargetDevice, UnrealAppConfig AppConfig, out string BasePath)
```

AST · строки 22–68

```
24 Вызывает CheckValid(AppConfig.Build)
26 Объявляет — MSGameStorePackagedBuild Build = AppConfig.Build as MSGameStorePackagedBuild;
29 Объявляет — GDKInstalledApp InstalledApp = MSGameStoreUtils.GetInstallApplicationDetail(Build.MetaData.PackageFullName);
30 Если InstalledApp == null || InstalledApp.Type != GDKInstalledApp.AppType.Packaged
32   Выбрасывает исключение — throw new AutomationException($"Could not find installed package {Build.MetaData.PackageFullName} from {Build.PackageFilename} or it does not have an install path");
34 Объявляет — string InstallPath = InstalledApp.DeployPath;
37 Объявляет — GDKGameConfigInfo MSGameConfig = new GDKGameConfigInfo(FileReference.Combine(DirectoryReference.FromString(InstallPath), "MicrosoftGame.config"));
38 Объявляет — string BaseExecutable = MSGameConfig.GetExecutableForConfiguration(AppConfig.Configuration);
39 Объявляет — string ExecutablePath = Path.Combine(InstallPath, BaseExecutable);
40 Если string.IsNullOrEmpty(Path.GetDirectoryName(BaseExecutable))
43   Объявляет — string Suffix = $"-{AppConfig.Platform}-{AppConfig.Configuration}.exe";
44   Если AppConfig.Configuration != UnrealTargetConfiguration.Development && !BaseExecutable.EndsWith(Suffix, StringComparison.OrdinalIgnoreCase)
46     Записывает в BaseExecutable значение Path.GetFileNameWithoutExtension(BaseExecutable) + Suffix
50   Объявляет — string AltExecutablePath = Path.Combine(InstallPath, AppConfig.ProjectName, "Binaries", AppConfig.Platform.ToString(), BaseExecutable);
51   Если File.Exists(AltExecutablePath)
53     Записывает в ExecutablePath значение AltExecutablePath
59 Объявляет — WindowsAppInstall WinApp = new WindowsAppInstall(AppConfig.Name, AppConfig.ProjectName, TargetDevice) { ExecutablePath = ExecutablePath, WorkingDirectory = InstallPath };
64 Вызывает WinApp.SetDefaultCommandLineArguments(AppConfig, TargetDevice.RunOptions, InstallPath)
66 Записывает в BasePath значение InstallPath
67 Возвращает WinApp
```

<a id="sym-6567"></a>

## Install

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 70 · method

```
Install(UnrealAppConfig AppConfig)
```

AST · строки 70–85

```
72 Вызывает CheckValid(AppConfig.Build)
74 Объявляет — MSGameStorePackagedBuild Build = AppConfig.Build as MSGameStorePackagedBuild;
77 Вызывает MSGameStoreUtils.UninstallPreviousPackageIfNewer(Build.MetaData.PackageFamilyName, Build.MetaData.Version, bRemoveAllPackages: true, bRemoveAllStaged: true)
80 Если !MSGameStoreUtils.InstallPackage(Build.PackageFilename)
82   Выбрасывает исключение — throw new AutomationException($"Unable to install package {Build.PackageFilename}");
84 Вызывает Log.Verbose("Installed package from {0}", Build.PackageFilename)
```

<a id="sym-6568"></a>

## CheckValid

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 87 · method

```
CheckValid(IBuild Build)
```

AST · строки 87–108

```
89 Если !(Build is MSGameStorePackagedBuild)
91   Выбрасывает исключение — throw new AutomationException("The given build is not an MSGameStore package");
94 Если !MSGamingExports.IsWindowsVersionSupported()
96   Выбрасывает исключение — throw new AutomationException("PC GDK requires at least Windows 10 May 2019 Update (version 1903)");
99 Если !MSGamingExports.IsWindowsDeveloperMode()
101   Выбрасывает исключение — throw new AutomationException("Windows is not in developer mode.");
104 Если !MSGamingExports.IsMSGamingRuntimeInstalled()
106   Выбрасывает исключение — throw new AutomationException("Microsoft.GamingServices is not installed.");
```

<a id="sym-6569"></a>

## MSGameStorePackagedBuildSource

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 118 · method

```
MSGameStorePackagedBuildSource()
```

Границы Ctags · строки 118–121

```
120 Пустое тело функции.
```

<a id="sym-6570"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreBuildSource.cs, строка 131 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

AST · строки 131–134

```
133 Возвращает GetBuildsAtPath<MSGameStorePackagedBuild>(InProjectName, InPath, MaxRecursion)
```

<a id="sym-6571"></a>

## InstallPackage

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 26 · method

```
InstallPackage(string PackagePath)
```

AST · строки 26–31

```
28 Вызывает Log.Info("Installing {Package}...", new FileInfo(PackagePath).Name)
29 Объявляет — IProcessResult Result = RunGDKCommand("wdapp", string.Format("install \"{0}\"", PackagePath));
30 Возвращает Result.ExitCode == 0
```

<a id="sym-6572"></a>

## UninstallPackage

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 38 · method

```
UninstallPackage(string PackageName)
```

AST · строки 38–43

```
40 Вызывает Log.Verbose("Uninstalling existing packaged build: {0}", PackageName)
41 Объявляет — IProcessResult Result = RunGDKCommand("wdapp", string.Format("uninstall {0}", PackageName));
42 Возвращает Result.ExitCode == 0
```

<a id="sym-6573"></a>

## GetAUMIDsForInstalledPackage

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 50 · method

```
GetAUMIDsForInstalledPackage(string PackageFamilyName)
```

AST · строки 50–62

```
52 Объявляет — IEnumerable<GDKInstalledApp> Apps = GetInstalledApplicationsDetail() .Where( App => App.GameConfig.PackageFamilyName == PackageFamilyName );
55 Перебор — foreach( GDKInstalledApp App in Apps.Where( App => App.GameConfig.AUMIDs != null) )
57   Перебор — foreach (string AUMID in App.GameConfig.AUMIDs)
59     Передаёт управление итератору — yield return AUMID;
```

<a id="sym-6574"></a>

## GetInstalledApplicationsDetail

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 67 · method

```
GetInstalledApplicationsDetail()
```

AST · строки 67–76

```
69 Объявляет — string Output = RunGDKCommandAndGetOutput("wdapp", "list /d /json");
70 Записывает в Output значение Output.Substring(Output.IndexOf('{'))
71 Объявляет — IEnumerable<GDKInstalledApp> Apps = GDKInstalledApp.ParseAppList( JsonDocument.Parse(Output) );
72 Перебор — foreach( GDKInstalledApp App in Apps )
74   Передаёт управление итератору — yield return App;
```

<a id="sym-6575"></a>

## GetInstallApplicationDetail

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 81 · method

```
GetInstallApplicationDetail(string PackageFullName)
```

AST · строки 81–96

```
83 Объявляет — IEnumerable<GDKInstalledApp> Matches = GetInstalledApplicationsDetail() .Where( App => App.GameConfig.PackageFullName == PackageFullName );
86 Если !Matches.Any()
88   Возвращает null
90 Иначе
90   Если Matches.Count() > 1
92     Выбрасывает исключение — throw new AutomationException($"there is more than one installed package named {PackageFullName}");
95 Возвращает Matches.First()
```

<a id="sym-6576"></a>

## UninstallPreviousPackageIfNewer

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 107 · method

```
UninstallPreviousPackageIfNewer(string InPackageFamilyName, string InPackageVersion, bool bRemoveAllPackages = false, bool bRemoveAllStaged = false)
```

AST · строки 107–149

```
109 Объявляет — Version PackageVersion;
110 Если !Version.TryParse(InPackageVersion, out PackageVersion)
112   Завершает вызов без значения
116 Объявляет — var InstalledApplications = GetInstalledApplicationsDetail() .Where( App => App.GameConfig.PackageFamilyName == InPackageFamilyName );
119 Перебор — foreach (var InstalledApplication in InstalledApplications)
121   Объявляет — GDKGameConfigInfo PackageData = InstalledApplication.GameConfig;
124   Объявляет — Version InstalledPackageVersion;
125   Объявляет — bool bShouldRemove = (Version.TryParse(PackageData.Version, out InstalledPackageVersion) && InstalledPackageVersion > PackageVersion);
128   Если InstalledApplication.Type == GDKInstalledApp.AppType.Staged
130     Если bShouldRemove || bRemoveAllStaged
132       Вызывает Log.Info($"uninstalling previous staged build {PackageData.PackageFullName}")
133       Вызывает RunGDKCommand("wdapp", $"unregister {PackageData.PackageFullName}" )
136   Иначе
136     Если InstalledApplication.Type == GDKInstalledApp.AppType.Packaged
138       Если bShouldRemove || bRemoveAllPackages
140         Вызывает Log.Info($"uninstalling previous package {PackageData.PackageFullName}")
141         Вызывает UninstallPackage(PackageData.PackageFullName)
145     Иначе
146       Вызывает Log.Warning($"encountered a package that Gauntlet does not know how to remove: {PackageData.PackageFullName}")
```

<a id="sym-6577"></a>

## GetAUMIDForInstalledPackage

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 158 · method

```
GetAUMIDForInstalledPackage( string PackageFamilyName, UnrealTargetConfiguration Configuration )
```

AST · строки 158–169

```
161 Объявляет — IEnumerable<string> AUMIDs = GetAUMIDsForInstalledPackage(PackageFamilyName);
162 Если !AUMIDs.Any()
164   Выбрасывает исключение — throw new AutomationException($"Could not find any AUMIDs in package {PackageFamilyName}");
168 Возвращает GDKGameConfigInfo.GetAUMIDForConfiguration(AUMIDs, Configuration)
```

<a id="sym-6578"></a>

## RunGDKCommand

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 174 · method

```
RunGDKCommand( string Command, string Args = "", bool bWait = true)
```

AST · строки 174–219

```
176 Объявляет — CommandUtils.ERunOptions RunOptions = CommandUtils.ERunOptions.AppMustExist;
178 Если Log.IsVeryVerbose
180   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.AllowSpew
183 Иначе
184   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.NoLoggingOfRunCommand
188 Если bWait == false
190   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.NoWaitForExit
193 Объявляет — string GDKDir = Environment.GetEnvironmentVariable("GameDK");
194 Если string.IsNullOrEmpty(GDKDir)
196   Выбрасывает исключение — throw new AutomationException("GameDK not set. Cannot find GDK tools");
198 Объявляет — string ToolPath = Path.Combine(GDKDir,"bin");
200 Объявляет — string Cmd = Path.Combine(ToolPath, Command);
201 Если Path.GetExtension(Cmd).Length == 0
203   Записывает в Cmd значение Path.ChangeExtension(Cmd, "exe")
206 Объявляет — IProcessResult Result = CommandUtils.Run(Cmd, Args, Options: RunOptions);
208 Если bWait && Result.ProcessObject != null
210   Вызывает Result.ProcessObject.WaitForExit(60 * 1000)
212   Если Result.HasExited == false
214     Выбрасывает исключение — throw new AutomationException("Command {0} {1} timed out", Cmd, Args);
218 Возвращает Result
```

<a id="sym-6579"></a>

## RunGDKCommandAndGetOutput

Source/Programs/AutomationTool/Gauntlet/Platform/Windows/MSGaming/Gauntlet.MSGameStoreUtils.cs, строка 224 · method

```
RunGDKCommandAndGetOutput( string Command, string Args = "")
```

AST · строки 224–227

```
226 Возвращает RunGDKCommand( Command, Args ).Output
```

<a id="sym-6580"></a>

## Resources

Source/Programs/AutomationTool/Gauntlet/Properties/Resources.Designer.cs, строка 32 · method

```
Resources()
```

Границы Ctags · строки 32–33

```
32 Пустое тело функции.
```

<a id="sym-6581"></a>

## CheckEssentialFunctions

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 14 · method

```
CheckEssentialFunctions(ITargetDevice TestDevice)
```

AST · строки 14–26

```
17 Вызывает CheckResult(TestDevice.PowerOn() && TestDevice.IsOn, "Failed to power on device")
20 Вызывает CheckResult(TestDevice.Reboot(), "Failed to reboot device")
23 Вызывает CheckResult(TestDevice.Connect() && TestDevice.IsConnected, "Failed to connect to device")
25 Возвращает TestFailures.Count == 0
```

<a id="sym-6582"></a>

## TestDeviceReservation

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 85 · method

```
TestDeviceReservation()
```

Границы Ctags · строки 85–109

```
87 Записывает в Constraints значение new List<UnrealDeviceTargetConstraint>()
88 Записывает в Reservations значение new List<DeviceReservationAutoRenew>()
89 Записывает в ConstraintMap значение new Dictionary<TestConstraintType, List<UnrealDeviceTargetConstraint>>() { {TestConstraintType.Name, new List<UnrealDeviceTargetConstraint>() }, {TestConstraintType.Tag, new List<UnrealDeviceTargetConstraint>() }, {TestConstraintType.Platform, new List<UnrealDeviceTargetConstraint>() }, }
95 Записывает в ReservationMap значение new Dictionary<UnrealDeviceTargetConstraint, DeviceReservationAutoRenew>()
97 Записывает в Platforms значение Gauntlet.Globals.Params.ParseValues("Platforms", true)
98 Если Platforms.Count == 0
100   Выбрасывает исключение — throw new AutomationException("One or more values for -Platforms= needs to be specified");
103 Если !Uri.TryCreate(Gauntlet.Globals.Params.ParseValue("DeviceServiceURL", string.Empty), UriKind.Absolute, out DeviceServiceURL)
105   Выбрасывает исключение — throw new AutomationException("-DeviceServiceURL= needs to be specified and valid");
108 Записывает в PoolID значение Gauntlet.Globals.Params.ParseValue("PoolID", PoolID)
```

<a id="sym-6583"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 111 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 111–166

```
114 Перебор — foreach (string PlatformString in Platforms)
116   Объявляет — UnrealTargetPlatform Platform = UnrealTargetPlatform.Parse(PlatformString);
119   Объявляет — string Name = PlatformString + "-TestDevice-Name";
120   Объявляет — UnrealDeviceTargetConstraint NameConstraint = new UnrealDeviceTargetConstraint(Platform, DeviceName: Name);
123   Объявляет — Reservation.Tags Tags = new Reservation.Tags();
124   Вызывает Tags.AddTag("Required Tag", Reservation.Tags.Type.Required)
126   Объявляет — UnrealDeviceTargetConstraint TagConstraint = new UnrealDeviceTargetConstraint(Platform, Tags: Tags);
129   Объявляет — UnrealDeviceTargetConstraint PlatformConstraint = new UnrealDeviceTargetConstraint(Platform);
131   Вызывает ConstraintMap[TestConstraintType.Name].Add(NameConstraint)
132   Вызывает ConstraintMap[TestConstraintType.Tag].Add(TagConstraint)
133   Вызывает ConstraintMap[TestConstraintType.Platform].Add(PlatformConstraint)
134   Вызывает Constraints.AddRange([NameConstraint, TagConstraint, PlatformConstraint])
138 Перебор — foreach (UnrealDeviceTargetConstraint Constraint in Constraints)
140   Объявляет — string[] FormattedConstraint = [Constraint.FormatWithIdentifier()];
142   Объявляет — DeviceReservationAutoRenew NewReservation = new DeviceReservationAutoRenew( DeviceServiceURL.ToString(), Reservation.Create(DeviceServiceURL, FormattedConstraint, TimeSpan.FromMinutes(5), 5, PoolID, Constraint.DeviceName, Constraint.Tags));
146   Вызывает Reservations.Add(NewReservation)
147   Вызывает ReservationMap.Add(Constraint, NewReservation)
151 Объявляет — Dictionary<UnrealDeviceTargetConstraint, string> FailedNames = AssertReservedDeviceStatus(TestConstraintType.Name);
152 Объявляет — Dictionary<UnrealDeviceTargetConstraint, string> FailedTags = AssertReservedDeviceStatus(TestConstraintType.Tag);
153 Объявляет — Dictionary<UnrealDeviceTargetConstraint, string> FailedPlatforms = AssertReservedDeviceStatus(TestConstraintType.Platform);
155 Объявляет — bool bAnyFailures = FailedNames.Any() || FailedTags.Any() || FailedPlatforms.Any();
156 Если bAnyFailures
158   Вызывает LogFailures(TestConstraintType.Name, FailedNames)
159   Вызывает LogFailures(TestConstraintType.Tag, FailedTags)
160   Вызывает LogFailures(TestConstraintType.Platform, FailedPlatforms)
163 Записывает в TargetTime значение DateTime.Now + TimeSpan.FromMinutes(1)
165 Возвращает !bAnyFailures && base.StartTest(Pass, NumPasses)
```

<a id="sym-6584"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 168 · method

```
TickTest()
```

AST · строки 168–187

```
170 Если !HasMarkedProblems
172   Записывает в HasMarkedProblems значение true
175   Перебор — foreach (UnrealDeviceTargetConstraint PlatformConstraint in ConstraintMap[TestConstraintType.Platform])
177     Объявляет — Device Device = ReservationMap[PlatformConstraint].Devices[0];
178     Вызывает Reservation.ReportDeviceError(DeviceServiceURL.ToString(), Device.Name, "Marking device as problem for self test")
179     Вызывает ReservationMap[PlatformConstraint].Dispose()
183 Если DateTime.Now > TargetTime
185   Вызывает MarkComplete()
```

<a id="sym-6585"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 189 · method

```
StopTest(StopReason InReason)
```

AST · строки 189–200

```
191 Перебор — foreach (DeviceReservationAutoRenew Entry in Reservations)
193   Вызывает Entry.Dispose()
196 Вызывает Reservations.Clear()
197 Вызывает ReservationMap.Clear()
199 Вызывает base.StopTest(InReason)
```

<a id="sym-6586"></a>

## AssertReservedDeviceStatus

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 202 · method

```
AssertReservedDeviceStatus(TestConstraintType Type)
```

AST · строки 202–286

```
204 Объявляет — Dictionary<UnrealDeviceTargetConstraint, string> FailedReservations = new Dictionary<UnrealDeviceTargetConstraint, string>();
206 Перебор — foreach (UnrealDeviceTargetConstraint Constraint in ConstraintMap[Type])
208   Объявляет — DeviceReservationAutoRenew Reservation = ReservationMap[Constraint];
210   Если Reservation.Devices.Count == 0
212     Вызывает FailedReservations.Add(Constraint, "No devices were reserved")
213     Переходит к следующей итерации — continue;
216   Если Reservation.Devices.Count > 1
218     Вызывает FailedReservations.Add(Constraint, "More than one device was reserved")
219     Переходит к следующей итерации — continue;
222   Объявляет — Device Device = Reservation.Devices[0];
223   Объявляет — DeviceDefinition DeviceDefinition = new DeviceDefinition() { Address = Device.IPOrHostName, Name = Device.Name, Platform = UnrealTargetPlatform.Parse(UnrealTargetPlatform.GetValidPlatformNames().FirstOrDefault(Entry => Entry == Device.Type.Replace("-DevKit", "", StringComparison.OrdinalIgnoreCase))), DeviceData = Device.DeviceData, Model = Device.Model, Tags = Device.Tags };
233   Если !Constraint.Check(DeviceDefinition)
235     Вызывает Log.Error("{Constraint} failed check", Constraint.ToString())
238   Выбор ветви — switch (Type)
239     Операция — { case TestConstraintType.Name: string ExpectedDeviceName = Constraint.Platform.ToString() + "-TestDevice-Name"; string ActualDeviceName = DeviceDefinition.Name; if (!ActualDeviceName.Equals(ExpectedDeviceName, StringComparison.OrdinalIgnoreCase)) { FailedReservations.Add(Constraint, $"Device name mismatch. Expected : {ExpectedDeviceName} | Actual: {ActualDeviceName}"); continue; } break; case TestConstraintType.Tag: string ExpectedDeviceTags = "Required Tag"; if (DeviceDefinition.Tags == null || DeviceDefinition.Tags.Count == 0) { string ActualTags = DeviceDefinition.Tags == null ? "<Null>" : "<Empty>"; FailedReservations.Add(Constraint, $"Device missing tags. Expected : {ExpectedDeviceTags} | Actual: {ActualTags}"); continue; } if (DeviceDefinition.Tags.Count > 1) { FailedReservations.Add(Constraint, $"Device unexpected tags. Expected : {ExpectedDeviceTags} | Actual: {string.Join(", ", DeviceDefinition.Tags)}"); continue; } string ActualDeviceTags = DeviceDefinition.Tags[0]; if (!ActualDeviceTags.Equals(ExpectedDeviceTags, StringComparison.OrdinalIgnoreCase)) { FailedReservations.Add(Constraint, $"Device tag mismatch. Expected : {ExpectedDeviceTags} | Actual {ActualDeviceTags}"); continue; } break; case TestConstraintType.Platform: UnrealTargetPlatform ExpectedPlatform = Constraint.Platform!.Value; UnrealTargetPlatform ActualPlatform = DeviceDefinition.Platform!.Value; if (ExpectedPlatform != ActualPlatform) { FailedReservations.Add(Constraint, $"Platform mismatch. Expected : {ExpectedPlatform} | Actual {ActualPlatform}"); continue; } break; }
285 Возвращает FailedReservations
```

<a id="sym-6587"></a>

## LogFailures

Source/Programs/AutomationTool/Gauntlet/SelfTest/Devices/Gauntlet.SelfTest.TestTargetDevice.cs, строка 288 · method

```
LogFailures(TestConstraintType Type, Dictionary<UnrealDeviceTargetConstraint, string> Failures)
```

AST · строки 288–301

```
290 Если !Failures.Any()
292   Завершает вызов без значения
295 Объявляет — string Error = $"{Type} Failures ({Failures.Count})";
296 Перебор — foreach (var Failure in Failures)
298   Обновляет Error операцией += с $"\n\t{Failure.Key.ToString()} | {Failure.Value}"
300 Вызывает Log.Error(Error)
```

<a id="sym-6588"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.CreateGif.cs, строка 15 · method

```
TickTest()
```

AST · строки 15–29

```
17 Объявляет — string ImagePath = Path.Combine(Environment.CurrentDirectory, @"Engine\Source\Programs\AutomationTool\Gauntlet\SelfTest\TestData\GifTest");
19 Объявляет — string OutPath = Path.Combine(Path.GetTempPath(), "Test.gif");
21 Объявляет — bool Success = Utils.Image.SaveImagesAsGif(ImagePath, OutPath);
23 Если Success
25   Вызывает File.Delete(OutPath)
28 Вызывает MarkComplete(Success ? TestResult.Passed : TestResult.Failed)
```

<a id="sym-6589"></a>

## SetNewStage

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 64 · method

```
SetNewStage(TestStages NewStage)
```

AST · строки 64–83

```
66 Вызывает Log.Info(" >> Executing {Stage}", NewStage.ToString())
68 Объявляет — int CurrentValue = (int)CurrentStage;
69 Объявляет — int NewValue = (int)NewStage;
71 Если NewValue <= CurrentValue
73   Выбрасывает исключение — throw new TestException("New state {0} is <= current state {1}", NewStage, CurrentStage);
76 Объявляет — int Delta = NewValue - CurrentValue;
77 Если Delta > 1
79   Выбрасывает исключение — throw new TestException("New state {0} is {1} steps more than the current state {2}", NewStage, Delta, CurrentStage);
82 Записывает в CurrentStage значение NewStage
```

<a id="sym-6590"></a>

## GetTestResult

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 85 · method

```
GetTestResult()
```

AST · строки 85–95

```
90 Если CurrentStage != TestStages.GetResult
92   Вызывает SetNewStage(TestStages.GetResult)
94 Возвращает TestResult.Passed
```

<a id="sym-6591"></a>

## SetTestResult

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 100 · method

```
SetTestResult(TestResult testResult)
```

AST · строки 100–103

```
102 Вызывает SetNewStage(TestStages.SetFinalResult)
```

<a id="sym-6592"></a>

## GetTestSummary

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 105 · method

```
GetTestSummary()
```

AST · строки 105–109

```
107 Вызывает SetNewStage(TestStages.Summary)
108 Возвращает "Summary"
```

<a id="sym-6593"></a>

## AddTestEvent

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 111 · method

```
AddTestEvent(UnrealTestEvent InEvent)
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-6594"></a>

## GetTestStatus

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 116 · method

```
GetTestStatus()
```

AST · строки 116–120

```
118 Вызывает SetNewStage(TestStages.Status)
119 Возвращает Completed ? TestStatus.Complete : TestStatus.InProgress
```

<a id="sym-6595"></a>

## GetWarnings

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 132 · method

```
GetWarnings()
```

AST · строки 132–135

```
134 Возвращает new string[0]
```

<a id="sym-6596"></a>

## GetErrors

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 141 · method

```
GetErrors()
```

AST · строки 141–144

```
143 Возвращает new string[0]
```

<a id="sym-6597"></a>

## IsReadyToStart

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 146 · method

```
IsReadyToStart()
```

AST · строки 146–150

```
148 Вызывает SetNewStage(TestStages.IsTestReady)
149 Возвращает true
```

<a id="sym-6598"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 152 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 152–156

```
154 Вызывает SetNewStage(TestStages.StartTest)
155 Возвращает true
```

<a id="sym-6599"></a>

## SetCancellationReason

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 158 · method

```
SetCancellationReason(string Reason)
```

AST · строки 158–160

```
159 Пустое тело функции.
```

<a id="sym-6600"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 162 · method

```
StopTest(StopReason InReason)
```

AST · строки 162–165

```
164 Вызывает SetNewStage(TestStages.StopTest)
```

<a id="sym-6601"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 167 · method

```
TickTest()
```

AST · строки 167–171

```
169 Вызывает SetNewStage(TestStages.TickTest)
170 Записывает в Completed значение true
```

<a id="sym-6602"></a>

## RestartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 173 · method

```
RestartTest()
```

AST · строки 173–176

```
175 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-6603"></a>

## SetContext

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 178 · method

```
SetContext(ITestContext InContext)
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-6604"></a>

## GetRunLocalCommand

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 182 · method

```
GetRunLocalCommand(string LaunchingBuildCommand)
```

AST · строки 182–187

```
184 Объявляет — string CommandToRunLocally = string.Format("RunUAT {0} -Test={1} ", LaunchingBuildCommand, GetType());
186 Возвращает CommandToRunLocally
```

<a id="sym-6605"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 189 · method

```
CleanupTest()
```

AST · строки 189–192

```
191 Вызывает SetNewStage(TestStages.CleanupTest)
```

<a id="sym-6606"></a>

## DisplayCommandlineHelp

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.OrderOfOpsTest.cs, строка 197 · method

```
DisplayCommandlineHelp()
```

AST · строки 197–200

```
198 Пустое тело функции.
```

<a id="sym-6607"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.TestAutoParam.cs, строка 60 · method

```
TickTest()
```

AST · строки 60–102

```
62 Объявляет — TestAutoParamOptions Options = new TestAutoParamOptions();
65 Вызывает AutoParam.ApplyDefaults(Options)
67 Вызывает CheckResult(Options.StringParam == "StringDefault", "Parsing StringParam failed")
68 Вызывает CheckResult(Options.StringProperty == "StringDefault", "Parsing StringProperty failed")
69 Вызывает CheckResult(Options.InternalName == "InternalDefault", "Parsing InternalName failed")
70 Вызывает CheckResult(Options.IntParam == 42, "Parsing IntParam failed")
71 Вызывает CheckResult(Options.FloatParam == 1.0f, "Parsing FloatParam failed")
72 Вызывает CheckResult(Options.BoolParam == false, "Parsing BoolParam failed")
73 Вызывает CheckResult(Options.BoolParam == false, "Parsing BoolParam failed")
74 Вызывает CheckResult(Options.SubParams.SubInt == 1, "Parsing SubParams failed")
75 Вызывает CheckResult(Options.EnumParam == TestAutoParamEnum.FirstType, "Parsing EnumParam failed")
80 Записывает в Options.UnspecifiedFloatParam значение 99
82 Объявляет — string Params = "-stringparam=NewString -externalname=ExternalValue -intparam=84 -floatparam=2.0 -boolparam -subint=2 -enumparam=SecondType";
83 Вызывает AutoParam.ApplyParams(Options, Params.Split('-').Select(S => S.Trim()).ToArray())
85 Вызывает CheckResult(Options.StringParam == "NewString", "Parsing StringParam failed")
86 Вызывает CheckResult(Options.StringProperty == "NewString", "Parsing StringProperty failed")
87 Вызывает CheckResult(Options.InternalName == "ExternalValue", "Parsing InternalName failed")
88 Вызывает CheckResult(Options.IntParam == 84, "Parsing IntParam failed")
89 Вызывает CheckResult(Options.FloatParam == 2.0f, "Parsing FloatParam failed")
90 Вызывает CheckResult(Options.BoolParam == true, "Parsing BoolParam failed")
91 Вызывает CheckResult(Options.SubParams.SubInt == 2, "Parsing SubParams failed")
92 Вызывает CheckResult(Options.UnspecifiedFloatParam == 99, "Parsing UnspecifiedFloatParam failed")
93 Вызывает CheckResult(Options.EnumParam == TestAutoParamEnum.SecondType, "Parsing EnumParam failed")
96 Записывает в Params значение "-OtherExternalName=SecondName"
97 Вызывает AutoParam.ApplyParams(Options, new string[] { "OtherExternalName=SecondName" })
99 Вызывает CheckResult(Options.InternalName == "SecondName", "Parsing InternalName failed")
101 Вызывает MarkComplete()
```

<a id="sym-6608"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Framework/Gauntlet.SelfTest.TestParsing.cs, строка 15 · method

```
TickTest()
```

AST · строки 15–94

```
18 Объявляет — Params MultiArgs1 = new Params(new[] { "foo=one", "foo=two" });
19 Объявляет — List<string> MultiArgs1Result = MultiArgs1.ParseValues("foo");
20 Вызывает CheckResult(MultiArgs1Result.Count == 2, "Incorrect result count")
21 Вызывает CheckResult(MultiArgs1Result[0] == "one" && MultiArgs1Result[1] == "two", "Incorrect result count")
24 Объявляет — Params MultiArgs2 = new Params(new[] { "foo=one,two" });
25 Объявляет — List<string> MultiArgs2Result = MultiArgs2.ParseValues("foo", true);
26 Вызывает CheckResult(MultiArgs2Result.Count == 2, "Incorrect result count")
27 Вызывает CheckResult(MultiArgs2Result[0] == "one" && MultiArgs2Result[1] == "two", "Incorrect result count")
30 Объявляет — Params MultiArgs3 = new Params(new[] { "foo=one, two" });
31 Объявляет — List<string> MultiArgs3Result = MultiArgs3.ParseValues("foo",true);
32 Вызывает CheckResult(MultiArgs3Result.Count == 2, "Incorrect result count")
33 Вызывает CheckResult(MultiArgs3Result[0] == "one" && MultiArgs3Result[1] == "two", "Incorrect result count")
36 Объявляет — Params MultiArgs4 = new Params(new[] { "foo=one", "foo=two", "foo=three" });
37 Объявляет — List<string> MultiDefaultResult4 = ["four", "five"];
38 Объявляет — List<string> MultiArgs4Result = MultiArgs4.ParseValues("dummy", Default: MultiDefaultResult4);
39 Вызывает CheckResult(MultiArgs4Result.Count == 2, "Incorrect result count")
40 Вызывает CheckResult(MultiArgs4Result[0] == "four" && MultiArgs4Result[1] == "five", "Incorrect result count")
43 Объявляет — Params MultiArgs5 = new Params(new[] { "foo=one" });
44 Объявляет — List<string> MultiArgs5Result = MultiArgs5.ParseValues("dummy");
45 Вызывает CheckResult(MultiArgs5Result != null, "Result is NULL")
46 Вызывает CheckResult(MultiArgs5Result.Count == 0, "Incorrect result count")
50 Объявляет — string TestCase1 = "Test1, Test2";
51 Объявляет — var Results1 = ArgumentWithParams.CreateFromString(TestCase1);
53 Вызывает CheckResult(Results1.Count == 2, "Incorrect result count")
54 Вызывает CheckResult(Results1[0].Argument == "Test1", "Incorrect Test Result")
55 Вызывает CheckResult(Results1[0].AllArguments.Length == 0, "Incorrect Test Result")
56 Вызывает CheckResult(Results1[1].Argument == "Test2", "Incorrect Test Result")
57 Вызывает CheckResult(Results1[1].AllArguments.Length == 0, "Incorrect Test Result")
61 Объявляет — string TestCase2 = "Test1,Test2(p1,p2=foo)";
63 Объявляет — var Results2 = ArgumentWithParams.CreateFromString(TestCase2);
65 Вызывает CheckResult(Results2.Count == 2, "Incorrect result count")
66 Вызывает CheckResult(Results2[0].Argument == "Test1", "Incorrect Test Result")
67 Вызывает CheckResult(Results2[0].AllArguments.Length == 0, "Incorrect Test Result")
69 Вызывает CheckResult(Results2[1].Argument == "Test2", "Incorrect Test Result")
70 Вызывает CheckResult(Results2[1].AllArguments.Length==2, "Failed to parse correct param count")
71 Вызывает CheckResult(Results2[1].ParseParam("p1"), "Failed to parse p1 from params")
72 Вызывает CheckResult(Results2[1].ParseValue("p2", null)=="foo", "Failed to parse p2 from params")
76 Объявляет — string TestCase3 = "Test3(p1,p2=foo bar,p3)";
78 Объявляет — var Results3 = ArgumentWithParams.CreateFromString(TestCase3);
80 Вызывает CheckResult(Results3.Count == 1, "Incorrect result count")
81 Вызывает CheckResult(Results3[0].Argument == "Test3", "Incorrect Test Result")
83 Вызывает CheckResult(Results3[0].AllArguments.Length == 3, "Failed to parse correct param count")
84 Вызывает CheckResult(Results3[0].ParseParam("p1"), "Failed to parse p1 from params")
85 Вызывает CheckResult(Results3[0].ParseValue("p2", null) == "foo bar", "Failed to parse p2 from params")
86 Вызывает CheckResult(Results3[0].ParseParam("p3"), "Failed to parse p3 from params")
93 Вызывает MarkComplete()
```

<a id="sym-6609"></a>

## GetTestResult

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 50 · method

```
GetTestResult()
```

AST · строки 50–53

```
52 Возвращает InnerResult
```

<a id="sym-6610"></a>

## SetTestResult

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 58 · method

```
SetTestResult(TestResult testResult)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-6611"></a>

## GetTestStatus

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 62 · method

```
GetTestStatus()
```

AST · строки 62–65

```
64 Возвращает InnerStatus
```

<a id="sym-6612"></a>

## GetTestSummary

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 67 · method

```
GetTestSummary()
```

AST · строки 67–70

```
69 Возвращает string.Format("{0} {1}", Name, GetTestResult())
```

<a id="sym-6613"></a>

## GetWarnings

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 76 · method

```
GetWarnings()
```

AST · строки 76–79

```
78 Возвращает new string[0]
```

<a id="sym-6614"></a>

## GetErrors

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 85 · method

```
GetErrors()
```

AST · строки 85–88

```
87 Возвращает new string[0]
```

<a id="sym-6615"></a>

## GetRunLocalCommand

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 90 · method

```
GetRunLocalCommand(string LaunchingBuildCommand)
```

AST · строки 90–95

```
92 Объявляет — string CommandToRunLocally = string.Format("RunUAT {0} -Test={1} ", LaunchingBuildCommand, GetType());
94 Возвращает CommandToRunLocally
```

<a id="sym-6616"></a>

## GetSubTests

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 97 · method

```
GetSubTests()
```

AST · строки 97–100

```
99 Возвращает new ITestNode[0]
```

<a id="sym-6617"></a>

## RestartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 102 · method

```
RestartTest()
```

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-6618"></a>

## SetContext

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 107 · method

```
SetContext(ITestContext InContext)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-6619"></a>

## IsReadyToStart

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 114 · method

```
IsReadyToStart()
```

AST · строки 114–117

```
116 Возвращает true
```

<a id="sym-6620"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 119 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 119–123

```
121 Записывает в InnerStatus значение TestStatus.InProgress
122 Возвращает true
```

<a id="sym-6621"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 124 · method

```
CleanupTest()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-6622"></a>

## SetCancellationReason

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 128 · method

```
SetCancellationReason(string Reason)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-6623"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 132 · method

```
StopTest(StopReason InReason)
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-6624"></a>

## AddTestEvent

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 136 · method

```
AddTestEvent(UnrealTestEvent InEvent)
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-6625"></a>

## BaseTestNode

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 141 · method

```
BaseTestNode()
```

Границы Ctags · строки 141–144

```
143 Записывает в TestFailures значение new List<string>()
```

<a id="sym-6626"></a>

## CheckResult

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 146 · method

```
CheckResult(bool Result, string Format, params object[] Args)
```

AST · строки 146–164

```
149 Если Result == false
151   Объявляет — StackTrace Stack = new StackTrace();
152   Объявляет — StackFrame StackFrame = Stack.GetFrame(1);
153   Объявляет — string TestClass = GetType().Name;
155   Объявляет — string UserMessage = string.Format(Format, Args);
157   Объявляет — string Msg = string.Format("Test Failure: {0}::{1} {2}", TestClass, StackFrame.GetMethod().Name, UserMessage);
158   Вызывает TestFailures.Add(Msg)
159   Вызывает Log.Error(Msg)
161 Вызывает Trace.Assert(Result)
163 Возвращает Result
```

<a id="sym-6627"></a>

## MarkComplete

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 166 · method

```
MarkComplete(TestResult InResult)
```

AST · строки 166–170

```
168 Записывает в InnerResult значение InResult
169 Записывает в InnerStatus значение TestStatus.Complete
```

<a id="sym-6628"></a>

## MarkComplete

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 172 · method

```
MarkComplete()
```

AST · строки 172–175

```
174 Вызывает MarkComplete(TestFailures.Count == 0 ? TestResult.Passed : TestResult.Failed)
```

<a id="sym-6629"></a>

## DisplayCommandlineHelp

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 180 · method

```
DisplayCommandlineHelp()
```

AST · строки 180–183

```
181 Пустое тело функции.
```

<a id="sym-6630"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.BaseNode.cs, строка 186 · method

```
TickTest()
```

Явное объявление · строки 186–186

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6631"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.Blank.cs, строка 17 · method

```
TickTest()
```

AST · строки 17–21

```
20 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6632"></a>

## Globals

Source/Programs/AutomationTool/Gauntlet/SelfTest/Gauntlet.SelfTest.Globals.cs, строка 15 · method

```
Globals()
```

Границы Ctags · строки 15–18

```
17 Записывает в DeviceDevkitName значение "AndrewGNeo"
```

<a id="sym-6633"></a>

## Execute

Source/Programs/AutomationTool/Gauntlet/SelfTest/TestGauntlet.cs, строка 26 · method

```
Execute()
```

AST · строки 26–66

```
28 Вызывает AutoParam.ApplyParamsAndDefaults(this, Environment.GetCommandLineArgs())
30 Если Verbose
32   Записывает в Gauntlet.Log.Level значение Gauntlet.LogLevel.Verbose
35 Объявляет — IEnumerable<string> TestList = new string[0];
38 Если Group.Length > 0
41   Записывает в TestList значение Utils.TestConstructor.GetTestNamesByGroup<ITestNode>(Group, new[] { "Gauntlet.SelfTest" })
43 Иначе
43   Если Tests.Length > 0
46     Записывает в TestList значение Tests.Split(',').Select(S => S.Trim())
49   Иначе
51     Записывает в TestList значение Utils.TestConstructor.GetTestNamesByGroup<ITestNode>(null, new[] { "Gauntlet.SelfTest" })
55 Объявляет — IEnumerable<ITestNode> Nodes = Utils.TestConstructor.ConstructTests<ITestNode, string[]>(TestList, null, new[] { "Gauntlet.SelfTest" });
58 Объявляет — var Executor = new TestExecutor(ToString());
60 Объявляет — TestExecutorOptions Options = new TestExecutorOptions();
61 Вызывает AutoParam.ApplyParamsAndDefaults(Options, this.Params)
63 Объявляет — bool AllTestsPassed = Executor.ExecuteTests(Options, Nodes);
65 Возвращает AllTestsPassed ? ExitCode.Success : ExitCode.Error_TestFailure
```

<a id="sym-6634"></a>

## GetFileContents

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 21 · method

```
GetFileContents(string FileName)
```

AST · строки 21–31

```
23 Объявляет — string FilePath = Path.Combine(BaseDataPath, FileName);
25 Если File.Exists(FilePath) == false
27   Выбрасывает исключение — throw new TestException("Missing data file {0}", FilePath);
30 Возвращает File.ReadAllText(FilePath)
```

<a id="sym-6635"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 33 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-6636"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 38 · method

```
TickTest()
```

AST · строки 38–41

```
40 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6637"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 48 · method

```
TickTest()
```

AST · строки 48–67

```
50 Объявляет — HashSet<string> Platforms = new HashSet<string>();
51 Вызывает Platforms.Add("Win64")
52 Вызывает Platforms.Add(Gauntlet.Globals.Params.ParseValue("Platform", "Win64"))
53 Перебор — foreach (var Platform in Platforms)
55   Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
57   Объявляет — int ExitCode = 2;
58   Вызывает Parser.GetTestExitCode(out ExitCode)
60   Если ExitCode != 0
62     Выбрасывает исключение — throw new TestException("LogParser did not find succesful exit for {0}", Platform);
66 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6638"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 74 · method

```
TickTest()
```

AST · строки 74–99

```
76 Объявляет — HashSet<string> Platforms = new HashSet<string>();
77 Вызывает Platforms.Add("Win64")
78 Вызывает Platforms.Add(Gauntlet.Globals.Params.ParseValue("Platform", "Win64"))
79 Перебор — foreach (var Platform in Platforms)
81   Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
83   Объявляет — var Ensures = Parser.GetEnsures();
85   Если !Ensures.Any()
87     Выбрасывает исключение — throw new TestException("LogParser failed to find ensure for {0}", Platform);
90   Объявляет — var Ensure = Ensures.First();
92   Если string.IsNullOrEmpty(Ensure.Message) || Ensure.Callstack.Length < 8
94     Выбрасывает исключение — throw new TestException("LogParser failed to find ensure details for {0}", Platform);
98 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6639"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 105 · method

```
TickTest()
```

AST · строки 105–127

```
107 Объявляет — HashSet<string> Platforms = new HashSet<string>();
108 Вызывает Platforms.Add("Win64")
109 Вызывает Platforms.Add("Linux")
110 Вызывает Platforms.Add(Gauntlet.Globals.Params.ParseValue("Platform", "Win64"))
111 Перебор — foreach (var Platform in Platforms)
113   Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}Assert.txt"));
115   Объявляет — UnrealLog.CallstackMessage FatalError = Parser.GetFatalError();
117   Если FatalError == null || FatalError.Callstack.Length < 8 || string.IsNullOrEmpty(FatalError.Message) || !FatalError.Message.Contains("Assert", StringComparison.OrdinalIgnoreCase)
122     Выбрасывает исключение — throw new TestException("LogParser returned incorrect assert info for {0}", Platform);
126 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6640"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 133 · method

```
TickTest()
```

AST · строки 133–156

```
135 Объявляет — HashSet<string> Platforms = new HashSet<string>();
136 Вызывает Platforms.Add("Win64")
137 Вызывает Platforms.Add("Linux")
138 Вызывает Platforms.Add(Gauntlet.Globals.Params.ParseValue("Platform", "Win64"))
139 Перебор — foreach (var Platform in Platforms)
141   Объявляет — CircularLogBuffer Buffer = ProcessUtils.CreateLogBuffer().Feed(GetFileContents($"{Platform}Assert.txt"));
142   Объявляет — UnrealLogParser Parser = new UnrealLogParser(Buffer.GetReader());
144   Объявляет — UnrealLog.CallstackMessage FatalError = Parser.GetFatalError();
146   Если FatalError == null || FatalError.Callstack.Length < 8 || string.IsNullOrEmpty(FatalError.Message) || !FatalError.Message.Contains("Assert", StringComparison.OrdinalIgnoreCase)
151     Выбрасывает исключение — throw new TestException("LogParser returned incorrect assert info for {0}", Platform);
155 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6641"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 166 · method

```
TickTest()
```

AST · строки 166–195

```
168 Объявляет — HashSet<string> Platforms = new HashSet<string>();
169 Вызывает Platforms.Add("Win64")
170 Вызывает Platforms.Add("Linux")
171 Вызывает Platforms.Add(Gauntlet.Globals.Params.ParseValue("Platform", "Win64"))
172 Перебор — foreach (var Platform in Platforms)
174   Вызывает Log.Info("Processing log: {Path}", Platform + "FatalError" + ".txt")
175   Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents(Platform + "FatalError" + ".txt"));
177   Объявляет — UnrealLog.CallstackMessage FatalError = Parser.GetFatalError();
179   Если FatalError == null || FatalError.Callstack.Length == 0 || string.IsNullOrEmpty(FatalError.Message)
181     Выбрасывает исключение — throw new TestException("LogParser returned incorrect assert info for {0}", Platform);
184   Иначе
185     Объявляет — int IncompleteCallstackLineCount = FatalError.Callstack.Where(L => L.Length <= IncompleteLineLength).Count();
186     Если IncompleteCallstackLineCount > 0
188       Объявляет — string Lines = string.Join("\n", FatalError.Callstack.Where(L => L.Length <= IncompleteLineLength));
189       Выбрасывает исключение — throw new TestException("LogParser returned some incomplete callstack lines for {0}:\n{1}", Platform, Lines);
194 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6642"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 204 · method

```
TickTest()
```

AST · строки 204–218

```
206 Объявляет — string Platform = Gauntlet.Globals.Params.ParseValue("Platform", "Win64");
207 Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
210 Объявляет — bool HadExit = Parser.HasRequestExit();
212 Если HadExit == false
214   Выбрасывает исключение — throw new TestException("LogParser returned incorrect RequestExit");
217 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6643"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 227 · method

```
TickTest()
```

AST · строки 227–241

```
229 Объявляет — string Platform = Gauntlet.Globals.Params.ParseValue("Platform", "Win64");
230 Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
233 Объявляет — IEnumerable<string> Lines = Parser.GetLogChannel("AutomationController");
235 Если !Lines.Any()
237   Выбрасывает исключение — throw new TestException("LogParser did not find any AutomationController channel message");
240 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6644"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 250 · method

```
TickTest()
```

AST · строки 250–264

```
252 Объявляет — string Platform = Gauntlet.Globals.Params.ParseValue("Platform", "Win64");
253 Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
256 Объявляет — IEnumerable<string> WarningLines = Parser.GetWarnings();
258 Если !WarningLines.Any()
260   Выбрасывает исключение — throw new TestException("LogParser did not find any warning");
263 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6645"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.LogParserTest.cs, строка 271 · method

```
TickTest()
```

AST · строки 271–285

```
273 Объявляет — string Platform = Gauntlet.Globals.Params.ParseValue("Platform", "Win64");
274 Объявляет — UnrealLogParser Parser = new UnrealLogParser(GetFileContents($"{Platform}NormalExit.txt"));
277 Объявляет — IEnumerable<string> ErrorLines = Parser.GetErrors();
279 Если !ErrorLines.Any()
281   Выбрасывает исключение — throw new TestException("LogParser did not find any error");
284 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6646"></a>

## TestUnrealBase

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBase.cs, строка 69 · method

```
TestUnrealBase()
```

Границы Ctags · строки 69–118

```
71 Записывает в ProjectName значение Gauntlet.Globals.Params.ParseValue("Project", "EngineTest")
72 Объявляет — string ConfigurationString = Gauntlet.Globals.Params.ParseValue("Configuration", "Development");
73 Записывает в BuildPath значение Gauntlet.Globals.Params.ParseValue("Build", null)
74 Записывает в DevkitName значение Gauntlet.Globals.Params.ParseValue("Device", "Default")
75 Записывает в UnrealPath значение Unreal.RootDirectory
76 Записывает в UsesSharedBuildType значение false
78 Если File.Exists(ProjectName)
80   Записывает в ProjectFile значение new FileReference(ProjectName)
81   Записывает в ProjectName значение ProjectFile.GetFileNameWithoutExtension()
84 Иначе
85   Если !string.IsNullOrEmpty(ProjectName)
87     Записывает в ProjectFile значение ProjectUtils.FindProjectFileFromName(ProjectName)
89     Если ProjectFile == null
91       Выбрасывает исключение — throw new AutomationException("Could not find project file for {0}", ProjectName);
93     Записывает в ProjectName значение ProjectFile.GetFileNameWithoutExtension()
97 Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64
99   Объявляет — IEnumerable<UnrealTargetPlatform> SupportedDevices = Gauntlet.Utils.InterfaceHelpers.FindImplementations<IDeviceBuildSupport>().Select(D => D.GetPlatform() ?? UnrealTargetPlatform.Win64);
100   Записывает в SupportedClientPlatforms значение SupportedDevices.Append(UnrealTargetPlatform.Win64).Distinct().ToArray()
101   Записывает в SupportedServerPlatforms значение new[] { UnrealTargetPlatform.Win64, UnrealTargetPlatform.Linux }
104 Иначе
105   Записывает в SupportedClientPlatforms значение new[] { UnrealTargetPlatform.Mac }
106   Записывает в SupportedServerPlatforms значение new[] { UnrealTargetPlatform.Mac }
109 Записывает в SupportedConfigurations значение new[] { UnrealTargetConfiguration.Development, UnrealTargetConfiguration.Test }
111 Объявляет — object RequestedConfiguration;
112 Если !Enum.TryParse(typeof(UnrealTargetConfiguration), ConfigurationString, true, out RequestedConfiguration)
114   Объявляет — string AllKeys = string.Join(", ", SupportedConfigurations);
115   Выбрасывает исключение — throw new AutomationException(string.Format("Unknown Configuration '{0}', it must be one of the values: {1}.", ConfigurationString, AllKeys));
117 Записывает в Configuration значение (UnrealTargetConfiguration)RequestedConfiguration
```

<a id="sym-6647"></a>

## BuildData

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildParsing.cs, строка 32 · method

```
BuildData(string InProjectName, string InFilename, UnrealTargetConfiguration InConfiguration, UnrealTargetPlatform InPlatform, UnrealTargetRole InRole, bool InContentProject=false)
```

Границы Ctags · строки 32–40

```
34 Записывает в ProjectName значение InProjectName
35 Записывает в FileName значение InFilename
36 Записывает в ExpectedConfiguration значение InConfiguration
37 Записывает в ExpectedPlatform значение InPlatform
38 Записывает в ExpectedRole значение InRole
39 Записывает в ContentProject значение InContentProject
```

<a id="sym-6648"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildParsing.cs, строка 43 · method

```
TickTest()
```

AST · строки 43–85

```
46 Объявляет — BuildData[] TestData = { // Test a content project new BuildData("ElementalDemo", "UnrealGame.exe", UnrealTargetConfiguration.Development, UnrealTargetPlatform.Win64, UnrealTargetRole.Client, true ), new BuildData("ElementalDemo", "UnrealGame-Win64-Test.exe", UnrealTargetConfiguration.Test, UnrealTargetPlatform.Win64, UnrealTargetRole.Client, true ), new BuildData("ElementalDemo", "UnrealGame-Win64-Shipping.exe", UnrealTargetConfiguration.Shipping, UnrealTargetPlatform.Win64, UnrealTargetRole.Client, true ), // Test a regular monolithic project new BuildData("ActionRPG", "ActionRPG.exe", UnrealTargetConfiguration.Development, UnrealTargetPlatform.Win64, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Win64-Test.exe", UnrealTargetConfiguration.Test, UnrealTargetPlatform.Win64, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Win64-Shipping.exe", UnrealTargetConfiguration.Shipping, UnrealTargetPlatform.Win64, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG.app", UnrealTargetConfiguration.Development, UnrealTargetPlatform.Mac, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Mac-Test.app", UnrealTargetConfiguration.Test, UnrealTargetPlatform.Mac, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Mac-Shipping.app", UnrealTargetConfiguration.Shipping, UnrealTargetPlatform.Mac, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG.ipa", UnrealTargetConfiguration.Development, UnrealTargetPlatform.IOS, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-IOS-Test.ipa", UnrealTargetConfiguration.Test, UnrealTargetPlatform.IOS, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-IOS-Shipping.ipa", UnrealTargetConfiguration.Shipping, UnrealTargetPlatform.IOS, UnrealTargetRole.Client ), // Test Android where the name contains build data new BuildData("ActionRPG", "ActionRPG-arm64.apk", UnrealTargetConfiguration.Development, UnrealTargetPlatform.Android, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Android-Test-arm64.apk", UnrealTargetConfiguration.Test, UnrealTargetPlatform.Android, UnrealTargetRole.Client ), new BuildData("ActionRPG", "ActionRPG-Android-Shipping-arm64.apk", UnrealTargetConfiguration.Shipping, UnrealTargetPlatform.Android, UnrealTargetRole.Client ), };
70 Перебор — foreach (BuildData Data in TestData)
72   Объявляет — string Executable = Data.FileName;
74   Объявляет — var FoundConfig = UnrealHelpers.GetConfigurationFromExecutableName(Data.ProjectName, Data.FileName);
75   Объявляет — var FoundRole = UnrealHelpers.GetRoleFromExecutableName(Data.ProjectName, Data.FileName);
76   Объявляет — var CalculatedName = UnrealHelpers.GetExecutableName(Data.ProjectName, Data.ExpectedPlatform, Data.ExpectedConfiguration, Data.ExpectedRole, Path.GetExtension(Data.FileName));
78   Вызывает CheckResult(FoundConfig == Data.ExpectedConfiguration, "Parsed configuration was wrong for {0}. Detected {1}, Expected {2}", Data.FileName, FoundConfig, Data.ExpectedConfiguration)
79   Вызывает CheckResult(FoundRole == Data.ExpectedRole, "Parsed role was wrong for {0}. Detected {1}, Expected {2}", Data.FileName, FoundRole, Data.ExpectedRole)
80   Вызывает CheckResult(Data.ContentProject || CalculatedName.Equals(Data.FileName, StringComparison.OrdinalIgnoreCase), "Generated name from platform/config/was wrong. Calcualted {0}, Expected {1}", CalculatedName, Data.FileName)
84 Вызывает MarkComplete()
```

<a id="sym-6649"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildSource.cs, строка 31 · method

```
TickTest()
```

AST · строки 31–64

```
34 Объявляет — UnrealBuildSource BuildSource = new UnrealBuildSource(this.ProjectName, ProjectFile, this.UnrealPath, UsesSharedBuildType, BuildPath);
37 Вызывает CheckResult(BuildSource.GetBuildCount(BuildHostPlatform.Current.Platform, BuildFlags.None) > 0, "No Editor build found.")
40 Объявляет — UnrealSessionRole EditorRole = new UnrealSessionRole(UnrealTargetRole.Editor, BuildHostPlatform.Current.Platform, Configuration);
42 Вызывает EditorRole.CommandLineParams.AddRawCommandline(extra_arguments)
44 Объявляет — List<string> Reasons = new List<string>();
47 Объявляет — bool ContainsEditor = BuildSource.CanSupportRole(EditorRole, ref Reasons);
48 Вызывает CheckResult(ContainsEditor, "{0", string.Join(", ", Reasons))
51 Объявляет — UnrealAppConfig Config = BuildSource.CreateConfiguration(EditorRole, new UnrealSessionRole[] { });
52 Вызывает CheckResult(Config != null, "Build source did not return a config for {0}", EditorRole.ToString())
54 Вызывает ValidateEditorConfig(Config, BuildSource)
55 Вызывает ValidateEditorExtraArguments(Config, BuildSource)
58 Вызывает TestBuildSourceForEditorTypes(BuildSource)
61 Вызывает TestBuildSourceForMonolithics(BuildSource)
63 Вызывает MarkComplete()
```

<a id="sym-6650"></a>

## TestBuildSourceForEditorTypes

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildSource.cs, строка 70 · method

```
TestBuildSourceForEditorTypes(UnrealBuildSource BuildSource)
```

AST · строки 70–85

```
73 Перебор — foreach (var E in Enum.GetValues(typeof(UnrealTargetRole)).Cast<UnrealTargetRole>())
75   Если E.UsesEditor()
77     Объявляет — UnrealAppConfig Config = BuildSource.CreateConfiguration(new UnrealSessionRole(E, BuildHostPlatform.Current.Platform, UnrealTargetConfiguration.Development));
79     Вызывает CheckResult(Config != null, "Editor config for {0} returned null!", E)
80     Вызывает CheckResult(string.IsNullOrEmpty(Config.Name) == false, "No config name!")
82     Вызывает ValidateEditorConfig(Config, BuildSource)
```

<a id="sym-6651"></a>

## TestBuildSourceForMonolithics

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildSource.cs, строка 93 · method

```
TestBuildSourceForMonolithics(UnrealBuildSource BuildSource)
```

AST · строки 93–128

```
95 Объявляет — List<UnrealSessionRole> AllRoles = new List<UnrealSessionRole>();
98 Перебор — foreach (var Platform in SupportedClientPlatforms)
100   Перебор — foreach (var Config in SupportedConfigurations)
102     Вызывает AllRoles.Add(new UnrealSessionRole(UnrealTargetRole.Client, Platform, Config))
107 Перебор — foreach (var Platform in SupportedServerPlatforms)
109   Перебор — foreach (var Config in SupportedConfigurations)
111     Вызывает AllRoles.Add(new UnrealSessionRole(UnrealTargetRole.Server, Platform, Config))
116 Перебор — foreach (var Role in AllRoles)
118   Объявляет — List<string> Issues = new List<string>();
119   Объявляет — bool Result = BuildSource.CanSupportRole(Role, ref Issues);
120   Вызывает Issues.ForEach(S => Log.Error(S))
121   Вызывает CheckResult(Result, "Failed to get artifacts for {0}", Role)
124   Объявляет — UnrealAppConfig Config = BuildSource.CreateConfiguration(Role);
126   Вызывает CheckResult(Config != null, "Build source did not return a config for {0}", Role.ToString())
```

<a id="sym-6652"></a>

## ValidateEditorConfig

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildSource.cs, строка 135 · method

```
ValidateEditorConfig(UnrealAppConfig Config, UnrealBuildSource BuildSource)
```

AST · строки 135–155

```
137 Объявляет — string Args = Config.CommandLine.Trim().ToLower();
139 Вызывает CheckResult(Config.ProcessType.UsesEditor(), "Config does not use editor!")
142 Вызывает CheckResult(Args.Contains(BuildSource.ProjectName.ToLower()), "Editor-based config for {0} needs to include project name as first argument", Config.ProcessType)
145 Если Config.ProcessType.IsClient()
147   Вызывает CheckResult(Args.Contains("-game"), "Editor-based game needs to include -game")
151 Если Config.ProcessType.IsServer()
153   Вызывает CheckResult(Args.Contains("-server"), "Editor-based game needs to include -server")
```

<a id="sym-6653"></a>

## ValidateEditorExtraArguments

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealBuildSource.cs, строка 162 · method

```
ValidateEditorExtraArguments(UnrealAppConfig Config, UnrealBuildSource BuildSource)
```

AST · строки 162–169

```
164 Объявляет — string Args = Config.CommandLine.Trim().ToLower();
165 Перебор — foreach (var expected in extra_arguments.Split(" "))
167   Вызывает CheckResult(Args.Contains(expected), $"Argument {expected} not passed to Editor command line.")
```

<a id="sym-6654"></a>

## TestCase

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 27 · method

```
TestCase(UnrealTargetRole Role)
```

Границы Ctags · строки 27–33

```
29 Записывает в this.Role значение Role
30 Записывает в this.Install значение null
31 Записывает в this.Instance значение null
32 Записывает в this.bHasStarted значение false
```

<a id="sym-6655"></a>

## TestUnrealInstallAndRunBase

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 55 · method

```
TestUnrealInstallAndRunBase()
```

Границы Ctags · строки 55–60

```
57 Вызывает AutoParam.ApplyParamsAndDefaults(this, Gauntlet.Globals.Params.AllArguments)
58 Записывает в Options значение new UnrealTestConfiguration()
59 Записывает в TestCases значение new Queue<TestCase>()
```

<a id="sym-6656"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 62 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 62–96

```
65 Объявляет — IDeviceFactory Factory = Utils.InterfaceHelpers.FindImplementations<IDeviceFactory>() .Where(F => F.CanSupportPlatform(Platform)) .FirstOrDefault();
68 Записывает в TargetDevice значение (TTargetDevice)Factory.CreateDevice(DevkitName, GetCleanCacheDirectory())
71 Если !string.IsNullOrEmpty(TestCasesOverride)
73   Вызывает TestCases.Clear()
74   Объявляет — string[] Roles = TestCasesOverride.Split(',');
76   Перебор — foreach(string Role in Roles)
78     Если Enum.TryParse(Role, out UnrealTargetRole TargetRole)
80       Вызывает TestCases.Enqueue(new TestCase(TargetRole))
83     Иначе
84       Выбрасывает исключение — throw new AutomationException("Requested role override \"{0}\" could not be parsed into a TargetRole", Role);
88 Иначе
88   Если !TestCases.Any()
90     Выбрасывает исключение — throw new AutomationException("No test cases have been defined for this platform. Has the test been implemented?");
93 Записывает в CurrentTestCase значение TestCases.Dequeue()
95 Возвращает base.StartTest(Pass, NumPasses)
```

<a id="sym-6657"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 98 · method

```
TickTest()
```

AST · строки 98–138

```
100 Если !CurrentTestCase.bHasStarted
102   Если !SetupTestCase()
104     Вызывает Log.Error("Failed test case for Role {TargetRole} during Setup stage. Starting next test case.", CurrentTestCase.Role)
105     Вызывает StartNextTestCase()
109   Записывает в CurrentTestCase.Instance значение CurrentTestCase.Install.Run()
110   Записывает в CurrentTestCase.bHasStarted значение true
111   Записывает в AppStartTime значение DateTime.Now
112   Завершает вызов без значения
116 Если (DateTime.Now - AppStartTime).TotalSeconds < 60
118   Завершает вызов без значения
122 Если CurrentTestCase.Instance.HasExited
124   Вызывает CheckResult(false, "Failed test case for {0} during Run stage. Starting next test case.", CurrentTestCase.Role)
128 Вызывает CurrentTestCase.Instance.Kill()
131 Вызывает Thread.Sleep(10 * 1000)
134 Объявляет — bool bAnyArtifacts = new DirectoryInfo(CurrentTestCase.Instance.ArtifactPath).GetFiles("*", SearchOption.AllDirectories).Any();
135 Вызывает CheckResult(bAnyArtifacts, "No artifacts on device!")
137 Вызывает StartNextTestCase()
```

<a id="sym-6658"></a>

## PerformFullDeviceClean

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 141 · method

```
PerformFullDeviceClean()
```

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-6659"></a>

## TestClearSavedDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 144 · method

```
TestClearSavedDirectory()
```

Явное объявление · строки 144–144

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6660"></a>

## TestInstallApplication

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 147 · method

```
TestInstallApplication(out IAppInstall Install)
```

Явное объявление · строки 147–147

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6661"></a>

## TestCopyAppConfigurationFiles

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 150 · method

```
TestCopyAppConfigurationFiles()
```

Явное объявление · строки 150–150

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6662"></a>

## SetupTestCase

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 152 · method

```
SetupTestCase()
```

AST · строки 152–205

```
155 Объявляет — string Path = CurrentTestCase.Role == UnrealTargetRole.Editor ? "Editor" : BuildPath;
156 Записывает в Build значение new UnrealBuildSource(ProjectName, ProjectFile, UnrealPath, UsesSharedBuildType, Path)
157 Если !CheckResult(Build.GetBuildCount(Platform) > 0, "Selected build was invalid")
159   Возвращает false
163 Объявляет — UnrealSessionRole Role = new UnrealSessionRole(CurrentTestCase.Role, Platform, TargetConfiguration, Options);
164 Вызывает Log.Info("Running test for {Role}", Role)
167 Записывает в AppConfig значение Build.CreateConfiguration(Role)
168 Если !CheckResult(AppConfig != null, "Could not create config for {0} {1} with platform {2} from build.", TargetConfiguration, Role, TargetDevice.Platform)
170   Возвращает false
174 Если !CheckResult(AppConfig.SkipInstall || PerformFullDeviceClean(), "Could not fully clean device {0}", TargetDevice)
176   Возвращает false
187 Объявляет — IAppInstall Install;
188 Если !CheckResult(TestInstallApplication(out Install), "Could not create AppInstall for {0} {1} with platform {2} from build.", TargetConfiguration, Role, TargetDevice.Platform)
190   Возвращает false
193 Записывает в CurrentTestCase.Install значение Install
204 Возвращает true
```

<a id="sym-6663"></a>

## CreateDummyFile

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 207 · method

```
CreateDummyFile()
```

AST · строки 207–212

```
209 Объявляет — FileInfo DummyFile = new FileInfo(Path.GetTempFileName());
210 Вызывает File.WriteAllText(DummyFile.FullName, "Foo")
211 Возвращает DummyFile
```

<a id="sym-6664"></a>

## CreateDummyUnrealFileToCopy

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 214 · method

```
CreateDummyUnrealFileToCopy()
```

AST · строки 214–219

```
216 Объявляет — FileInfo DummyFile = CreateDummyFile();
217 Объявляет — UnrealFileToCopy FileToCopy = new UnrealFileToCopy(DummyFile.FullName, EIntendedBaseCopyDirectory.Saved, DummyFile.Name);
218 Возвращает FileToCopy
```

<a id="sym-6665"></a>

## GetCleanCacheDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 221 · method

```
GetCleanCacheDirectory()
```

AST · строки 221–238

```
223 Объявляет — DirectoryInfo TempDir = new DirectoryInfo(Gauntlet.Globals.TempDir);
224 Если TempDir.Exists
226   Вызывает TempDir.Delete(true)
228 Вызывает TempDir.Create()
230 Объявляет — DirectoryInfo CacheDirectory = new DirectoryInfo(Path.Combine(TempDir.FullName, "DeviceCache", Platform.ToString(), "TestInstallRun"));
231 Если CacheDirectory.Exists
233   Вызывает CacheDirectory.Delete(true)
235 Вызывает CacheDirectory.Create()
237 Возвращает CacheDirectory.FullName
```

<a id="sym-6666"></a>

## StartNextTestCase

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunBase.cs, строка 240 · method

```
StartNextTestCase()
```

AST · строки 240–252

```
242 Если TestCases.Any()
244   Записывает в CurrentTestCase значение TestCases.Dequeue()
247 Иначе
249   Вызывает Log.Info("All test cases completed")
250   Вызывает MarkComplete()
```

<a id="sym-6667"></a>

## TestUnrealInstallAndRunDesktop

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunDesktop.cs, строка 10 · method

```
TestUnrealInstallAndRunDesktop()
```

Границы Ctags · строки 10–15

```
12 Вызывает TestCases.Enqueue(new TestCase(UnrealTargetRole.Editor))
13 Вызывает TestCases.Enqueue(new TestCase(UnrealTargetRole.Client))
14 Вызывает TestCases.Enqueue(new TestCase(UnrealTargetRole.Server))
```

<a id="sym-6668"></a>

## TestClearSavedDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunDesktop.cs, строка 17 · method

```
TestClearSavedDirectory()
```

AST · строки 17–54

```
20 Объявляет — string PlatformName = Platform == UnrealTargetPlatform.Win64 ? "Windows" : Platform.ToString();
21 Объявляет — string SavedPath = AppConfig.Build is StagedBuild ? Path.Combine(BuildPath, PlatformName + "Client", ProjectName, "Saved") : Path.Combine(ProjectFile.Directory.FullName, "Saved");
25 Объявляет — DirectoryInfo SavedUserDirectory = new DirectoryInfo(Path.Combine(TargetDevice.LocalCachePath, "UserDir", "Saved"));
26 Объявляет — DirectoryInfo SavedDirectory = new DirectoryInfo(SavedPath);
29 Объявляет — FileInfo SourceFile = CreateDummyFile();
30 Объявляет — FileInfo SavedFile = new FileInfo(Path.Combine(SavedUserDirectory.FullName, SourceFile.Name));
31 Объявляет — FileInfo UserSavedFile = new FileInfo(Path.Combine(SavedDirectory.FullName, SourceFile.Name));
33 Вызывает SavedFile.Directory.Create()
34 Вызывает UserSavedFile.Directory.Create()
36 Вызывает SourceFile.CopyTo(SavedFile.FullName)
37 Вызывает SourceFile.CopyTo(UserSavedFile.FullName)
40 Если !SavedFile.Exists || !UserSavedFile.Exists
42   Вызывает Log.Error("Failed to copy over dummy file")
43   Возвращает false
47 Вызывает TargetDevice.CleanArtifacts()
50 Объявляет — bool bSavedWasDeleted = !SavedFile.Directory.Exists;
51 Объявляет — bool bUserSavedWasDeleted = !UserSavedFile.Directory.Exists;
53 Возвращает bSavedWasDeleted && bUserSavedWasDeleted
```

<a id="sym-6669"></a>

## TestInstallApplication

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunDesktop.cs, строка 56 · method

```
TestInstallApplication(out IAppInstall Install)
```

AST · строки 56–63

```
59 Вызывает TargetDevice.GetPlatformDirectoryMappings().Clear()
61 Записывает в Install значение TargetDevice.InstallApplication(AppConfig)
62 Возвращает Install != null
```

<a id="sym-6670"></a>

## TestCopyAppConfigurationFiles

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealInstallAndRunDesktop.cs, строка 65 · method

```
TestCopyAppConfigurationFiles()
```

AST · строки 65–76

```
67 Объявляет — UnrealFileToCopy File = CreateDummyUnrealFileToCopy();
68 Вызывает AppConfig.FilesToCopy.Add(File)
70 Вызывает TargetDevice.CopyAdditionalFiles(AppConfig.FilesToCopy)
72 Объявляет — string CopyDirectory = Path.Combine(TargetDevice.GetPlatformDirectoryMappings()[EIntendedBaseCopyDirectory.Saved], File.TargetRelativeLocation);
73 Объявляет — FileInfo CopiedFile = new FileInfo(CopyDirectory);
75 Возвращает CopiedFile.Exists
```

<a id="sym-6671"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealOptions.cs, строка 22 · method

```
TickTest()
```

AST · строки 22–61

```
25 Объявляет — UnrealBuildSource Build = new UnrealBuildSource(this.ProjectName, this.ProjectFile, this.UnrealPath, this.UsesSharedBuildType, this.BuildPath);
28 Объявляет — UnrealSessionRole ClientRole = new UnrealSessionRole(UnrealTargetRole.Client, UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development);
29 Объявляет — UnrealSessionRole ServerRole = new UnrealSessionRole(UnrealTargetRole.Server, UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development);
32 Объявляет — UnrealAppConfig ClientConfig = Build.CreateConfiguration(ClientRole);
33 Объявляет — UnrealAppConfig ServerConfig = Build.CreateConfiguration(ServerRole);
35 Объявляет — UnrealOptions Options = new UnrealOptions();
38 Объявляет — string[] Params = new string[] { "nullrhi", "ResX=800", "ResY=600", "Map=FooMap", "epicapp=Prod", "buildidoverride=1111", "commonargs=-somethingcommon", "-clientargs=-somethingclient", "-serverargs=-somethingserver" };
41 Вызывает AutoParam.ApplyParams(Options, Params)
43 Вызывает Options.ApplyToConfig(ClientConfig)
44 Вызывает Options.ApplyToConfig(ServerConfig)
46 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-nullrhi"), "Client Arg not applied!")
47 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-ResX=800"), "Client Arg not applied!")
48 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-ResY=600"), "Client Arg not applied!")
49 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-somethingclient"), "Client Arg not applied!")
51 Вызывает CheckResult(ServerConfig.CommandLine.Contains("-Map=FooMap") == false, "Server Arg incorrectly applied!")
52 Вызывает CheckResult(ServerConfig.CommandLine.StartsWith("FooMap"), "Server Args not start with map!")
53 Вызывает CheckResult(ServerConfig.CommandLine.Contains("-somethingserver"), "Server Arg not applied!")
55 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-buildidoverride=1111"), "Common Arg not applied!")
56 Вызывает CheckResult(ClientConfig.CommandLine.Contains("-somethingcommon"), "Common Arg not applied!")
57 Вызывает CheckResult(ServerConfig.CommandLine.Contains("-buildidoverride=1111"), "Common Arg not applied!")
58 Вызывает CheckResult(ServerConfig.CommandLine.Contains("-somethingcommon"), "Common Arg not applied!")
60 Вызывает MarkComplete()
```

<a id="sym-6672"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 24 · method

```
TickTest()
```

AST · строки 24–89

```
26 Вызывает AccountPool.Initialize()
28 Вызывает AccountPool.Instance.RegisterAccount(new EpicAccount("Foo", "Bar"))
31 Вызывает DevicePool.Instance.RegisterDevices(new ITargetDevice[] { new TargetDeviceWindows("Local PC1", Globals.TempDir) , new TargetDeviceWindows("Local PC2", Globals.TempDir) })
37 Объявляет — UnrealBuildSource Build = new UnrealBuildSource(this.ProjectName, this.ProjectFile, this.UnrealPath, this.UsesSharedBuildType, this.BuildPath, new string[] { "" });
40 Объявляет — UnrealOptions Options = new UnrealOptions();
43 Записывает в Options.Map значение "OrionEntry"
44 Записывает в Options.Log значение true
47 Объявляет — string ServerArgs = " -nomcp -log";
50 Объявляет — string LocalIP = Dns.GetHostEntry(Dns.GetHostName()).AddressList.Where(o => o.AddressFamily == System.Net.Sockets.AddressFamily.InterNetwork).First().ToString();
51 Объявляет — string ClientArgs = string.Format(" -ExecCmds=\"open {0}\"", LocalIP);
54 Объявляет — string PlatformString = Gauntlet.Globals.Params.ParseValue("Platform", "Win64");
55 Объявляет — UnrealTargetPlatform Platform = UnrealTargetPlatform.Parse(PlatformString);
56 Объявляет — UnrealSession Session = new UnrealSession(Build, new[] { new UnrealSessionRole(UnrealTargetRole.Client, Platform, Configuration, ClientArgs, Options) , new UnrealSessionRole(UnrealTargetRole.Server, UnrealTargetPlatform.Win64, Configuration, ServerArgs, Options) });
62 Объявляет — UnrealSessionInstance SessionInstance = Session.LaunchSession();
65 Объявляет — DateTime StartTime = DateTime.Now;
67 Цикл с условием — while (SessionInstance.ClientsRunning && SessionInstance.ServerRunning)
69   Если (DateTime.Now - StartTime).TotalSeconds > 120
71     Выходит из ближайшего цикла или switch — break;
74   Вызывает Thread.Sleep(1000)
78 Вызывает CheckResult(SessionInstance.ClientsRunning, "Clients exited during test")
79 Вызывает CheckResult(SessionInstance.ServerRunning, "Server exited during test")
82 Вызывает SessionInstance.Shutdown()
85 Вызывает AccountPool.Shutdown()
86 Вызывает DevicePool.Shutdown()
88 Вызывает MarkComplete(TestResult.Passed)
```

<a id="sym-6673"></a>

## TestUnrealSessionSaveRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 115 · method

```
TestUnrealSessionSaveRoleArtifacts()
```

Границы Ctags · строки 115–126

```
117 Если Utils.SystemHelpers.IsNetworkPath(BuildPath)
119   Выбрасывает исключение — throw new AutomationException("{0} expects to write temp files to the build directory. You to provide a local build path!", this);
121 Записывает в SourceArtifactDirectories значение new()
122 Если Directory.Exists(Gauntlet.Globals.LogDir)
124   Вызывает Directory.Delete(Gauntlet.Globals.LogDir, true)
```

<a id="sym-6674"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 128 · method

```
TickTest()
```

AST · строки 128–131

```
130 Вызывает MarkComplete()
```

<a id="sym-6675"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 133 · method

```
StartTest(int Pass, int NumPasses)
```

AST · строки 133–184

```
135 Вызывает MockDependencies()
143 Защищённый блок — try
146   Объявляет — List<FileInfo> SourceArtifacts = CreateSourceArtifacts();
149   Объявляет — List<UnrealRoleArtifacts> Artifacts = Session.SaveRoleArtifacts(Context, Instance, Gauntlet.Globals.LogDir).ToList();
152   Если !VerifySourceFilesAreDeleted(SourceArtifacts)
154     Вызывает Log.Error("Failed to verify SaveRoleArtifacts deleted source artifacts. See above for details.")
155     Возвращает false
159   Если !VerifyArtifactsAreInDestinationDirectory(Artifacts)
161     Вызывает Log.Error("Failed to verify SaveRoleArtifacts moved over all expected artifact files. See above for details.")
162     Возвращает false
166 finally
169   Объявляет — FileInfo ClientBuildFile = new(Path.Combine(ClientBuildDirectory.FullName, ClientBuildFileName));
170   Если ClientBuildFile.Exists
172     Вызывает ClientBuildFile.Delete()
175   Объявляет — FileInfo ServerBuildFile = new(Path.Combine(ServerBuildDirectory.FullName, ServerBuildFileName));
176   Если ServerBuildFile.Exists
178     Вызывает ServerBuildFile.Delete()
182 Записывает в InnerStatus значение TestStatus.Complete
183 Возвращает true
```

<a id="sym-6676"></a>

## MockDependencies

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 186 · method

```
MockDependencies()
```

AST · строки 186–245

```
188 Объявляет — UnrealTargetPlatform Platform = UnrealTargetPlatform.Win64;
189 Объявляет — UnrealBuildSource Build = new(ProjectName, ProjectFile, UnrealPath, UsesSharedBuildType, BuildPath);
190 Вызывает DevicePool.Instance.SetLocalOptions(Gauntlet.Globals.TempDir, false, null)
193 Объявляет — UnrealDeviceTargetConstraint DefaultConstraint = new UnrealDeviceTargetConstraint(UnrealTargetPlatform.Win64);
194 Объявляет — List<EIntendedBaseCopyDirectory> DefaultAdditionalDirectories = new();
195 Записывает в Client значение new UnrealSessionRole(UnrealTargetRole.Client, Platform, Configuration, null) { Constraint = DefaultConstraint, AdditionalArtifactDirectories = DefaultAdditionalDirectories }
200 Записывает в Server значение new UnrealSessionRole(UnrealTargetRole.Server, Platform, Configuration, null) { Constraint = DefaultConstraint, AdditionalArtifactDirectories = DefaultAdditionalDirectories }
205 Объявляет — List<UnrealSessionRole> Roles = new() { Client, Server };
208 Объявляет — UnrealTestRoleContext ClientContext = new();
209 Записывает в ClientContext.Type значение Client.RoleType
210 Записывает в ClientContext.Platform значение Platform
211 Записывает в ClientContext.Configuration значение Client.Configuration
213 Объявляет — UnrealTestRoleContext ServerContext = new();
214 Записывает в ServerContext.Type значение Server.RoleType
215 Записывает в ServerContext.Platform значение Platform
216 Записывает в ServerContext.Configuration значение Server.Configuration
218 Объявляет — Dictionary<UnrealTargetRole, UnrealTestRoleContext> RoleContexts = new() { { Client.RoleType, ClientContext }, { Server.RoleType, ServerContext } };
224 Записывает в Session значение new UnrealSession(Build, Roles)
225 Вызывает Session.TryReserveDevices()
227 Объявляет — TargetDeviceWindows ClientDevice = (TargetDeviceWindows)Session.UnrealDeviceReservation.ReservedDevices[0];
228 Объявляет — TargetDeviceWindows ServerDevice = (TargetDeviceWindows)Session.UnrealDeviceReservation.ReservedDevices[1];
229 Вызывает ClientDevice.PopulateDirectoryMappings(Path.Combine(BuildPath, "WindowsClient", ProjectName))
230 Вызывает ServerDevice.PopulateDirectoryMappings(Path.Combine(BuildPath, "WindowsServer", ProjectName))
233 Объявляет — UnrealSessionInstance.RoleInstance ClientRoleInstance = new(Client, GetAppInstanceForDevice(ClientDevice, Build.BuildName));
234 Объявляет — UnrealSessionInstance.RoleInstance ServerRoleInstance = new(Server, GetAppInstanceForDevice(ServerDevice, Build.BuildName));
235 Объявляет — UnrealSessionInstance.RoleInstance[] RoleInstances = { ClientRoleInstance, ServerRoleInstance };
237 Записывает в ClientBuildDirectory значение new (ClientRoleInstance.AppInstance.Device.GetPlatformDirectoryMappings()[EIntendedBaseCopyDirectory.Build])
238 Записывает в ServerBuildDirectory значение new(ServerRoleInstance.AppInstance.Device.GetPlatformDirectoryMappings()[EIntendedBaseCopyDirectory.Build])
240 Вызывает SourceArtifactDirectories.Add(Client.RoleType, new DirectoryInfo(ClientRoleInstance.AppInstance.ArtifactPath))
241 Вызывает SourceArtifactDirectories.Add(Server.RoleType, new DirectoryInfo(ServerRoleInstance.AppInstance.ArtifactPath))
243 Записывает в Context значение new UnrealTestContext(Build, RoleContexts, new UnrealTestOptions())
244 Записывает в Instance значение new UnrealSessionInstance(RoleInstances)
```

<a id="sym-6677"></a>

## CreateSourceArtifacts

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 247 · method

```
CreateSourceArtifacts()
```

AST · строки 247–287

```
249 Объявляет — DirectoryInfo ClientArtifactSource = SourceArtifactDirectories[UnrealTargetRole.Client];
250 Объявляет — DirectoryInfo ServerArtifactSource = SourceArtifactDirectories[UnrealTargetRole.Server];
251 Объявляет — string CrashReporterPath = Path.Combine("Config", "CrashReportClient", "UECC-Windows-ABCabc123");
254 Объявляет — DirectoryInfo ClientCrashReporterDirectory = new(Path.Combine(ClientArtifactSource.FullName, CrashReporterPath));
255 Объявляет — FileInfo ClientFileWithinLongCrashReporterDirectory = CreateDummyFileInDirectory(ClientCrashReporterDirectory);
256 Объявляет — FileInfo ClientBasicFile = CreateDummyFileInDirectory(ClientArtifactSource);
257 Объявляет — FileInfo ClientBuildFile = CreateDummyFileInDirectory(ClientBuildDirectory);
258 Записывает в ClientCrashReporterFileName значение ClientFileWithinLongCrashReporterDirectory.Name
259 Записывает в ClientDummyFileName значение ClientBasicFile.Name
260 Записывает в ClientBuildFileName значение ClientBuildFile.Name
262 Вызывает Client.AdditionalArtifactDirectories.Add(EIntendedBaseCopyDirectory.Build)
265 Объявляет — DirectoryInfo ScreenshotDirectory = new(Path.Combine(ClientArtifactSource.FullName, "Screenshots", "Windows"));
266 Объявляет — FileInfo RedImage = CreateDummyPNGInDirectory("Red", ScreenshotDirectory);
267 Объявляет — FileInfo BlueImage = CreateDummyPNGInDirectory("Blue", ScreenshotDirectory);
270 Объявляет — DirectoryInfo ServerCrashReporterDirectory = new(Path.Combine(ServerArtifactSource.FullName, CrashReporterPath));
271 Объявляет — FileInfo ServerFileWithinLongCrashReporterDirectory = CreateDummyFileInDirectory(ServerCrashReporterDirectory);
272 Объявляет — FileInfo ServerBasicFile = CreateDummyFileInDirectory(ServerArtifactSource);
273 Объявляет — FileInfo ServerBuildFile = CreateDummyFileInDirectory(ServerBuildDirectory);
274 Записывает в ServerCrashReporterFileName значение ServerFileWithinLongCrashReporterDirectory.Name
275 Записывает в ServerDummyFileName значение ServerBasicFile.Name
276 Записывает в ServerBuildFileName значение ServerBuildFile.Name
278 Вызывает Server.AdditionalArtifactDirectories.Add(EIntendedBaseCopyDirectory.Build)
280 Возвращает new List<FileInfo>() { // Build files created to test AdditionalArtifactDirectories should be copied and not moved, so don't include them here ClientFileWithinLongCrashReporterDirectory, ClientBasicFile, ServerFileWithinLongCrashReporterDirectory, ServerBasicFile, RedImage, BlueImage }
```

<a id="sym-6678"></a>

## VerifyArtifactsAreInDestinationDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 289 · method

```
VerifyArtifactsAreInDestinationDirectory(List<UnrealRoleArtifacts> Artifacts)
```

AST · строки 289–334

```
291 Объявляет — UnrealRoleArtifacts ClientArtifacts = Artifacts.Where(Role => Role.SessionRole.RoleType == UnrealTargetRole.Client).First();
292 Объявляет — UnrealRoleArtifacts ServerArtifacts = Artifacts.Where(Role => Role.SessionRole.RoleType == UnrealTargetRole.Server).First();
294 Объявляет — DirectoryInfo ClientDirectory = new(ClientArtifacts.ArtifactPath);
295 Объявляет — DirectoryInfo ServerDirectory = new(ServerArtifacts.ArtifactPath);
296 Объявляет — string TruncatedCrashReporterPath = Path.Combine("Config", "CrashReportClient", "UECC-Windows-00");
298 Объявляет — FileInfo ClientCrashReporterFile = new(Path.Combine(ClientDirectory.FullName, TruncatedCrashReporterPath, ClientCrashReporterFileName));
299 Объявляет — FileInfo ClientBasicFile = new(Path.Combine(ClientDirectory.FullName, ClientDummyFileName));
300 Объявляет — FileInfo ClientBuildFile = new(Path.Combine(ClientDirectory.FullName, "Build", ClientBuildFileName));
303 Объявляет — DirectoryInfo ScreenshotDirectory = new(Path.Combine(ClientDirectory.FullName, "Screenshots", "Windows"));
304 Объявляет — FileInfo RedImage = new(Path.Combine(ScreenshotDirectory.FullName, "Red.jpg"));
305 Объявляет — FileInfo BlueImage = new(Path.Combine(ScreenshotDirectory.FullName, "Blue.jpg"));
306 Объявляет — FileInfo TestGif = new(Path.Combine(ClientDirectory.FullName, "ClientTest.gif"));
308 Объявляет — FileInfo ServerCrashReporterFile = new(Path.Combine(ServerDirectory.FullName, TruncatedCrashReporterPath, ServerCrashReporterFileName));
309 Объявляет — FileInfo ServerBasicFile = new(Path.Combine(ServerDirectory.FullName, ServerDummyFileName));
310 Объявляет — FileInfo ServerBuildFile = new(Path.Combine(ServerDirectory.FullName, "Build", ServerBuildFileName));
313 Объявляет — FileInfo ClientLog = new(Path.Combine(ClientDirectory.FullName, "ClientOutput.log"));
314 Объявляет — FileInfo ServerLog = new(Path.Combine(ServerDirectory.FullName, "ServerOutput.log"));
316 Объявляет — List<FileInfo> FilesToVerifyExist = new() { ClientCrashReporterFile, ClientBasicFile, ClientBuildFile, ClientLog, ServerCrashReporterFile, ServerBasicFile, ServerBuildFile, ServerLog, RedImage, BlueImage, TestGif, };
323 Объявляет — bool bSucceeded = true;
324 Перебор — foreach (FileInfo File in FilesToVerifyExist)
326   Если !File.Exists
328     Записывает в bSucceeded значение false
329     Вызывает Log.Error("Unable locate file {File}", File)
333 Возвращает bSucceeded
```

<a id="sym-6679"></a>

## GetAppInstanceForDevice

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 336 · method

```
GetAppInstanceForDevice(TargetDeviceWindows Device, string BuildName)
```

AST · строки 336–358

```
338 Объявляет — string ArtifactPath = Path.Combine(Device.LocalCachePath, "UserDir", "Saved");
341 Объявляет — FileInfo Log = new(Path.Combine(ArtifactPath, "Logs", "Output.log"));
342 Вызывает Log.Directory.Create()
343 Вызывает File.WriteAllText(Log.FullName, "Foo Log")
345 Объявляет — WindowsAppInstall Install = new WindowsAppInstall(BuildName, ProjectName, Device) { ArtifactPath = ArtifactPath };
350 Объявляет — LongProcessResult DummyProcess = new("cmd", "/C echo Dummy", CommandUtils.ERunOptions.NoStdOutRedirect);
351 Объявляет — WindowsAppInstance AppInstance = new(Install, DummyProcess, Log.FullName);
356 Вызывает Thread.Sleep(5000)
357 Возвращает AppInstance
```

<a id="sym-6680"></a>

## CreateDummyFileInDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 360 · method

```
CreateDummyFileInDirectory(DirectoryInfo Directory)
```

AST · строки 360–372

```
362 Если !Directory.Exists
364   Вызывает Directory.Create()
367 Объявляет — FileInfo TempFile = new FileInfo(Path.GetTempFileName());
368 Объявляет — FileInfo DummyFile = new FileInfo(Path.Combine(Directory.FullName, TempFile.Name));
369 Вызывает File.WriteAllText(DummyFile.FullName, "Foo")
371 Возвращает DummyFile
```

<a id="sym-6681"></a>

## CreateDummyPNGInDirectory

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 374 · method

```
CreateDummyPNGInDirectory(string BrushColor, DirectoryInfo Directory)
```

AST · строки 374–390

```
376 Если !Directory.Exists
378   Вызывает Directory.Create()
381 Объявляет — string ImagePath = Path.Combine(Directory.FullName, BrushColor + ".png");
382 Объявляет — Color NamedColor = Color.FromName(BrushColor);
383 Область использования — using (MagickImage Image = new MagickImage(MagickColor.FromRgb(NamedColor.R, NamedColor.G, NamedColor.B), 16, 16))
385   Записывает в Image.Format значение MagickFormat.Png
386   Вызывает Image.Write(ImagePath)
389 Возвращает new FileInfo(ImagePath)
```

<a id="sym-6682"></a>

## VerifySourceFilesAreDeleted

Source/Programs/AutomationTool/Gauntlet/SelfTest/Unreal/Gauntlet.SelfTest.TestUnrealSession.cs, строка 392 · method

```
VerifySourceFilesAreDeleted(IEnumerable<FileInfo> SourceFiles)
```

AST · строки 392–406

```
394 Объявляет — bool bSucceeded = true;
395 Перебор — foreach(FileInfo File in SourceFiles)
397   Вызывает File.Refresh()
398   Если File.Exists
400     Вызывает Log.Error("Source artifact file {File} should no longer exist, but was found!", File)
401     Записывает в bSucceeded значение false
405 Возвращает bSucceeded
```

<a id="sym-6683"></a>

## Checker

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/Checker.cs, строка 16 · method

```
Checker()
```

Границы Ctags · строки 16–19

```
18 Записывает в Validations значение new()
```

<a id="sym-6684"></a>

## AddValidation

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/Checker.cs, строка 26 · method

```
AddValidation(string ActionKey, Func<bool> Action)
```

AST · строки 26–29

```
28 Вызывает Validations.Add(ActionKey, new Validation(ActionKey, Action))
```

<a id="sym-6685"></a>

## PerformValidations

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/Checker.cs, строка 35 · method

```
PerformValidations()
```

AST · строки 35–51

```
37 Если !Validations.Any()
39   Возвращает false
42 Объявляет — IEnumerable<Validation> PassedValidations = Validations.Values.Where(I => !I.IsValidated && I.Validate());
44 Перебор — foreach (var Item in PassedValidations)
46   Записывает в Item.IsValidated значение true
47   Вызывает Log.Info($"Validated: {Item.ActionKey}")
50 Возвращает Validations.Values.All(I => I.IsValidated)
```

<a id="sym-6686"></a>

## HasValidated

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/Checker.cs, строка 57 · method

```
HasValidated(string ActionKey)
```

AST · строки 57–60

```
59 Возвращает Validations.TryGetValue(ActionKey, out var Validation) && Validation.IsValidated
```

<a id="sym-6687"></a>

## Validation

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/Checker.cs, строка 72 · method

```
Validation(string InActionKey, Func<bool> InValidate)
```

Границы Ctags · строки 72–76

```
74 Записывает в ActionKey значение InActionKey
75 Записывает в Validate значение InValidate
```

<a id="sym-6688"></a>

## ContentFolder

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolder.cs, строка 18 · method

```
ContentFolder(string InName)
```

Границы Ctags · строки 18–23

```
20 Записывает в Name значение InName
21 Записывает в SubFolders значение new List<ContentFolder>()
22 Записывает в Files значение new List<string>()
```

<a id="sym-6689"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolder.cs, строка 29 · method

```
ToString()
```

AST · строки 29–34

```
31 Объявляет — var Sb = new StringBuilder();
32 Вызывает BuildFolderString(Sb, 0)
33 Возвращает Sb.ToString()
```

<a id="sym-6690"></a>

## BuildFolderString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolder.cs, строка 36 · method

```
BuildFolderString(StringBuilder Sb, int IndentLevel)
```

AST · строки 36–49

```
38 Вызывает Sb.AppendLine($"{new string(' ', IndentLevel * 2)}{Name}")
40 Перебор — foreach (string File in Files)
42   Вызывает Sb.AppendLine($"{new string(' ', (IndentLevel + 1) * 2)}- {File}")
45 Перебор — foreach (ContentFolder SubFolder in SubFolders)
47   Вызывает SubFolder.BuildFolderString(Sb, IndentLevel + 1)
```

<a id="sym-6691"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolderEqualityComparer.cs, строка 15 · method

```
Equals(ContentFolder x, ContentFolder y)
```

AST · строки 15–35

```
17 Если ReferenceEquals(x, y)
19   Возвращает true
22 Если ReferenceEquals(x, null) || ReferenceEquals(y, null)
24   Возвращает false
27 Если x.GetType() != y.GetType()
29   Возвращает false
32 Возвращает x.Name.Equals(y.Name, StringComparison.InvariantCultureIgnoreCase) && !x.Files.Except(y.Files, StringComparer.InvariantCultureIgnoreCase).Any() && x.SubFolders.All(s => y.SubFolders.Any(subY => Equals(s, subY)))
```

<a id="sym-6692"></a>

## GetHashCode

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolderEqualityComparer.cs, строка 37 · method

```
GetHashCode(ContentFolder obj)
```

AST · строки 37–40

```
39 Возвращает 0
```

<a id="sym-6693"></a>

## ReadFolderStructure

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolderReader.cs, строка 22 · method

```
ReadFolderStructure(string Dir, int Depth)
```

AST · строки 22–32

```
24 Если !Directory.Exists(Dir)
26   Выбрасывает исключение — throw new ArgumentException($"The cooked content path does not exist {Dir}");
29 Объявляет — ContentFolder RootFolder = new ContentFolder(Path.GetFileName(Dir));
30 Вызывает PopulateFolderDetails(RootFolder, Dir, Depth)
31 Возвращает RootFolder
```

<a id="sym-6694"></a>

## PopulateFolderDetails

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentFolderReader.cs, строка 34 · method

```
PopulateFolderDetails(ContentFolder Folder, string Dir, int Depth)
```

AST · строки 34–55

```
36 Если Depth < 0
38   Завершает вызов без значения
41 Защищённый блок — try
43   Записывает в Folder.Files значение Directory.GetFiles(Dir).Select(Path.GetFileName).ToList()
44   Записывает в Folder.SubFolders значение Directory.GetDirectories(Dir).Select(D => { ContentFolder SubFolder = new ContentFolder(Path.GetFileName(D)); PopulateFolderDetails(SubFolder, D, Depth - 1); return SubFolder; }).ToList()
51   Обработчик исключения — catch (Exception E)
53     Вызывает Log.Warning(E.Message)
```

<a id="sym-6695"></a>

## GetCookedContent

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 11 · method

```
GetCookedContent()
```

Явное объявление · строки 11–11

```
11 Объявляет член интерфейса ICookedContentProvider. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6696"></a>

## BaseCookedContentProvider

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 22 · method

```
BaseCookedContentProvider(ContentProviderConfig Config)
```

Границы Ctags · строки 22–65

```
24 Объявляет — protected ContentProviderConfig Config = Config;
26 Вложенное определение — public virtual ContentFolder GetCookedContent()
```

<a id="sym-6697"></a>

## WindowsCookedContentProvider

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 67 · method

```
WindowsCookedContentProvider(ContentProviderConfig Config)
```

Границы Ctags · строки 67–76

```
69 Вложенное определение — public override ContentFolder GetCookedContent()
```

<a id="sym-6698"></a>

## LinuxCookedContentProvider

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 78 · method

```
LinuxCookedContentProvider(ContentProviderConfig Config)
```

Границы Ctags · строки 78–87

```
80 Вложенное определение — public override ContentFolder GetCookedContent()
```

<a id="sym-6699"></a>

## MacCookedContentProvider

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 89 · method

```
MacCookedContentProvider(ContentProviderConfig Config)
```

Границы Ctags · строки 89–98

```
91 Вложенное определение — public override ContentFolder GetCookedContent()
```

<a id="sym-6700"></a>

## CookedContentProviderFactory

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/ContentProviders.cs, строка 100 · method

```
CookedContentProviderFactory(ContentProviderConfig Config)
```

Границы Ctags · строки 100–119

```
102 Объявляет — private readonly UnrealTargetPlatform TargetPlatform = Config.TargetPlatform;
103 Объявляет — private readonly Dictionary<UnrealTargetPlatform, ICookedContentProvider> ProvidersByPlatform = new() { { UnrealTargetPlatform.Win64, new WindowsCookedContentProvider(Config) }, { UnrealTargetPlatform.Linux, new LinuxCookedContentProvider(Config) }, { UnrealTargetPlatform.Mac, new MacCookedContentProvider(Config) } };
110 Вложенное определение — public ICookedContentProvider GetProvider()
```

<a id="sym-6701"></a>

## TryLaunchDeferredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 11 · method

```
TryLaunchDeferredRole(UnrealSessionInstance TestInstance, UnrealTargetRole RoleType)
```

AST · строки 11–23

```
13 Объявляет — RoleInstance DeferredRole = TestInstance ?.DeferredRoles ?.FirstOrDefault(R => R.Role.RoleType == RoleType);
17 Если DeferredRole is null || !TestInstance.LaunchDeferredRole(DeferredRole.Role)
19   Возвращает false
22 Возвращает true
```

<a id="sym-6702"></a>

## GetRunningInstances

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 25 · method

```
GetRunningInstances(UnrealSession UnrealApp)
```

AST · строки 25–28

```
27 Возвращает GetRunningRoles(UnrealApp).Select(R => R.AppInstance).ToArray()
```

<a id="sym-6703"></a>

## GetRunningInstance

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 30 · method

```
GetRunningInstance(UnrealSession UnrealApp, UnrealTargetRole RoleType)
```

AST · строки 30–33

```
32 Возвращает GetRunningRoles(UnrealApp).FirstOrDefault(R => R.Role.RoleType == RoleType)?.AppInstance
```

<a id="sym-6704"></a>

## HaveAllInstancesExited

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 35 · method

```
HaveAllInstancesExited(UnrealSession UnrealApp)
```

AST · строки 35–38

```
37 Возвращает GetAllRoles(UnrealApp).All(R => R.AppInstance.HasExited)
```

<a id="sym-6705"></a>

## AddRequiredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 42 · method

```
AddRequiredRole(UnrealTestConfiguration Config, UnrealTargetRole InRole)
```

AST · строки 42–53

```
44 Если !Config.RequiredRoles.ContainsKey(InRole)
46   Записывает в Config.RequiredRoles[InRole] значение []
49 Объявляет — UnrealTestRole NewRole = new UnrealTestRole(InRole, null);
50 Вызывает Config.RequiredRoles[InRole].Add(NewRole)
52 Возвращает NewRole
```

<a id="sym-6706"></a>

## GetRunningRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 55 · method

```
GetRunningRoles(UnrealSession UnrealApp)
```

AST · строки 55–58

```
57 Возвращает GetAllRoles(UnrealApp).Where(R => !R.AppInstance.WasKilled && !R.AppInstance.HasExited)
```

<a id="sym-6707"></a>

## GetAllRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/CookUtils/CookHelpers.cs, строка 60 · method

```
GetAllRoles(UnrealSession UnrealApp)
```

AST · строки 60–63

```
62 Возвращает UnrealApp.SessionInstance?.RunningRoles ?? []
```

<a id="sym-6708"></a>

## GenerateSessionID

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 153 · method

```
GenerateSessionID()
```

AST · строки 153–153

```
153 Записывает в SessionID значение Guid.NewGuid().ToString()
```

<a id="sym-6709"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 163 · method

```
ApplyToConfig(UnrealAppConfig AppConfig, UnrealSessionRole ConfigRole, IEnumerable<UnrealSessionRole> OtherRoles)
```

AST · строки 163–383

```
166 Вызывает base.ApplyToConfig(AppConfig, ConfigRole, OtherRoles)
169 Если string.IsNullOrEmpty(RunTest)
171   Выбрасывает исключение — throw new AutomationException("No AutomationTest argument specified. Use -RunTest=\"Group:AI\", -RunTest=\"Project\", -RunTest=\"Navigation.Landscape Ramp Test\" etc.");
174 Если ConfigRole.RoleType.IsEditor()
176   Если ResumeOnCriticalFailure
178     Обновляет AppConfig.CommandLine операцией += с " -ResumeRunTest"
181   Если WriteTestResultsForHorde
183     Если string.IsNullOrEmpty(ReportExportPath)
185       Записывает в ReportExportPath значение Path.Combine(Globals.TempDir, "TestReport")
187     Если string.IsNullOrEmpty(HordeTestDataPath)
189       Записывает в HordeTestDataPath значение HordeReport.DefaultTestDataDir
191     Если string.IsNullOrEmpty(HordeArtifactPath)
193       Записывает в HordeArtifactPath значение HordeReport.DefaultArtifactsDir
197   Объявляет — string ReportArgs = "";
198   Если !string.IsNullOrEmpty(ReportExportPath)
200     Записывает в ReportArgs значение string.Format(" -ReportExportPath=\"{0}\"", ReportExportPath)
202   Если !string.IsNullOrEmpty(ReportURL)
204     Обновляет ReportArgs операцией += с string.Format(" -ReportURL=\"{0}\"", ReportURL)
206   Обновляет AppConfig.CommandLine операцией += с ReportArgs
210 Если !string.IsNullOrEmpty(PublishTelemetryTo) || !string.IsNullOrEmpty(TelemetryDirectory)
212   Если string.IsNullOrEmpty(TelemetryDirectory)
214     Записывает в TelemetryDirectory значение Path.Combine(Globals.TempDir, "Telemetry")
216   Если Directory.Exists(TelemetryDirectory)
219     Вызывает Directory.Delete(TelemetryDirectory, true)
221   Обновляет AppConfig.CommandLine операцией += с string.Format("-TelemetryDirectory=\"{0}\"", TelemetryDirectory)
224 Объявляет — string AutomationTestArgument = string.Format("RunTest {0};", RunTest);
226 Если !string.IsNullOrEmpty(TagFilter)
228   Записывает в AutomationTestArgument значение $"ApplyTagFilter {TagFilter};{AutomationTestArgument}"
231 Объявляет — bool bAllowZeroTestResults = Globals.Params.ParseParam("AllowZeroTestResults");
232 Если bAllowZeroTestResults
234   Записывает в AutomationTestArgument значение $"AllowZeroTestResults;{AutomationTestArgument}"
238 Если this.Attended == false
240   Обновляет AutomationTestArgument операцией += с "Quit;"
241   Обновляет AppConfig.CommandLine операцией += с " -unattended"
245 Если EnableStereoTestVariants
247   Обновляет AutomationTestArgument операцией += с "EnableStereoTests;"
250 Объявляет — bool HasNoOtherRole = !OtherRoles.Any();
252 Если ConfigRole.RoleType.IsEditor() && HasNoOtherRole
254   Обновляет AppConfig.CommandLine операцией += с string.Format(" -ExecCmds=\"Automation {0}\"", AutomationTestArgument)
257 Иначе
259   Объявляет — string HostIP = UnrealHelpers.GetHostIpAddress();
261   Если ConfigRole.RoleType.IsClient()
264     Объявляет — string ClientAutomationTestArgument = "List;";
267     Если EnableStereoTestVariants
269       Обновляет ClientAutomationTestArgument операцией += с "EnableStereoTests;"
272     Обновляет AppConfig.CommandLine операцией += с string.Format(" -sessionid={0} -messaging -TcpMessagingConnect={1}:6666 -ExecCmds=\"Automation {2}\"", SessionID, HostIP, ClientAutomationTestArgument)
274   Иначе
274     Если ConfigRole.RoleType.IsEditor()
276       Обновляет AppConfig.CommandLine операцией += с string.Format(" -ExecCmds=\"Automation StartRemoteSession {0}; {1}\" -TcpMessagingListen={2}:6666 -multihome={3}", SessionID, AutomationTestArgument, HostIP, HostIP)
280 Если (ConfigRole.RoleType.IsEditor() && HasNoOtherRole) || ConfigRole.RoleType.IsClient()
283   Если RayTracing
285     Обновляет AppConfig.CommandLine операцией += с " -dpcvars=r.RayTracing=1,r.Lumen.HardwareRayTracing=1"
288   Иначе
289     Обновляет AppConfig.CommandLine операцией += с " -noraytracing"
293   Если ConfigRole.Platform != null && ((UnrealTargetPlatform)ConfigRole.Platform).IsInGroup(UnrealPlatformGroup.Desktop)
295     Объявляет — Type RHIType = null;
296     Объявляет — UnrealTargetPlatform TargetPlatform = (UnrealTargetPlatform)ConfigRole.Platform;
299     Если TargetPlatform.IsInGroup(UnrealPlatformGroup.Windows)
301       Записывает в RHIType значение typeof(ValidRHI.Win64)
302       Если AttachRenderDoc && !RayTracing
304         Обновляет AppConfig.CommandLine операцией += с " -attachRenderDoc"
307       Если PreferNvidia
309         Обновляет AppConfig.CommandLine операцией += с " -preferNvidia"
312       Если D3DDebug
314         Обновляет AppConfig.CommandLine операцией += с " -d3ddebug"
317       Если StompMalloc
319         Обновляет AppConfig.CommandLine операцией += с " -stompmalloc"
322     Иначе
322       Если TargetPlatform.IsInGroup(UnrealPlatformGroup.Apple)
324         Записывает в RHIType значение typeof(ValidRHI.Mac)
326       Иначе
326         Если TargetPlatform.IsInGroup(UnrealPlatformGroup.Linux)
328           Записывает в RHIType значение typeof(ValidRHI.Linux)
332     Если !string.IsNullOrEmpty(RHI)
334       Если RHIType == null
336         Выбрасывает исключение — throw new AutomationException(string.Format("Unknown target platform '{0}' for RHI '{1}'", TargetPlatform, RHI));
340       Объявляет — string[] RHIArguments = RHI.Split('-');
341       Перебор — foreach (string Argument in RHIArguments)
343         Если Enum.IsDefined(RHIType, Argument.ToLower()) || Enum.IsDefined(typeof(ValidRHI.ShaderModel), Argument.ToLower())
345           Обновляет AppConfig.CommandLine операцией += с string.Format(" -{0}", Argument)
348         Иначе
349           Выбрасывает исключение — throw new AutomationException(string.Format("Unknown RHI target or Shader Model '{0}' for {1}", Argument, RHIType.Name));
356 Если RHIValidation
358   Обновляет AppConfig.CommandLine операцией += с " -rhivalidation"
362 Если ConfigRole.RoleType.UsesEditor()
364   Если VerifyDDC
366     Обновляет AppConfig.CommandLine операцией += с " -VerifyDDC"
369   Если !string.IsNullOrEmpty(DDC)
371     Обновляет AppConfig.CommandLine операцией += с string.Format(" -ddc={0}", DDC)
375 Если !string.IsNullOrEmpty(VerboseLogCategories)
377   Объявляет — string LogCmdsString = string.Join(',', VerboseLogCategories .Split(',') .Select(LogName => LogName + " Verbose"));
381   Обновляет AppConfig.CommandLine операцией += с string.Format(" -LogCmds=\"{0}\"", LogCmdsString)
```

<a id="sym-6710"></a>

## EditorAutomation

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 392 · method

```
EditorAutomation(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 392–396

```
394 Пустое тело функции.
```

<a id="sym-6711"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 402 · method

```
GetConfiguration()
```

AST · строки 402–416

```
404 Если CachedConfig != null
406   Возвращает CachedConfig
409 Объявляет — AutomationTestConfig Config = base.GetConfiguration();
412 Объявляет — UnrealTestRole EditorRole = Config.RequireRole(Config.CookedEditor ? UnrealTargetRole.CookedEditor : UnrealTargetRole.Editor);
413 Вызывает EditorRole.CommandLineParams.AddRawCommandline("-NoWatchdog -stdout -FORCELOGFLUSH -CrashForUAT")
415 Возвращает Config
```

<a id="sym-6712"></a>

## TargetAutomation

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 425 · method

```
TargetAutomation(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 425–428

```
427 Пустое тело функции.
```

<a id="sym-6713"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 434 · method

```
GetConfiguration()
```

AST · строки 434–456

```
436 Если CachedConfig != null
438   Возвращает CachedConfig
441 Объявляет — AutomationTestConfig Config = base.GetConfiguration();
444 Объявляет — UnrealTestRole EditorRole = Config.RequireRole(UnrealTargetRole.Editor);
445 Вызывает EditorRole.CommandLineParams.AddRawCommandline("-NoWatchdog -stdout -FORCELOGFLUSH -CrashForUAT")
447 Если Config.Attended == false
450   Вызывает EditorRole.CommandLineParams.Add("nullrhi")
454 Вызывает Config.RequireRole(UnrealTargetRole.Client)
455 Возвращает Config
```

<a id="sym-6714"></a>

## AutomationNodeBase

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 477 · method

```
AutomationNodeBase(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 477–480

```
479 Пустое тело функции.
```

<a id="sym-6715"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 611 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 611–640

```
613 Записывает в LastAutomationEntryTime значение DateTime.MinValue
614 Записывает в LogReader значение null
615 Записывает в TestPassResults значение null
617 Если GetCachedConfiguration() is AutomationTestConfig Config
619   Если (Config.WriteTestResultsForHorde || Config.ResumeOnCriticalFailure) && string.IsNullOrEmpty(Config.ReportExportPath)
621     Записывает в Config.ReportExportPath значение Path.Combine(Globals.TempDir, "TestReport")
623   Объявляет — string ReportExportPath = Config.ReportExportPath;
624   Если !string.IsNullOrEmpty(ReportExportPath)
627     Если Directory.Exists(ReportExportPath)
629       Объявляет — DirectoryInfo ReportDirInfo = new DirectoryInfo(ReportExportPath);
630       Вызывает ReportDirInfo.Delete(true)
633   Если Config.LogIdleTimeout > 0
635     Записывает в IdleTimeoutSec значение Config.LogIdleTimeout
639 Возвращает base.StartTest(Pass, InNumPasses)
```

<a id="sym-6716"></a>

## RestartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 642 · method

```
RestartTest()
```

AST · строки 642–654

```
644 Записывает в LastAutomationEntryTime значение DateTime.MinValue
645 Записывает в LogReader значение null
646 Записывает в TestPassResults значение null
648 Если GetCachedConfiguration() is AutomationTestConfig Config
650   Вызывает Config.GenerateSessionID()
653 Возвращает base.RestartTest()
```

<a id="sym-6717"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 659 · method

```
TickTest()
```

AST · строки 659–708

```
661 Объявляет — IAppInstance AppInstance = null;
664 Если TestInstance.EditorApp == null && TestInstance.ClientApps.Length == 1
666   Записывает в AppInstance значение TestInstance.ClientApps[0]
669 Иначе
671   Записывает в AppInstance значение TestInstance.EditorApp
674 Если LogReader == null
676   Записывает в LogReader значение new UnrealLogStreamParser(AppInstance.GetLogBufferReader())
678 Вызывает LogReader.ReadStream()
680 Объявляет — IEnumerable<string> ChannelEntries = LogReader.GetLogFromEditorBusyChannels();
682 Если ChannelEntries.Any()
685   Вызывает ChannelEntries.ToList().ForEach(S => Log.Info(S))
686   Записывает в LastAutomationEntryTime значение DateTime.Now
689 Иначе
691   Если LastAutomationEntryTime == DateTime.MinValue
693     Записывает в LastAutomationEntryTime значение DateTime.Now
696   Объявляет — double ElapsedTime = (DateTime.Now - LastAutomationEntryTime).TotalSeconds;
699   Если ElapsedTime > IdleTimeoutSec
701     Вызывает Log.Warning(KnownLogEvents.Gauntlet_TestEvent, "No activity observed in last {Time:0.00} minutes. Aborting test", IdleTimeoutSec / 60)
702     Вызывает MarkTestComplete()
703     Вызывает SetUnrealTestResult(TestResult.TimedOut)
707 Вызывает base.TickTest()
```

<a id="sym-6718"></a>

## GetTestPassResults

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 710 · method

```
GetTestPassResults(UnrealLog InLog)
```

AST · строки 710–767

```
712 Если TestPassResults == null
714   Объявляет — string AutomationReportPath = string.Empty;
715   Если GetCachedConfiguration() is AutomationTestConfig Config
717     Записывает в AutomationReportPath значение Config.ReportExportPath
718     Если !string.IsNullOrEmpty(AutomationReportPath)
720       Объявляет — string JsonReportFile = Path.Combine(AutomationReportPath, "index.json");
721       Если File.Exists(JsonReportFile)
723         Защищённый блок — try
725           Записывает в TestPassResults значение UnrealAutomatedTestPassResults.LoadFromJson(JsonReportFile)
727           Обработчик исключения — catch (Exception Ex)
729             Вызывает Log.Warning(KnownLogEvents.Gauntlet_TestEvent, "Failed to load Json report. {Exception}", Ex)
735   Если TestPassResults == null && InLog != null
738     Записывает в TestPassResults значение new UnrealAutomatedTestPassResults()
739     Объявляет — AutomationLogParser LogParser = new AutomationLogParser(InLog);
740     Объявляет — IEnumerable<UnrealAutomatedTestResult> LogTestResults = LogParser.GetResults();
741     Если LogTestResults.Any()
743       Перебор — foreach (UnrealAutomatedTestResult LogTestResult in LogTestResults)
745         Вызывает TestPassResults.AddTest(LogTestResult)
749     Иначе
750       Перебор — foreach (UnrealLog.LogEntry Entry in LogParser.AutomationWarningsAndErrors)
752         Выбор ветви — switch (Entry.Level)
753           Операция — { case UnrealLog.LogLevel.Error: AddTestEvent(new UnrealTestEvent(EventSeverity.Error, Entry.Message, Enumerable.Empty<string>())); break; case UnrealLog.LogLevel.Warning: AddTestEvent(new UnrealTestEvent(EventSeverity.Warning, Entry.Message, Enumerable.Empty<string>())); break; }
766 Возвращает TestPassResults
```

<a id="sym-6719"></a>

## UpdateTestStateOnCriticalFailure

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 773 · method

```
UpdateTestStateOnCriticalFailure(UnrealAutomatedTestPassResults JsonTestPassResults)
```

AST · строки 773–976

```
775 Объявляет — bool HasSessionTimeout = RoleResults != null && RoleResults.Where(R => R.ProcessResult == UnrealProcessResult.TimeOut).Any();
776 Объявляет — string HordeArtifactPath = GetCachedConfiguration().HordeArtifactPath;
777 Объявляет — var MainRole = GetCachedConfiguration().GetMainRequiredRole();
779 Объявляет — UnrealLog.CallstackMessage FatalError = null;
780 Объявляет — UnrealRoleResult FatalErrorRoleResult = null;
781 Если RoleResults != null
783   Перебор — foreach (var Result in RoleResults)
785     Если Result.LogSummary.FatalError != null
787       Записывает в FatalError значение Result.LogSummary.FatalError
788       Записывает в FatalErrorRoleResult значение Result
789       Выходит из ближайшего цикла или switch — break;
793 Объявляет — UnrealAutomatedTestResult LastTestInProgress = null;
794 Если JsonTestPassResults.InProcess > 0
797   Вызывает Log.Verbose("Found in-process tests: {Count}", JsonTestPassResults.InProcess)
798   Записывает в LastTestInProgress значение JsonTestPassResults.Tests.FirstOrDefault((T => T.State == TestStateType.InProcess))
799   Если !String.IsNullOrEmpty(LastTestInProgress.TestDisplayName)
801     Объявляет — string ErrorMessage = null;
802     Если HasSessionTimeout
804       Записывает в ErrorMessage значение String.Format("Session reached timeout after {0:0.00} minutes.", MaxDuration / 60)
806     Иначе
806       Если GetTestResult() == TestResult.TimedOut
809         Записывает в ErrorMessage значение String.Format("No activity observed in last {0:0.00} minutes. Test aborted.", IdleTimeoutSec / 60)
812       Иначе
813         Если FatalError != null
815           Объявляет — string StartedTestFullName = GetLastStartedTestFullNameFromRoleResult(FatalErrorRoleResult);
816           Если !string.IsNullOrEmpty(StartedTestFullName)
818             Если LastTestInProgress.FullTestPath != StartedTestFullName
821               Объявляет — UnrealAutomatedTestResult LastStartedTestFromLog = JsonTestPassResults.Tests.FirstOrDefault((T => T.FullTestPath == StartedTestFullName));
822               Если LastStartedTestFromLog == null
824                 Вызывает Log.Warning("Failed to find the test from the test state log entry '{0}'", StartedTestFullName)
829               Иначе
831                 Записывает в LastTestInProgress.State значение TestStateType.NotRun
832                 Операция — JsonTestPassResults.NotRun++
833                 Операция — JsonTestPassResults.InProcess--
835                 Записывает в LastTestInProgress значение LastStartedTestFromLog
837                 Если LastTestInProgress.State != TestStateType.Fail
839                   Выбор ветви — switch (LastTestInProgress.State)
840                     Операция — { case TestStateType.InProcess: JsonTestPassResults.InProcess--; break; case TestStateType.NotRun: Log.Warning("The current state from the json report for the test '{0}' is NotRun (it will be changed to Fail). Log entry says it was started. That state is inconsistent.", StartedTestFullName); JsonTestPassResults.NotRun--; break; case TestStateType.Success: JsonTestPassResults.Succeeded--; break; default: break; }
856                   Операция — ;
857                   Записывает в LastTestInProgress.State значение TestStateType.Fail
858                   Операция — JsonTestPassResults.Failed++
863           Записывает в ErrorMessage значение FatalError.FormatForLog()
866         Иначе
867           Записывает в ErrorMessage значение "Engine crashed. No callstack could be found in the log."
870     Если LastTestInProgress != null
872       Если !String.IsNullOrEmpty(ErrorMessage)
874         Вызывает LastTestInProgress.AddError(ErrorMessage, !HasSessionTimeout && FatalError != null)
876       Если !CanRetry() || JsonTestPassResults.NotRun == 0
880         Записывает в LastTestInProgress.State значение TestStateType.Fail
881         Если !CanRetry()
883           Вызывает LastTestInProgress.AddWarning(string.Format("Session reached maximum of retries({0}) to resume on critical failure!", Retries))
887     Вызывает JsonTestPassResults.WriteToJson()
890 Иначе
890   Если FatalError != null
892     Объявляет — string ErrorMessage = FatalError.FormatForLog();
893     Объявляет — string StartedTestFullName = GetLastStartedTestFullNameFromRoleResult(FatalErrorRoleResult);
894     Если !string.IsNullOrEmpty(StartedTestFullName)
897       Объявляет — UnrealAutomatedTestResult LastStartedTestFromLog = JsonTestPassResults.Tests.FirstOrDefault((T => T.FullTestPath == StartedTestFullName));
898       Если LastStartedTestFromLog == null
900         Вызывает Log.Warning("Failed to find the test from the test state log entry '{0}'", StartedTestFullName)
903       Иначе
904         Вызывает LastStartedTestFromLog.AddError(ErrorMessage, true)
905         Если LastStartedTestFromLog.State == TestStateType.Success
907           Записывает в LastStartedTestFromLog.State значение TestStateType.Fail
908           Операция — JsonTestPassResults.Succeeded--
909           Операция — JsonTestPassResults.Failed++
911         Если !CanRetry()
913           Вызывает LastStartedTestFromLog.AddWarning(string.Format("Session reached maximum of retries({0}) to resume on critical failure!", Retries))
915         Вызывает JsonTestPassResults.WriteToJson()
919 Если JsonTestPassResults.NotRun > 0
922   Вызывает Log.Verbose("Found not-run tests: {Count}", JsonTestPassResults.NotRun)
923   Если (GetCachedConfiguration() is AutomationTestConfig Config) && Config.ResumeOnCriticalFailure && !HasSessionTimeout
926     Если SetToRetryIfPossible()
929       Если SessionArtifacts != null && !string.IsNullOrEmpty(HordeArtifactPath)
931         Объявляет — HordeReport.SimpleTestReport TempReport = new HordeReport.SimpleTestReport();
932         Вызывает TempReport.SetOutputArtifactPath(HordeArtifactPath)
933         Перебор — foreach (UnrealRoleArtifacts Artifact in SessionArtifacts)
935           Если string.IsNullOrEmpty(Artifact.LogPath)
935             Переходит к следующей итерации — continue;
936           Объявляет — string LogName = Path.GetRelativePath(Path.GetFullPath(Context.Options.LogDir), Path.GetFullPath(Artifact.LogPath));
937           Если TempReport.AttachArtifact(Artifact.LogPath, LogName) && Artifact.SessionRole.RoleType == MainRole.Type
940             Записывает в JsonTestPassResults.Devices.Last().AppInstanceLog значение Gauntlet.FileUtils.ConvertPathToUnix(Path.GetRelativePath(Globals.UnrealRootDir, Path.Combine(HordeArtifactPath, LogName)))
943         Вызывает JsonTestPassResults.WriteToJson()
948     Иначе
949       Вызывает Log.Warning(KnownLogEvents.Gauntlet_TestEvent, "Reach maximum of retries({Count}) to resume on critical failure!", Retries)
951       Объявляет — string Message = string.Format("Session reached maximum of retries({0}) to resume on critical failure!", Retries);
952       Если LastTestInProgress != null && !string.IsNullOrEmpty(LastTestInProgress.FullTestPath)
954         Обновляет Message операцией += с string.Format(" \nLast critical failure was caught on {0}", LastTestInProgress.FullTestPath)
956       Объявляет — var NotRunTests = JsonTestPassResults.Tests.Where((T => T.State == TestStateType.NotRun));
957       Перебор — foreach (var Test in NotRunTests)
959         Вызывает Test.AddInfo(Message)
961       Вызывает JsonTestPassResults.WriteToJson()
964   Иначе
964     Если HasSessionTimeout
967       Объявляет — string Message = string.Format("Session reached timeout after {0} seconds.", MaxDuration);
968       Объявляет — var NotRunTests = JsonTestPassResults.Tests.Where((T => T.State == TestStateType.NotRun));
969       Перебор — foreach (var Test in NotRunTests)
971         Вызывает Test.AddInfo(Message)
973       Вызывает JsonTestPassResults.WriteToJson()
```

<a id="sym-6720"></a>

## GetLastStartedTestFullNameFromRoleResult

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 983 · method

```
GetLastStartedTestFullNameFromRoleResult(UnrealRoleResult RoleResult)
```

AST · строки 983–1002

```
985 Объявляет — var LogEntry = RoleResult == null ? null : RoleResult.LogSummary.LogEntries.LastOrDefault(Entry => Entry.Category == "AutomationTestStateTrace", null);
987 Если LogEntry != null
989   Объявляет — string LogEntryPrefix = "Test is about to start. Name={";
990   Объявляет — string LogEntrySuffix = "}";
991   Если LogEntry.Message.StartsWith(LogEntryPrefix) && LogEntry.Message.EndsWith(LogEntrySuffix)
993     Объявляет — string StartedTestFullName = LogEntry.Message.Substring( LogEntryPrefix.Length, LogEntry.Message.Length - LogEntryPrefix.Length - LogEntrySuffix.Length);
997     Возвращает StartedTestFullName
1001 Возвращает null
```

<a id="sym-6721"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1013 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 1013–1055

```
1015 Объявляет — UnrealProcessResult UnrealResult = base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode);
1018 Если InArtifacts.SessionRole.RoleType.IsEditor() && InLog.HasAbnormalExit == false
1022   Если InLog.FatalError == null
1024     Объявляет — var TestResults = GetTestPassResults(InLog);
1027     Если TestResults != null && TestResults.Failed > 0
1029       Записывает в ExitReason значение string.Format("{0} of {1} test(s) failed", TestResults.Failed, TestResults.Tests.Count)
1030       Записывает в ExitCode значение -1
1031       Возвращает UnrealProcessResult.EngineTestError
1035     Если TestResults == null || TestResults.Tests.Count == 0
1037       Объявляет — bool bAllowZeroTestResults = Globals.Params.ParseParam("AllowZeroTestResults");
1038       Если bAllowZeroTestResults
1040         Записывает в ExitReason значение "No tests were executed, but AllowZeroTestResults is set, so treating this as a success."
1041         Записывает в ExitCode значение 0
1042         Возвращает UnrealProcessResult.ExitOk
1045       Иначе
1046         Записывает в ExitReason значение "No tests were executed!"
1047         Записывает в ExitCode значение -1
1048         Возвращает UnrealProcessResult.InitializationFailure
1054 Возвращает UnrealResult
```

<a id="sym-6722"></a>

## SaveRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1057 · method

```
SaveRoleArtifacts(string OutputPath)
```

AST · строки 1057–1080

```
1060 Перебор — foreach (UnrealSessionInstance.RoleInstance RoleInstance in TestInstance.RunningRoles)
1062   Объявляет — DirectoryInfo SrcDirectory = new DirectoryInfo(RoleInstance.AppInstance.ArtifactPath);
1063   Если SrcDirectory.Exists
1065     Перебор — foreach (DirectoryInfo Dir in SrcDirectory.GetDirectories())
1067       Если Dir.Name.Equals("Screenshots", StringComparison.OrdinalIgnoreCase)
1069         Защищённый блок — try
1069           Вызывает Dir.Delete(true)
1069           Обработчик исключения — catch
1069             Вызывает Log.Verbose("Could not delete directory: {Dir}", Dir.FullName)
1071       Иначе
1071         Если Dir.Name.Equals("Automation", StringComparison.OrdinalIgnoreCase)
1073           Вызывает Dir.GetDirectories("Tmp", SearchOption.TopDirectoryOnly).ToList().ForEach(T => { try { T.Delete(true); } catch { Log.Verbose("Could not delete directory: {Dir}", T.FullName); } })
1079 Возвращает base.SaveRoleArtifacts(OutputPath)
```

<a id="sym-6723"></a>

## CreateReport

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1086 · method

```
CreateReport(TestResult Result)
```

AST · строки 1086–1135

```
1088 Объявляет — ITestReport Report = null;
1089 Если GetCachedConfiguration() is AutomationTestConfig Config
1092   Объявляет — var TestPassResults = GetTestPassResults(null);
1093   Если TestPassResults != null
1095     Вызывает UpdateTestStateOnCriticalFailure(TestPassResults)
1098   Объявляет — bool WriteTestResultsForHorde = Config.WriteTestResultsForHorde;
1099   Если WriteTestResultsForHorde
1101     Если Config.SimpleHordeReport
1103       Записывает в Report значение base.CreateReport(Result)
1106     Иначе
1107       Объявляет — string ReportPath = Config.ReportExportPath;
1108       Если !string.IsNullOrEmpty(ReportPath)
1110         Записывает в Report значение CreateUnrealEngineTestPassReport(ReportPath, Config.ReportURL)
1111         Если Report != null
1113           Объявляет — var MainRolePlatform = Context.GetRoleContext(Config.GetMainRequiredRole().Type).Platform;
1114           Вызывает Report.SetMetadata("RHI", string.IsNullOrEmpty(Config.RHI) || !MainRolePlatform.IsInGroup(UnrealPlatformGroup.Desktop) ? "default" : Config.RHI.ToLower())
1120   Объявляет — string TelemetryDirectory = Config.TelemetryDirectory;
1121   Если Report != null && !string.IsNullOrEmpty(TelemetryDirectory) && Directory.Exists(TelemetryDirectory)
1123     Если Report is ITelemetryReport Telemetry
1125       Вызывает UnrealAutomationTelemetry.LoadOutputsIntoReport(TelemetryDirectory, Telemetry)
1128     Иначе
1129       Вызывает Log.Warning("Publishing Telemetry is requested but '{Config}' does not support telemetry input.", Report.GetType().FullName)
1134 Возвращает Report
```

<a id="sym-6724"></a>

## LogTestSummaryHeader

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1142 · method

```
LogTestSummaryHeader()
```

AST · строки 1142–1384

```
1144 Вызывает base.LogTestSummaryHeader()
1146 Объявляет — bool bAllowZeroTestResults = Globals.Params.ParseParam("AllowZeroTestResults");
1149 Объявляет — var EditorRole = RoleResults.Where(R => R.Artifacts.SessionRole.RoleType.IsEditor()).FirstOrDefault();
1151 Если EditorRole != null
1153   Объявляет — UnrealAutomatedTestPassResults JsonTestPassResults = GetTestPassResults(EditorRole.LogSummary);
1156   Объявляет — List<UnrealAutomatedTestResult> AllTests = JsonTestPassResults.Tests.Where(T => !T.WasSkipped).ToList();
1157   Объявляет — List<UnrealAutomatedTestResult> IncompleteTests = AllTests.Where(T => !T.IsComplete).ToList();
1158   Объявляет — List<UnrealAutomatedTestResult> FailedTests = AllTests.Where(T => T.IsComplete && T.HasFailed).ToList();
1159   Объявляет — List<UnrealAutomatedTestResult> TestsWithWarnings = AllTests.Where(T => T.HasSucceeded && T.HasWarnings).ToList();
1161   Объявляет — Action<IEnumerable<object>> NotifyMoreIfNeeded = E => { int Count = E.Count(); if (Count > MaxEventsDisplayPerTest) { Log.Info(" (and {Count} more)", Count - MaxEventsDisplayPerTest); } };
1170   Если GetRolesThatExitedAbnormally().Any()
1172     Если AllTests.Count == 0
1174       Если bAllowZeroTestResults
1176         Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * No tests were executed, check the test filter.")
1177         Вызывает Log.Info("")
1180       Иначе
1181         Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * No tests were executed.")
1182         Вызывает Log.Info("")
1185     Иначе
1185       Если FailedTests.Count > 0 || IncompleteTests.Count > 0
1187         Объявляет — var Failures = FailedTests.Concat(IncompleteTests.Where(T => T.State == TestStateType.InProcess));
1188         Если Failures.Any()
1190           Вызывает Log.Info(" ### The following Engine test(s) were incomplete or failed:")
1191           Перебор — foreach (UnrealAutomatedTestResult Result in Failures)
1193             Объявляет — string Message = !Result.IsComplete ? " * Test '{Name}' did not complete." : " * Test '{Name}' failed.";
1194             Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, Message, Result.FullTestPath)
1195             Объявляет — var Errors = Result.GetErrorEntries().Distinct().Select(E => E.AsLogEvent());
1196             Перебор — foreach (LogEvent Error in Errors.Take(MaxEventsDisplayPerTest))
1198               Вызывает Log.Error(Error.Id, "    " + (Error.Format ?? Error.Message), Args: Error.Properties?.Select(P => P.Value).ToArray())
1200             Вызывает NotifyMoreIfNeeded(Errors)
1201             Объявляет — var Warnings = Result.WarningEvents.Distinct();
1202             Перебор — foreach (var Warning in Warnings)
1204               Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Warning.FormatToString())
1206             Вызывает NotifyMoreIfNeeded(Result.WarningEvents)
1207             Вызывает Log.Info("")
1210         Объявляет — List<UnrealAutomatedTestResult> NotRun = IncompleteTests.Where(T => T.State == TestStateType.NotRun).ToList();
1211         Если NotRun.Any()
1213           Объявляет — int TotalNotRun = NotRun.Count;
1214           Вызывает Log.Info(" ### The following Engine test(s) were not run:")
1215           Вызывает Log.Info(string.Join("\n", NotRun.Take(10).Select(T => " * "+T.FullTestPath)))
1216           Если TotalNotRun > 10
1218             Вызывает Log.Info(" (and {Count} more)", TotalNotRun - 10)
1220           Вызывает Log.Info("")
1225   Иначе
1226     Если AllTests.Count == 0
1228       Если bAllowZeroTestResults
1230         Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * No tests were executed - confirm with test filter.")
1231         Вызывает Gauntlet.Horde.UpdateStepMessage(Gauntlet.Horde.GauntletHordeStepMessage.ZeroTestsRun)
1234       Иначе
1235         Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * No tests were executed.")
1238       Объявляет — IEnumerable<UnrealTestEvent> Errors = TestNodeEvents.Where(E => E.IsError).Distinct();
1239       Объявляет — IEnumerable<UnrealTestEvent> Warnings = TestNodeEvents.Where(E => E.IsWarning).Distinct();
1240       Если Errors.Any() || Warnings.Any()
1242         Вызывает Log.Info("   See log above for details.")
1243         Перебор — foreach (var Error in Errors.Take(MaxEventsDisplayPerTest))
1245           Если bAllowZeroTestResults
1247             Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Error.Summary)
1250           Иначе
1251             Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Error.Summary)
1254         Вызывает NotifyMoreIfNeeded(Errors)
1255         Перебор — foreach (var Warning in Warnings.Take(MaxEventsDisplayPerTest))
1257           Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Warning.Summary)
1259         Вызывает NotifyMoreIfNeeded(Warnings)
1260         Вызывает Log.Info("")
1263       Иначе
1264         Вызывает Log.Info("   Unknown failure.\n")
1268     Иначе
1270       Если FailedTests.Count > 0
1272         Вызывает Log.Info(" ### The following Engine test(s) failed:")
1274         Перебор — foreach (UnrealAutomatedTestResult Result in FailedTests)
1276           Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * Test '{Name}' failed.", Result.FullTestPath)
1277           Объявляет — var Events = Result.GetErrorEntries().Distinct().Select(E => E.AsLogEvent());
1278           Перебор — foreach (LogEvent Error in Events.Take(MaxEventsDisplayPerTest))
1280             Вызывает Log.Error(Error.Id, "    " + (Error.Format ?? Error.Message), Args: Error.Properties?.Select(P => P.Value).ToArray())
1282           Вызывает NotifyMoreIfNeeded(Events)
1283           Вызывает Log.Info("")
1287       Если TestsWithWarnings.Count > 0
1289         Вызывает Log.Info(" ### The following Engine test(s) completed with warnings:")
1291         Перебор — foreach (UnrealAutomatedTestResult Result in TestsWithWarnings)
1293           Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * Test '{Name}' completed with warnings.", Result.FullTestPath)
1295           Объявляет — IEnumerable<UnrealAutomationEvent> WarningEvents = Result.WarningEvents.Distinct();
1296           Перебор — foreach (var Event in WarningEvents.Take(MaxEventsDisplayPerTest))
1298             Вызывает Log.Warning(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Event.FormatToString())
1300           Вызывает NotifyMoreIfNeeded(WarningEvents)
1301           Вызывает Log.Info("")
1305       Если IncompleteTests.Count > 0
1307         Вызывает Log.Info(" ### The following Engine test(s) timed out or did not run:")
1309         Перебор — foreach (UnrealAutomatedTestResult Result in IncompleteTests)
1311           Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, " * Test '{Name}' did not run or complete.", Result.FullTestPath)
1313           Объявляет — IEnumerable<UnrealAutomationEvent> ErrorAndWarningEvents = Result.WarningAndErrorEvents.Distinct();
1314           Перебор — foreach (var Event in ErrorAndWarningEvents.Take(MaxEventsDisplayPerTest))
1316             Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    " + Event.FormatToString())
1318           Вызывает NotifyMoreIfNeeded(ErrorAndWarningEvents)
1320         Вызывает Log.Info("")
1324       Объявляет — List<string> TestSummary = new List<string>();
1326       Объявляет — int PassedTests = AllTests.Count - (FailedTests.Count + IncompleteTests.Count);
1327       Объявляет — int TestsPassedWithoutWarnings = PassedTests - TestsWithWarnings.Count;
1329       Вызывает TestSummary.Add(string.Format(" * {0} Test(s) Requested", AllTests.Count))
1332       Если TestsPassedWithoutWarnings > 0
1334         Вызывает TestSummary.Add(string.Format(" * {0} Test(s) Passed", TestsPassedWithoutWarnings))
1337       Если TestsWithWarnings.Count > 0
1339         Вызывает TestSummary.Add(string.Format(" * {0} Test(s) Passed with warnings", TestsWithWarnings.Count))
1342       Если FailedTests.Count > 0
1344         Вызывает TestSummary.Add(string.Format(" * {0} Test(s) Failed", FailedTests.Count))
1347       Если IncompleteTests.Count > 0
1349         Вызывает TestSummary.Add(string.Format(" * {0} Test(s) didn't complete", IncompleteTests.Count))
1352       Вызывает Log.Info(" ### Summary")
1353       Вызывает Log.Info(string.Join("\n", TestSummary))
1354       Вызывает Log.Info("")
1358   Если EditorRole.LogSummary.EngineInitialized
1360     Объявляет — string AutomationReportPath = string.Empty;
1361     Объявляет — string AutomationReportURL = string.Empty;
1362     Если GetCachedConfiguration() is AutomationTestConfig Config
1364       Записывает в AutomationReportPath значение Config.ReportExportPath
1365       Записывает в AutomationReportURL значение Config.ReportURL
1367     Если !string.IsNullOrEmpty(AutomationReportPath) || !string.IsNullOrEmpty(AutomationReportURL)
1369       Вызывает Log.Info(" ### Links")
1371       Если string.IsNullOrEmpty(AutomationReportURL) == false
1373         Вызывает Log.Info("  View results here: {URL}", AutomationReportURL)
1376       Если string.IsNullOrEmpty(AutomationReportPath) == false
1378         Вызывает Log.Info("  Open results in UnrealEd from {Path}", AutomationReportPath)
1380       Вызывает Log.Info("")
```

<a id="sym-6725"></a>

## GetErrors

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1390 · method

```
GetErrors()
```

AST · строки 1390–1410

```
1392 Объявляет — List<string> AllErrors = new List<string>(base.GetErrors());
1394 Перебор — foreach (var Role in GetRolesThatFailed())
1396   Если Role.Artifacts.SessionRole.RoleType.IsEditor()
1398     Объявляет — AutomationLogParser Parser = new AutomationLogParser(Role.LogSummary);
1399     Вызывает AllErrors.AddRange( Parser.GetResults().Where(R => R.HasFailed) .SelectMany(R => R.Entries .Where(E => E.Event.Type == EventType.Error) .Distinct().Select(E => string.Format("[test={0}] {1}", R.TestDisplayName, E)) ) )
1409 Возвращает AllErrors
```

<a id="sym-6726"></a>

## GetWarnings

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Automation.cs, строка 1416 · method

```
GetWarnings()
```

AST · строки 1416–1441

```
1418 Объявляет — List<string> AllWarnings = new List<string>(base.GetWarnings());
1420 Если SessionArtifacts == null
1422   Возвращает AllWarnings
1425 Перебор — foreach (var Role in RoleResults)
1427   Если Role.Artifacts.SessionRole.RoleType == UnrealTargetRole.Editor
1429     Объявляет — AutomationLogParser Parser = new AutomationLogParser(Role.LogSummary);
1430     Вызывает AllWarnings.AddRange( Parser.GetResults() .SelectMany(R => R.Entries .Where(E => E.Event.Type == EventType.Warning) .Distinct().Select(E => string.Format("[test={0}] {1}", R.TestDisplayName, E)) ) )
1440 Возвращает AllWarnings
```

<a id="sym-6727"></a>

## BootTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 43 · method

```
BootTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-6728"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 55 · method

```
GetConfiguration()
```

AST · строки 55–71

```
57 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
59 Объявляет — UnrealTestRole Client = Config.RequireRole(UnrealTargetRole.Client);
60 Если string.IsNullOrEmpty(GetCompletionString())
62   Вызывает Client.CommandLineParams.Add("ExecCmds", "Automation SoftQuit")
65 Объявляет — float logIdleTimeout = Globals.Params.ParseValue("LogIdleTimeout", kTimeOutDuration);
66 Если logIdleTimeout > 0
68   Записывает в kTimeOutDuration значение logIdleTimeout
70 Возвращает Config
```

<a id="sym-6729"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 79 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 79–93

```
82 Если !base.StartTest(Pass, InNumPasses)
84   Возвращает false
88 Записывает в LastLogTime значение DateTime.Now
89 Записывает в LogReader значение null
90 Записывает в DidDetectLaunch значение false
92 Возвращает true
```

<a id="sym-6730"></a>

## GetCompletionString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 99 · method

```
GetCompletionString()
```

AST · строки 99–103

```
102 Возвращает null
```

<a id="sym-6731"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 108 · method

```
TickTest()
```

AST · строки 108–150

```
111 Вызывает base.TickTest()
114 Объявляет — IAppInstance RunningInstance = this.TestInstance.RunningRoles.First().AppInstance;
116 Если LogReader == null
118   Записывает в LogReader значение new UnrealLogStreamParser(RunningInstance.GetLogBufferReader())
120 Вызывает LogReader.ReadStream()
122 Объявляет — IEnumerable<string> BusyLogLines = LogReader.GetLogFromEditorBusyChannels();
123 Если BusyLogLines.Any()
125   Записывает в LastLogTime значение DateTime.Now
127   Вызывает BusyLogLines.ToList().ForEach(S => Log.Info("{0}", S))
132 Если (DateTime.Now - LastLogTime).TotalSeconds > kTimeOutDuration
134   Вызывает ReportError("No logfile activity observed in last {Time:0.00} minutes. Ending test", kTimeOutDuration / 60)
135   Вызывает MarkTestComplete()
136   Вызывает SetUnrealTestResult(TestResult.TimedOut)
139 Объявляет — string CompletionString = GetCompletionString();
140 Если !string.IsNullOrEmpty(CompletionString)
142   Если LogReader.GetLogLinesContaining(CompletionString).Any()
144     Вызывает Log.Info("Found '{0}'. Ending Test", GetCompletionString())
145     Вызывает MarkTestComplete()
146     Записывает в DidDetectLaunch значение true
147     Вызывает SetUnrealTestResult(TestResult.Passed)
```

<a id="sym-6732"></a>

## CreateReport

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 161 · method

```
CreateReport(TestResult Result, UnrealTestContext Context, UnrealBuildSource Build, IEnumerable<UnrealRoleResult> InResults, string InArtifactPath)
```

AST · строки 161–193

```
163 Если Result == TestResult.Passed
165   Если !string.IsNullOrEmpty(GetCompletionString()) && !DidDetectLaunch
167     Вызывает Gauntlet.Horde.UpdateStepMessage(Gauntlet.Horde.GauntletHordeStepMessage.FailedToStart)
168     Вызывает ReportError("Failed to detect completion of launch")
171   Иначе
173     Объявляет — bool MissingLogs = false;
175     Перебор — foreach (var RoleResult in InResults)
177       Если !File.Exists(RoleResult.Artifacts.LogPath)
179         Записывает в MissingLogs значение true
180         Вызывает Gauntlet.Horde.UpdateStepMessage(Gauntlet.Horde.GauntletHordeStepMessage.MissingArtifacts)
181         Вызывает ReportError("No log files found for {0}. Were they not retrieved from the device?", RoleResult.Artifacts.SessionRole)
185     Если !MissingLogs
187       Вызывает Log.Info("Found valid log artifacts for test")
192 Возвращает base.CreateReport(GetTestResult())
```

<a id="sym-6733"></a>

## EditorBootTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 201 · method

```
EditorBootTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 201–204

```
203 Пустое тело функции.
```

<a id="sym-6734"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 210 · method

```
GetConfiguration()
```

AST · строки 210–218

```
212 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
214 Вызывает Config.ClearRoles()
215 Объявляет — UnrealTestRole EditorRole = Config.RequireRole(Config.CookedEditor ? UnrealTargetRole.CookedEditor : UnrealTargetRole.Editor);
216 Вызывает EditorRole.CommandLineParams.Add("execcmds", "QUIT_EDITOR")
217 Возвращает Config
```

<a id="sym-6735"></a>

## GetCompletionString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 220 · method

```
GetCompletionString()
```

AST · строки 220–223

```
222 Возвращает null
```

<a id="sym-6736"></a>

## TargetBootTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 231 · method

```
TargetBootTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 231–234

```
233 Пустое тело функции.
```

<a id="sym-6737"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 240 · method

```
GetConfiguration()
```

AST · строки 240–245

```
242 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
243 Вызывает Config.RequireRole(UnrealTargetRole.Client)
244 Возвращает Config
```

<a id="sym-6738"></a>

## BootTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.BootTest.cs, строка 258 · method

```
BootTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 258–262

```
261 Вызывает Log.Warning("Gauntlet.UnrealTest.BootTest is deprecated and will be removed in 4.27. Use UE.BootTest. All arguments are the same")
```

<a id="sym-6739"></a>

## ColdCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ColdCookByTheBook.cs, строка 12 · method

```
ColdCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 12–18

```
14 Записывает в DataCacheFolderPath значение Path.Combine(Context.Options.TempDir, "LocalDataCache")
15 Вызывает RecreateDataCacheFolder()
17 Обновляет BaseEditorCommandLine операцией += с @$" -SharedDataCachePath=None -LocalDataCachePath=""{DataCacheFolderPath}"" -ddc=cold"
```

<a id="sym-6740"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ColdCookByTheBook.cs, строка 20 · method

```
GetConfiguration()
```

AST · строки 20–26

```
22 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
23 Записывает в Config.MaxDuration значение 60 * 60
25 Возвращает Config
```

<a id="sym-6741"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ColdCookByTheBook.cs, строка 28 · method

```
StopTest(StopReason InReason)
```

AST · строки 28–32

```
30 Вызывает DeleteDataCacheFolder()
31 Вызывает base.StopTest(InReason)
```

<a id="sym-6742"></a>

## RecreateDataCacheFolder

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ColdCookByTheBook.cs, строка 34 · method

```
RecreateDataCacheFolder()
```

AST · строки 34–42

```
36 Если Directory.Exists(DataCacheFolderPath)
38   Вызывает DeleteDataCacheFolder()
41 Вызывает Directory.CreateDirectory(DataCacheFolderPath)
```

<a id="sym-6743"></a>

## DeleteDataCacheFolder

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ColdCookByTheBook.cs, строка 44 · method

```
DeleteDataCacheFolder()
```

AST · строки 44–52

```
46 Если !Directory.Exists(DataCacheFolderPath)
48   Завершает вызов без значения
51 Вызывает Directory.Delete(DataCacheFolderPath, true)
```

<a id="sym-6744"></a>

## CookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 17 · method

```
CookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-6745"></a>

## InitTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 22 · method

```
InitTest()
```

AST · строки 22–29

```
24 Вызывает base.InitTest()
26 Записывает в ClientLogParser значение new UnrealLogStreamParser()
28 Вызывает Checker.AddValidation("The client is started", IsClientStarted)
```

<a id="sym-6746"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 31 · method

```
GetConfiguration()
```

AST · строки 31–38

```
33 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
35 Вызывает SetClientRole(Config)
37 Возвращает Config
```

<a id="sym-6747"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 40 · method

```
TickTest()
```

AST · строки 40–45

```
42 Вызывает ReadClientLogStream()
44 Вызывает base.TickTest()
```

<a id="sym-6748"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 47 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 47–56

```
50 Если InArtifacts.SessionRole.RoleType == UnrealTargetRole.Client
52   Записывает в InLog.EngineInitializedPattern значение ClientStartedPattern
55 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6749"></a>

## SetClientRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 58 · method

```
SetClientRole(UnrealTestConfiguration Config)
```

AST · строки 58–64

```
60 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
61 Записывает в ClientRole.DeferredLaunch значение true
63 Обновляет ClientRole.CommandLine операцией += с @" -log -ExecCmds=""Automation SoftQuit"""
```

<a id="sym-6750"></a>

## ReadClientLogStream

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 66 · method

```
ReadClientLogStream()
```

AST · строки 66–76

```
68 Объявляет — IAppInstance ClientApp = CookHelpers.GetRunningInstance(UnrealApp, UnrealTargetRole.Client);
70 Если ClientApp is null
72   Завершает вызов без значения
75 Вызывает ClientLogParser.ReadStream(ClientApp.GetLogBufferReader())
```

<a id="sym-6751"></a>

## IsCookingComplete

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 78 · method

```
IsCookingComplete()
```

AST · строки 78–92

```
80 Объявляет — bool IsCookingComplete = base.IsCookingComplete();
82 Если IsCookingComplete
84   Если !CookHelpers.TryLaunchDeferredRole(UnrealApp.SessionInstance, UnrealTargetRole.Client)
86     Вызывает ReportError($"Couldn't launch the deferred role {UnrealTargetRole.Client}")
87     Вызывает CompleteTest(TestResult.Failed)
91 Возвращает IsCookingComplete
```

<a id="sym-6752"></a>

## IsClientStarted

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBook.cs, строка 94 · method

```
IsClientStarted()
```

AST · строки 94–97

```
96 Возвращает ClientLogParser.GetLogLinesContaining(ClientStartedPattern).Any()
```

<a id="sym-6753"></a>

## CookByTheBookCacheSettings

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 16 · method

```
CookByTheBookCacheSettings(UnrealTestContext InContext)
```

Границы Ctags · строки 16–19

```
18 Вызывает SetupDataCacheSetting()
```

<a id="sym-6754"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 21 · method

```
StopTest(StopReason InReason)
```

AST · строки 21–25

```
23 Вызывает ReverseDataCacheSetting()
24 Вызывает base.StopTest(InReason)
```

<a id="sym-6755"></a>

## SetupDataCacheSetting

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 27 · method

```
SetupDataCacheSetting()
```

AST · строки 27–42

```
29 Объявляет — string ProjectPath = GetProjectPath();
31 Записывает в Setting значение $"[CookPlatformDataCacheSettings]{Environment.NewLine}Texture2D = 1"
32 Записывает в SettingsFilePath значение Path.Combine(ProjectPath, "Config", SettingsFileName)
33 Записывает в SettingsFileContent значение File.ReadAllText(SettingsFilePath)
35 Если DoesOriginalFileContainSetting()
37   Завершает вызов без значения
40 Вызывает RemoveReadOnlyFileAttribute()
41 Вызывает File.AppendAllText(SettingsFilePath, $"{Environment.NewLine}{Setting}")
```

<a id="sym-6756"></a>

## ReverseDataCacheSetting

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 44 · method

```
ReverseDataCacheSetting()
```

AST · строки 44–53

```
46 Если DoesOriginalFileContainSetting()
48   Завершает вызов без значения
51 Вызывает File.WriteAllText(SettingsFilePath, SettingsFileContent)
52 Вызывает SetReadOnlyFileAttribute()
```

<a id="sym-6757"></a>

## RemoveReadOnlyFileAttribute

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 55 · method

```
RemoveReadOnlyFileAttribute()
```

AST · строки 55–59

```
57 Объявляет — FileAttributes EditedAttributes = File.GetAttributes(SettingsFilePath) & ~FileAttributes.ReadOnly;
58 Вызывает File.SetAttributes(SettingsFilePath, EditedAttributes)
```

<a id="sym-6758"></a>

## SetReadOnlyFileAttribute

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 61 · method

```
SetReadOnlyFileAttribute()
```

AST · строки 61–65

```
63 Объявляет — FileAttributes EditedAttributes = File.GetAttributes(SettingsFilePath) | FileAttributes.ReadOnly;
64 Вызывает File.SetAttributes(SettingsFilePath, EditedAttributes)
```

<a id="sym-6759"></a>

## DoesOriginalFileContainSetting

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookCacheSettings.cs, строка 67 · method

```
DoesOriginalFileContainSetting()
```

AST · строки 67–70

```
69 Возвращает SettingsFileContent.Contains(Setting, StringComparison.InvariantCultureIgnoreCase)
```

<a id="sym-6760"></a>

## CookByTheBookEditor

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 32 · method

```
CookByTheBookEditor(UnrealTestContext InContext)
```

Границы Ctags · строки 32–35

```
34 Вызывает CleanContentDir()
```

<a id="sym-6761"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 37 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 37–44

```
39 Объявляет — bool IsStarted = base.StartTest(Pass, InNumPasses);
41 Вызывает InitTest()
43 Возвращает IsStarted
```

<a id="sym-6762"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 46 · method

```
GetConfiguration()
```

AST · строки 46–55

```
48 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
50 Записывает в Config.AllRolesExit значение true
52 Вызывает SetEditorRole(Config, false)
54 Возвращает Config
```

<a id="sym-6763"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 57 · method

```
TickTest()
```

AST · строки 57–76

```
59 Вызывает EditorLogParser.ReadStream()
61 Записывает в CookErrors значение FindCookErrors()
63 Если CookErrors.Any()
65   Вызывает ReportError("There are cook errors. Ending test")
66   Вызывает CompleteTest(TestResult.Failed)
69 Если Checker.PerformValidations() && CookHelpers.HaveAllInstancesExited(UnrealApp)
71   Вызывает ReportInfo("The cooking process was successful, the cooking content is correct. Ending test")
72   Вызывает CompleteTest(TestResult.Passed)
75 Вызывает base.TickTest()
```

<a id="sym-6764"></a>

## InitTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 78 · method

```
InitTest()
```

AST · строки 78–90

```
80 Записывает в CookErrors значение []
82 Записывает в Checker значение new Checker()
83 Вызывает Checker.AddValidation(CookingIsStartedKey, IsCookingStarted)
84 Вызывает Checker.AddValidation(CookingInProgressKey, IsCookingInProgress)
85 Вызывает Checker.AddValidation(CookingCompleteKey, IsCookingComplete)
86 Вызывает Checker.AddValidation(CookingContentIsPlacedCorrectlyKey, IsCookedContentPlacedCorrectly)
88 Вызывает InitEditorLogStreamParser()
89 Вызывает SetupContentProvider()
```

<a id="sym-6765"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 92 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 92–110

```
95 Если InArtifacts.SessionRole.RoleType == UnrealTargetRole.Editor
97   Записывает в InLog.EngineInitializedPattern значение CookingStartedPattern
100 Объявляет — string ErrorDescription = GetExitReason();
102 Если !string.IsNullOrEmpty(ErrorDescription)
104   Записывает в ExitCode значение -1
105   Записывает в ExitReason значение ErrorDescription
106   Возвращает UnrealProcessResult.TestFailure
109 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6766"></a>

## SetEditorRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 112 · method

```
SetEditorRole(UnrealTestConfiguration Config, bool IsDeferred)
```

AST · строки 112–119

```
114 Объявляет — string TargetPlatformName = GetTargetPlatformName();
115 Объявляет — string ZenStoreArg = IsZenStoreUsed ? "-zenstore" : "-skipzenstore";
116 Объявляет — UnrealTestRole EditorRole = CookHelpers.AddRequiredRole(Config, UnrealTargetRole.Editor);
117 Обновляет EditorRole.CommandLine операцией += с $@" {BaseEditorCommandLine} -targetplatform={TargetPlatformName} {ZenStoreArg}"
118 Записывает в EditorRole.DeferredLaunch значение IsDeferred
```

<a id="sym-6767"></a>

## SetupContentProvider

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 121 · method

```
SetupContentProvider()
```

AST · строки 121–133

```
123 Объявляет — ContentProviderConfig Config = new ContentProviderConfig { TargetPlatform = GetTargetPlatform(), TargetPlatformName = GetTargetPlatformName(), ProjectName = Context.Options.Project, IsZenStoreUsed = IsZenStoreUsed };
131 Объявляет — CookedContentProviderFactory ContentProviderFactory = new CookedContentProviderFactory(Config);
132 Записывает в ContentProvider значение ContentProviderFactory.GetProvider()
```

<a id="sym-6768"></a>

## InitEditorLogStreamParser

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 135 · method

```
InitEditorLogStreamParser()
```

AST · строки 135–144

```
137 Если CookHelpers.GetRunningInstance(UnrealApp, UnrealTargetRole.Editor) is not { } EditorApp
139   Завершает вызов без значения
142 Объявляет — ILogStreamReader LogStreamReader = EditorApp.GetLogBufferReader();
143 Записывает в EditorLogParser значение new UnrealLogStreamParser(LogStreamReader)
```

<a id="sym-6769"></a>

## IsCookingStarted

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 146 · method

```
IsCookingStarted()
```

AST · строки 146–149

```
148 Возвращает EditorLogParser.GetLogLinesContaining(CookingStartedPattern).Any()
```

<a id="sym-6770"></a>

## IsCookingInProgress

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 151 · method

```
IsCookingInProgress()
```

AST · строки 151–154

```
153 Возвращает EditorLogParser.GetLogLinesMatchingPattern(CookingInProgressPattern).Any()
```

<a id="sym-6771"></a>

## IsCookingComplete

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 156 · method

```
IsCookingComplete()
```

AST · строки 156–159

```
158 Возвращает EditorLogParser.GetLogLinesContaining(CookingCompletePattern).Any()
```

<a id="sym-6772"></a>

## IsCookedContentPlacedCorrectly

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 161 · method

```
IsCookedContentPlacedCorrectly()
```

AST · строки 161–182

```
163 Если !Checker.HasValidated(CookingCompleteKey)
165   Возвращает false
168 Объявляет — ContentFolder ActualCookedContent = GetActualCookedContent();
169 Объявляет — ContentFolder ExpectedCookedContent = GetExpectedCookedContent();
170 Объявляет — ContentFolderEqualityComparer Comparer = new ContentFolderEqualityComparer();
171 Объявляет — bool IsCookedContentPlacedCorrectly = Comparer.Equals(ExpectedCookedContent, ActualCookedContent);
173 Вызывает ReportInfo(ActualCookedContent.ToString())
175 Если !IsCookedContentPlacedCorrectly
177   Вызывает ReportError("The cooked content is not valid")
178   Вызывает CompleteTest(TestResult.Failed)
181 Возвращает IsCookedContentPlacedCorrectly
```

<a id="sym-6773"></a>

## GetActualCookedContent

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 184 · method

```
GetActualCookedContent()
```

AST · строки 184–190

```
186 Объявляет — string SavedCookedPlatformPath = GetSavedCookedPlatformPath();
187 Объявляет — ContentFolder CookedContent = ContentFolderReader.ReadFolderStructure(SavedCookedPlatformPath, 1);
189 Возвращает CookedContent
```

<a id="sym-6774"></a>

## GetExpectedCookedContent

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 192 · method

```
GetExpectedCookedContent()
```

AST · строки 192–197

```
194 Объявляет — ContentFolder CookedContent = ContentProvider.GetCookedContent();
196 Возвращает CookedContent
```

<a id="sym-6775"></a>

## FindCookErrors

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 199 · method

```
FindCookErrors()
```

AST · строки 199–208

```
201 Объявляет — string[] CookErrors = EditorLogParser .GetEventsFromChannels(["LogCook"]) .Where(E => E.Level == UnrealLog.LogLevel.Error) .Select(E => E.Message) .ToArray();
207 Возвращает CookErrors
```

<a id="sym-6776"></a>

## CleanContentDir

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 210 · method

```
CleanContentDir()
```

AST · строки 210–220

```
212 Объявляет — string SavedCookedPath = GetSavedCookedPath();
214 Если !Directory.Exists(SavedCookedPath)
216   Завершает вызов без значения
219 Вызывает Directory.Delete(SavedCookedPath, true)
```

<a id="sym-6777"></a>

## GetExitReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 222 · method

```
GetExitReason()
```

AST · строки 222–239

```
224 Объявляет — StringBuilder ErrorBuilder = new StringBuilder();
226 Если CookErrors.Any()
228   Вызывает ErrorBuilder.Append($"There are cook errors: {string.Join("\n", CookErrors)}")
231 Объявляет — string[] FailedEvents = GetFailedValidations();
233 Если FailedEvents.Any()
235   Вызывает ErrorBuilder.Append($"The expected events in the logs have not occurred: {string.Join("\n", FailedEvents)}")
238 Возвращает ErrorBuilder.ToString()
```

<a id="sym-6778"></a>

## GetFailedValidations

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 241 · method

```
GetFailedValidations()
```

AST · строки 241–247

```
243 Возвращает Checker.Validations.Values .Where(I => !I.IsValidated) .Select(I => I.ActionKey) .ToArray()
```

<a id="sym-6779"></a>

## GetSavedPath

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 249 · method

```
GetSavedPath()
```

AST · строки 249–255

```
251 Объявляет — string ProjectPath = GetProjectPath();
252 Объявляет — string SavedPath = Path.Combine(ProjectPath, "Saved");
254 Возвращает SavedPath
```

<a id="sym-6780"></a>

## GetProjectPath

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 257 · method

```
GetProjectPath()
```

AST · строки 257–263

```
259 Объявляет — string NormalizedProjectFilePath = Context.Options.ProjectPath.ToNormalizedPath();
260 Объявляет — string ProjectPath = Path.GetDirectoryName(NormalizedProjectFilePath) ?? string.Empty;
262 Возвращает ProjectPath
```

<a id="sym-6781"></a>

## GetSavedCookedPlatformPath

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 265 · method

```
GetSavedCookedPlatformPath()
```

AST · строки 265–272

```
267 Объявляет — string SavedCookedPath = GetSavedCookedPath();
268 Объявляет — string TargetPlatformName = GetTargetPlatformName();
269 Объявляет — string SavedCookedPlatformPath = Path.Combine(SavedCookedPath, TargetPlatformName);
271 Возвращает SavedCookedPlatformPath
```

<a id="sym-6782"></a>

## GetSavedCookedPath

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 274 · method

```
GetSavedCookedPath()
```

AST · строки 274–280

```
276 Объявляет — string SavedPath = GetSavedPath();
277 Объявляет — string SavedCookedPath = Path.Combine(SavedPath, "Cooked");
279 Возвращает SavedCookedPath
```

<a id="sym-6783"></a>

## GetTargetPlatform

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 282 · method

```
GetTargetPlatform()
```

AST · строки 282–287

```
284 Объявляет — UnrealTargetPlatform TargetPlatform = Context.GetRoleContext(UnrealTargetRole.Editor).Platform;
286 Возвращает TargetPlatform
```

<a id="sym-6784"></a>

## GetTargetPlatformName

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 289 · method

```
GetTargetPlatformName()
```

AST · строки 289–295

```
291 Объявляет — UnrealTargetPlatform TargetPlatform = GetTargetPlatform();
292 Объявляет — string TargetPlatformName = UnrealHelpers.GetPlatformName(TargetPlatform, UnrealTargetRole.Editor, false);
294 Возвращает TargetPlatformName
```

<a id="sym-6785"></a>

## CompleteTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditor.cs, строка 297 · method

```
CompleteTest(TestResult TestResult)
```

AST · строки 297–301

```
299 Вызывает MarkTestComplete()
300 Вызывает SetUnrealTestResult(TestResult)
```

<a id="sym-6786"></a>

## CookByTheBookEditors

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditors.cs, строка 15 · method

```
CookByTheBookEditors(UnrealTestContext InContext)
```

Границы Ctags · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-6787"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditors.cs, строка 20 · method

```
CleanupTest()
```

AST · строки 20–23

```
22 Записывает в IsEditorRestarted значение false
```

<a id="sym-6788"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditors.cs, строка 25 · method

```
GetConfiguration()
```

AST · строки 25–32

```
27 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
29 Вызывает SetEditorRole(Config, true)
31 Возвращает Config
```

<a id="sym-6789"></a>

## RestartEditorRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditors.cs, строка 34 · method

```
RestartEditorRole()
```

AST · строки 34–50

```
36 Вызывает ReportInfo("Restart the editor")
38 Вызывает StopRunningRoles()
39 Вызывает MarkTestStarted()
41 Если !CookHelpers.TryLaunchDeferredRole(UnrealApp.SessionInstance, UnrealTargetRole.Editor)
43   Вызывает ReportError($"Couldn't launch the deferred role {UnrealTargetRole.Editor}")
44   Вызывает CompleteTest(TestResult.Failed)
45   Завершает вызов без значения
48 Записывает в IsEditorRestarted значение true
49 Вызывает InitTest()
```

<a id="sym-6790"></a>

## StopRunningRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookByTheBookEditors.cs, строка 52 · method

```
StopRunningRoles()
```

AST · строки 52–69

```
54 Объявляет — IAppInstance[] RunningInstances = CookHelpers.GetRunningInstances(UnrealApp);
56 Если !RunningInstances.Any()
58   Вызывает ReportError("Couldn't stop the running roles")
59   Вызывает CompleteTest(TestResult.Failed)
60   Завершает вызов без значения
63 Вызывает ReportInfo("Shutting down the running roles")
65 Перебор — foreach (IAppInstance RunningInstance in RunningInstances)
67   Вызывает RunningInstance.Kill()
```

<a id="sym-6791"></a>

## GetHeartbeatLogCategories

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 29 · method

```
GetHeartbeatLogCategories()
```

AST · строки 29–29

```
29 Результат выражения — LogCategories
```

<a id="sym-6792"></a>

## CookOnTheFly

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 34 · method

```
CookOnTheFly(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-6793"></a>

## GetStartedCookServerString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 39 · method

```
GetStartedCookServerString()
```

AST · строки 39–42

```
41 Возвращает "Unreal Network File Server is ready"
```

<a id="sym-6794"></a>

## GetClientConnectedString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 44 · method

```
GetClientConnectedString()
```

AST · строки 44–47

```
46 Возвращает "Client connected"
```

<a id="sym-6795"></a>

## GetCookingRequestString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 49 · method

```
GetCookingRequestString()
```

AST · строки 49–52

```
51 Возвращает "Received cook request"
```

<a id="sym-6796"></a>

## GetCookingProcessString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 54 · method

```
GetCookingProcessString()
```

AST · строки 54–57

```
56 Возвращает "Cooked packages"
```

<a id="sym-6797"></a>

## GetGameStartString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 59 · method

```
GetGameStartString()
```

AST · строки 59–62

```
61 Возвращает "Starting Game"
```

<a id="sym-6798"></a>

## GetCookModeString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 64 · method

```
GetCookModeString()
```

AST · строки 64–67

```
66 Возвращает "CookMode=CookOnTheFly"
```

<a id="sym-6799"></a>

## GetEngineInitializedString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 69 · method

```
GetEngineInitializedString()
```

AST · строки 69–72

```
71 Возвращает "Engine is initialized"
```

<a id="sym-6800"></a>

## GetReceivedPackagesCookedString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 74 · method

```
GetReceivedPackagesCookedString()
```

AST · строки 74–77

```
76 Возвращает "Received 'PackagesCooked' message"
```

<a id="sym-6801"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 79 · method

```
GetConfiguration()
```

AST · строки 79–103

```
81 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
82 Объявляет — UnrealTestRole EditorRole = Config.RequireRole(UnrealTargetRole.Editor);
83 Обновляет EditorRole.CommandLine операцией += с "-run=cook -cookonthefly -zenstore -log"
85 Объявляет — UnrealTargetPlatform TargetPlatform = Context.GetRoleContext(Config.GetMainRequiredRole().Type).Platform;
86 Записывает в CookedProjectDirectoryPath значение Path.GetDirectoryName(Context.Options.ProjectPath.ToNormalizedPath())
87 Объявляет — string ProjectName = Context.Options.Project;
88 Объявляет — string TargetPlatformName = UnrealHelpers.GetPlatformName(TargetPlatform, UnrealTargetRole.Editor, false);
89 Записывает в SavedCookedPath значение Path.Combine(CookedProjectDirectoryPath, "Saved", "Cooked")
90 Записывает в CookedSettingsFilePath значение Path.Combine(SavedCookedPath, TargetPlatformName, ProjectName, "Metadata", "CookedSettings.txt")
92 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
93 Объявляет — string HostIP = UnrealHelpers.GetHostIpAddress();
94 Если HostIP == null
96   Выбрасывает исключение — throw new AutomationException("Could not find local IP address");
99 Записывает в ClientRole.DeferredLaunch значение true
100 Обновляет ClientRole.CommandLine операцией += с string.Format("-cookonthefly -filehostip=\"{0}\" -log -LogCmds=\"LogCookOnTheFly Verbose\"", HostIP)
102 Возвращает Config
```

<a id="sym-6802"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 105 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 105–115

```
107 Если !base.StartTest(Pass, InNumPasses)
109   Возвращает false
112 Записывает в StartTime значение DateTime.Now
114 Возвращает true
```

<a id="sym-6803"></a>

## AttachToEditorLog

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 117 · method

```
AttachToEditorLog()
```

AST · строки 117–126

```
119 Если TestInstance.EditorApp != null
121   Записывает в EditorLogParser значение new(TestInstance.EditorApp.GetLogBufferReader())
122   Возвращает true
125 Возвращает false
```

<a id="sym-6804"></a>

## AttachToClientLog

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 128 · method

```
AttachToClientLog()
```

AST · строки 128–149

```
130 Если TestInstance.ClientApps.Any()
132   Записывает в ClientLogParser значение new(TestInstance.ClientApps.First().GetLogBufferReader())
133   Записывает в ClientCookOnTheFlyCheckers значение new()
134   Вызывает ClientCookOnTheFlyCheckers.AddValidation( "Client Engine initialization", new(() => ClientLogParser.GetLogLinesContaining(GetEngineInitializedString()).Any()) )
137   Вызывает ClientCookOnTheFlyCheckers.AddValidation( "Client Game started", new(() => ClientLogParser.GetLogLinesContaining(GetGameStartString()).Any()) )
140   Вызывает ClientCookOnTheFlyCheckers.AddValidation( "Client Received cooked packages", new(() => ClientLogParser.GetLogLinesContaining(GetReceivedPackagesCookedString()).Any()) )
144   Возвращает true
148 Возвращает false
```

<a id="sym-6805"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 151 · method

```
TickTest()
```

AST · строки 151–286

```
153 Вызывает base.TickTest()
155 Если EditorLogParser == null && !AttachToEditorLog()
157   Вызывает Phases.Start("Start Cook Server")
158   Завершает вызов без значения
161 Объявляет — const int TimeoutDuration = 10;
162 Если (DateTime.Now - StartTime).TotalMinutes > TimeoutDuration
164   Вызывает ReportError("No logfile activity observed in last {0} minutes. Ending test", TimeoutDuration)
165   Вызывает MarkTestComplete()
166   Вызывает SetUnrealTestResult(Gauntlet.TestResult.TimedOut)
169 Объявляет — IAppInstance EditorInstance = TestInstance.EditorApp;
170 Если EditorInstance == null
172   Вызывает ReportError("Editor instance shouldn't be null")
173   Вызывает MarkTestComplete()
174   Вызывает SetUnrealTestResult(Gauntlet.TestResult.Failed)
177 Вызывает EditorLogParser.ReadStream()
178 Если !ServerStarted
180   Объявляет — string CompletionString = GetStartedCookServerString();
181   Если EditorLogParser.GetLogLinesContaining(CompletionString).Any()
183     Вызывает ReportInfo("Found '{0}'. Cook Server Started", CompletionString)
184     Записывает в ServerStarted значение true
185     Вызывает Phases.Get("Start Cook Server")?.End()
186     Вызывает Phases.Start("Start Client")
190 Если ServerStarted && !DeferredClientStarted
192   Если !CookHelpers.TryLaunchDeferredRole(UnrealApp.SessionInstance, UnrealTargetRole.Client)
194     Вызывает ReportError($"Couldn't launch the deferred role {UnrealTargetRole.Client}")
195     Вызывает MarkTestComplete()
196     Вызывает SetUnrealTestResult(TestResult.Failed)
197     Завершает вызов без значения
200   Записывает в DeferredClientStarted значение true
201   Вызывает Phases.Get("Start Client")?.End()
202   Вызывает Phases.Start("Connect to Client")
205 Если !ClientConnected
207   Объявляет — string ClientConnectedString = GetClientConnectedString();
209   Если EditorLogParser.GetLogLinesContaining(ClientConnectedString).Any()
211     Вызывает ReportInfo("Found '{0}'. Client connected", ClientConnectedString)
212     Записывает в ClientConnected значение true
213     Вызывает Phases.Get("Connect to Client")?.End()
214     Вызывает Phases.Start("Change CookOnTheFly Mode")
218 Если !CookingRequest
220   Объявляет — string CookingRequestString = GetCookingRequestString();
222   Если EditorLogParser.GetLogLinesContaining(CookingRequestString).Any()
224     Вызывает ReportInfo("Found '{0}'. Cooking request exists", CookingRequestString)
225     Записывает в CookingRequest значение true
226     Вызывает Phases.Get("Get Cooking Request")?.End()
227     Вызывает Phases.Start("Check for active CookOnTheFly Channel")
231 Если !CookingProcessStarted
233   Записывает в CookingProcessStarted значение EditorLogParser.GetLogLinesContaining(GetCookingProcessString()).Any()
236 Если CookingProcessStarted && !CookOnTheFlyModeChange && File.Exists(CookedSettingsFilePath)
238   Объявляет — string CookedSettingsFileText = File.ReadAllText(CookedSettingsFilePath);
239   Объявляет — string CookModeString = GetCookModeString();
240   Объявляет — DateTime CookedDirectoryLastModifiedTime = File.GetLastWriteTime(SavedCookedPath);
241   Если CookedSettingsFileText.Contains(CookModeString) && (CookedDirectoryLastModifiedTime>StartTime)
243     Вызывает ReportInfo("Found '{0}'. The cook mode changed for the project", CookModeString)
244     Записывает в CookOnTheFlyModeChange значение true
245     Вызывает Phases.Get("Change CookOnTheFly Mode")?.End()
246     Вызывает Phases.Start("Get Cooking Request")
250 Если CookOnTheFlyModeChange
252   Объявляет — IAppInstance[] ClientInstances = TestInstance.ClientApps;
253   Объявляет — IAppInstance ClientInstance = null;
254   Если ClientInstances.Count().Equals(1)
256     Записывает в ClientInstance значение ClientInstances.First()
259   Иначе
260     Вызывает ReportError("There should only be one client instance")
261     Вызывает MarkTestComplete()
262     Вызывает SetUnrealTestResult(Gauntlet.TestResult.Failed)
265   Если ClientInstance == null
267     Вызывает ReportError("Client instance shouldn't be null")
268     Вызывает MarkTestComplete()
269     Вызывает SetUnrealTestResult(Gauntlet.TestResult.Failed)
272   Если ClientLogParser == null && !AttachToClientLog()
274     Завершает вызов без значения
277   Вызывает ClientLogParser.ReadStream()
278   Если ClientCookOnTheFlyCheckers.PerformValidations() && CookingProcessStarted
280     Вызывает ReportInfo("Found '{0}', '{1}', '{2}'. The CookOnTheFly log channel is active. The cooking process is taking place.", GetGameStartString(), GetCookingProcessString(), GetReceivedPackagesCookedString())
281     Вызывает Phases.Get("Check for active CookOnTheFly Channel")?.End()
282     Вызывает MarkTestComplete()
283     Вызывает SetUnrealTestResult(Gauntlet.TestResult.Passed)
```

<a id="sym-6806"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookOnTheFly.cs, строка 288 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 288–296

```
290 Если InArtifacts.SessionRole.RoleType == UnrealTargetRole.Editor
292   Записывает в InLog.EngineInitializedPattern значение GetStartedCookServerString()
295 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6807"></a>

## CookSinglePackageByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 16 · method

```
CookSinglePackageByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 16–21

```
18 Записывает в Map значение Context.TestParams.ParseValue("map", string.Empty)
19 Записывает в IsWorldPartitionMap значение Context.TestParams.ParseParam("worldpartitionmap")
20 Обновляет BaseEditorCommandLine операцией += с $" -map={Map} -cooksinglepackagenorefs"
```

<a id="sym-6808"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 23 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 23–34

```
25 Объявляет — bool IsStarted = base.StartTest(Pass, InNumPasses);
27 Если string.IsNullOrEmpty(Map)
29   Вызывает ReportError("A map is not set")
30   Вызывает CompleteTest(TestResult.Failed)
33 Возвращает IsStarted
```

<a id="sym-6809"></a>

## IsCookedContentPlacedCorrectly

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 36 · method

```
IsCookedContentPlacedCorrectly()
```

AST · строки 36–50

```
38 Если !Checker.HasValidated(CookingCompleteKey)
40   Возвращает false
43 Объявляет — string SavedCookedPlatformPath = GetSavedCookedPlatformPath();
45 Объявляет — bool bIsSinglePackageCorrect = IsSinglePackageCorrect(SavedCookedPlatformPath);
47 Возвращает IsWorldPartitionMap ? bIsSinglePackageCorrect && AreStreamingPartsCorrect(SavedCookedPlatformPath) : bIsSinglePackageCorrect
```

<a id="sym-6810"></a>

## IsSinglePackageCorrect

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 52 · method

```
IsSinglePackageCorrect(string SavedCookedPlatformPath)
```

AST · строки 52–69

```
54 Объявляет — FileInfo[] MapFiles = DirectoryUtils .FindMatchingFiles(SavedCookedPlatformPath, @$"^{Map}\.(uexp|umap)$", -1) .ToArray();
57 Объявляет — FileInfo[] AssetFiles = DirectoryUtils .FindMatchingFiles(SavedCookedPlatformPath, @"^.*\.uasset$", -1) .ToArray();
61 Объявляет — bool IsSinglePackageCorrect = MapFiles.Length == 2 && !AssetFiles.Any();
63 Если IsSinglePackageCorrect
65   Вызывает ReportInfo($"The target package is cooked and correct: {GetFileNames(MapFiles)}")
68 Возвращает IsSinglePackageCorrect
```

<a id="sym-6811"></a>

## AreStreamingPartsCorrect

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 71 · method

```
AreStreamingPartsCorrect(string SavedCookedPlatformPath)
```

AST · строки 71–87

```
73 Объявляет — FileInfo[] StreamingParts = DirectoryUtils .FindMatchingFiles(SavedCookedPlatformPath, @$"^(?!{Map}\.(uexp|umap)$).*\.(uexp|umap)$", -1) .ToArray();
77 Объявляет — bool AreStreamingPartsCorrect = StreamingParts.Any() && StreamingParts.All(F => GeneratedFolder.Equals(F.Directory?.Name, StringComparison.InvariantCultureIgnoreCase));
81 Если AreStreamingPartsCorrect
83   Вызывает ReportInfo($"The streaming parts of the map are in the _Generated_ folder: {GetFileNames(StreamingParts)}")
86 Возвращает AreStreamingPartsCorrect
```

<a id="sym-6812"></a>

## GetFileNames

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.CookSinglePackageByTheBook.cs, строка 89 · method

```
GetFileNames(FileInfo[] Files)
```

AST · строки 89–92

```
91 Возвращает $"\n{string.Join("\n", Files.Select(F => F.Name))}"
```

<a id="sym-6813"></a>

## TestEnsuresAreCaught

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 16 · method

```
TestEnsuresAreCaught(UnrealTestContext InContext)
```

Границы Ctags · строки 16–20

```
19 Записывает в ErrorType значение ErrorTypes.Ensure
```

<a id="sym-6814"></a>

## TestChecksAreCaught

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 28 · method

```
TestChecksAreCaught(UnrealTestContext InContext)
```

Границы Ctags · строки 28–32

```
31 Записывает в ErrorType значение ErrorTypes.Check
```

<a id="sym-6815"></a>

## TestFatalErrorsAreCaught

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 40 · method

```
TestFatalErrorsAreCaught(UnrealTestContext InContext)
```

Границы Ctags · строки 40–44

```
43 Записывает в ErrorType значение ErrorTypes.Fatal
```

<a id="sym-6816"></a>

## TestCrashesAreCaught

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 52 · method

```
TestCrashesAreCaught(UnrealTestContext InContext)
```

Границы Ctags · строки 52–56

```
55 Записывает в ErrorType значение ErrorTypes.GPF
```

<a id="sym-6817"></a>

## ErrorTestBase

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 77 · method

```
ErrorTestBase(UnrealTestContext InContext)
```

Границы Ctags · строки 77–83

```
80 Записывает в ErrorType значение ErrorTypes.Check
81 Записывает в ErrorDelay значение 5
82 Записывает в Server значение false
```

<a id="sym-6818"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 85 · method

```
GetConfiguration()
```

AST · строки 85–115

```
87 Объявляет — UnrealGame.UnrealTestConfig Config = base.GetConfiguration();
89 Объявляет — string ErrorParam = Context.TestParams.ParseValue("ErrorType", null);
91 Если string.IsNullOrEmpty(ErrorParam) == false
93   Записывает в ErrorType значение (ErrorTypes)Enum.Parse(typeof(ErrorTypes), ErrorParam)
96 Записывает в ErrorDelay значение Context.TestParams.ParseValue("ErrorDelay", ErrorDelay)
97 Записывает в Server значение Context.TestParams.ParseParam("Server")
99 Объявляет — string Args = string.Format(" -errortest.type={0} -errortest.delay={1}", ErrorType, ErrorDelay);
101 Если Server
103   Объявляет — var ServerRole = Config.RequireRole(UnrealTargetRole.Server);
104   Вызывает ServerRole.Controllers.Add("ErrorTest")
105   Обновляет ServerRole.CommandLine операцией += с Args
108 Иначе
109   Объявляет — var ClientRole = Config.RequireRole(UnrealTargetRole.Client);
110   Вызывает ClientRole.Controllers.Add("ErrorTest")
111   Обновляет ClientRole.CommandLine операцией += с Args
114 Возвращает Config
```

<a id="sym-6819"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ErrorTest.cs, строка 117 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 117–216

```
119 Объявляет — string LocalReason = "";
121 Объявляет — TestResult FinalResult = TestResult.Invalid;
122 Если ErrorType == ErrorTypes.Ensure
125   Объявляет — int EnsureCount = InLog.Ensures.Count();
126   Объявляет — int CallstackLength = EnsureCount > 0 ? InLog.Ensures.First().Callstack.Length : 0;
128   Если EnsureCount == 0
130     Записывает в FinalResult значение TestResult.Failed
131     Записывает в LocalReason значение string.Format("No ensure error found for failure of type {0}", ErrorType)
133   Иначе
133     Если EnsureCount != 1
135       Записывает в FinalResult значение TestResult.Failed
136       Записывает в LocalReason значение string.Format("Incorrect ensure count found for failure of type {0}", ErrorType)
138     Иначе
138       Если CallstackLength == 0
140         Записывает в FinalResult значение TestResult.Failed
141         Записывает в LocalReason значение string.Format("No callstack error found for failure of type {0}", ErrorType)
144       Иначе
145         Записывает в FinalResult значение TestResult.Passed
146         Записывает в LocalReason значение string.Format("Found {0} ensures, test result = {1}", EnsureCount, FinalResult)
150 Иначе
151   Если InLog.FatalError == null
153     Записывает в FinalResult значение TestResult.Failed
154     Вызывает Log.Info("No fatal error found for failure of type {0}", ErrorType)
156   Иначе
156     Если InLog.FatalError.Callstack.Length == 0
158       Записывает в FinalResult значение TestResult.Failed
159       Вызывает Log.Info("No callstack found for failure of type {0}", ErrorType)
162     Иначе
164       Если ErrorType == ErrorTypes.Check
166         Если !InLog.FatalError.Message.ToLower().Contains("assertion failed")
168           Записывает в FinalResult значение TestResult.Failed
169           Записывает в LocalReason значение string.Format("Unexpected assertion message")
172         Иначе
173           Записывает в FinalResult значение TestResult.Passed
175         Вызывает Log.Info("Assertion message was {0}", InLog.FatalError.Message)
177       Иначе
177         Если ErrorType == ErrorTypes.Fatal
179           Если !InLog.FatalError.Message.ToLower().Contains("fatal erro")
181             Записывает в FinalResult значение TestResult.Failed
182             Записывает в LocalReason значение string.Format("Unexpected Fatal Error message")
185           Иначе
186             Записывает в FinalResult значение TestResult.Passed
189           Вызывает Log.Info("Fatal Error message was {0}", InLog.FatalError.Message)
191         Иначе
191           Если ErrorType == ErrorTypes.GPF
193             Если !InLog.FatalError.Message.ToLower().Contains("exception")
195               Записывает в FinalResult значение TestResult.Failed
196               Записывает в LocalReason значение string.Format("Unexpected exception message")
199             Иначе
200               Записывает в FinalResult значение TestResult.Passed
203             Вызывает Log.Info("Exception message was {0}", InLog.FatalError.Message)
208 Если FinalResult != TestResult.Invalid
210   Записывает в ExitCode значение (FinalResult == TestResult.Passed) ? 0 : 6
211   Записывает в ExitReason значение LocalReason
212   Возвращает FinalResult == TestResult.Passed ? UnrealProcessResult.ExitOk : UnrealProcessResult.TestFailure
215 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6820"></a>

## FastCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.FastCookByTheBook.cs, строка 9 · method

```
FastCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 9–12

```
11 Обновляет BaseEditorCommandLine операцией += с " -fastcook"
```

<a id="sym-6821"></a>

## GetExpectedCookedContent

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.FastCookByTheBook.cs, строка 14 · method

```
GetExpectedCookedContent()
```

AST · строки 14–20

```
16 Объявляет — ContentFolder CookedContent = base.GetExpectedCookedContent();
17 Вызывает CookedContent.Files.Add("Fastcook.txt")
19 Возвращает CookedContent
```

<a id="sym-6822"></a>

## IncrementalCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 17 · method

```
IncrementalCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 17–21

```
19 Записывает в IsZenStoreUsed значение true
20 Обновляет BaseEditorCommandLine операцией += с $" -cookincremental -userdir={Context.Options.ProjectPath.Directory.FullName} -CookIncrementalAllowAllClasses -CookIncrementallyModifiedDiagnostics"
```

<a id="sym-6823"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 23 · method

```
GetConfiguration()
```

AST · строки 23–30

```
25 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
27 Вызывает SetClientRoles(Config)
29 Возвращает Config
```

<a id="sym-6824"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 32 · method

```
TickTest()
```

AST · строки 32–42

```
34 Вызывает ReadClientLogStream()
36 Вызывает base.TickTest()
38 Если !IsEditorRestarted && Checker.HasValidated(ClientStartedKey)
40   Вызывает RestartEditorRole()
```

<a id="sym-6825"></a>

## InitTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 44 · method

```
InitTest()
```

AST · строки 44–61

```
46 Вызывает base.InitTest()
48 Записывает в ClientLogParser значение new UnrealLogStreamParser()
49 Вызывает Checker.AddValidation(ClientStartedKey, IsClientStarted)
51 Если !IsEditorRestarted
53   Вызывает Checker.AddValidation("Full cook is detected", IsFullCook)
54   Вызывает Checker.AddValidation("Cooked Packages number greater then 0", AreCookedPackages)
57 Иначе
58   Вызывает Checker.AddValidation("Incremental cook is detected", IsIncrementalCook)
59   Вызывает Checker.AddValidation("Cooked Packages number is equal to 0", NoCookedPackages)
```

<a id="sym-6826"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 63 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 63–72

```
66 Если InArtifacts.SessionRole.RoleType == UnrealTargetRole.Client
68   Записывает в InLog.EngineInitializedPattern значение "Starting Game"
71 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6827"></a>

## IsCookingComplete

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 74 · method

```
IsCookingComplete()
```

AST · строки 74–88

```
76 Объявляет — bool IsCookingComplete = base.IsCookingComplete();
78 Если IsCookingComplete
80   Если !CookHelpers.TryLaunchDeferredRole(UnrealApp.SessionInstance, UnrealTargetRole.Client)
82     Вызывает ReportError($"Couldn't launch the deferred role {UnrealTargetRole.Client}")
83     Вызывает CompleteTest(TestResult.Failed)
87 Возвращает IsCookingComplete
```

<a id="sym-6828"></a>

## SetClientRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 90 · method

```
SetClientRoles(UnrealTestConfiguration Config)
```

AST · строки 90–99

```
92 Объявляет — UnrealTestRole[] ClientRoles = Config.RequireRoles(UnrealTargetRole.Client, 2).ToArray();
94 Перебор — foreach (UnrealTestRole ClientRole in ClientRoles)
96   Записывает в ClientRole.DeferredLaunch значение true
97   Обновляет ClientRole.CommandLine операцией += с @" -log -ExecCmds=""Automation SoftQuit"""
```

<a id="sym-6829"></a>

## ReadClientLogStream

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 101 · method

```
ReadClientLogStream()
```

AST · строки 101–111

```
103 Объявляет — IAppInstance ClientApp = CookHelpers.GetRunningInstance(UnrealApp, UnrealTargetRole.Client);
105 Если ClientApp is null
107   Завершает вызов без значения
110 Вызывает ClientLogParser.ReadStream(ClientApp.GetLogBufferReader())
```

<a id="sym-6830"></a>

## IsClientStarted

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 113 · method

```
IsClientStarted()
```

AST · строки 113–113

```
113 Результат выражения — ClientLogParser.GetLogLinesContaining("Starting Game").Any()
```

<a id="sym-6831"></a>

## AreCookedPackages

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 114 · method

```
AreCookedPackages()
```

AST · строки 114–114

```
114 Результат выражения — EditorLogParser.GetLogLinesMatchingPattern(@"Packages Cooked:\s*[1-9]\d*").Any()
```

<a id="sym-6832"></a>

## NoCookedPackages

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 115 · method

```
NoCookedPackages()
```

AST · строки 115–115

```
115 Результат выражения — EditorLogParser.GetLogLinesContaining("Packages Cooked: 0").Any()
```

<a id="sym-6833"></a>

## IsIncrementalCook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 116 · method

```
IsIncrementalCook()
```

AST · строки 116–116

```
116 Результат выражения — EditorLogParser.GetLogLinesContaining("INCREMENTAL COOK DEPENDENCIES: Enabled").Any()
```

<a id="sym-6834"></a>

## IsFullCook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IncrementalCookByTheBook.cs, строка 117 · method

```
IsFullCook()
```

AST · строки 117–117

```
117 Результат выражения — EditorLogParser.GetLogLinesContaining("FULL COOK: -cookincremental was specified").Any()
```

<a id="sym-6835"></a>

## InstallOnly

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.InstallOnly.cs, строка 22 · method

```
InstallOnly(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 22–25

```
24 Пустое тело функции.
```

<a id="sym-6836"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.InstallOnly.cs, строка 31 · method

```
GetConfiguration()
```

AST · строки 31–47

```
33 Объявляет — InstallOnlyConfiguration Config = base.GetConfiguration();
34 Цикл — for (int i = 0; i < Config.ClientCount; i++)
36   Записывает в Config.RequireRole(UnrealTargetRole.Client).InstallOnly значение true
38 Цикл — for (int i = 0; i < Config.ServerCount; i++)
40   Записывает в Config.RequireRole(UnrealTargetRole.Server).InstallOnly значение true
44 Записывает в Config.WriteTestResultsForHorde значение false
46 Возвращает Config
```

<a id="sym-6837"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.InstallOnly.cs, строка 52 · method

```
TickTest()
```

AST · строки 52–56

```
54 Вызывает MarkTestComplete()
55 Вызывает SetTestResult(TestResult.Passed)
```

<a id="sym-6838"></a>

## InterruptedCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.InterruptedCookByTheBook.cs, строка 9 · method

```
InterruptedCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-6839"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.InterruptedCookByTheBook.cs, строка 14 · method

```
TickTest()
```

AST · строки 14–22

```
16 Вызывает base.TickTest()
18 Если !IsEditorRestarted && Checker.HasValidated(CookingInProgressKey)
20   Вызывает RestartEditorRole()
```

<a id="sym-6840"></a>

## IterativeCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 24 · method

```
IterativeCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 24–28

```
26 Записывает в PacketsStatistics значение []
27 Обновляет BaseEditorCommandLine операцией += с " -cookcultures=en -IgnoreIniSettingsOutOfDate -legacyiterative"
```

<a id="sym-6841"></a>

## InitTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 30 · method

```
InitTest()
```

AST · строки 30–37

```
32 Вызывает base.InitTest()
34 Вызывает Checker.AddValidation(IterativeCookKey, IsIterativeCook)
35 Вызывает Checker.AddValidation(StatisticsShownKey, ArePacketStatisticsShown)
36 Вызывает Checker.AddValidation(DiffTotalKey, IsNumberOfDifferentPackagesZero)
```

<a id="sym-6842"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 39 · method

```
TickTest()
```

AST · строки 39–48

```
41 Вызывает base.TickTest()
43 Если !IsEditorRestarted && Checker.HasValidated(StatisticsShownKey)
45   Вызывает RestartEditorRole()
46   Вызывает Checker.AddValidation(PacketsSkippedKey, AreCookedPacketsSkipped)
```

<a id="sym-6843"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 50 · method

```
GetConfiguration()
```

AST · строки 50–56

```
52 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
53 Записывает в Config.MaxDuration значение 60 * 20
55 Возвращает Config
```

<a id="sym-6844"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 58 · method

```
CleanupTest()
```

AST · строки 58–62

```
60 Записывает в PacketsStatistics значение []
61 Вызывает base.CleanupTest()
```

<a id="sym-6845"></a>

## ArePacketStatisticsShown

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 64 · method

```
ArePacketStatisticsShown()
```

AST · строки 64–82

```
66 Объявляет — string MatchedLine = EditorLogParser.GetLogLinesContaining(PacketsStatisticsPattern).FirstOrDefault();
68 Если MatchedLine == null
70   Возвращает false
73 Объявляет — Match Match = Regex.Match(MatchedLine, DetailedPacketsStatisticsPattern);
75 Если !Match.Success
77   Возвращает false
80 Вызывает PacketsStatistics.Add((Match.Groups[1].Value, Match.Groups[2].Value))
81 Возвращает true
```

<a id="sym-6846"></a>

## AreCookedPacketsSkipped

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 84 · method

```
AreCookedPacketsSkipped()
```

AST · строки 84–87

```
86 Возвращает PacketsStatistics.Count == 2 && PacketsStatistics.First().Cooked == PacketsStatistics.Last().Skipped
```

<a id="sym-6847"></a>

## IsIterativeCook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 89 · method

```
IsIterativeCook()
```

AST · строки 89–92

```
91 Возвращает EditorLogParser.GetLogLinesContaining(IterativePattern).Any()
```

<a id="sym-6848"></a>

## IsNumberOfDifferentPackagesZero

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.IterativeCookByTheBook.cs, строка 94 · method

```
IsNumberOfDifferentPackagesZero()
```

AST · строки 94–97

```
96 Возвращает EditorLogParser.GetLogLinesContaining(DiffTotalPattern).Any()
```

<a id="sym-6849"></a>

## DedicatedServer

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 19 · method

```
DedicatedServer(UnrealTestContext InContext)
```

Границы Ctags · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-6850"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 23 · method

```
GetConfiguration()
```

AST · строки 23–40

```
25 Объявляет — EpicGameTestConfig Config = base.GetConfiguration();
26 Записывает в Config.PreAssignAccount значение false
27 Записывает в Config.NoMCP значение true
29 Объявляет — IEnumerable<UnrealTestRole> Clients = Config.RequireRoles(UnrealTargetRole.Client, 2);
30 Объявляет — UnrealTestRole Server = Config.RequireRole(UnrealTargetRole.Server);
32 Вызывает Server.Controllers.Add("NetTestGauntletServerController")
33 Обновляет Server.CommandLine операцией += с " -log"
34 Обновляет Clients.ElementAt(0).CommandLine операцией += с " -log"
35 Вызывает Clients.ElementAt(0).Controllers.Add("NetTestGauntletClientController")
36 Обновляет Clients.ElementAt(1).CommandLine операцией += с " -log"
37 Вызывает Clients.ElementAt(1).Controllers.Add("NetTestGauntletClientController")
39 Возвращает Config
```

<a id="sym-6851"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 47 · method

```
ApplyToConfig(UnrealAppConfig AppConfig, UnrealSessionRole ConfigRole, IEnumerable<UnrealSessionRole> OtherRoles)
```

AST · строки 47–81

```
49 Вызывает base.ApplyToConfig(AppConfig, ConfigRole, OtherRoles)
51 Если ConfigRole.RoleType.IsClient()
53   Если ListenServerIP.Length == 0
55     Если AppConfig.Platform == UnrealTargetPlatform.Win64
57       Объявляет — var LocalAddress = UnrealHelpers.GetHostIpAddress();
59       Если LocalAddress == null
61         Выбрасывает исключение — throw new AutomationException("Could not find local IP address");
64       Объявляет — string RequestedClientIP = Globals.Params.ParseValue("clientip", "");
65       Объявляет — string ClientIP = string.IsNullOrEmpty(RequestedClientIP) ? LocalAddress.ToString() : RequestedClientIP;
68       Если !string.IsNullOrEmpty(RequestedClientIP)
70         Обновляет AppConfig.CommandLine операцией += с string.Format(" -multihome={0}", ClientIP)
73       Записывает в ListenServerIP значение ClientIP
77   Иначе
78     Обновляет AppConfig.CommandLine операцией += с string.Format(" -ExecCmds=\"open {0}\" -log", ListenServerIP)
```

<a id="sym-6852"></a>

## ListenServer

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 86 · method

```
ListenServer(UnrealTestContext InContext)
```

Границы Ctags · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-6853"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 90 · method

```
GetConfiguration()
```

AST · строки 90–102

```
92 Объявляет — ListenServerConfig Config = base.GetConfiguration();
94 Объявляет — IEnumerable<UnrealTestRole> Clients = Config.RequireRoles(UnrealTargetRole.Client, 3);
96 Вызывает Clients.ElementAt(0).Controllers.Add("NetTestGauntletServerController")
97 Обновляет Clients.ElementAt(0).CommandLine операцией += с string.Format(" -ExecCmds=\"open {0}?Listen\" -log", Config.Map)
98 Вызывает Clients.ElementAt(1).Controllers.Add("NetTestGauntletClientController")
99 Вызывает Clients.ElementAt(2).Controllers.Add("NetTestGauntletClientController")
101 Возвращает Config
```

<a id="sym-6854"></a>

## NetworkingNodeBase

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 114 · method

```
NetworkingNodeBase(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 114–118

```
117 Записывает в LogWarningsAndErrorsAfterSummary значение false
```

<a id="sym-6855"></a>

## LogTestSummaryHeader

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 124 · method

```
LogTestSummaryHeader()
```

AST · строки 124–147

```
126 Вызывает base.LogTestSummaryHeader()
128 Объявляет — var FailingRoles = RoleResults.Where(R => R.ExitCode != 0);
130 Если FailingRoles.Any()
132   Перебор — foreach (var Role in FailingRoles)
134     Объявляет — var LogErrors = Role.LogSummary.Errors.Where(E => E.Level == UnrealLog.LogLevel.Error);
136     Если LogErrors.Any()
138       Вызывает Log.Info(" * The following errors did appear in {RoleContext} log:", Role.Artifacts.SessionRole.ToString())
140       Перебор — foreach (var LogError in LogErrors.Distinct())
142         Вызывает Log.Error(KnownLogEvents.Gauntlet_UnrealEngineTestEvent, "    - " + LogError.Message)
```

<a id="sym-6856"></a>

## CreateReport

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.Networking.cs, строка 149 · method

```
CreateReport(TestResult Result)
```

AST · строки 149–169

```
151 Объявляет — ITestReport Report = base.CreateReport(Result);
153 Если Report != null
155   Перебор — foreach (var Role in RoleResults.Where(R => R.ExitCode != 0))
157     Объявляет — var LogErrors = Role.LogSummary.Errors.Where(E => E.Level == UnrealLog.LogLevel.Error);
158     Перебор — foreach (var LogError in LogErrors.Distinct())
160       Вызывает Report.AddEvent(EventType.Error, LogError.Message)
164   Объявляет — TConfigClass Config = GetCachedConfiguration();
165   Если !string.IsNullOrEmpty(Config.Map)
165     Вызывает Report.SetMetadata("Map", Config.Map)
168 Возвращает Report
```

<a id="sym-6857"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 61 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

Явное объявление · строки 61–61

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-6858"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 63 · method

```
ToString()
```

AST · строки 63–66

```
65 Возвращает GetType().Name.Replace("Action", "")
```

<a id="sym-6859"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 71 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

AST · строки 71–74

```
73 Возвращает (AppInstance is IWithPLMSuspend) ? (AppInstance as IWithPLMSuspend).Suspend() : Owner.CachedConfig.PassTestIfUnsupported
```

<a id="sym-6860"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 79 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

AST · строки 79–82

```
81 Возвращает (AppInstance is IWithPLMSuspend) ? (AppInstance as IWithPLMSuspend).Resume() : Owner.CachedConfig.PassTestIfUnsupported
```

<a id="sym-6861"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 87 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

AST · строки 87–90

```
89 Возвращает (AppInstance is IWithPLMConstrain) ? (AppInstance as IWithPLMConstrain).Constrain() : Owner.CachedConfig.PassTestIfUnsupported
```

<a id="sym-6862"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 95 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

AST · строки 95–98

```
97 Возвращает (AppInstance is IWithPLMConstrain) ? (AppInstance as IWithPLMConstrain).Unconstrain() : Owner.CachedConfig.PassTestIfUnsupported
```

<a id="sym-6863"></a>

## ActionWait

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 104 · method

```
ActionWait( int InWaitTimeSeconds = 5 )
```

Границы Ctags · строки 104–107

```
106 Записывает в WaitTimeSeconds значение InWaitTimeSeconds
```

<a id="sym-6864"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 109 · method

```
Run(IAppInstance AppInstance, PLMTest Owner)
```

AST · строки 109–113

```
111 Вызывает System.Threading.Thread.Sleep(WaitTimeSeconds * 1000)
112 Возвращает true
```

<a id="sym-6865"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 115 · method

```
ToString()
```

AST · строки 115–118

```
117 Возвращает $"Wait {WaitTimeSeconds}s"
```

<a id="sym-6866"></a>

## ParseCustomSequence

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 129 · method

```
ParseCustomSequence(string Sequence)
```

AST · строки 129–174

```
131 Объявляет — List<Action> Result = new List<Action>();
134 Объявляет — Action Suspend = new ActionSuspend();
135 Объявляет — Action Resume = new ActionResume();
136 Объявляет — Action Constrain = new ActionConstrain();
137 Объявляет — Action Unconstrain = new ActionUnconstrain();
140 Объявляет — int Pos = 0;
141 Цикл с условием — while (Pos < Sequence.Length)
143   Выбор ветви — switch (Char.ToUpper(Sequence[Pos]))
144     Операция — { case 'S': Result.Add(Suspend); break; case 'R': Result.Add(Resume); break; case 'C': Result.Add(Constrain); break; case 'U': Result.Add(Unconstrain); break; case 'W': { Pos++; int NumStart = Pos; while (Pos < Sequence.Length && Char.IsNumber(Sequence[Pos])) { Pos++; } if (NumStart == Pos) { throw new AutomationException($"no number specified for W in custom sequence {Sequence}[{Pos}]"); } string NumString = Sequence.Substring(NumStart, Pos - NumStart); int Value = int.Parse(NumString); Result.Add(new ActionWait(Value)); Pos--; } break; }
170   Операция — Pos++
173 Возвращает Result.ToArray()
```

<a id="sym-6867"></a>

## GetDefaultSequence

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 176 · method

```
GetDefaultSequence(PLMTestConfiguration Config)
```

AST · строки 176–212

```
178 Объявляет — List<Action> Result = new List<Action>();
181 Объявляет — Action Suspend = new ActionSuspend();
182 Объявляет — Action Resume = new ActionResume();
183 Объявляет — Action Constrain = new ActionConstrain();
184 Объявляет — Action Unconstrain = new ActionUnconstrain();
187 Цикл — for (int Loop = 0; Loop < Config.Loops; Loop++)
189   Если Loop == 0
191     Вызывает Result.Add(new ActionWait(Config.InitialWait))
194   Иначе
195     Вызывает Result.Add(new ActionWait(Config.LoopWait))
198   Если Config.TestSuspend
200     Вызывает Result.Add(Suspend)
201     Вызывает Result.Add(Resume)
204   Если Config.TestConstrain
206     Вызывает Result.Add(Constrain)
207     Вызывает Result.Add(Unconstrain)
211 Возвращает Result.ToArray()
```

<a id="sym-6868"></a>

## PLMTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 224 · method

```
PLMTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 224–238

```
227 Объявляет — PLMTestConfiguration Config = GetConfiguration();
229 Записывает в CurrentActionIndex значение 0
230 Если string.IsNullOrEmpty(Config.CustomSequence)
232   Записывает в Actions значение GetDefaultSequence(Config)
235 Иначе
236   Записывает в Actions значение ParseCustomSequence(Config.CustomSequence)
```

<a id="sym-6869"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 244 · method

```
GetConfiguration()
```

AST · строки 244–251

```
246 Объявляет — PLMTestConfiguration Config = base.GetConfiguration();
248 Объявляет — UnrealTestRole Client = Config.RequireRole(UnrealTargetRole.Client);
250 Возвращает Config
```

<a id="sym-6870"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 259 · method

```
StartTest(int Pass, int InNumPasses)
```

AST · строки 259–270

```
262 Если !base.StartTest(Pass, InNumPasses)
264   Возвращает false
267 Записывает в CurrentActionIndex значение 0
268 Записывает в bHasEngineInit значение false
269 Возвращает true
```

<a id="sym-6871"></a>

## GetCompletionString

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 276 · method

```
GetCompletionString()
```

AST · строки 276–279

```
278 Возвращает "Engine is initialized. Leaving FEngineLoop::Init()"
```

<a id="sym-6872"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.PLMTest.cs, строка 284 · method

```
TickTest()
```

AST · строки 284–326

```
287 Вызывает base.TickTest()
289 Если !bHasEngineInit
292   Объявляет — IAppInstance RunningInstance = this.TestInstance.RunningRoles.First().AppInstance;
293   Объявляет — UnrealLogParser LogParser = new UnrealLogParser(RunningInstance.GetLogBufferReader());
294   Если LogParser.GetAllContainingLines(GetCompletionString(), StringComparison.OrdinalIgnoreCase).Any()
296     Вызывает Log.Info("Found '{0}'. Starting PLM tests...", GetCompletionString() )
297     Записывает в bHasEngineInit значение true
300 Иначе
300   Если CurrentActionIndex >= Actions.Length
302     Вызывает Log.Info("All actions completed. Ending test")
303     Вызывает MarkTestComplete()
304     Вызывает SetUnrealTestResult(TestResult.Passed)
307   Иначе
308     Объявляет — IAppInstance RunningInstance = this.TestInstance.RunningRoles.First().AppInstance;
309     Объявляет — Action CurrentAction = Actions[CurrentActionIndex];
310     Вызывает Log.Info($"{CurrentAction}...")
313     Объявляет — bool bSuccess = CurrentAction.Run( RunningInstance, this );
314     Если !bSuccess
316       Вызывает ReportError($"{CurrentAction} failed. Ending test")
317       Вызывает MarkTestComplete()
318       Вызывает SetUnrealTestResult(TestResult.Failed)
321     Иначе
323       Операция — CurrentActionIndex++
```

<a id="sym-6873"></a>

## UnversionedCookByTheBook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.UnversionedCookByTheBook.cs, строка 12 · method

```
UnversionedCookByTheBook(UnrealTestContext InContext)
```

Границы Ctags · строки 12–15

```
14 Обновляет BaseEditorCommandLine операцией += с " -cookcultures=en -unversioned"
```

<a id="sym-6874"></a>

## InitTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.UnversionedCookByTheBook.cs, строка 17 · method

```
InitTest()
```

AST · строки 17–22

```
19 Вызывает base.InitTest()
21 Вызывает Checker.AddValidation("Unversioned cook enabled", IsUnversionedCook)
```

<a id="sym-6875"></a>

## IsUnversionedCook

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.UnversionedCookByTheBook.cs, строка 24 · method

```
IsUnversionedCook()
```

AST · строки 24–27

```
26 Возвращает EditorLogParser.GetLogLinesContaining(UnversionedPattern).Any()
```

<a id="sym-6876"></a>

## ZenLoaderTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 34 · method

```
ZenLoaderTest(UnrealTestContext InContext)
```

Границы Ctags · строки 34–43

```
36 Записывает в BuildPath значение Path.Combine(Context.Options.Build, GetTargetPlatformName())
37 Записывает в ContentPath значение Path.Combine(BuildPath, Context.Options.Project, "Content")
39 Если !Directory.Exists(ContentPath)
41   Вызывает Directory.CreateDirectory(ContentPath)
```

<a id="sym-6877"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 45 · method

```
GetConfiguration()
```

AST · строки 45–54

```
47 Объявляет — ZenLoaderTestConfiguration Config = base.GetConfiguration();
48 Вызывает ParsePackagingParams(Config)
50 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
51 Обновляет ClientRole.CommandLine операцией += с @" -log -ExecCmds=""Automation SoftQuit"""
53 Возвращает Config
```

<a id="sym-6878"></a>

## GetExitCodeAndReason

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 56 · method

```
GetExitCodeAndReason(StopReason InReason, UnrealLog InLog, UnrealRoleArtifacts InArtifacts, out string ExitReason, out int ExitCode)
```

AST · строки 56–70

```
59 Вызывает InitStagingOutputConditions()
60 Записывает в InLog.EngineInitializedPattern значение "Starting Game"
62 Если !IsStagingOutputValid()
64   Записывает в ExitCode значение -1
65   Записывает в ExitReason значение "The staging output doesn't match the packaging parameters"
66   Возвращает UnrealProcessResult.TestFailure
69 Возвращает base.GetExitCodeAndReason(InReason, InLog, InArtifacts, out ExitReason, out ExitCode)
```

<a id="sym-6879"></a>

## InitStagingOutputConditions

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 72 · method

```
InitStagingOutputConditions()
```

AST · строки 72–97

```
74 Записывает в ActualStagingOutputConditions значение [ new(StagingOutput.Utoc, () => DirectoryUtils.FindMatchingFiles(ContentPath, @"^.*\.(ucas|utoc|uondemandtoc)$", -1).Any()), new(StagingOutput.LegacyPak, () => DirectoryUtils.FindMatchingFiles(ContentPath, @"^.*\.pak$", -1).Any()), new(StagingOutput.Streaming, () => DirectoryUtils.FindMatchingFiles(BuildPath, @"ue\.projectstore").Any()) ]
84 Записывает в ExpectedStagingOutputConditions значение [ new(StagingOutput.Utoc, () => InputProjectPackOption.HasFlag(ProjectPackOption.UseIoStore) && InputEditorPackOption != EditorPackOption.UseLooseFiles), new(StagingOutput.LegacyPak, () => InputProjectPackOption == ProjectPackOption.UsePak && InputEditorPackOption != EditorPackOption.UseLooseFiles), new(StagingOutput.Streaming, () => InputProjectPackOption.HasFlag(ProjectPackOption.UseIoStore) && InputProjectPackOption.HasFlag(ProjectPackOption.UseZen) && InputEditorPackOption == EditorPackOption.UseLooseFiles) ]
```

<a id="sym-6880"></a>

## IsStagingOutputValid

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 99 · method

```
IsStagingOutputValid()
```

AST · строки 99–108

```
101 Объявляет — StagingOutput ActualStagingOutput = DefineStagingOutput(ActualStagingOutputConditions);
102 Объявляет — StagingOutput ExpectedStagingOutput = DefineStagingOutput(ExpectedStagingOutputConditions);
104 Вызывает Log.Info("{TestName}: Packaging params: {ProjectPackaging}; {EditorPackaging}.\nActual staging output: {Actual}; Expected staging output: {Expected}", nameof(ZenLoaderTest), CachedConfig.ProjectPackaging, CachedConfig.EditorPackaging, ActualStagingOutput, ExpectedStagingOutput)
107 Возвращает ActualStagingOutput == ExpectedStagingOutput
```

<a id="sym-6881"></a>

## GetTargetPlatformName

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 113 · method

```
GetTargetPlatformName()
```

AST · строки 113–119

```
115 Объявляет — UnrealTargetPlatform? TargetPlatform = Context.Constraint.Platform ?? UnrealTargetPlatform.Win64;
116 Объявляет — string TargetPlatformName = TargetPlatform == UnrealTargetPlatform.Win64 ? "Windows" : TargetPlatform.ToString();
118 Возвращает TargetPlatformName
```

<a id="sym-6882"></a>

## ParsePackagingParams

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 121 · method

```
ParsePackagingParams(ZenLoaderTestConfiguration Config)
```

AST · строки 121–132

```
123 Объявляет — string EditedProjectPackaging = Config.ProjectPackaging.Replace("+", ",");
125 Записывает в InputProjectPackOption значение Enum.TryParse(EditedProjectPackaging, true, out ProjectPackOption parsedProjectOptions) ? parsedProjectOptions : ProjectPackOption.None
129 Записывает в InputEditorPackOption значение Enum.TryParse(Config.EditorPackaging, true, out EditorPackOption parsedEditorOptions) ? parsedEditorOptions : EditorPackOption.None
```

<a id="sym-6883"></a>

## StagingOutputCondition

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenLoaderTest.cs, строка 176 · method

```
StagingOutputCondition(StagingOutput InStagingOutput, Func<bool> InExists)
```

Границы Ctags · строки 176–180

```
178 Записывает в StagingOutput значение InStagingOutput
179 Записывает в Exists значение InExists
```

<a id="sym-6884"></a>

## ZenStreaming

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenStreaming.cs, строка 19 · method

```
ZenStreaming(UnrealTestContext InContext)
```

Границы Ctags · строки 19–26

```
21 Вызывает File.WriteAllText(StreamingStatsFile, string.Empty)
22 Записывает в ClientLogParser значение new UnrealLogStreamParser()
24 Записывает в ZenArgs значение Globals.Params.ParseValue("zenargs", string.Empty)
25 Записывает в ReplayFile значение Globals.Params.ParseValue("replayfile", string.Empty)
```

<a id="sym-6885"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenStreaming.cs, строка 28 · method

```
GetConfiguration()
```

AST · строки 28–37

```
30 Объявляет — UnrealTestConfiguration Config = base.GetConfiguration();
31 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
33 Объявляет — string command = @$" {ZenArgs} -execcmds=""DemoPlay {ReplayFile}"" -exitafterreplay";
34 Вызывает ClientRole.CommandLineParams.Add(command)
36 Возвращает Config
```

<a id="sym-6886"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenStreaming.cs, строка 39 · method

```
StopTest(StopReason InReason)
```

AST · строки 39–45

```
41 Вызывает ReadClientLogStream()
42 Вызывает ParseStreamingStats()
44 Вызывает base.StopTest(InReason)
```

<a id="sym-6887"></a>

## ReadClientLogStream

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenStreaming.cs, строка 47 · method

```
ReadClientLogStream()
```

AST · строки 47–57

```
49 Объявляет — IAppInstance ClientApp = TestInstance.ClientApps.FirstOrDefault();
51 Если ClientApp is null
53   Завершает вызов без значения
56 Вызывает ClientLogParser.ReadStream(ClientApp.StdOut)
```

<a id="sym-6888"></a>

## ParseStreamingStats

Source/Programs/AutomationTool/Gauntlet/Unreal/Automation/UE.ZenStreaming.cs, строка 59 · method

```
ParseStreamingStats()
```

AST · строки 59–70

```
61 Объявляет — string[] LogZenLines = ClientLogParser.GetLogFromChannel("LogStreaming").ToArray();
63 Если !LogZenLines.Any()
65   Завершает вызов без значения
68 Объявляет — string LogLinesToSave = string.Join(Environment.NewLine, LogZenLines);
69 Вызывает File.AppendAllText(StreamingStatsFile, LogLinesToSave)
```

<a id="sym-6889"></a>

## UnrealAppConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealAppConfig.cs, строка 135 · method

```
UnrealAppConfig()
```

Границы Ctags · строки 135–143

```
137 Записывает в Name значение "UnrealApp"
138 Записывает в ProjectName значение "UnknownProject"
139 Записывает в CommandLine значение ""
140 Записывает в Configuration значение UnrealTargetConfiguration.Development
141 Записывает в Sandbox значение "Gauntlet"
142 Записывает в FilterLoggingDelegate значение null
```

<a id="sym-6890"></a>

## UnrealOptions

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealConfigOptions.cs, строка 51 · method

```
UnrealOptions()
```

Границы Ctags · строки 51–55

```
54 Вызывает AutoParam.ApplyDefaults(this)
```

<a id="sym-6891"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealConfigOptions.cs, строка 57 · method

```
ApplyToConfig(UnrealAppConfig AppConfig)
```

AST · строки 57–103

```
59 Объявляет — string CmdArgs = CommonArgs;
62 Если Unattended
64   Обновляет CmdArgs операцией += с " -unattended"
67 Если Log
69   Обновляет CmdArgs операцией += с " -log"
72 Если Debug
74   Обновляет CmdArgs операцией += с " -debug"
78 Если AppConfig.ProcessType.IsClient()
80   Если NullRHI
82     Обновляет CmdArgs операцией += с " -nullrhi"
85   Если Windowed
87     Обновляет CmdArgs операцией += с " -windowed"
89     Если ResX > 0 && ResY > 0
91       Обновляет CmdArgs операцией += с string.Format(" -ResX={0} -ResY={1}", ResX, ResY)
96 Обновляет AppConfig.CommandLine операцией += с " " + CmdArgs
99 Если AppConfig.ProcessType.IsServer() && string.IsNullOrEmpty(Map) == false
101   Записывает в AppConfig.CommandLine значение string.Format("{0} {1}", Map, AppConfig.CommandLine)
```

<a id="sym-6892"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealConfigOptions.cs, строка 104 · method

```
Clone()
```

AST · строки 104–107

```
106 Возвращает this.MemberwiseClone()
```

<a id="sym-6893"></a>

## ParametersWereApplied

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 34 · method

```
ParametersWereApplied(string[] Params)
```

AST · строки 34–40

```
36 Если String.IsNullOrEmpty(ProfileOutputDirectory)
38   Выбрасывает исключение — throw new AutomationException("ProfileOutputDirectory option must be specified for profiling data");
```

<a id="sym-6894"></a>

## PGONode

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 49 · method

```
PGONode(UnrealTestContext InContext)
```

Границы Ctags · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-6895"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 54 · method

```
GetConfiguration()
```

AST · строки 54–92

```
56 Если CachedConfig != null
58   Возвращает CachedConfig as TConfigClass
61 Объявляет — var Config = CachedConfig = base.GetConfiguration();
64 Записывает в Config.MaxDuration значение 60 * 60
67 Записывает в LocalOutputDirectory значение Path.GetFullPath(Config.ProfileOutputDirectory)
70 Если !Directory.Exists(LocalOutputDirectory)
72   Вызывает Directory.CreateDirectory(LocalOutputDirectory)
75 Записывает в ScreenshotDirectory значение Config.ScreenshotDirectory
77 Если !String.IsNullOrEmpty(ScreenshotDirectory)
79   Если Directory.Exists(ScreenshotDirectory)
81     Вызывает Directory.Delete(ScreenshotDirectory, true)
84   Вызывает Directory.CreateDirectory(ScreenshotDirectory)
87 Записывает в PGOPlatform значение PGOPlatformManager.GetPGOPlatform(Context.GetRoleContext(UnrealTargetRole.Client).Platform)
88 Вызывает PGOPlatform.ApplyConfiguration(Config)
90 Возвращает Config as TConfigClass
```

<a id="sym-6896"></a>

## GetUnrealTestResult

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 102 · method

```
GetUnrealTestResult()
```

AST · строки 102–110

```
104 Если ProcessPGODataFailed
106   Возвращает TestResult.Failed
109 Возвращает base.GetUnrealTestResult()
```

<a id="sym-6897"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 112 · method

```
TickTest()
```

AST · строки 112–190

```
114 Вызывает base.TickTest()
116 Если GetTestStatus() == TestStatus.Complete || ResultsGathered
118   Если !ResultsGathered
120     Записывает в ResultsGathered значение true
122     Защищённый блок — try
125       Вызывает Log.Info("Gathering profiling results to {0}", TestInstance.ClientApps[0].ArtifactPath)
126       Вызывает PGOPlatform.GatherResults(TestInstance.ClientApps[0].ArtifactPath)
128       Обработчик исключения — catch (Exception Ex)
130         Записывает в ProcessPGODataFailed значение true
131         Вызывает Log.Error("Error getting PGO results: {0}", Ex)
136   Завершает вызов без значения
140 Объявляет — TimeSpan Delta = DateTime.Now - ScreenshotTime;
141 Объявляет — ITargetDevice Device = TestInstance.ClientApps[0].Device;
143 Объявляет — string ImageFilename;
144 Если !String.IsNullOrEmpty(ScreenshotDirectory) && Delta >= ScreenshotInterval && Device != null && PGOPlatform.TakeScreenshot(Device, ScreenshotDirectory, out ImageFilename)
146   Записывает в ScreenshotTime значение DateTime.Now
148   Если !File.Exists(Path.Combine(ScreenshotDirectory, ImageFilename))
150     Вызывает Log.Info("PGOPlatform.TakeScreenshot returned true, but output image {0} does not exist! skipping", ImageFilename)
152   Иначе
152     Если new FileInfo(Path.Combine(ScreenshotDirectory, ImageFilename)).Length <= 0
154       Вызывает Log.Info("PGOPlatform.TakeScreenshot returned true, but output image {0} is size 0! skipping", ImageFilename)
157     Иначе
158       Защищённый блок — try
160         Объявляет — TimeSpan ImageTimestamp = DateTime.UtcNow - ScreenshotStartTime;
161         Объявляет — string ImageOutputPath = Path.Combine(ScreenshotDirectory, ImageTimestamp.ToString().Replace(':', '-') + ".jpg");
162         Вызывает ImageUtils.ResaveImageAsJpgWithScaleAndQuality(Path.Combine(ScreenshotDirectory, ImageFilename), ImageOutputPath, ScreenshotScale, ScreenshotQuality)
165         Защищённый блок — try
165           Вызывает File.Delete(Path.Combine(ScreenshotDirectory, ImageFilename))
166           Обработчик исключения — catch (Exception e)
168             Вызывает Log.Warning("Got Exception Deleting temp iamge: {0}", e.ToString())
171         Обработчик исключения — catch (Exception e)
173           Вызывает Log.Info("Got Exception Renaming PGO image {0}: {1}", ImageFilename, e.ToString())
175           Объявляет — TimeSpan ImageTimestamp = DateTime.UtcNow - ScreenshotStartTime;
176           Объявляет — string CopyFileName = Path.Combine(ScreenshotDirectory, ImageTimestamp.ToString().Replace(':', '-') + ".bmp");
177           Вызывает Log.Info("Copying unconverted image {0} to {1}", ImageFilename, CopyFileName)
178           Защищённый блок — try
180             Вызывает File.Copy(Path.Combine(ScreenshotDirectory, ImageFilename), CopyFileName)
182             Обработчик исключения — catch (Exception e2)
184               Вызывает Log.Warning("Got Exception copying un-converted screenshot image: {0}", e2.ToString())
```

<a id="sym-6898"></a>

## ConfigureClientForReplay

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 196 · method

```
ConfigureClientForReplay( PGOConfig Config, UnrealTestRole ClientRole, string LocalReplayFileName )
```

Явное объявление · строки 196–196

```
196 Объявляет член интерфейса IPGOCustomReplayPlatform. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6899"></a>

## ParametersWereApplied

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 208 · method

```
ParametersWereApplied(string[] Params)
```

AST · строки 208–217

```
210 Вызывает base.ParametersWereApplied(Params)
213 Если string.IsNullOrEmpty(LocalReplay) || !File.Exists(LocalReplay)
215   Выбрасывает исключение — throw new AutomationException("LocalReplay option must be specified with absolute path to existing replay file");
```

<a id="sym-6900"></a>

## BasicReplayPGONode

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 226 · method

```
BasicReplayPGONode(UnrealTestContext InContext)
```

Границы Ctags · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-6901"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 230 · method

```
GetConfiguration()
```

AST · строки 230–257

```
232 Если CachedConfig != null
234   Возвращает CachedConfig
236 Объявляет — var Config = base.GetConfiguration();
239 Объявляет — UnrealTestRole ClientRole = Config.RequireRole(UnrealTargetRole.Client);
240 Обновляет ClientRole.CommandLine операцией += с $" -Deterministic -ExitAfterReplay -NoCheckpointHangDetector"
241 Обновляет ClientRole.CommandLine операцией += с $" {Config.AdditionalCommandLine}"
243 Если PGOPlatform is IPGOCustomReplayPlatform PGOCustomReplayPlatform
246   Вызывает PGOCustomReplayPlatform.ConfigureClientForReplay(Config, ClientRole, Config.LocalReplay)
249 Иначе
251   Объявляет — string ReplayName = Path.GetFileNameWithoutExtension(Config.LocalReplay);
252   Вызывает ClientRole.FilesToCopy.Add(new UnrealFileToCopy(Config.LocalReplay, EIntendedBaseCopyDirectory.Demos, Path.GetFileName(Config.LocalReplay)))
253   Обновляет ClientRole.CommandLine операцией += с $" -Replay=\"{ReplayName}\" "
256 Возвращает Config
```

<a id="sym-6902"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 264 · method

```
ApplyConfiguration(PGOConfig Config)
```

Явное объявление · строки 264–264

```
264 Объявляет член интерфейса IPGOPlatform. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6903"></a>

## GatherResults

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 266 · method

```
GatherResults(string ArtifactPath)
```

Явное объявление · строки 266–266

```
266 Объявляет член интерфейса IPGOPlatform. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6904"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 268 · method

```
TakeScreenshot(ITargetDevice Device, string ScreenshotDirectory, out string ImageFilename)
```

Явное объявление · строки 268–268

```
268 Объявляет член интерфейса IPGOPlatform. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6905"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 270 · method

```
GetPlatform()
```

Явное объявление · строки 270–270

```
270 Объявляет член интерфейса IPGOPlatform. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6906"></a>

## GetPGOPlatform

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 278 · method

```
GetPGOPlatform(UnrealTargetPlatform Platform)
```

AST · строки 278–287

```
280 Объявляет — Type PGOPlatformType;
281 Если !PGOPlatforms.TryGetValue(Platform, out PGOPlatformType)
283   Выбрасывает исключение — throw new AutomationException("Invalid PGO Platform: {0}", Platform);
286 Возвращает Activator.CreateInstance(PGOPlatformType) as IPGOPlatform
```

<a id="sym-6907"></a>

## RegisterPGOPlatform

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 289 · method

```
RegisterPGOPlatform(UnrealTargetPlatform Platform, Type PGOPlatformType)
```

AST · строки 289–292

```
291 Записывает в PGOPlatforms[Platform] значение PGOPlatformType
```

<a id="sym-6908"></a>

## PGOPlatformManager

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealPGONode.cs, строка 296 · method

```
PGOPlatformManager()
```

Границы Ctags · строки 296–305

```
298 Объявляет — IEnumerable<IPGOPlatform> DiscoveredPGOPlatforms = Utils.InterfaceHelpers.FindImplementations<IPGOPlatform>();
300 Перебор — foreach (IPGOPlatform PGOPlatform in DiscoveredPGOPlatforms)
302   Записывает в PGOPlatforms[PGOPlatform.GetPlatform()] значение PGOPlatform.GetType()
```

<a id="sym-6909"></a>

## ApplyConfigToRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealRoleConfiguration.cs, строка 17 · method

```
ApplyConfigToRole(UnrealTestRole Role)
```

Явное объявление · строки 17–17

```
17 Объявляет член интерфейса IUnrealRoleConfiguration. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6910"></a>

## VerifyRoleConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealRoleConfiguration.cs, строка 18 · method

```
VerifyRoleConfig(UnrealTestRole Role)
```

Явное объявление · строки 18–18

```
18 Объявляет член интерфейса IUnrealRoleConfiguration. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-6911"></a>

## IsDummy

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 138 · method

```
IsDummy()
```

AST · строки 138–138

```
138 Возвращает RoleModifier == ERoleModifier.Dummy
```

<a id="sym-6912"></a>

## IsNullRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 184 · method

```
IsNullRole()
```

AST · строки 184–184

```
184 Возвращает RoleModifier == ERoleModifier.Null
```

<a id="sym-6913"></a>

## UnrealSessionRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 194 · method

```
UnrealSessionRole(UnrealTargetRole InType, UnrealTargetPlatform? InPlatform, UnrealTargetConfiguration InConfiguration, IConfigOption<UnrealAppConfig> InOptions)
```

Границы Ctags · строки 194–197

```
196 Пустое тело функции.
```

<a id="sym-6914"></a>

## UnrealSessionRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 207 · method

```
UnrealSessionRole(UnrealTargetRole InType, UnrealTargetPlatform? InPlatform, UnrealTargetConfiguration InConfiguration, string InCommandLine = null, IConfigOption<UnrealAppConfig> InOptions = null, bool CompressScreenshots = true, bool CreateGifFromScreenshots = true)
```

Границы Ctags · строки 207–265

```
209 Записывает в RoleType значение InType
211 Записывает в Platform значение InPlatform
212 Записывает в Configuration значение InConfiguration
213 Записывает в MapOverride значение string.Empty
215 Если string.IsNullOrEmpty(InCommandLine)
217   Записывает в CommandLine значение string.Empty
220 Иначе
221   Записывает в CommandLine значение InCommandLine
224 Записывает в RequiredBuildFlags значение BuildFlags.None
226 Если Globals.IsRunningDev && !RoleType.UsesEditor()
228   Обновляет RequiredBuildFlags операцией |= с BuildFlags.CanReplaceExecutable
232 Объявляет — IDeviceBuildSupport TargetBuildSupport = InterfaceHelpers.FindImplementations<IDeviceBuildSupport>().Where(B => B.CanSupportPlatform(InPlatform)).FirstOrDefault();
233 Если TargetBuildSupport != null
235   Если Globals.Params.ParseParam("bulk") && TargetBuildSupport.CanSupportBuildType(BuildFlags.Bulk)
237     Обновляет RequiredBuildFlags операцией |= с BuildFlags.Bulk
239   Иначе
239     Если TargetBuildSupport.CanSupportBuildType(BuildFlags.NotBulk)
241       Обновляет RequiredBuildFlags операцией |= с BuildFlags.NotBulk
244   Если Globals.Params.ParseParam("packaged") && TargetBuildSupport.CanSupportBuildType(BuildFlags.Packaged)
246     Обновляет RequiredBuildFlags операцией |= с BuildFlags.Packaged
248   Иначе
248     Если Globals.Params.ParseParam("staged") && TargetBuildSupport.CanSupportBuildType(BuildFlags.Loose)
250       Обновляет RequiredBuildFlags операцией |= с BuildFlags.Loose
254 Объявляет — string RoleName = RoleType.ToString().ToLower();
255 Записывает в RequiredFlavor значение Globals.Params.ParseValue(RoleName + "flavor", "")
257 Записывает в InstallOnly значение false
258 Записывает в DeferredLaunch значение false
259 Записывает в Options значение InOptions
260 Записывает в FilesToCopy значение new List<UnrealFileToCopy>()
261 Записывает в CommandLineParams значение new GauntletCommandLine()
262 Записывает в RoleModifier значение ERoleModifier.None
263 Записывает в this.CompressScreenshots значение CompressScreenshots
264 Записывает в this.CreateGifFromScreenshots значение CreateGifFromScreenshots
```

<a id="sym-6915"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 271 · method

```
ToString()
```

AST · строки 271–274

```
273 Возвращает string.Format("{0} {1} {2} {3}", Platform, Configuration, RoleType, RequiredFlavor)
```

<a id="sym-6916"></a>

## RoleInstance

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 290 · method

```
RoleInstance(UnrealSessionRole InRole, IAppInstance InInstance)
```

Границы Ctags · строки 290–294

```
292 Записывает в Role значение InRole
293 Записывает в AppInstance значение InInstance
```

<a id="sym-6917"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 310 · method

```
ToString()
```

AST · строки 310–313

```
312 Возвращает Role.ToString()
```

<a id="sym-6918"></a>

## UnrealSessionInstance

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 407 · method

```
UnrealSessionInstance(RoleInstance[] InAllRoles, Dictionary<RoleInstance, IAppInstall> InDeferredRoleToAppInstall = null)
```

Границы Ctags · строки 407–411

```
409 Записывает в AllRoles значение InAllRoles
410 Записывает в DeferredRoleToAppInstall значение InDeferredRoleToAppInstall
```

<a id="sym-6919"></a>

## ~UnrealSessionInstance

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 413 · method

```
~UnrealSessionInstance()
```

Границы Ctags · строки 413–416

```
415 Вызывает Dispose(false)
```

<a id="sym-6920"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 421 · method

```
Dispose(bool disposing)
```

AST · строки 421–433

```
423 Если !disposedValue
425   Если disposing
430   Вызывает Shutdown()
431   Записывает в disposedValue значение true
```

<a id="sym-6921"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 436 · method

```
Dispose()
```

AST · строки 436–440

```
439 Вызывает Dispose(true)
```

<a id="sym-6922"></a>

## FindInstallForDeferredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 448 · method

```
FindInstallForDeferredRole( UnrealSessionRole Role )
```

AST · строки 448–461

```
450 Объявляет — IAppInstall AppInstall = DeferredRoleToAppInstall .Where(X => X.Key.Role == Role) .Select(X => X.Value) .FirstOrDefault();
455 Если AppInstall == null
457   Вызывает Log.Error("Cannot find derferred role {0}", Role.ToString())
460 Возвращает AppInstall
```

<a id="sym-6923"></a>

## LaunchDeferredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 469 · method

```
LaunchDeferredRole( UnrealSessionRole Role )
```

AST · строки 469–472

```
471 Возвращает LaunchDeferredRole(Role, out _)
```

<a id="sym-6924"></a>

## LaunchDeferredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 480 · method

```
LaunchDeferredRole(UnrealSessionRole Role, out RoleInstance RoleInstance)
```

AST · строки 480–523

```
482 Записывает в RoleInstance значение null
483 Если Role.DeferredLaunch == false
485   Вызывает Log.Error("Cannot start deferred role {0} because it is not marked 'DeferredLaunch'", Role.ToString())
486   Возвращает false
489 Объявляет — int CurrentRoleInstanceIndex = AllRoles.FindIndex(X => X.Role == Role);
490 Если CurrentRoleInstanceIndex < 0
492   Вызывает Log.Error("Cannot start dereferred role {0} because it cannot be found among the 'all roles' list", Role.ToString())
493   Возвращает false
496 Объявляет — IAppInstall CurrentInstall = FindInstallForDeferredRole(Role);
498 Объявляет — bool Success = false;
500 Защищённый блок — try
502   Вызывает Log.Info("Starting deferred {0} on {1}", Role, CurrentInstall.Device)
503   Объявляет — IAppInstance Instance = CurrentInstall.Run();
504   Вызывает IDeviceUsageReporter.RecordStart(Instance.Device.Name, Instance.Device.Platform, IDeviceUsageReporter.EventType.Test)
506   Если Instance != null || Globals.CancelSignalled
509     Вызывает DeferredRoleToAppInstall.Remove(AllRoles[CurrentRoleInstanceIndex])
510     Записывает в RoleInstance значение new RoleInstance(Role, Instance)
511     Записывает в AllRoles[CurrentRoleInstanceIndex] значение RoleInstance
514   Записывает в Success значение true
516   Обработчик исключения — catch (DeviceException Ex)
518     Вызывает Log.Error("Cannot start deferred role {0} because device {Name} threw an exception during launch. \nException={Exception}", Role.ToString(), CurrentInstall.Device, Ex.Message)
519     Записывает в Success значение false
522 Возвращает Success
```

<a id="sym-6925"></a>

## RecoverProcessForRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 530 · method

```
RecoverProcessForRole(UnrealSessionRole Role, IAppInstall CurInstall)
```

AST · строки 530–560

```
532 Объявляет — int CurrentRoleInstanceIndex = AllRoles.FindIndex(X => X.Role == Role);
533 Если CurrentRoleInstanceIndex < 0
535   Вызывает Log.Error("Cannot restart role {0} because it cannot be found among the 'all roles' list", Role.ToString())
536   Возвращает false
538 Объявляет — bool Success = false;
540 Защищённый блок — try
542   Вызывает Log.Info("Attempting to restore {0} on {1}", Role, CurInstall.Device)
543   Объявляет — IAppInstance Instance = CurInstall.Run();
545   Если Instance != null || Globals.CancelSignalled
548     Записывает в AllRoles[CurrentRoleInstanceIndex].AppInstance значение Instance
551   Записывает в Success значение true
553   Обработчик исключения — catch (DeviceException Ex)
555     Вызывает Log.Error("Cannot restart role {0} because device {Name} threw an exception during launch. \nException={Exception}", Role.ToString(), CurInstall.Device, Ex.Message)
556     Записывает в Success значение false
559 Возвращает Success
```

<a id="sym-6926"></a>

## Shutdown

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 566 · method

```
Shutdown(bool GenerateDumpOnKill = false)
```

AST · строки 566–611

```
569 Если ClientApps != null
571   Объявляет — List<IAppInstance> RunningApps = ClientApps.Where(App =>( App != null && App.HasExited == false)).ToList();
573   Если RunningApps.Count > 0
575     Вызывает Log.Info("Shutting down {0} clients", RunningApps.Count)
576     Вызывает RunningApps.ForEach(App => { App.Kill(GenerateDumpOnKill); // Apps that are still running have timed out => fail IDeviceUsageReporter.RecordEnd(App.Device.Name, App.Device.Platform, IDeviceUsageReporter.EventType.Test, IDeviceUsageReporter.EventState.Success); })
584   Объявляет — List<IAppInstance> ClosedApps = ClientApps.Where(App => (App != null && App.HasExited == true)).ToList();
585   Если ClosedApps.Count > 0
587     Вызывает ClosedApps.ForEach(App => { // Apps that have already exited have 'succeeded' IDeviceUsageReporter.RecordEnd(App.Device.Name, App.Device.Platform, IDeviceUsageReporter.EventType.Test, IDeviceUsageReporter.EventState.Failure); })
595 Если ServerApp != null
597   Если ServerApp.HasExited == false
599     Вызывает Log.Info("Shutting down server")
600     Вызывает ServerApp.Kill(GenerateDumpOnKill)
605 Вызывает RunningRoles.Where(R => !R.Role.InstallOnly && R.AppInstance.HasExited == false).ToList().ForEach(R => R.AppInstance.Kill(GenerateDumpOnKill))
608 Вызывает RunningRoles.Where(R => !R.Role.InstallOnly).ToList().ForEach(R => R.AppInstance.WaitForExit())
610 Вызывает Thread.Sleep(3000)
```

<a id="sym-6927"></a>

## UnrealRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 646 · method

```
UnrealRoleArtifacts(UnrealSessionRole InSessionRole, IAppInstance InAppInstance, string InArtifactPath, string InLogPath)
```

Границы Ctags · строки 646–652

```
648 Записывает в SessionRole значение InSessionRole
649 Записывает в AppInstance значение InAppInstance
650 Записывает в ArtifactPath значение InArtifactPath
651 Записывает в LogPath значение InLogPath
```

<a id="sym-6928"></a>

## UnrealSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 730 · method

```
UnrealSession(UnrealBuildSource InSource, IEnumerable<UnrealSessionRole> InSessionRoles)
```

Границы Ctags · строки 730–761

```
732 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
734 Записывает в BuildSource значение InSource
735 Записывает в SessionRoles значение InSessionRoles.ToArray()
736 Записывает в ShouldRetainDevices значение !Globals.Params.ParseParam("ReacquireDevicesPerPass")
738 Записывает в RolesToDevices значение new Dictionary<UnrealSessionRole, ITargetDevice>()
739 Записывает в RolesToConfigs значение new Dictionary<UnrealSessionRole, UnrealAppConfig>()
740 Записывает в RolesToInstalls значение new Dictionary<UnrealSessionRole, IAppInstall>()
742 Записывает в LaunchSessionAttempts значение 3
743 Записывает в DeviceReservationAttempts значение 5
744 Записывает в DeviceReservationRetryTime значение 120
746 Если SessionRoles.Length == 0
748   Выбрасывает исключение — throw new AutomationException("No roles specified for Unreal session");
751 Объявляет — List<string> ValidationIssues = new List<string>();
753 Если !CheckRolesArePossible(ref ValidationIssues)
755   Вызывает ValidationIssues.ForEach(S => Log.Error(KnownLogEvents.Gauntlet_BuildDropEvent, S))
756   Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.BuildNotFound, "The test was unable to find the necessary executables.")
757   Выбрасывает исключение — throw new AutomationException("One or more issues occurred when validating build {0} against requested roles", InSource.BuildName);
760 Записывает в UnrealDeviceReservation значение new UnrealDeviceReservation()
```

<a id="sym-6929"></a>

## ~UnrealSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 766 · method

```
~UnrealSession()
```

Границы Ctags · строки 766–769

```
768 Вызывает Dispose(false)
```

<a id="sym-6930"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 774 · method

```
Dispose(bool disposing)
```

AST · строки 774–786

```
776 Если !disposedValue
778   Если disposing
783   Вызывает ShutdownSession()
784   Записывает в disposedValue значение true
```

<a id="sym-6931"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 789 · method

```
Dispose()
```

AST · строки 789–793

```
792 Вызывает Dispose(true)
```

<a id="sym-6932"></a>

## TryReserveDevices

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 800 · method

```
TryReserveDevices()
```

AST · строки 800–845

```
802 Если ShouldRetainDevices && HasAcquiredDevices()
804   Возвращает true
808 Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> RequiredDeviceTypes = new Dictionary<UnrealDeviceTargetConstraint, int>();
809 Объявляет — IEnumerable<UnrealSessionRole> RolesThatRequireDevice = SessionRoles .Where(Role => !Role.IsNullRole()) .Where(RoleNeedsDevice);
814 Перебор — foreach (UnrealSessionRole Role in RolesThatRequireDevice)
816   Если RequiredDeviceTypes.ContainsKey(Role.Constraint)
818     Операция — ++RequiredDeviceTypes[Role.Constraint]
821   Иначе
822     Вызывает RequiredDeviceTypes.Add(Role.Constraint, 1)
826 Защищённый блок — try
828   Возвращает UnrealDeviceReservation.TryReserveDevices(RequiredDeviceTypes, RolesThatRequireDevice.Count(), true)
830   Обработчик исключения — catch (Exception ex)
832     Если ex.InnerException != null && ex.InnerException is WebException && (ex.InnerException as WebException).Response != null && ((ex.InnerException as WebException).Response is HttpWebResponse WebResponse) && WebResponse.StatusCode == HttpStatusCode.Conflict
839       Вызывает Log.Info(ex.Message)
840       Возвращает false
843     Выбрасывает исключение — throw;
```

<a id="sym-6933"></a>

## TryReserveDevices

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 847 · method

```
TryReserveDevices(int Attempts)
```

AST · строки 847–870

```
849 Цикл — for (int RemainingAttempts = Attempts; RemainingAttempts > 0; --RemainingAttempts)
851   Если Globals.CancelSignalled
853     Вызывает ReleaseSessionDevices(true)
854     Возвращает false
857   Если TryReserveDevices()
859     Возвращает true
862   Иначе
863     Вызывает Thread.Sleep(1000 * DeviceReservationRetryTime)
867 Вызывает Log.Error("Failed to reserve devices after {Attempts} attempts", Attempts)
868 Вызывает ReleaseSessionDevices(true)
869 Возвращает false
```

<a id="sym-6934"></a>

## CheckRolesArePossible

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 877 · method

```
CheckRolesArePossible(ref List<string> Issues)
```

AST · строки 877–889

```
879 Объявляет — bool Success = true;
880 Перебор — foreach (var Role in SessionRoles)
882   Если !BuildSource.CanSupportRole(Role, ref Issues)
884     Записывает в Success значение false
888 Возвращает Success
```

<a id="sym-6935"></a>

## LaunchSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 897 · method

```
LaunchSession()
```

AST · строки 897–993

```
899 Если Globals.Params.ParseParam("LegacyLaunchSession")
901   Возвращает Legacy_LaunchSession()
905 Записывает в SessionInstance значение null
911 Цикл — for (int RemainingAttempts = LaunchSessionAttempts; RemainingAttempts > 0; --RemainingAttempts)
914   Если !TryReserveDevices(DeviceReservationAttempts)
916     Если Globals.CancelSignalled
918       Возвращает null
921     Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.NotEnoughDevices, "The test was unable to secure enough devices to run.")
922     Выбрасывает исключение — throw new AutomationException("Failed to acquire all devices for launch. See above for details.");
925   Если Globals.CancelSignalled
927     Возвращает null
930   Если !TryAssignDevicesToRoles()
933     Вызывает ReleaseSessionDevices(true)
934     Переходит к следующей итерации — continue;
939   Защищённый блок — try
941     Вызывает ReadyDevicesForSession()
943     Обработчик исключения — catch (Exception Ex)
945       Если IsOutOfSpaceException(Ex) || IsOverlayException(Ex) || Ex is not DeviceException
947         Записывает в RemainingAttempts значение 0
948         Вызывает ReleaseSessionDevices(true)
949         Переходит к следующей итерации — continue;
951       Иначе
951         Если RemainingAttempts > 1
953           Вызывает Log.Info("A new device will be selected and another attempt at launching session will be made.")
956       Вызывает ReleaseProblemDevices()
957       Переходит к следующей итерации — continue;
960   Если Globals.CancelSignalled
962     Вызывает ReleaseSessionDevices(true)
963     Возвращает null
968   Защищённый блок — try
970     Записывает в SessionInstance значение LaunchProcesses()
972     Обработчик исключения — catch
974       Если RemainingAttempts > 1
976         Вызывает Log.Info("A new device will be selected and another attempt at launching session will be made.")
979       Вызывает ReleaseProblemDevices()
980       Переходит к следующей итерации — continue;
983   Если Globals.CancelSignalled
985     Вызывает ReleaseSessionDevices(true)
986     Возвращает null
989   Возвращает SessionInstance
992 Возвращает null
```

<a id="sym-6936"></a>

## RestartSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 999 · method

```
RestartSession()
```

AST · строки 999–1006

```
1001 Вызывает ShutdownSession()
1005 Возвращает LaunchSession()
```

<a id="sym-6937"></a>

## ShutdownInstance

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1011 · method

```
ShutdownInstance()
```

AST · строки 1011–1018

```
1013 Если SessionInstance != null
1015   Вызывает SessionInstance.Dispose()
1016   Записывает в SessionInstance значение null
```

<a id="sym-6938"></a>

## ShutdownSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1024 · method

```
ShutdownSession()
```

AST · строки 1024–1032

```
1026 Вызывает ShutdownInstance()
1028 Если !ShouldRetainDevices
1030   Вызывает ReleaseSessionDevices()
```

<a id="sym-6939"></a>

## ReleaseSessionDevices

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1034 · method

```
ReleaseSessionDevices(bool bForce = false)
```

AST · строки 1034–1057

```
1037 Если SessionInstance != null && SessionInstance.RunningRoles != null
1039   Перебор — foreach (UnrealSessionInstance.RoleInstance RunningRole in SessionInstance.RunningRoles)
1041     Вызывает Log.Info("Shutting down {0}", RunningRole.AppInstance.Device)
1042     Вызывает RunningRole.AppInstance.Kill()
1043     Вызывает RunningRole.AppInstance.Device.Disconnect()
1047 Если UnrealDeviceReservation == null
1049   Завершает вызов без значения
1052 Вызывает UnrealDeviceReservation.ReleaseDevices(bForce)
1054 Вызывает RolesToDevices.Clear()
1055 Вызывает RolesToConfigs.Clear()
1056 Вызывает RolesToInstalls.Clear()
```

<a id="sym-6940"></a>

## ReleaseProblemDevices

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1059 · method

```
ReleaseProblemDevices()
```

AST · строки 1059–1088

```
1062 Если SessionInstance != null && SessionInstance.RunningRoles != null
1064   Перебор — foreach (UnrealSessionInstance.RoleInstance RunningRole in SessionInstance.RunningRoles.Where(Role => Role.AppInstance != null))
1066     Вызывает Log.Info("Shutting down {0}", RunningRole.AppInstance.Device)
1067     Вызывает RunningRole.AppInstance.Kill()
1068     Вызывает RunningRole.AppInstance.Device.Disconnect()
1072 Если UnrealDeviceReservation == null
1074   Завершает вызов без значения
1077 Объявляет — IEnumerable<ITargetDevice> ProblemDevices = UnrealDeviceReservation.ReleaseProblemDevices();
1078 Объявляет — IEnumerable<UnrealSessionRole> RolesToClear = RolesToDevices.Keys.Where(Role => ProblemDevices.Contains(RolesToDevices[Role]));
1080 Вызывает Log.Info("Released problem devices...")
1081 Перебор — foreach(UnrealSessionRole Role in RolesToClear)
1083   Вызывает Log.Info("\t {DeviceName}", RolesToDevices[Role].Name)
1084   Вызывает RolesToDevices.Remove(Role)
1085   Вызывает RolesToConfigs.Remove(Role)
1086   Вызывает RolesToInstalls.Remove(Role)
```

<a id="sym-6941"></a>

## SaveRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1097 · method

```
SaveRoleArtifacts(UnrealTestContext InContext, UnrealSessionInstance.RoleInstance InRunningRole, string DestinationArtifactPath)
```

AST · строки 1097–1101

```
1099 Объявляет — string DummyOutputString = null;
1100 Возвращает SaveRoleArtifacts(InContext, InRunningRole, DestinationArtifactPath, ref DummyOutputString)
```

<a id="sym-6942"></a>

## SaveRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1103 · method

```
SaveRoleArtifacts(UnrealTestContext InContext, UnrealSessionInstance.RoleInstance InRunningRole, string DestinationArtifactPath, ref string DirectoryToCleanUp)
```

AST · строки 1103–1292

```
1105 Объявляет — DirectoryInfo SourceDirectory = new DirectoryInfo(InRunningRole.AppInstance.ArtifactPath);
1106 Объявляет — DirectoryInfo DestinationDirectory = new DirectoryInfo(DestinationArtifactPath);
1107 Вызывает DestinationDirectory.Create()
1110 Объявляет — string RoleName = (InRunningRole.Role.IsDummy() ? "Dummy" : "") + InRunningRole.Role.RoleType.ToString();
1113 Перебор — foreach (EIntendedBaseCopyDirectory AdditionalDirectory in InRunningRole.Role.AdditionalArtifactDirectories)
1115   Объявляет — Dictionary<EIntendedBaseCopyDirectory, string> PlatformMappings = InRunningRole.AppInstance.Device.GetPlatformDirectoryMappings();
1116   Если PlatformMappings.ContainsKey(AdditionalDirectory)
1118     Объявляет — DirectoryInfo AdditionalSourceDirectory = new DirectoryInfo(PlatformMappings[AdditionalDirectory]);
1119     Если AdditionalSourceDirectory.Exists
1121       Объявляет — string TargetDirectory = Path.Combine(DestinationDirectory.FullName, AdditionalSourceDirectory.Name);
1123       Защищённый блок — try
1125         Вызывает SystemHelpers.CopyDirectory(AdditionalSourceDirectory.FullName, TargetDirectory)
1127         Обработчик исключения — catch (Exception Exception)
1129           Вызывает Log.Warning("Encountered an {Exception} when trying to copy additional artifact directory {BaseCopyDirectory}" + " from {AdditionalSourceDirectory} to {TargetDirectory}.", Exception, AdditionalDirectory, AdditionalDirectory, TargetDirectory)
1139 Объявляет — bool IsEditorBuild = InRunningRole.Role.RoleType.UsesEditor();
1140 Объявляет — bool IsBuildMachine = CommandUtils.IsBuildMachine;
1141 Объявляет — bool SkipArchivingAssets = (Globals.IsRunningDev && !InRunningRole.Role.ArchiveDevArtifacts) || (IsEditorBuild && (IsBuildMachine == false || InRunningRole.AppInstance.ExitCode == 0));
1142 Объявляет — bool bRetainArtifacts = InContext.TestParams.ParseParam("RetainDeviceArtifacts");
1145 Если !SkipArchivingAssets
1147   Если SourceDirectory.Exists
1150     Перебор — foreach (DirectoryInfo SubDirectory in SourceDirectory.EnumerateDirectories("*", SearchOption.AllDirectories))
1152       Если SubDirectory.Name.Equals(EIntendedBaseCopyDirectory.PersistentDownloadDir.ToString(), StringComparison.OrdinalIgnoreCase)
1154         Защищённый блок — try
1156           Вызывает SubDirectory.Delete(true)
1158           Обработчик исключения — catch (Exception Exception)
1160             Вызывает Log.Info("Encountered a {Exception} when attempting to delete PersistentDownloadDirectory {Directory}. The PDD will be present in artifacts", Exception, SubDirectory)
1162         Выходит из ближайшего цикла или switch — break;
1167     Защищённый блок — try
1170       Если !InRunningRole.Role.RoleType.IsServer()
1172         Вызывает SaveScreenshots(RoleName, SourceDirectory.FullName, DestinationDirectory.FullName, InRunningRole.Role.CompressScreenshots, InRunningRole.Role.CreateGifFromScreenshots)
1176       Вызывает SystemHelpers.CopyDirectory(SourceDirectory.FullName, DestinationDirectory.FullName, SystemHelpers.CopyOptions.Default, TruncateLongPathFilter)
1178       Обработчик исключения — catch (Exception Exception)
1180         Записывает в bRetainArtifacts значение true
1181         Вызывает Log.Warning("Encountered an {Exception} when copying saved artifacts from {SourceDirectory} to {DestinationDirectory}. " + "Artifacts will not be saved locally, but the source artifacts will not be deleted.", Exception, SourceDirectory, DestinationDirectory)
1186   Иначе
1187     Вызывает Log.Info("Unable to find source artifact directory {SourceDirectory}", SourceDirectory.FullName)
1191 Иначе
1192   Если IsEditorBuild
1194     Вызывает Log.Info("Skipping archival of assets for editor {Role}", RoleName)
1196   Иначе
1196     Если Globals.IsRunningDev
1198       Вызывает Log.Info("Skipping archival of assets for dev build")
1203 Объявляет — string ArtifactLogFilePath = Path.GetFullPath(Path.Combine(DestinationDirectory.FullName, RoleName + "Output.log"));
1204 Защищённый блок — try
1206   Если !InRunningRole.AppInstance.WriteOutputToFile(ArtifactLogFilePath)
1208     Записывает в ArtifactLogFilePath значение string.Empty
1211   Обработчик исключения — catch (Exception Ex)
1213     Объявляет — string Message = "Encountered an {0} when attempting to write the {1} process log. The log will not be present in the artifacts.\n {2}";
1214     Вызывает Log.Warning(Message, Ex.GetType().Name, RoleName, Ex.Message)
1215     Записывает в ArtifactLogFilePath значение string.Empty
1222 Если SkipArchivingAssets && !bRetainArtifacts && SourceDirectory.Exists
1224   Если DirectoryToCleanUp != null
1226     Записывает в DirectoryToCleanUp значение SourceDirectory.FullName
1229   Иначе
1231     Вложенное определение — void SetAttributesNormal(DirectoryInfo Directory)
1242     Операция — ;
1243     Защищённый блок — try
1245       Вызывает SetAttributesNormal(SourceDirectory)
1247       Обработчик исключения — catch
1249         Вызывает Log.Info("Could not remove the read-only attribute from {SourceDirectory}.", SourceDirectory)
1251     Защищённый блок — try
1253       Вызывает SourceDirectory.Delete(true)
1255       Обработчик исключения — catch (Exception Exception)
1257         Вызывает Log.Info("Encountered an exception when deleting source artifacts at {SourceDirectory}. Artifacts will remain on the device.\n\tError message: {Exception}", SourceDirectory, Exception.Message)
1262 Если !string.IsNullOrEmpty(ArtifactLogFilePath)
1264   Вызывает Log.Info($"Wrote {RoleName} Log to {ArtifactLogFilePath}")
1267   Если IsBuildMachine && Horde.IsHordeJob
1271     Объявляет — string LogName = ArtifactLogFilePath.Replace(Path.GetFullPath(InContext.Options.LogDir), "").TrimStart(Path.DirectorySeparatorChar);
1272     Если Path.IsPathFullyQualified(LogName)
1276       Записывает в LogName значение RoleName + "Output.log"
1278     Объявляет — string HordeLogFilePath = Path.GetFullPath(Path.Combine(CommandUtils.CmdEnv.LogFolder, LogName));
1279     Вызывает Log.Verbose($"Copy log for Horde to {HordeLogFilePath}")
1280     Объявляет — string TargetDirectry = Path.GetDirectoryName(HordeLogFilePath);
1281     Если !Directory.Exists(TargetDirectry)
1281       Вызывает Directory.CreateDirectory(TargetDirectry)
1282     Вызывает File.Copy(ArtifactLogFilePath, HordeLogFilePath, true)
1287 Вызывает SavePSOs(InContext, InRunningRole, DestinationDirectory.FullName)
1291 Возвращает new UnrealRoleArtifacts(InRunningRole.Role, InRunningRole.AppInstance, DestinationDirectory.FullName, ArtifactLogFilePath)
```

<a id="sym-6943"></a>

## SaveRoleArtifacts

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1301 · method

```
SaveRoleArtifacts(UnrealTestContext Context, UnrealSessionInstance TestInstance, string OutputPath)
```

AST · строки 1301–1430

```
1303 Объявляет — int DummyClientCount = 0;
1304 Объявляет — Dictionary<UnrealTargetRole, int> RoleCounts = new Dictionary<UnrealTargetRole, int>();
1305 Объявляет — List<UnrealRoleArtifacts> AllArtifacts = new List<UnrealRoleArtifacts>();
1307 Объявляет — HashSet<string> DirectoriesToDelete = new();
1308 Перебор — foreach (UnrealSessionInstance.RoleInstance App in TestInstance.RunningRoles)
1310   Объявляет — string RoleName = (App.Role.IsDummy() ? "Dummy" : "") + App.Role.RoleType.ToString();
1311   Объявляет — string FolderName = RoleName;
1313   Объявляет — int RoleCount = 1;
1315   Если App.Role.IsDummy()
1317     Операция — DummyClientCount++
1318     Записывает в RoleCount значение DummyClientCount
1321   Иначе
1322     Если !RoleCounts.ContainsKey(App.Role.RoleType)
1324       Вызывает RoleCounts.Add(App.Role.RoleType, 1)
1327     Иначе
1328       Операция — RoleCounts[App.Role.RoleType]++
1331     Записывает в RoleCount значение RoleCounts[App.Role.RoleType]
1334   Если RoleCount > 1
1336     Обновляет FolderName операцией += с string.Format("_{0:00}", RoleCount)
1339   Объявляет — string DestPath = Path.Combine(OutputPath, FolderName);
1341   Если !App.Role.IsNullRole() && !App.Role.InstallOnly
1343     Вызывает Log.VeryVerbose("Calling SaveRoleArtifacts, Role: {0}  Artifact Path: {1}", App.ToString(), App.AppInstance.ArtifactPath)
1344     Объявляет — UnrealRoleArtifacts Artifacts = null;
1345     Объявляет — ITargetDevice device = App.AppInstance.Device;
1346     Вызывает IDeviceUsageReporter.RecordStart(device.Name, device.Platform, IDeviceUsageReporter.EventType.SavingArtifacts)
1347     Защищённый блок — try
1349       Объявляет — string DirectoryToDelete = "";
1350       Записывает в Artifacts значение SaveRoleArtifacts(Context, App, DestPath, ref DirectoryToDelete)
1351       Если !string.IsNullOrEmpty(DirectoryToDelete)
1353         Вызывает DirectoriesToDelete.Add(DirectoryToDelete)
1357       Обработчик исключения — catch (Exception SaveArtifactsException)
1360         Вызывает IDeviceUsageReporter.RecordEnd(device.Name, device.Platform, IDeviceUsageReporter.EventType.SavingArtifacts, IDeviceUsageReporter.EventState.Failure)
1363         Если SaveArtifactsException.Message.Contains("A retry should be performed")
1365           Вызывает Log.Info("Rebooting device and retrying save role artifacts once.")
1366           Вызывает App.AppInstance.Device.Reboot()
1367           Объявляет — string DirectoryToDelete = "";
1368           Записывает в Artifacts значение SaveRoleArtifacts(Context, App, DestPath)
1369           Если !string.IsNullOrEmpty(DirectoryToDelete)
1371             Вызывает DirectoriesToDelete.Add(DirectoryToDelete)
1375         Иначе
1377           Выбрасывает исключение — throw;
1381     Вызывает IDeviceUsageReporter.RecordEnd(device.Name, device.Platform, IDeviceUsageReporter.EventType.SavingArtifacts, IDeviceUsageReporter.EventState.Success)
1383     Если Artifacts != null
1385       Вызывает AllArtifacts.Add(Artifacts)
1389   Иначе
1390     Вызывает Log.Verbose("Skipping SaveRoleArtifacts for Null Role: {0}", App.ToString())
1395 Вложенное определение — void SetAttributesNormal(DirectoryInfo Directory)
1407 Перебор — foreach (string DirectoryToDelete in DirectoriesToDelete)
1409   Объявляет — DirectoryInfo Directory = new DirectoryInfo(DirectoryToDelete);
1410   Защищённый блок — try
1412     Вызывает SetAttributesNormal(Directory)
1414     Обработчик исключения — catch
1416       Вызывает Log.Info("Could not remove the read-only attribute from {SourceDirectory}.", Directory)
1418   Защищённый блок — try
1420     Вызывает Directory.Delete(true)
1422     Обработчик исключения — catch (Exception Exception)
1424       Вызывает Log.Info("Encountered an exception when deleting source artifacts at {SourceDirectory}. Artifacts will remain on the device.\n\tError message: {Exception}", Directory, Exception.Message)
1429 Возвращает AllArtifacts
```

<a id="sym-6944"></a>

## Legacy_LaunchSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1432 · method

```
Legacy_LaunchSession()
```

AST · строки 1432–1678

```
1434 Записывает в SessionInstance значение null
1437 Объявляет — int SessionRetries = 2;
1441 Цикл с условием — while (SessionInstance == null && Globals.CancelSignalled == false)
1443   Объявляет — int ReservationRetries = 5;
1444   Объявляет — int ReservationRetryWait = 120;
1446   Объявляет — IEnumerable<UnrealSessionRole> RolesNeedingDevices = SessionRoles.Where(R => R.IsNullRole() == false);
1448   Цикл с условием — while (UnrealDeviceReservation.ReservedDevices.Count() < RolesNeedingDevices.Count())
1451     Вызывает TryReserveDevices()
1453     Если Globals.CancelSignalled
1455       Выходит из ближайшего цикла или switch — break;
1459     Если UnrealDeviceReservation.ReservedDevices.Count() != SessionRoles.Count()
1461       Если ReservationRetries == 0
1463         Выбрасывает исключение — throw new AutomationException("Unable to acquire all devices for test.");
1465       Вызывает Log.Info("\nUnable to find enough device(s). Waiting {0} secs (retries left={1})\n", ReservationRetryWait, --ReservationRetries)
1466       Вызывает Thread.Sleep(ReservationRetryWait * 1000)
1470   Если Globals.CancelSignalled
1472     Возвращает null
1475   Объявляет — Dictionary<IAppInstall, UnrealSessionRole> InstallsToRoles = new Dictionary<IAppInstall, UnrealSessionRole>();
1476   Объявляет — Dictionary<IAppInstall, UnrealAppConfig> InstallsToConfig = new Dictionary<IAppInstall, UnrealAppConfig>();
1479   Объявляет — IEnumerable<ITargetDevice> DevicesToInstallOn = UnrealDeviceReservation.ReservedDevices.ToArray();
1481   Объявляет — bool InstallSuccess = true;
1484   Объявляет — List<UnrealSessionRole> SortedRoles = SessionRoles.OrderBy(R => R.Constraint.IsIdentity() ? 1 : 0).ToList();
1487   Перебор — foreach (UnrealSessionRole Role in SortedRoles)
1489     Объявляет — ITargetDevice Device = null;
1491     Если Role.IsNullRole() == false
1493       Записывает в Device значение DevicesToInstallOn.Where(D => D.IsConnected && D.Platform == Role.Platform && (Role.Constraint.IsIdentity() || DevicePool.Instance.GetConstraint(D) == Role.Constraint)).First()
1496       Записывает в DevicesToInstallOn значение DevicesToInstallOn.Where(D => D != Device)
1499     Иначе
1500       Записывает в Device значение new TargetDeviceNull(string.Format("Null{0}", Role.RoleType))
1503     Вызывает Role.PreConfigureDevice?.Invoke(Device, Role)
1505     Объявляет — IEnumerable<UnrealSessionRole> OtherRoles = SortedRoles.Where(R => R != Role);
1508     Объявляет — UnrealAppConfig AppConfig = BuildSource.CreateConfiguration(Role, OtherRoles);
1511     Записывает в AppConfig.Sandbox значение Sandbox
1513     Объявляет — IAppInstall Install = null;
1514     Если RolesToInstalls == null || !RolesToInstalls.ContainsKey(Role) || ReinstallPerPass
1517       Если BuildHostPlatform.Current.Platform != Device.Platform
1519         Вызывает AppConfig.CommandLineParams.Add("DeviceTag", Device.Name)
1522       Вызывает IDeviceUsageReporter.RecordStart(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Device, IDeviceUsageReporter.EventState.Success)
1523       Вызывает IDeviceUsageReporter.RecordStart(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Success, BuildSource.BuildName)
1524       Защищённый блок — try
1527         Если !Role.SkipCleanDeviceArtifacts
1529           Вызывает Device.CleanArtifacts(AppConfig)
1532         Записывает в Install значение Device.InstallApplication(AppConfig)
1533         Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Success)
1535         Обработчик исключения — catch (Exception Ex)
1537           Записывает в InstallSuccess значение false
1538           Объявляет — string ErrorMessage = string.Format("Encountered error setting up device {0} for role {1}. {2}", Device, Role, Ex);
1539           Если ErrorMessage.Contains("not enough space") && Device.Platform == BuildHostPlatform.Current.Platform
1541             Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.NotEnoughDriveSpace, ErrorMessage)
1542             Вызывает Log.Error(ErrorMessage)
1545             Записывает в SessionRetries значение 0
1546             Выходит из ближайшего цикла или switch — break;
1550           Если Ex is DeviceException
1552             Вызывает UnrealDeviceReservation.MarkProblemDevice(Device, ErrorMessage)
1555           Иначе
1556             Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, ErrorMessage)
1559           Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Failure)
1560           Выходит из ближайшего цикла или switch — break;
1564       Если Globals.CancelSignalled
1566         Выходит из ближайшего цикла или switch — break;
1570       Вызывает Role.ConfigureDevice?.Invoke(Device)
1572       Записывает в InstallsToRoles[Install] значение Role
1573       Записывает в InstallsToConfig[Install] значение AppConfig
1575       Если ReinstallPerPass
1577         Записывает в RolesToInstalls[Role] значение Install
1581     Иначе
1582       Записывает в Install значение RolesToInstalls[Role]
1583       Записывает в InstallsToRoles[Install] значение Role
1584       Записывает в InstallsToConfig[Install] значение AppConfig
1585       Вызывает Log.Info("Using previous install of {0} on {1}", Install.Name, Install.Device.Name)
1589   Если InstallSuccess == false
1591     Вызывает ReleaseSessionDevices(true)
1593     Если SessionRetries == 0
1595       Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.InvalidPerfSpec, "Unable to install application for session.")
1596       Выбрасывает исключение — throw new AutomationException("Unable to install application for session.");
1599     Вызывает Log.Info("\nUnable to install application for session (retries left={0})\n", --SessionRetries)
1602   Если InstallSuccess && Globals.CancelSignalled == false
1604     Объявляет — List<UnrealSessionInstance.RoleInstance> AllRoles = new List<UnrealSessionInstance.RoleInstance>();
1605     Объявляет — Dictionary<UnrealSessionInstance.RoleInstance, IAppInstall> DeferredRoleToAppInstall = new Dictionary<UnrealSessionInstance.RoleInstance, IAppInstall>();
1608     Перебор — foreach (var InstallRoleKV in InstallsToRoles)
1610       Объявляет — IAppInstall CurrentInstall = InstallRoleKV.Key;
1611       Если InstallRoleKV.Value.InstallOnly
1613         Вызывает AllRoles.Add(new UnrealSessionInstance.RoleInstance(InstallRoleKV.Value, null))
1614         Переходит к следующей итерации — continue;
1616       Если InstallRoleKV.Value.DeferredLaunch
1618         Объявляет — UnrealSessionInstance.RoleInstance DeferredRoleInstance = new UnrealSessionInstance.RoleInstance(InstallRoleKV.Value, null);
1620         Вызывает DeferredRoleToAppInstall.Add(DeferredRoleInstance, CurrentInstall)
1621         Вызывает AllRoles.Add(DeferredRoleInstance)
1622         Переходит к следующей итерации — continue;
1624       Объявляет — bool Success = false;
1626       Защищённый блок — try
1628         Вызывает Log.Info("Starting {0} on {1}", InstallRoleKV.Value, CurrentInstall.Device)
1629         Объявляет — IAppInstance Instance = CurrentInstall.Run();
1630         Вызывает IDeviceUsageReporter.RecordStart(Instance.Device.Name, Instance.Device.Platform, IDeviceUsageReporter.EventType.Test)
1632         Если Instance != null || Globals.CancelSignalled
1634           Вызывает AllRoles.Add(new UnrealSessionInstance.RoleInstance(InstallRoleKV.Value, Instance))
1637         Записывает в Success значение true
1639         Обработчик исключения — catch (DeviceException Ex)
1642           Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to start build on {DeviceName}. Marking as problem device and retrying with new set", CurrentInstall.Device.Name)
1643           Вызывает UnrealDeviceReservation.MarkProblemDevice(CurrentInstall.Device, $"Device threw an exception during launch.\nException={Ex.Message}")
1644           Записывает в Success значение false
1647       Если Success == false
1650         Перебор — foreach (UnrealSessionInstance.RoleInstance RunningRole in AllRoles.Where(X => X.AppInstance != null))
1652           Вызывает Log.Info("Shutting down {DeviceName}", RunningRole.AppInstance.Device.Name)
1653           Вызывает RunningRole.AppInstance.Kill()
1654           Вызывает RunningRole.AppInstance.Device.Disconnect()
1657         Вызывает ReleaseSessionDevices(true)
1659         Если SessionRetries == 0
1661           Выбрасывает исключение — throw new AutomationException("Unable to start application for session, see log for details.");
1664         Вызывает Log.Info("\nUnable to start application for session (retries left={0})\n", --SessionRetries)
1666         Выходит из ближайшего цикла или switch — break;
1670     Если AllRoles.Count() == SessionRoles.Count()
1672       Записывает в SessionInstance значение new UnrealSessionInstance(AllRoles.ToArray(), DeferredRoleToAppInstall)
1677 Возвращает SessionInstance
```

<a id="sym-6945"></a>

## HasAcquiredDevices

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1683 · method

```
HasAcquiredDevices()
```

AST · строки 1683–1689

```
1685 Объявляет — IEnumerable<UnrealSessionRole> RolesThatRequireDevice = SessionRoles.Where(Role => !Role.IsNullRole());
1686 Возвращает UnrealDeviceReservation != null && UnrealDeviceReservation.ReservedDevices != null && UnrealDeviceReservation.ReservedDevices.Count() == RolesThatRequireDevice.Count()
```

<a id="sym-6946"></a>

## RoleNeedsDevice

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1694 · method

```
RoleNeedsDevice(UnrealSessionRole Role)
```

AST · строки 1694–1697

```
1696 Возвращает !(RolesToDevices.ContainsKey(Role) && RolesToDevices[Role] != null)
```

<a id="sym-6947"></a>

## RoleNeedsInstall

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1702 · method

```
RoleNeedsInstall(UnrealSessionRole Role)
```

AST · строки 1702–1707

```
1704 Возвращает ReinstallPerPass || !(RolesToConfigs.ContainsKey(Role) && RolesToConfigs[Role] != null) || !(RolesToInstalls.ContainsKey(Role) && RolesToInstalls[Role] != null)
```

<a id="sym-6948"></a>

## DeviceMatchesRoleConstraint

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1712 · method

```
DeviceMatchesRoleConstraint(UnrealSessionRole Role, ITargetDevice Device)
```

AST · строки 1712–1719

```
1714 Объявляет — bool bRoleMatchesConstraint = Role.Constraint.Equals(DevicePool.Instance.GetConstraint(Device));
1716 Возвращает Device.IsConnected && Device.Platform == Role.Platform && Role.Constraint.IsIdentity() || bRoleMatchesConstraint
```

<a id="sym-6949"></a>

## TryAssignDevicesToRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1725 · method

```
TryAssignDevicesToRoles()
```

AST · строки 1725–1762

```
1728 Объявляет — IEnumerable<UnrealSessionRole> RolesSortedByConstraint = SessionRoles.OrderBy(R => R.Constraint.IsIdentity() ? 1 : 0);
1729 Объявляет — IEnumerable<ITargetDevice> ReservedDevices = UnrealDeviceReservation.ReservedDevices;
1731 Перебор — foreach (UnrealSessionRole Role in RolesSortedByConstraint)
1733   Если RoleNeedsDevice(Role)
1735     Объявляет — ITargetDevice DeviceToAssign = null;
1737     Если Role.IsNullRole()
1739       Записывает в DeviceToAssign значение new TargetDeviceNull($"Null{Role.RoleType}")
1742     Иначе
1743       Защищённый блок — try
1745         Записывает в DeviceToAssign значение ReservedDevices.Where(Device => DeviceMatchesRoleConstraint(Role, Device)).First()
1746         Вызывает IDeviceUsageReporter.RecordStart(DeviceToAssign.Name, DeviceToAssign.Platform, IDeviceUsageReporter.EventType.Device, IDeviceUsageReporter.EventState.Success)
1748         Обработчик исключения — catch (Exception Ex)
1750           Вызывает Log.Warning("Failed to assign a reserved device to role {Role}. " + "This usually means devices were unexpectedly released mid session\n{Exception}", Role, Ex)
1752           Возвращает false
1756     Вызывает RolesToDevices.Add(Role, DeviceToAssign)
1757     Записывает в ReservedDevices значение ReservedDevices.Except(Enumerable.Repeat(DeviceToAssign, 1))
1761 Возвращает true
```

<a id="sym-6950"></a>

## ReadyDevicesForSession

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1772 · method

```
ReadyDevicesForSession()
```

AST · строки 1772–1889

```
1774 Перебор — foreach(UnrealSessionRole Role in SessionRoles)
1776   Объявляет — UnrealAppConfig AppConfig = null;
1777   Объявляет — ITargetDevice Device = RolesToDevices[Role];
1779   Если Globals.CancelSignalled
1781     Завершает вызов без значения
1784   Защищённый блок — try
1786     Если RoleNeedsInstall(Role)
1788       Вызывает RolesToConfigs.Remove(Role)
1789       Вызывает RolesToInstalls.Remove(Role)
1791       Вызывает Role.PreConfigureDevice?.Invoke(Device, Role)
1794       Объявляет — IEnumerable<UnrealSessionRole> OtherRoles = SessionRoles.Where(Other => Other != Role);
1795       Записывает в AppConfig значение BuildSource.CreateConfiguration(Role, OtherRoles)
1796       Записывает в AppConfig.Sandbox значение Sandbox
1797       Вызывает AppConfig.CommandLineParams.AddUnique("DeviceTag", Device.Name)
1798       Вызывает RolesToConfigs.Add(Role, AppConfig)
1800       Если AppConfig.FullClean
1802         Вызывает Log.Info("Fully cleaning device before install...")
1803         Вызывает Device.FullClean()
1806       Если !Role.SkipCleanDeviceArtifacts
1808         Вызывает Device.CleanArtifacts(AppConfig)
1811       Если AppConfig.SkipInstall
1813         Вызывает Log.Info("Skipping install due to SkipInstall")
1816       Иначе
1818         Объявляет — DateTimeStopwatch Stopwatch = DateTimeStopwatch.Start();
1819         Вызывает Log.Info("Installing {BuildName} of type {BuildType} to {DeviceName}...", BuildSource.BuildName, AppConfig.Build.GetType().Name, Device.Name)
1820         Вызывает IDeviceUsageReporter.RecordStart(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Success, BuildSource.BuildName)
1822         Защищённый блок — try
1824           Вызывает Device.InstallBuild(AppConfig)
1825           Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Success)
1826           Вызывает Log.Info("Installation completed in {InstallTime}", GetInstallTime(Stopwatch.ElapsedTime))
1828           Обработчик исключения — catch
1830             Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Install, IDeviceUsageReporter.EventState.Failure)
1831             Выбрасывает исключение — throw;
1835       Объявляет — IAppInstall Install = Device.CreateAppInstall(AppConfig);
1836       Вызывает RolesToInstalls.Add(Role, Install)
1839     Иначе
1840       Записывает в AppConfig значение RolesToConfigs[Role]
1841       Если !Role.SkipCleanDeviceArtifacts
1843         Вызывает Device.CleanArtifacts(AppConfig)
1847     Если RolesToConfigs[Role].Build.SupportsAdditionalFileCopy
1849       Вызывает Device.CopyAdditionalFiles(RolesToConfigs[Role].FilesToCopy)
1852     Вызывает Role.ConfigureDevice?.Invoke(Device)
1854     Обработчик исключения — catch(Exception Ex)
1856       Объявляет — string Message = $"Encountered {Ex.GetType()} when creating installation.\n{Ex.Message}";
1858       Объявляет — bool IsHostPlatform = Device.Platform == BuildHostPlatform.Current.Platform;
1859       Объявляет — EventId EventType = IsHostPlatform ? KnownLogEvents.Gauntlet : KnownLogEvents.Gauntlet_DeviceEvent;
1861       Если IsOutOfSpaceException(Ex) && IsHostPlatform
1866         Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.NotEnoughDriveSpace, Message)
1867         Вызывает Log.Error(EventType, Message)
1868         Выбрасывает исключение — throw;
1870       Иначе
1870         Если IsOverlayException(Ex)
1874           Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.OverlayException, Message)
1875           Вызывает Log.Error(EventType, "Device {DeviceName} {Message}", Device.Name, Message)
1876           Выбрасывает исключение — throw;
1878         Иначе
1878           Если Ex is DeviceException && !IsHostPlatform
1880             Вызывает UnrealDeviceReservation.MarkProblemDevice(Device, Message)
1883           Иначе
1884             Вызывает Log.Warning(EventType, Message)
1886       Выбрасывает исключение — throw;
```

<a id="sym-6951"></a>

## LaunchProcesses

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1897 · method

```
LaunchProcesses()
```

AST · строки 1897–1962

```
1899 Объявляет — List<UnrealSessionInstance.RoleInstance> RoleInstances = new();
1900 Объявляет — Dictionary<UnrealSessionInstance.RoleInstance, IAppInstall> DeferredRolesToInstalls = new();
1902 Перебор — foreach (KeyValuePair<UnrealSessionRole, IAppInstall> RoleInstall in RolesToInstalls)
1904   Объявляет — UnrealSessionRole Role = RoleInstall.Key;
1905   Объявляет — IAppInstall Install = RoleInstall.Value;
1906   Объявляет — UnrealAppConfig Config = RolesToConfigs[Role];
1909   Если Role.InstallOnly
1911     Вызывает RoleInstances.Add(new UnrealSessionInstance.RoleInstance(Role, null))
1912     Переходит к следующей итерации — continue;
1917   Иначе
1917     Если Role.DeferredLaunch
1919       Объявляет — UnrealSessionInstance.RoleInstance DeferredRoleInstance = new(Role, null);
1920       Вызывает RoleInstances.Add(DeferredRoleInstance)
1921       Вызывает DeferredRolesToInstalls.Add(DeferredRoleInstance, Install)
1922       Переходит к следующей итерации — continue;
1925   Защищённый блок — try
1927     Вызывает Log.Info("Launching {Install} on {DeviceName}", Install, RolesToDevices[Role].Name)
1928     Объявляет — IAppInstance AppInstance = Install.Run();
1930     Если AppInstance == null
1932       Выбрасывает исключение — throw new AutomationException("Failed to create an IAppInstance after attempting Run() on {0}", Install);
1935     Иначе
1936       Вызывает RoleInstances.Add(new UnrealSessionInstance.RoleInstance(Role, AppInstance))
1939     Обработчик исключения — catch(Exception Ex)
1942       Перебор — foreach (UnrealSessionInstance.RoleInstance Instance in RoleInstances.Where(Role => Role.AppInstance != null))
1944         Вызывает Log.Info("Shutting down {AppInstance}", Instance.AppInstance)
1945         Вызывает Instance.AppInstance.Kill()
1948       Объявляет — string WarningMessage = $"Encountered exception when attempting to run install: {Ex}";
1949       Если Ex is DeviceException
1951         Вызывает UnrealDeviceReservation.MarkProblemDevice(Install.Device, WarningMessage)
1954       Иначе
1955         Вызывает Log.Warning(WarningMessage)
1957       Выбрасывает исключение — throw;
1961 Возвращает new UnrealSessionInstance(RoleInstances.ToArray(), DeferredRolesToInstalls)
```

<a id="sym-6952"></a>

## SaveScreenshots

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 1964 · method

```
SaveScreenshots(string RoleName, string SourceDirectory, string DestinationDirectory, bool bCompressImages, bool bCreateGif)
```

AST · строки 1964–2029

```
1966 Защищённый блок — try
1968   Объявляет — string ScreenshotPath = PathUtils.FindRelevantPath(BasePath: SourceDirectory, "Screenshots");
1970   Если string.IsNullOrEmpty(ScreenshotPath) || !Directory.Exists(ScreenshotPath)
1972     Вызывает Log.Verbose("Could not locate Screenshots subdirectory in artifact path {ArtifactPath}. Skipping GIF creation", SourceDirectory)
1973     Завершает вызов без значения
1979   Объявляет — DirectoryInfo ScreenshotDirectory = new(ScreenshotPath);
1980   Объявляет — DirectoryInfo ImageStage = new(Path.Combine(Path.GetTempPath(), "ImageStage", RoleName));
1981   Если ImageStage.Exists
1983     Вызывает ImageStage.Delete(true)
1987   Вызывает SystemHelpers.CopyDirectory(ScreenshotPath, ImageStage.FullName, SystemHelpers.CopyOptions.Mirror)
1990   Объявляет — IEnumerable<DirectoryInfo> ImageDirectories = ImageStage .EnumerateDirectories() .Concat(Enumerable.Repeat(ImageStage, 1));
1995   Перебор — foreach (DirectoryInfo ImageDirectory in ImageDirectories)
1997     Объявляет — FileInfo[] Files = ImageDirectory.GetFiles();
1998     Если Files.Any()
2000       Если bCompressImages
2002         Вызывает Image.ConvertImages(ImageDirectory.FullName, ImageDirectory.FullName, "jpg", true)
2005       Объявляет — string GifPath = GenerateNotTakenFilePath(Path.Combine(DestinationDirectory, RoleName + "Test.gif"));
2006       Если bCreateGif
2008         Если Image.SaveImagesAsGif(ImageDirectory.FullName, GifPath)
2010           Вызывает Log.Info("Saved gif to {0}", GifPath)
2017   Объявляет — string RelativeScreenshotDirectory = ScreenshotPath.Replace(SourceDirectory, string.Empty).Trim('\\').Trim('/');
2018   Объявляет — string ScreenshotDestination = Path.Combine(DestinationDirectory, RelativeScreenshotDirectory);
2019   Вызывает SystemHelpers.CopyDirectory(ImageStage.FullName, ScreenshotDestination, SystemHelpers.CopyOptions.Mirror)
2022   Вызывает ScreenshotDirectory.Delete(true)
2023   Вызывает ImageStage.Delete(true)
2025   Обработчик исключения — catch (Exception Ex)
2027     Вызывает Log.Info("Failed to downsize and gif-ify images! {0}", Ex.Message)
```

<a id="sym-6953"></a>

## SavePSOs

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2031 · method

```
SavePSOs(UnrealTestContext InContext, UnrealSessionInstance.RoleInstance InRunningRole, string DestSavedDir)
```

AST · строки 2031–2119

```
2033 Если InRunningRole.Role.RoleType.IsServer()
2035   Завершает вызов без значения
2038 Если !InContext.Options.LogPSO
2040   Завершает вызов без значения
2043 Если !Directory.Exists(DestSavedDir)
2045   Защищённый блок — try
2047     Вызывает Directory.CreateDirectory(DestSavedDir)
2049     Обработчик исключения — catch (Exception Ex)
2051       Вызывает Log.Info($"Archive path '{DestSavedDir}' was not found!\n{Ex.Message}")
2052       Завершает вызов без значения
2057 Защищённый блок — try
2059   Перебор — foreach (string ThisFile in CommandUtils.FindFiles_NoExceptions(true, "*.rec.upipelinecache", true, DestSavedDir))
2061     Объявляет — bool Copied = false;
2062     Объявляет — string JustFile = Path.GetFileName(ThisFile);
2063     Если !JustFile.StartsWith("++")
2065       Переходит к следующей итерации — continue;
2068     Объявляет — string[] Parts = JustFile.Split(new Char[] { '+', '-' }).Where(A => A != "").ToArray();
2069     Если Parts.Count() >= 2
2071       Объявляет — string ProjectName = Parts[0].ToString();
2072       Объявляет — string BuildRoot = CommandUtils.CombinePaths(CommandUtils.RootBuildStorageDirectory());
2074       Объявляет — string SrcBuildPath = CommandUtils.CombinePaths(BuildRoot, ProjectName);
2075       Объявляет — string SrcBuildPath2 = CommandUtils.CombinePaths(BuildRoot, ProjectName.Replace("Game", "").Replace("game", ""));
2077       Если !CommandUtils.DirectoryExists(SrcBuildPath)
2079         Записывает в SrcBuildPath значение SrcBuildPath2
2081       Если CommandUtils.DirectoryExists(SrcBuildPath)
2083         Объявляет — var JustBuildFolder = JustFile.Replace("-" + Parts.Last(), "");
2085         Объявляет — string PlatformStr = InRunningRole.Role.Platform.ToString();
2086         Объявляет — string SrcCLMetaPath = CommandUtils.CombinePaths(SrcBuildPath, JustBuildFolder, PlatformStr, "MetaData");
2087         Если CommandUtils.DirectoryExists(SrcCLMetaPath)
2089           Объявляет — string SrcCLMetaPathCollected = CommandUtils.CombinePaths(SrcCLMetaPath, "CollectedPSOs");
2090           Если !CommandUtils.DirectoryExists(SrcCLMetaPathCollected)
2092             Вызывает Log.Info("Creating Directory {0}", SrcCLMetaPathCollected)
2093             Вызывает CommandUtils.CreateDirectory(SrcCLMetaPathCollected)
2095           Если CommandUtils.DirectoryExists(SrcCLMetaPathCollected)
2097             Объявляет — string DestFile = CommandUtils.CombinePaths(SrcCLMetaPathCollected, JustFile);
2098             Вызывает CommandUtils.CopyFile_NoExceptions(ThisFile, DestFile, true)
2099             Если CommandUtils.FileExists(true, DestFile)
2101               Вызывает Log.Info("Deleting local file, copied to {0}", DestFile)
2102               Вызывает CommandUtils.DeleteFile_NoExceptions(ThisFile, true)
2103               Записывает в Copied значение true
2109     Если !Copied
2111       Вызывает Log.Warning("Could not find anywhere to put this file {0}", JustFile)
2115   Обработчик исключения — catch (Exception Ex)
2117     Вызывает Log.Info("Failed to copy upipelinecaches to the network {0}", Ex)
```

<a id="sym-6954"></a>

## GenerateNotTakenFilePath

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2121 · method

```
GenerateNotTakenFilePath(string DesiredPath)
```

AST · строки 2121–2160

```
2123 Объявляет — string ResultPath = null;
2125 Объявляет — FileInfo PotentialPathFileInfo = new FileInfo(DesiredPath);
2127 Цикл — for (int NumericPostfix = 0; (string.IsNullOrEmpty(ResultPath)) && (NumericPostfix < int.MaxValue); NumericPostfix++)
2129   Объявляет — string PotentialPath = DesiredPath;
2131   Если NumericPostfix > 0
2133     Записывает в PotentialPath значение Path.Combine( PotentialPathFileInfo.DirectoryName, string.Format("{0}_{1}", Path.GetFileNameWithoutExtension(PotentialPathFileInfo.Name), NumericPostfix))
2137     Если !string.IsNullOrEmpty(PotentialPathFileInfo.Extension)
2139       Обновляет PotentialPath операцией += с PotentialPathFileInfo.Extension
2143   Объявляет — bool PathIsTaken = File.Exists(PotentialPath);
2144   Если PathIsTaken
2146     Вызывает Log.VeryVerbose("File already exists at {0}", PotentialPath)
2149   Иначе
2150     Записывает в ResultPath значение PotentialPath
2154 Если string.IsNullOrEmpty(ResultPath)
2156   Выбрасывает исключение — throw new AutomationException("Cannot generate not taken file path for the path {0}", DesiredPath);
2159 Возвращает ResultPath
```

<a id="sym-6955"></a>

## TruncateLongPathFilter

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2169 · method

```
TruncateLongPathFilter(string LongFilePath)
```

AST · строки 2169–2189

```
2171 Объявляет — Dictionary<string, string> LongCrashReporterStringToIndex = new Dictionary<string, string>();
2173 Объявляет — Match RegexMatch = Regex.Match(LongFilePath, @"((?i)UECC)-.+-([\dA-Fa-f]+)");
2175 Если RegexMatch.Success
2177   Объявляет — string LongString = RegexMatch.Groups[2].ToString();
2179   Если !LongCrashReporterStringToIndex.ContainsKey(LongString)
2181     Записывает в LongCrashReporterStringToIndex[LongString] значение LongCrashReporterStringToIndex.Keys.Count.ToString("D2")
2184   Объявляет — string ShortSring = LongCrashReporterStringToIndex[LongString];
2185   Записывает в LongFilePath значение LongFilePath.Replace(LongString, ShortSring)
2188 Возвращает LongFilePath
```

<a id="sym-6956"></a>

## GetInstallTime

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2191 · method

```
GetInstallTime(TimeSpan Time)
```

AST · строки 2191–2198

```
2193 Объявляет — string Hours = Time.Hours > 0 ? string.Format("{0} hrs, ", Time.Hours) : string.Empty;
2194 Объявляет — string Minutes = Time.Minutes > 0 ? string.Format("{0} mins, ", Time.Minutes) : string.Empty;
2195 Объявляет — string Seconds = string.Format("{0} secs", Time.Seconds);
2197 Возвращает Hours + Minutes + Seconds
```

<a id="sym-6957"></a>

## IsOutOfSpaceException

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2200 · method

```
IsOutOfSpaceException(Exception Ex)
```

AST · строки 2200–2203

```
2202 Возвращает Ex.Message.Contains("not enough space", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-6958"></a>

## IsOverlayException

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealSession.cs, строка 2205 · method

```
IsOverlayException(Exception Ex)
```

AST · строки 2205–2208

```
2207 Возвращает Ex.Message.Contains("Overlay Error", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-6959"></a>

## GauntletCommandLine

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 32 · method

```
GauntletCommandLine()
```

Границы Ctags · строки 32–39

```
34 Записывает в Project значение string.Empty
35 Записывает в GameMap значение string.Empty
36 Записывает в AdditionalExplicitCommandLineArgs значение string.Empty
37 Записывает в Params значение new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase)
38 Записывает в NonOptionParams значение new HashSet<string>(StringComparer.OrdinalIgnoreCase)
```

<a id="sym-6960"></a>

## GauntletCommandLine

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 42 · method

```
GauntletCommandLine(GauntletCommandLine InCopy)
```

Границы Ctags · строки 42–49

```
44 Записывает в Project значение InCopy.Project
45 Записывает в GameMap значение InCopy.GameMap
46 Записывает в AdditionalExplicitCommandLineArgs значение InCopy.AdditionalExplicitCommandLineArgs
47 Записывает в Params значение new Dictionary<string, object>(InCopy.Params, StringComparer.OrdinalIgnoreCase)
48 Записывает в NonOptionParams значение new HashSet<string>(StringComparer.OrdinalIgnoreCase)
```

<a id="sym-6961"></a>

## AddRawCommandline

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 57 · method

```
AddRawCommandline(string InRawCommandline, bool bOverrideExistingValues = true)
```

AST · строки 57–77

```
60 Объявляет — MatchCollection Matches = CommandlineOptionRegex.Matches(InRawCommandline);
62 Перебор — foreach (Match M in Matches)
64   Если M.Groups["option"] == null || string.IsNullOrWhiteSpace(M.Groups["option"].ToString())
66     Переходит к следующей итерации — continue;
68   Если bOverrideExistingValues
70     Вызывает Add(M.Groups["option"].ToString().Trim(), string.IsNullOrWhiteSpace(M.Groups["value"].ToString()) ? null : M.Groups["value"])
73   Иначе
74     Вызывает AddUnique(M.Groups["option"].ToString().Trim(), string.IsNullOrWhiteSpace(M.Groups["value"].ToString()) ? null : M.Groups["value"])
```

<a id="sym-6962"></a>

## CombineCommandLines

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 85 · method

```
CombineCommandLines(GauntletCommandLine InCommandline, bool bOverrideExistingValues = true)
```

AST · строки 85–91

```
87 Перебор — foreach (string Key in InCommandline.Params.Keys)
89   Вызывает Add(Key, InCommandline.Params[Key])
```

<a id="sym-6963"></a>

## AddUnique

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 99 · method

```
AddUnique(string ParamName, object ParamVal = null)
```

AST · строки 99–121

```
101 Если Params.ContainsKey(ParamName)
103   Если (ParamName.ToLower() == "execcmds" || ParamName.ToLower() == "dpcvars") && ParamVal != null
105     Вызывает AddOrAppendParamValue(ParamName, ParamVal.ToString())
106     Возвращает true
109   Если Params[ParamName] != null
111     Возвращает (Params[ParamName] == ParamVal)
114   Иначе
115     Записывает в Params[ParamName] значение ParamVal
116     Возвращает true
119 Вызывает Params.Add(ParamName, ParamVal)
120 Возвращает true
```

<a id="sym-6964"></a>

## Add

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 131 · method

```
Add(string ParamName, object ParamVal = null, bool IsNonOption = false)
```

AST · строки 131–168

```
133 Если IsNonOption
135   Вызывает NonOptionParams.Add(ParamName)
138 Если Params.ContainsKey(ParamName)
140   Если (ParamName.ToLower() == "execcmds" || ParamName.ToLower() == "dpcvars") && ParamVal != null
142     Вызывает AddOrAppendParamValue(ParamName, ParamVal.ToString())
143     Завершает вызов без значения
146   Если ParamVal == null && Params[ParamName] != null
148     Вызывает Gauntlet.Log.Info(string.Format("Ignored attempt to convert param {0} from a param with value to a flag", ParamName))
149     Завершает вызов без значения
151   Иначе
151     Если ParamVal != null
153       Если Params[ParamName] == null
155         Вызывает Gauntlet.Log.Info(string.Format("Converting param {0} from a flag to a param with value {1}.", ParamName, ParamVal))
157       Иначе
157         Если Params[ParamName] != null && ParamVal.ToString().Trim() != Params[ParamName].ToString().Trim()
159           Вызывает Gauntlet.Log.Info(string.Format("Overriding value of param {0} from {1} to {2}", ParamName, Params[ParamName], ParamVal))
161       Записывает в Params[ParamName] значение ParamVal
165 Иначе
166   Вызывает Params.Add(ParamName, ParamVal)
```

<a id="sym-6965"></a>

## AddOrAppendParamValue

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 176 · method

```
AddOrAppendParamValue(string ParamName, string ParamVal, string DelimiterToUse = ",")
```

AST · строки 176–194

```
178 Если Params.ContainsKey(ParamName)
180   Если Params[ParamName] == null
182     Записывает в Params[ParamName] значение ParamVal
184   Иначе
184     Если Params[ParamName].ToString() != ParamVal
186       Записывает в Params[ParamName] значение Params[ParamName].ToString() + DelimiterToUse + ParamVal
187       Записывает в Params[ParamName] значение Params[ParamName].ToString().Replace("\"", "")
191 Иначе
192   Вызывает Params.Add(ParamName, ParamVal)
```

<a id="sym-6966"></a>

## RemoveParam

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 199 · method

```
RemoveParam(string ParamName)
```

AST · строки 199–205

```
201 Если Params.ContainsKey(ParamName)
203   Вызывает Params.Remove(ParamName)
```

<a id="sym-6967"></a>

## GetParamValue

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 213 · method

```
GetParamValue(string ParamName)
```

AST · строки 213–220

```
215 Если !Params.ContainsKey(ParamName)
217   Возвращает null
219 Возвращает Params[ParamName]
```

<a id="sym-6968"></a>

## GetGroupParamValues

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 230 · method

```
GetGroupParamValues(string GroupName, string SubParamDelimeter = ",", string SubValueDelimeter = " ")
```

AST · строки 230–252

```
232 Объявляет — Dictionary<string, string> Group = new Dictionary<string, string>();
234 Объявляет — string FullArgument = GetParamValue(GroupName).ToString();
235 Объявляет — string[] SubParams = FullArgument.Split(SubParamDelimeter);
236 Перебор — foreach (string SubParam in SubParams)
238   Объявляет — int Index = SubParam.IndexOf(SubValueDelimeter);
240   Если Index < 1
243     Вызывает Group.Add(SubParam, string.Empty)
246   Иначе
247     Вызывает Group.Add(SubParam.Substring(0, Index), SubParam.Substring(Index + 1))
251 Возвращает Group
```

<a id="sym-6969"></a>

## HasParam

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 259 · method

```
HasParam(string ParamName)
```

AST · строки 259–262

```
261 Возвращает (Params != null && Params.ContainsKey(ParamName))
```

<a id="sym-6970"></a>

## HasGroupParam

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 272 · method

```
HasGroupParam(string GroupName, string SubParamName, string SubParamDelimeter = ",", string SubValueDelimeter = " ")
```

AST · строки 272–275

```
274 Возвращает HasParam(GroupName) && GetGroupParamValues(GroupName, SubParamDelimeter, SubValueDelimeter).ContainsKey(SubParamName)
```

<a id="sym-6971"></a>

## ClearCommandLine

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 280 · method

```
ClearCommandLine()
```

AST · строки 280–284

```
282 Вызывает Params.Clear()
283 Записывает в AdditionalExplicitCommandLineArgs значение string.Empty
```

<a id="sym-6972"></a>

## GenerateFullCommandLine

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 293 · method

```
GenerateFullCommandLine(bool CanAlterCommandArgs = true)
```

AST · строки 293–327

```
295 Объявляет — string FinalCommandline = "";
296 Если CanAlterCommandArgs
298   Если !string.IsNullOrEmpty(Project)
300     Обновляет FinalCommandline операцией += с string.Format("\"{0}\" ", Project)
302   Если !string.IsNullOrEmpty(GameMap)
304     Обновляет FinalCommandline операцией += с string.Format("\"{0}\" ", GameMap)
307 Перебор — foreach (string Key in Params.Keys)
309   Объявляет — string CurrentArgument;
310   Если Params[Key] != null && !string.IsNullOrWhiteSpace(Params[Key].ToString())
312     Записывает в CurrentArgument значение string.Format("{0}{1}={2}", NonOptionParams.Contains(Key) ? "" : "-", Key, (Params[Key].ToString().Contains(' ') && !Params[Key].ToString().Contains('\"')) ? string.Format("\"{0}\"", Params[Key]) : Params[Key])
317   Иначе
318     Записывает в CurrentArgument значение string.Format("{0}{1}", NonOptionParams.Contains(Key) ? "" : "-", Key)
320   Записывает в FinalCommandline значение string.Format("{0} {1} ", FinalCommandline, CurrentArgument)
322 Если !string.IsNullOrEmpty(AdditionalExplicitCommandLineArgs)
324   Записывает в FinalCommandline значение string.Format("{0} {1}", FinalCommandline, AdditionalExplicitCommandLineArgs)
326 Возвращает FinalCommandline
```

<a id="sym-6973"></a>

## GetArgumentList

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 329 · method

```
GetArgumentList(string Args)
```

AST · строки 329–364

```
331 Объявляет — List<string> ArgList = CommandLineRegex.Matches(Args).Select(Match => Match.Value).ToList();
332 Цикл — for (int Index = 0; Index < ArgList.Count; Index++)
334   Объявляет — bool bJsonScope = false;
335   Объявляет — int ScopeEndIndex = -1;
336   Цикл — for (int CharIndex = 0; CharIndex < ArgList[Index].Length; CharIndex++)
339     Если !bJsonScope
341       Если ArgList[Index][CharIndex] == '{'
343         Записывает в ScopeEndIndex значение ArgList[Index].LastIndexOf('}')
344         Если ScopeEndIndex != -1 && ScopeEndIndex > CharIndex
346           Записывает в bJsonScope значение true
350       Если ArgList[Index][CharIndex] == '"'
352         Записывает в ArgList[Index] значение ArgList[Index].Remove(CharIndex, 1)
353         Операция — CharIndex--
356     Иначе
356       Если CharIndex == ScopeEndIndex
358         Записывает в bJsonScope значение false
363 Возвращает ArgList
```

<a id="sym-6974"></a>

## PreConfigureDeviceHandler

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 416 · method

```
PreConfigureDeviceHandler(ITargetDevice Device, UnrealSessionRole Role)
```

Явное объявление · строки 416–416

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-6975"></a>

## ConfigureDeviceHandler

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 421 · method

```
ConfigureDeviceHandler(ITargetDevice Device)
```

Явное объявление · строки 421–421

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-6976"></a>

## OnTryToRestoreProcessDelegate

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 427 · method

```
OnTryToRestoreProcessDelegate(UnrealSessionInstance.RoleInstance InRole)
```

Явное объявление · строки 427–427

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-6977"></a>

## UnrealTestRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 444 · method

```
UnrealTestRole(UnrealTargetRole InType, UnrealTargetPlatform? InPlatformOverride)
```

Границы Ctags · строки 444–461

```
446 Записывает в Type значение InType
447 Записывает в PlatformOverride значение InPlatformOverride
448 Записывает в CommandLine значение string.Empty
449 Записывает в MapOverride значение string.Empty
450 Записывает в ExplicitClientCommandLine значение string.Empty
451 Записывает в Controllers значение new List<string>()
452 Записывает в FilesToCopy значение new List<UnrealFileToCopy>()
453 Записывает в RoleConfigurations значение new List<IUnrealRoleConfiguration>()
454 Записывает в AdditionalArtifactDirectories значение new List<EIntendedBaseCopyDirectory>()
455 Записывает в RoleType значение ERoleModifier.None
456 Записывает в InstallOnly значение false
457 Записывает в DeferredLaunch значение false
458 Записывает в CommandLineParams значение new GauntletCommandLine()
459 Записывает в CompressScreenshots значение true
460 Записывает в RespawnProcessOnUnexpectedExit значение false
```

<a id="sym-6978"></a>

## UnrealHeartbeatOptions

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 626 · method

```
UnrealHeartbeatOptions(float InHeartbeatPeriod = 30f, bool bShouldExpectHeartbeats = false, float InTimeoutBeforeFirstActiveHeartbeat = 0f, float InTimeoutBetweenActiveHeartbeats = 0f, float InTimeoutBetweenAnyHeartbeats = 90f, float InLogHeartbeatInterval = 0f)
```

Границы Ctags · строки 626–634

```
628 Записывает в HeartbeatPeriod значение InHeartbeatPeriod
629 Записывает в bExpectHeartbeats значение bShouldExpectHeartbeats
630 Записывает в TimeoutBeforeFirstActiveHeartbeat значение InTimeoutBeforeFirstActiveHeartbeat
631 Записывает в TimeoutBetweenActiveHeartbeats значение InTimeoutBetweenActiveHeartbeats
632 Записывает в TimeoutBetweenAnyHeartbeats значение InTimeoutBetweenAnyHeartbeats
633 Записывает в LogHeartbeatInterval значение InLogHeartbeatInterval
```

<a id="sym-6979"></a>

## UnrealTestConfiguration

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 866 · method

```
UnrealTestConfiguration()
```

Границы Ctags · строки 866–876

```
868 Записывает в MaxDuration значение 600
871 Записывает в RequiredRoles значение new Dictionary<UnrealTargetRole, List<UnrealTestRole>>()
873 Записывает в HeartbeatOptions значение new UnrealHeartbeatOptions()
875 Записывает в MaxDurationReachedResult значение EMaxDurationReachedResult.Failure
```

<a id="sym-6980"></a>

## AddDummyClients

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 883 · method

```
AddDummyClients(int Quantity, string AdditionalCommandLine = "")
```

AST · строки 883–890

```
885 Объявляет — IEnumerable<UnrealTestRole> DummyClientRole = RequireRoles(UnrealTargetRole.Client, UnrealTargetPlatform.Win64, Quantity, ERoleModifier.Dummy);
886 Перебор — foreach (UnrealTestRole DummyClient in DummyClientRole)
888   Обновляет DummyClient.CommandLine операцией += с " -nullrhi " + AdditionalCommandLine
```

<a id="sym-6981"></a>

## RequireRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 898 · method

```
RequireRole(UnrealTargetRole InRole)
```

AST · строки 898–905

```
900 Если InRole.IsEditor()
902   Возвращает GetEditorRole()
904 Возвращает RequireRoles(InRole, 1).First()
```

<a id="sym-6982"></a>

## RequireRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 907 · method

```
RequireRole(UnrealTargetRole InRole, UnrealTargetPlatform PlatformOverride)
```

AST · строки 907–914

```
909 Если InRole.IsEditor()
911   Записывает в InRole значение CookedEditor ? UnrealTargetRole.CookedEditor : UnrealTargetRole.Editor
913 Возвращает RequireRoles(InRole, PlatformOverride, 1).First()
```

<a id="sym-6983"></a>

## GetEditorRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 916 · method

```
GetEditorRole()
```

AST · строки 916–920

```
918 Объявляет — UnrealTargetRole EditorRole = CookedEditor ? UnrealTargetRole.CookedEditor : UnrealTargetRole.Editor;
919 Возвращает RequireRoles(EditorRole, 1).First()
```

<a id="sym-6984"></a>

## RequireRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 928 · method

```
RequireRoles(UnrealTargetRole InRole, int Count)
```

AST · строки 928–931

```
930 Возвращает RequireRoles(InRole, null, Count)
```

<a id="sym-6985"></a>

## ClearRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 936 · method

```
ClearRoles()
```

AST · строки 936–939

```
938 Вызывает RequiredRoles.Clear()
```

<a id="sym-6986"></a>

## RequireRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 941 · method

```
RequireRoles(UnrealTargetRole InRole, UnrealTargetPlatform? PlatformOverride, int Count, ERoleModifier roleType = ERoleModifier.None)
```

AST · строки 941–961

```
943 Если RequiredRoles.ContainsKey(InRole) == false
945   Записывает в RequiredRoles[InRole] значение new List<UnrealTestRole>()
948 Объявляет — List<UnrealTestRole> RoleList = new List<UnrealTestRole>();
950 Вызывает RequiredRoles[InRole].ForEach((R) => { if (R.PlatformOverride == PlatformOverride) RoleList.Add(R); })
952 Цикл — for (int i = RoleList.Count; i < Count; i++)
954   Объявляет — UnrealTestRole NewRole = new UnrealTestRole(InRole, PlatformOverride);
955   Записывает в NewRole.RoleType значение roleType
956   Вызывает RoleList.Add(NewRole)
957   Вызывает RequiredRoles[InRole].Add(NewRole)
960 Возвращает RoleList
```

<a id="sym-6987"></a>

## RoleCount

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 968 · method

```
RoleCount(UnrealTargetRole Role)
```

AST · строки 968–978

```
970 Объявляет — int Roles = 0;
972 Если RequiredRoles.ContainsKey(Role)
974   Записывает в Roles значение RequiredRoles[Role].Count
977 Возвращает Roles
```

<a id="sym-6988"></a>

## GetRequiredRoles

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 985 · method

```
GetRequiredRoles(UnrealTargetRole InRole)
```

AST · строки 985–992

```
987 Если RequiredRoles.ContainsKey(InRole)
989   Возвращает RequiredRoles[InRole]
991 Возвращает new List<UnrealTestRole>()
```

<a id="sym-6989"></a>

## GetMainRequiredRole

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 998 · method

```
GetMainRequiredRole()
```

AST · строки 998–1026

```
1000 Объявляет — var PriorityList = new UnrealTargetRole[] { UnrealTargetRole.Client, UnrealTargetRole.EditorGame, UnrealTargetRole.Server, UnrealTargetRole.EditorServer, UnrealTargetRole.Host, UnrealTargetRole.Editor, UnrealTargetRole.CookedEditor };
1009 Перебор — foreach (UnrealTargetRole TargetRole in PriorityList)
1011   Объявляет — IEnumerable<UnrealTestRole> Roles = GetRequiredRoles(TargetRole);
1012   Если Roles.Any()
1014     Возвращает Roles.First()
1018 Если RequiredRoles.Any()
1020   Объявляет — var RoleEnumerator = RequiredRoles.Values.GetEnumerator();
1021   Вызывает RoleEnumerator.MoveNext()
1022   Возвращает RoleEnumerator.Current.First()
1025 Возвращает new UnrealTestRole(UnrealTargetRole.Unknown, null)
```

<a id="sym-6990"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 1032 · method

```
ApplyToConfig(UnrealAppConfig AppConfig)
```

AST · строки 1032–1035

```
1034 Выбрасывает исключение — throw new AutomationException("Unreal tests should use ApplyToConfig(Config, Role, OtherRoles)");
```

<a id="sym-6991"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestConfiguration.cs, строка 1044 · method

```
ApplyToConfig(UnrealAppConfig AppConfig, UnrealSessionRole ConfigRole, IEnumerable<UnrealSessionRole> OtherRoles)
```

AST · строки 1044–1144

```
1046 Если NullRHI
1048   Обновляет AppConfig.CommandLine операцией += с " -nullrhi"
1050 Иначе
1050   Если AppConfig.ProcessType.IsClient()
1052     Если AppConfig.Platform == UnrealTargetPlatform.Win64 || AppConfig.Platform == UnrealTargetPlatform.Mac || AppConfig.Platform == UnrealTargetPlatform.Linux
1054       Если !IgnoreDefaultResolutionAndWindowMode
1056         Если ResX != 0
1058           Обновляет AppConfig.CommandLine операцией += с String.Format(" -ResX={0} ", ResX)
1061         Если ResY != 0
1063           Обновляет AppConfig.CommandLine операцией += с String.Format(" -ResY={0}", ResY)
1066         Если WindowMode == EWindowMode.Windowed || Windowed
1068           Обновляет AppConfig.CommandLine операцией += с " -windowed"
1070         Иначе
1070           Если WindowMode == EWindowMode.Fullscreen
1072             Обновляет AppConfig.CommandLine операцией += с " -fullscreen"
1074           Иначе
1074             Если WindowMode == EWindowMode.WindowedFullscreen
1076               Обновляет AppConfig.CommandLine операцией += с " -fullscreen"
1079             Иначе
1080               Вызывает Log.Warning("Test config uses an unsupported WindowMode: {0}! WindowMode not set.", Enum.GetName(typeof(EWindowMode), WindowMode))
1085     Если ScreenshotPeriod > 0 && NullRHI == false
1087       Обновляет AppConfig.CommandLine операцией += с string.Format(" -gauntlet.screenshotperiod={0}", ScreenshotPeriod)
1091 Если AppConfig.Platform == UnrealTargetPlatform.Linux
1095   Обновляет AppConfig.CommandLine операцией += с " -noexclusivelockonwrite"
1096   Обновляет AppConfig.CommandLine операцией += с " -RemoveInvalidKeys"
1100 Если !AutomationTool.Automation.IsBuildMachine
1102   Обновляет AppConfig.CommandLine операцией += с " -log"
1105 Если Attended == false
1107   Обновляет AppConfig.CommandLine операцией += с " -unattended -nosplash"
1115   Если AppConfig.Platform == UnrealTargetPlatform.Linux
1117     Обновляет AppConfig.CommandLine операцией += с " -renderoffscreen -nocef"
1121 Обновляет AppConfig.CommandLine операцией += с " -stdout -FullStdOutLogOutput"
1123 Объявляет — float HeartbeatPeriod = Globals.Params.ParseValue("HeartbeatPeriod", HeartbeatOptions.HeartbeatPeriod);
1124 Если HeartbeatPeriod > 0
1126   Обновляет AppConfig.CommandLine операцией += с string.Format(" -gauntlet.heartbeatperiod={0}", HeartbeatPeriod)
1129 Объявляет — string MapChoice = string.IsNullOrEmpty(ConfigRole.MapOverride) ? Map : ConfigRole.MapOverride;
1131 Если string.IsNullOrEmpty(MapChoice) == false
1133   Если AppConfig.ProcessType.IsServer() || (AppConfig.ProcessType.IsClient() && RoleCount(UnrealTargetRole.Server) == 0)
1136     Записывает в AppConfig.CommandLineParams.GameMap значение MapChoice
1140 Если CommandUtils.IsBuildMachine
1142   Вызывает AppConfig.CommandLineParams.AddUnique("BUILDMACHINE")
```

<a id="sym-6992"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 22 · method

```
ToString()
```

AST · строки 22–25

```
24 Возвращает string.Format("{0}({1})", TestName, string.Join(",", Platforms.Aggregate(new List<string>(), (L, P) => { L.Add(P.Argument); return L; })))
```

<a id="sym-6993"></a>

## CreateRequest

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 28 · method

```
CreateRequest(string InName)
```

AST · строки 28–28

```
28 Возвращает new TestRequest() { TestName = InName, TestParams = new Params(new string[0]) }
```

<a id="sym-6994"></a>

## UnrealTestOptions

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 224 · method

```
UnrealTestOptions()
```

Границы Ctags · строки 224–230

```
227 Записывает в Configuration значение UnrealTargetConfiguration.Development
228 Записывает в SearchPaths значение new string[0]
229 Записывает в BuildSourceType значение typeof(UnrealBuildSource)
```

<a id="sym-6995"></a>

## ParametersWereApplied

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 236 · method

```
ParametersWereApplied(string[] InParams)
```

AST · строки 236–397

```
239 Записывает в this.Params значение new Params(InParams)
241 Если string.IsNullOrEmpty(TempDir)
243   Записывает в TempDir значение Globals.TempDir
246 Иначе
247   Записывает в Globals.TempDir значение TempDir
250 Если string.IsNullOrEmpty(LogDir)
252   Записывает в LogDir значение Globals.LogDir
255 Иначе
256   Записывает в Globals.LogDir значение LogDir
259 Записывает в LogDir значение Path.GetFullPath(LogDir)
260 Записывает в TempDir значение Path.GetFullPath(TempDir)
263 Если File.Exists(Project)
265   Записывает в ProjectPath значение new FileReference(Project)
266   Записывает в Project значение ProjectPath.GetFileNameWithoutExtension()
269 Иначе
270   Если !string.IsNullOrEmpty(Project)
272     Записывает в ProjectPath значение ProjectUtils.FindProjectFileFromName(Project)
274     Если ProjectPath == null
276       Выбрасывает исключение — throw new AutomationException("Could not find project file for {0}", Project);
278     Записывает в Project значение ProjectPath.GetFileNameWithoutExtension()
282 Если string.IsNullOrEmpty(Sandbox)
284   Записывает в Sandbox значение Project
290 Объявляет — List<string> PlatformArgStrings = Params.ParseValues("Platform=");
301 Записывает в PlatformList значение PlatformArgStrings.SelectMany(P => ArgumentWithParams.CreateFromString(P)).ToList()
303 Объявляет — List<string> TestArgStrings = Params.ParseValues("test=");
306 Вызывает TestList.Clear()
308 Если TestArgStrings.Count == 0
310   Записывает в TestArgStrings значение Params.ParseValues("tests=")
313 Перебор — foreach (string TestArg in TestArgStrings)
315   Перебор — foreach (ArgumentWithParams TestWithParms in ArgumentWithParams.CreateFromString(TestArg))
317     Объявляет — TestRequest Test = new TestRequest() { TestName = TestWithParms.Argument, TestParams = new Params(TestWithParms.AllArguments) };
320     Перебор — foreach (string PlatformArg in Test.TestParams.ParseValues("Platform="))
322       Объявляет — List<ArgumentWithParams> PlatParams = ArgumentWithParams.CreateFromString(PlatformArg);
323       Вызывает Test.Platforms.AddRange(PlatParams)
326       Вызывает PlatParams.ForEach(TestPlat => { if (PlatformList.Where(Plat => Plat.Argument == TestPlat.Argument).Count() == 0) PlatformList.Add(TestPlat); })
329     Вызывает TestList.Add(Test)
334 Если PlatformList.Count == 0
337   Вызывает PlatformList.Add(new ArgumentWithParams(BuildHostPlatform.Current.Platform.ToString(), new string[0]))
341 Объявляет — bool HaveTests = TestList.Count > 0 || PlatformList.Where(Plat => Plat.ParseValues("test").Count() > 0).Count() > 0;
343 Объявляет — List<string> DeviceArgStrings = Params.ParseValues("device=");
345 Если DeviceArgStrings.Count == 0
347   Записывает в DeviceArgStrings значение Params.ParseValues("devices=")
350 Записывает в DeviceList значение DeviceArgStrings.SelectMany(D => ArgumentWithParams.CreateFromString(D)).ToList()
352 Если DeviceList.Count == 0
355   Вызывает DeviceList.Add(new ArgumentWithParams("default", new string[0]))
359 Объявляет — string[] CleanArgs = Params.AllArguments .Where(Arg => !Arg.StartsWith("test=", StringComparison.OrdinalIgnoreCase) && !Arg.StartsWith("platform=", StringComparison.OrdinalIgnoreCase) && !Arg.StartsWith("device=", StringComparison.OrdinalIgnoreCase)) .ToArray();
364 Записывает в Params значение new Params(CleanArgs)
367 Если !string.IsNullOrEmpty(CustomModuleRoles)
369   Перебор — foreach (var Pair in CustomModuleRoles.Split("+"))
371     Объявляет — var SplittedPair = Pair.Split(":");
372     Если SplittedPair.Length > 1
374       Объявляет — string Name = SplittedPair[0];
375       Объявляет — UnrealTargetRole Role = UnrealTargetRole.Unknown;
376       Если Enum.TryParse(SplittedPair[1], out Role)
378         Вызывает UnrealHelpers.AddCustomModuleName(Name, Role)
381       Иначе
382         Выбрасывает исключение — throw new AutomationException(string.Format("Target Role '{0}' for Custom Module '{1}' is unknown.", SplittedPair[1], Name));
386     Иначе
387       Вызывает Gauntlet.Log.Warning("CustomModuleRoles is poorly formatted. Expected <name>:<role> pair. Got '{0}'", Pair)
391 Если !string.IsNullOrEmpty(Target) && Target != Project
393   Объявляет — bool IsEditor = Build.Equals("Editor", StringComparison.InvariantCultureIgnoreCase) || Globals.Params.ParseParam("editor");
394   Объявляет — UnrealTargetRole Role = IsEditor? UnrealTargetRole.Editor : UnrealTargetRole.Client;
395   Вызывает UnrealHelpers.AddCustomModuleName(IsEditor? string.Format("{0}Editor", Target): Target, Role)
```

<a id="sym-6996"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 438 · method

```
Clone()
```

AST · строки 438–442

```
441 Возвращает this.MemberwiseClone()
```

<a id="sym-6997"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 444 · method

```
ToString()
```

AST · строки 444–448

```
446 Объявляет — string Description = string.Format("{0} {1} {2}", Platform, Configuration, Type);
447 Возвращает Description
```

<a id="sym-6998"></a>

## GetRoleContext

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 470 · method

```
GetRoleContext(UnrealTargetRole Role)
```

AST · строки 470–473

```
472 Возвращает RoleContext[Role]
```

<a id="sym-6999"></a>

## UnrealTestContext

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 482 · method

```
UnrealTestContext(UnrealBuildSource InBuildInfo, Dictionary<UnrealTargetRole, UnrealTestRoleContext> InRoleContexts, UnrealTestOptions InOptions)
```

Границы Ctags · строки 482–490

```
485 Записывает в BuildInfo значение InBuildInfo
486 Записывает в Options значение InOptions
487 Записывает в TestParams значение new Params(new string[0])
489 Записывает в RoleContext значение InRoleContexts
```

<a id="sym-7000"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Unreal/Base/Gauntlet.UnrealTestContext.cs, строка 492 · method

```
Clone()
```

AST · строки 492–501

```
494 Объявляет — UnrealTestContext Copy = (UnrealTestContext)this.MemberwiseClone();
497 Записывает в Copy.RoleContext значение this.RoleContext.ToDictionary(entry => entry.Key, entry => (UnrealTestRoleContext)entry.Value.Clone())
500 Возвращает Copy
```

