# Записи 19001–20000

[По модулям](README.md) · [Предыдущий том](symbols-0019.md) · [Следующий том](symbols-0021.md)

<a id="sym-19001"></a>

## MustBeUnique

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 187 · method

```
MustBeUnique(this UhtEngineType engineType)
```

AST · строки 187–201

```
189 Выбор ветви — switch (engineType)
190   Операция — { case UhtEngineType.Class: case UhtEngineType.Interface: case UhtEngineType.NativeInterface: case UhtEngineType.ScriptStruct: case UhtEngineType.Enum: return true; default: return false; }
```

<a id="sym-19002"></a>

## MustBeUniqueFindOptions

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 208 · method

```
MustBeUniqueFindOptions(this UhtEngineType engineType)
```

AST · строки 208–224

```
210 Выбор ветви — switch (engineType)
211   Операция — { case UhtEngineType.Class: case UhtEngineType.Interface: case UhtEngineType.ScriptStruct: case UhtEngineType.Enum: return UhtFindOptions.Class | UhtFindOptions.ScriptStruct | UhtFindOptions.Enum; case UhtEngineType.NativeInterface: return UhtFindOptions.Class; default: return (UhtFindOptions)0; }
```

<a id="sym-19003"></a>

## MustNotBeReserved

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 231 · method

```
MustNotBeReserved(this UhtEngineType engineType)
```

AST · строки 231–245

```
233 Выбор ветви — switch (engineType)
234   Операция — { case UhtEngineType.Class: case UhtEngineType.Interface: case UhtEngineType.NativeInterface: case UhtEngineType.ScriptStruct: case UhtEngineType.Enum: return true; default: return false; }
```

<a id="sym-19004"></a>

## HasEngineName

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 252 · method

```
HasEngineName(this UhtEngineType engineType)
```

AST · строки 252–255

```
254 Возвращает engineType != UhtEngineType.NativeInterface
```

<a id="sym-19005"></a>

## AddChildrenToSymbolTable

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 262 · method

```
AddChildrenToSymbolTable(this UhtEngineType engineType)
```

AST · строки 262–272

```
264 Выбор ветви — switch (engineType)
265   Операция — { case UhtEngineType.Property: return false; default: return true; }
```

<a id="sym-19006"></a>

## FindOptions

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 280 · method

```
FindOptions(this UhtEngineType engineType)
```

AST · строки 280–297

```
282 Выбор ветви — switch (engineType)
283   Операция — { case UhtEngineType.Package: return 0; case UhtEngineType.Class: return UhtFindOptions.Class; case UhtEngineType.Interface: return UhtFindOptions.Class; case UhtEngineType.NativeInterface: return UhtFindOptions.Class; case UhtEngineType.ScriptStruct: return UhtFindOptions.ScriptStruct; case UhtEngineType.Enum: return UhtFindOptions.Enum; case UhtEngineType.Function: return UhtFindOptions.Function; case UhtEngineType.Delegate: return UhtFindOptions.DelegateFunction; case UhtEngineType.SparseDelegate: return UhtFindOptions.DelegateFunction; case UhtEngineType.Property: return UhtFindOptions.Property; default: throw new UhtIceException("Invalid engine extended type"); }
```

<a id="sym-19007"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 425 · method

```
HasAnyFlags(this UhtFindOptions inFlags, UhtFindOptions testFlags)
```

AST · строки 425–428

```
427 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-19008"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 436 · method

```
HasAllFlags(this UhtFindOptions inFlags, UhtFindOptions testFlags)
```

AST · строки 436–439

```
438 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-19009"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 448 · method

```
HasExactFlags(this UhtFindOptions inFlags, UhtFindOptions testFlags, UhtFindOptions matchFlags)
```

AST · строки 448–451

```
450 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-19010"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 506 · method

```
HasAnyFlags(this UhtValidationOptions inFlags, UhtValidationOptions testFlags)
```

AST · строки 506–509

```
508 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-19011"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 517 · method

```
HasAllFlags(this UhtValidationOptions inFlags, UhtValidationOptions testFlags)
```

AST · строки 517–520

```
519 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-19012"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 529 · method

```
HasExactFlags(this UhtValidationOptions inFlags, UhtValidationOptions testFlags, UhtValidationOptions matchFlags)
```

AST · строки 529–532

```
531 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-19013"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 598 · method

```
HasAnyFlags(this UhtDefineScope inFlags, UhtDefineScope testFlags)
```

AST · строки 598–601

```
600 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-19014"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 609 · method

```
HasAllFlags(this UhtDefineScope inFlags, UhtDefineScope testFlags)
```

AST · строки 609–612

```
611 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-19015"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 621 · method

```
HasExactFlags(this UhtDefineScope inFlags, UhtDefineScope testFlags, UhtDefineScope matchFlags)
```

AST · строки 621–624

```
623 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-19016"></a>

## GetCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 631 · method

```
GetCompilerDirective(this UhtDefineScope defineScope)
```

AST · строки 631–648

```
633 Выбор ветви — switch (defineScope)
634   Операция — { case UhtDefineScope.EditorOnlyData: return UhtCompilerDirective.WithEditorOnlyData; case UhtDefineScope.Editor: return UhtCompilerDirective.WithEditor; case UhtDefineScope.VerseVM: return UhtCompilerDirective.WithVerseVM; case UhtDefineScope.VerseBPVM: return UhtCompilerDirective.WithVerseBPVM; case UhtDefineScope.Tests: return UhtCompilerDirective.WithTests; default: throw new UhtIceException("A single valid define scope must be passed to GetCompilerDirective()"); }
```

<a id="sym-19017"></a>

## IsMultiThreadedResolvePhase

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 721 · method

```
IsMultiThreadedResolvePhase(this UhtResolvePhase resolvePhase)
```

AST · строки 721–730

```
723 Выбор ветви — switch (resolvePhase)
724   Операция — { case UhtResolvePhase.Final: return false; default: return true; }
```

<a id="sym-19018"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 767 · method

```
Write(IMemoryWriter writer)
```

AST · строки 767–774

```
769 Вызывает writer.WriteBoolean(ClassOrStructCommentRequired)
770 Вызывает writer.WriteBoolean(FunctionToolTipsRequired)
771 Вызывает writer.WriteBoolean(MemberToolTipsRequired)
772 Вызывает writer.WriteBoolean(ParameterToolTipsRequired)
773 Вызывает writer.WriteBoolean(FloatRangesRequired)
```

<a id="sym-19019"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 949 · method

```
ToString()
```

AST · строки 949–949

```
949 Возвращает SourceName
```

<a id="sym-19020"></a>

## UhtType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 979 · method

```
UhtType(UhtModule module)
```

Границы Ctags · строки 979–987

```
981 Записывает в Module значение module
982 Записывает в Outer значение null
983 Записывает в SourceName значение String.Empty
984 Записывает в LineNumber значение 1
985 Записывает в TypeIndex значение Session.GetNextTypeIndex()
986 Записывает в MetaData значение new UhtMetaData(this, Session.Config)
```

<a id="sym-19021"></a>

## UhtType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 996 · method

```
UhtType(UhtHeaderFile headerFile, UhtType outer, int lineNumber, UhtMetaData? metaData = null)
```

Границы Ctags · строки 996–1007

```
998 Записывает в _headerFile значение headerFile
999 Записывает в Module значение _headerFile.Module
1000 Записывает в Outer значение outer
1001 Записывает в SourceName значение String.Empty
1002 Записывает в LineNumber значение lineNumber
1003 Записывает в TypeIndex значение Session.GetNextTypeIndex()
1004 Записывает в MetaData значение metaData ?? new UhtMetaData(this, Session.Config)
1005 Записывает в MetaData.MessageSite значение this
1006 Записывает в MetaData.Config значение Session.Config
```

<a id="sym-19022"></a>

## UhtType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1014 · method

```
UhtType(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 1014–1031

```
1016 Вызывает reader.AddType(this)
1017 Записывает в _headerFile значение reader.Header
1018 Записывает в Module значение _headerFile.Module
1019 Записывает в Outer значение outer
1020 Записывает в TypeIndex значение Session.GetNextTypeIndex()
1021 Записывает в MetaData значение new UhtMetaData(this, Session.Config)
1022 Записывает в MetaData.MessageSite значение this
1023 Записывает в MetaData.Config значение Session.Config
1025 Записывает в LineNumber значение reader.ReadInt32()
1026 Вызывает MetaData.Read(reader)
1027 Записывает в SourceName значение reader.ReadString()
1028 Записывает в _engineName значение reader.ReadOptionalString()
1029 Записывает в DefineScope значение (UhtDefineScope)reader.ReadUInt64()
1030 Записывает в IsValid значение reader.ReadBoolean()
```

<a id="sym-19023"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1037 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 1037–1045

```
1039 Вызывает writer.WriteInt32(LineNumber)
1040 Вызывает MetaData.Write(writer)
1041 Вызывает writer.WriteString(SourceName)
1042 Вызывает writer.WriteOptionalString(_engineName)
1043 Вызывает writer.WriteUInt64((ulong)DefineScope)
1044 Вызывает writer.WriteBoolean(IsValid)
```

<a id="sym-19024"></a>

## AddChild

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1051 · method

```
AddChild(UhtType child)
```

AST · строки 1051–1054

```
1053 Вызывает AddChildDirectly(child)
```

<a id="sym-19025"></a>

## AddChildDirectly

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1060 · method

```
AddChildDirectly(UhtType child)
```

AST · строки 1060–1064

```
1062 Обновляет _children операцией ??= с []
1063 Вызывает _children.Add(child)
```

<a id="sym-19026"></a>

## MoveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1070 · method

```
MoveChildren(UhtType source)
```

AST · строки 1070–1086

```
1072 Если _headerFile == null || _headerFile != source._headerFile
1074   Выбрасывает исключение — throw new UhtIceException("Children can not be moved to a package or between header files");
1076 Если source._children != null
1078   Обновляет _children операцией ??= с []
1079   Перебор — foreach (UhtType child in source._children)
1081     Записывает в child.Outer значение this
1082     Вызывает _children.Add(child)
1084   Записывает в source._children значение null
```

<a id="sym-19027"></a>

## Resolve

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1095 · method

```
Resolve(UhtResolvePhase phase)
```

AST · строки 1095–1140

```
1097 Объявляет — int initState = (int)phase << 1;
1098 Объявляет — int currentState = Interlocked.Add(ref _resolveState, 0);
1101 Если currentState > initState
1103   Возвращает true
1108 Записывает в currentState значение Interlocked.CompareExchange(ref _resolveState, initState, currentState)
1109 Если currentState > initState
1111   Возвращает true
1113 Иначе
1113   Если currentState == initState
1115     Если phase.IsMultiThreadedResolvePhase()
1117       Тело цикла — do
1119         Вызывает Thread.Yield()
1120         Записывает в currentState значение Interlocked.Add(ref _resolveState, 0)
1117       Условие продолжения — currentState == initState
1123     Возвращает true
1126   Иначе
1127     Объявляет — bool result = true;
1128     Защищённый блок — try
1130       Вызывает ResolveSuper(phase)
1131       Записывает в result значение ResolveSelf(phase)
1132       Вызывает ResolveChildren(phase)
1134     finally
1136       Вызывает Interlocked.Increment(ref _resolveState)
1138     Возвращает result
```

<a id="sym-19028"></a>

## ResolveSuper

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1146 · method

```
ResolveSuper(UhtResolvePhase phase)
```

AST · строки 1146–1148

```
1147 Пустое тело функции.
```

<a id="sym-19029"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1155 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 1155–1158

```
1157 Возвращает true
```

<a id="sym-19030"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1164 · method

```
ResolveChildren(UhtResolvePhase phase)
```

AST · строки 1164–1170

```
1166 Если _children != null
1168   Вызывает ResolveChildren(_children, phase)
```

<a id="sym-19031"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1177 · method

```
ResolveChildren(List<UhtType> children, UhtResolvePhase phase)
```

AST · строки 1177–1206

```
1179 Если phase == UhtResolvePhase.InvalidCheck
1181   Объявляет — int outIndex = 0;
1182   Цикл — for (int index = 0; index < children.Count; ++index)
1184     Объявляет — UhtType child = children[index];
1185     Если child.Resolve(phase)
1187       Записывает в children[outIndex++] значение child
1190     Иначе
1191       Записывает в child.IsValid значение false
1194   Если outIndex < children.Count
1196     Вызывает children.RemoveRange(outIndex, children.Count - outIndex)
1200 Иначе
1201   Перебор — foreach (UhtType child in children)
1203     Вызывает child.Resolve(phase)
```

<a id="sym-19032"></a>

## RemoveInvalidChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1212 · method

```
RemoveInvalidChildren()
```

AST · строки 1212–1230

```
1214 Если _children != null
1216   Объявляет — int outIndex = 0;
1217   Цикл — for (int index = 0; index < _children.Count; ++index)
1219     Объявляет — UhtType child = _children[index];
1220     Если child.IsValid
1222       Записывает в _children[outIndex++] значение child
1225   Если outIndex < _children.Count
1227     Вызывает _children.RemoveRange(outIndex, _children.Count - outIndex)
```

<a id="sym-19033"></a>

## BindSuperAndBases

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1235 · method

```
BindSuperAndBases()
```

AST · строки 1235–1244

```
1237 Если _children != null
1239   Перебор — foreach (UhtType child in _children)
1241     Вызывает child.BindSuperAndBases()
```

<a id="sym-19034"></a>

## FindType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1256 · method

```
FindType(UhtFindOptions options, string name, IUhtMessageSite? messageSite = null, int lineNumber = -1)
```

AST · строки 1256–1259

```
1258 Возвращает Session.FindType(this, options, name, messageSite, lineNumber)
```

<a id="sym-19035"></a>

## FindType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1268 · method

```
FindType(UhtFindOptions options, ref UhtToken name, IUhtMessageSite? messageSite = null)
```

AST · строки 1268–1271

```
1270 Возвращает Session.FindType(this, options, ref name, messageSite)
```

<a id="sym-19036"></a>

## FindType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1281 · method

```
FindType(UhtFindOptions options, UhtTokenList identifiers, IUhtMessageSite? messageSite = null, int lineNumber = -1)
```

AST · строки 1281–1284

```
1283 Возвращает Session.FindType(this, options, identifiers, messageSite, lineNumber)
```

<a id="sym-19037"></a>

## FindType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1294 · method

```
FindType(UhtFindOptions options, UhtToken[] identifiers, IUhtMessageSite? messageSite = null, int lineNumber = -1)
```

AST · строки 1294–1297

```
1296 Возвращает Session.FindType(this, options, identifiers, messageSite, lineNumber)
```

<a id="sym-19038"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1306 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 1306–1311

```
1308 Вызывает ValidateMetaData()
1309 Вызывает ValidateDocumentationPolicy()
1310 Возвращает options
```

<a id="sym-19039"></a>

## ValidateMetaData

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1313 · method

```
ValidateMetaData()
```

AST · строки 1313–1329

```
1315 Объявляет — UhtSpecifierValidatorTable? table = SpecifierValidatorTable;
1316 Если table != null
1318   Если MetaData.Dictionary != null && MetaData.Dictionary.Count > 0
1320     Перебор — foreach (KeyValuePair<UhtMetaDataKey, string> kvp in MetaData.Dictionary)
1322       Если table.TryGetValue(kvp.Key.Name, out UhtSpecifierValidator? specifier)
1324         Вызывает specifier.Delegate(this, MetaData, kvp.Key, kvp.Value)
```

<a id="sym-19040"></a>

## ValidateDocumentationPolicy

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1331 · method

```
ValidateDocumentationPolicy()
```

AST · строки 1331–1363

```
1333 Если Session.Config == null
1335   Завершает вызов без значения
1339 Объявляет — string deprecatedValue = MetaData.GetValueOrDefaultHierarchical(UhtNames.Deprecated);
1340 Если !String.IsNullOrEmpty(deprecatedValue)
1342   Завершает вызов без значения
1345 Объявляет — string policyName = DocumentationPolicyName;
1346 Если String.IsNullOrEmpty(policyName)
1348   Записывает в policyName значение Session.Config.DefaultDocumentationPolicy
1351 Если String.IsNullOrEmpty(policyName)
1353   Завершает вызов без значения
1355 Иначе
1355   Если Session.Config.DocumentationPolicies.TryGetValue(policyName, out UhtDocumentationPolicy? policy)
1357     Вызывает ValidateDocumentationPolicy(policy)
1360   Иначе
1361     Вызывает this.LogError(MetaData.LineNumber, $"Documentation policy '{policyName}' is not known")
```

<a id="sym-19041"></a>

## ValidateDocumentationPolicy

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1369 · method

```
ValidateDocumentationPolicy(UhtDocumentationPolicy policy)
```

AST · строки 1369–1371

```
1370 Пустое тело функции.
```

<a id="sym-19042"></a>

## ValidateType

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1378 · method

```
ValidateType(UhtType type, UhtValidationOptions options)
```

AST · строки 1378–1388

```
1381 Записывает в options значение type.Validate(options)
1384 Перебор — foreach (UhtType child in type.Children)
1386   Вызывает ValidateType(child, options)
```

<a id="sym-19043"></a>

## AppendPathName

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1397 · method

```
AppendPathName(StringBuilder builder, UhtType? stopOuter = null)
```

AST · строки 1397–1404

```
1399 Вызывает AppendPathNameInternal(builder, stopOuter)
1400 Если builder.Length == 0
1402   Вызывает builder.Append("None")
```

<a id="sym-19044"></a>

## AppendPathNameInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1406 · method

```
AppendPathNameInternal(StringBuilder builder, UhtType? stopOuter = null)
```

AST · строки 1406–1433

```
1408 Если this != stopOuter
1410   Объявляет — UhtType? outer = Outer;
1411   Если outer != null && outer != stopOuter
1413     Вызывает outer.AppendPathName(builder, stopOuter)
1416     Если outer is not UhtPackage && outer.Outer is UhtPackage
1418       Вызывает builder.Append(UhtFCString.SubObjectDelimiter)
1422     Иначе
1422       Если outer is not UhtProperty && this is UhtProperty
1424         Вызывает builder.Append(UhtFCString.SubObjectDelimiter)
1427       Иначе
1428         Вызывает builder.Append('.')
1431   Вызывает builder.Append(EngineName)
```

<a id="sym-19045"></a>

## AppendFullName

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1439 · method

```
AppendFullName(StringBuilder builder)
```

AST · строки 1439–1444

```
1441 Вызывает builder.Append(EngineClassName)
1442 Вызывает builder.Append(' ')
1443 Вызывает AppendPathName(builder)
```

<a id="sym-19046"></a>

## GetDisplayNameText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1450 · method

```
GetDisplayNameText()
```

AST · строки 1450–1461

```
1452 Если MetaData.TryGetValue(UhtNames.DisplayName, out string? nativeDisplayName)
1454   Возвращает nativeDisplayName
1460 Возвращает SourceName
```

<a id="sym-19047"></a>

## GetToolTipText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1468 · method

```
GetToolTipText(bool shortToolTip = false)
```

AST · строки 1468–1492

```
1470 Объявляет — string nativeToolTip = String.Empty;
1471 Если shortToolTip
1473   Записывает в nativeToolTip значение MetaData.GetValueOrDefault(UhtNames.ShortToolTip)
1476 Если nativeToolTip.Length == 0
1478   Записывает в nativeToolTip значение MetaData.GetValueOrDefault(UhtNames.ToolTip)
1481 Если nativeToolTip.Length == 0
1486   Возвращает SourceName
1489 Иначе
1490   Возвращает nativeToolTip.TrimEnd().Replace("@see", "See:", StringComparison.Ordinal)
```

<a id="sym-19048"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1499 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 1499–1501

```
1500 Пустое тело функции.
```

<a id="sym-19049"></a>

## AppendOuterNames

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 1515 · method

```
AppendOuterNames(this StringBuilder builder, UhtType? outer)
```

AST · строки 1515–1550

```
1517 Если outer == null
1519   Возвращает builder
1522 Если outer is UhtClass
1524   Вызывает builder.Append('_')
1525   Вызывает builder.Append(outer.SourceName)
1527 Иначе
1527   Если outer is UhtScriptStruct
1530     Если outer.Outer is not UhtPackage
1532       Вызывает AppendOuterNames(builder, outer.Outer)
1534     Вызывает builder.Append('_')
1535     Вызывает builder.Append(outer.SourceName)
1537   Иначе
1537     Если outer is UhtPackage package
1539       Вызывает builder.Append('_')
1540       Вызывает builder.Append(package.Module.ShortName)
1543     Иначе
1544       Вызывает AppendOuterNames(builder, outer.Outer)
1545       Вызывает builder.Append('_')
1546       Вызывает builder.Append(outer.EngineName)
1549 Возвращает builder
```

<a id="sym-19050"></a>

## Rent

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 21 · method

```
Rent(int size)
```

AST · строки 21–25

```
23 Объявляет — T[] block = ArrayPool<T>.Shared.Rent(size);
24 Возвращает new UhtPoolBuffer<T>(block, size)
```

<a id="sym-19051"></a>

## Return

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 31 · method

```
Return(UhtPoolBuffer<T> buffer)
```

AST · строки 31–37

```
33 Если buffer.IsSet
35   Вызывает ArrayPool<T>.Shared.Return(buffer.GetBlock())
```

<a id="sym-19052"></a>

## UhtPoolBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 67 · method

```
UhtPoolBuffer(T[] block, int size)
```

Границы Ctags · строки 67–71

```
69 Записывает в _block значение block
70 Записывает в Memory значение new Memory<T>(block, 0, size)
```

<a id="sym-19053"></a>

## GetBlock

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 76 · method

```
GetBlock()
```

AST · строки 76–79

```
78 Возвращает _block ?? []
```

<a id="sym-19054"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 85 · method

```
Reset(int size)
```

AST · строки 85–88

```
87 Записывает в Memory значение new Memory<T>(GetBlock(), 0, size)
```

<a id="sym-19055"></a>

## UhtRentedPoolBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 106 · method

```
UhtRentedPoolBuffer(int size)
```

Границы Ctags · строки 106–109

```
108 Записывает в Buffer значение UhtPoolBuffers.Rent<T>(size)
```

<a id="sym-19056"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 114 · method

```
Dispose()
```

AST · строки 114–117

```
116 Вызывает UhtPoolBuffers.Return<T>(Buffer)
```

<a id="sym-19057"></a>

## RentPoolBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 130 · method

```
RentPoolBuffer(this StringBuilder builder)
```

AST · строки 130–136

```
132 Объявляет — int length = builder.Length;
133 Объявляет — UhtRentedPoolBuffer<char> buffer = new(length);
134 Вызывает builder.CopyTo(0, buffer.Buffer.Memory.Span, length)
135 Возвращает buffer
```

<a id="sym-19058"></a>

## RentPoolBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 145 · method

```
RentPoolBuffer(this StringBuilder builder, int startIndex, int length)
```

AST · строки 145–150

```
147 Объявляет — UhtRentedPoolBuffer<char> buffer = new(length);
148 Вызывает builder.CopyTo(startIndex, buffer.Buffer.Memory.Span, length)
149 Возвращает buffer
```

<a id="sym-19059"></a>

## UhtBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 211 · method

```
UhtBuffer(int size, int bucket, int bucketSize)
```

Границы Ctags · строки 211–216

```
213 Записывает в Block значение new char[bucketSize]
214 Записывает в Bucket значение bucket
215 Вызывает Reset(size)
```

<a id="sym-19060"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 222 · method

```
Reset(int size)
```

AST · строки 222–225

```
224 Записывает в Memory значение new Memory<char>(Block, 0, size)
```

<a id="sym-19061"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 232 · method

```
Borrow(int size)
```

AST · строки 232–253

```
234 Если size <= MinSize
236   Возвращает BorrowInternal(size, 0, MinSize)
239 Иначе
242   Объявляет — uint usize = (uint)size;
243   Операция — --usize
244   Обновляет usize операцией |= с usize >> 1
245   Обновляет usize операцией |= с usize >> 2
246   Обновляет usize операцией |= с usize >> 4
247   Обновляет usize операцией |= с usize >> 8
248   Обновляет usize операцией |= с usize >> 16
249   Операция — ++usize
250   Объявляет — int bucket = BitOperations.Log2(usize) - s_buckedAdjustment;
251   Возвращает BorrowInternal(size, bucket, (int)usize)
```

<a id="sym-19062"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 260 · method

```
Borrow(StringBuilder builder)
```

AST · строки 260–266

```
262 Объявляет — int length = builder.Length;
263 Объявляет — UhtBuffer buffer = Borrow(length);
264 Вызывает builder.CopyTo(0, buffer.Memory.Span, length)
265 Возвращает buffer
```

<a id="sym-19063"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 275 · method

```
Borrow(StringBuilder builder, int startIndex, int length)
```

AST · строки 275–280

```
277 Объявляет — UhtBuffer buffer = Borrow(length);
278 Вызывает builder.CopyTo(startIndex, buffer.Memory.Span, length)
279 Возвращает buffer
```

<a id="sym-19064"></a>

## Return

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 286 · method

```
Return(UhtBuffer buffer)
```

AST · строки 286–293

```
288 Под блокировкой — lock (s_lookAsideArray)
290   Записывает в buffer.NextBuffer значение s_lookAsideArray[buffer.Bucket]
291   Записывает в s_lookAsideArray[buffer.Bucket] значение buffer
```

<a id="sym-19065"></a>

## BorrowInternal

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 302 · method

```
BorrowInternal(int size, int bucket, int bucketSize)
```

AST · строки 302–315

```
304 Под блокировкой — lock (s_lookAsideArray)
306   Если s_lookAsideArray[bucket] != null
308     Объявляет — UhtBuffer buffer = s_lookAsideArray[bucket]!;
309     Записывает в s_lookAsideArray[bucket] значение buffer.NextBuffer
310     Вызывает buffer.Reset(size)
311     Возвращает buffer
314 Возвращает new UhtBuffer(size, bucket, bucketSize)
```

<a id="sym-19066"></a>

## UhtBorrowBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 334 · method

```
UhtBorrowBuffer(int size)
```

Границы Ctags · строки 334–337

```
336 Записывает в Buffer значение UhtBuffer.Borrow(size)
```

<a id="sym-19067"></a>

## UhtBorrowBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 343 · method

```
UhtBorrowBuffer(StringBuilder builder)
```

Границы Ctags · строки 343–346

```
345 Записывает в Buffer значение UhtBuffer.Borrow(builder)
```

<a id="sym-19068"></a>

## UhtBorrowBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 354 · method

```
UhtBorrowBuffer(StringBuilder builder, int startIndex, int length)
```

Границы Ctags · строки 354–357

```
356 Записывает в Buffer значение UhtBuffer.Borrow(builder, startIndex, length)
```

<a id="sym-19069"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 362 · method

```
Dispose()
```

AST · строки 362–365

```
364 Вызывает UhtBuffer.Return(Buffer)
```

<a id="sym-19070"></a>

## UhtByteBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 426 · method

```
UhtByteBuffer(int size, int bucket, int bucketSize)
```

Границы Ctags · строки 426–431

```
428 Записывает в Block значение new byte[bucketSize]
429 Записывает в Bucket значение bucket
430 Вызывает Reset(size)
```

<a id="sym-19071"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 437 · method

```
Reset(int size)
```

AST · строки 437–440

```
439 Записывает в Memory значение new Memory<byte>(Block, 0, size)
```

<a id="sym-19072"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 447 · method

```
Borrow(int size)
```

AST · строки 447–468

```
449 Если size <= MinSize
451   Возвращает BorrowInternal(size, 0, MinSize)
454 Иначе
457   Объявляет — uint usize = (uint)size;
458   Операция — --usize
459   Обновляет usize операцией |= с usize >> 1
460   Обновляет usize операцией |= с usize >> 2
461   Обновляет usize операцией |= с usize >> 4
462   Обновляет usize операцией |= с usize >> 8
463   Обновляет usize операцией |= с usize >> 16
464   Операция — ++usize
465   Объявляет — int bucket = BitOperations.Log2(usize) - s_buckedAdjustment;
466   Возвращает BorrowInternal(size, bucket, (int)usize)
```

<a id="sym-19073"></a>

## Return

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 474 · method

```
Return(UhtByteBuffer buffer)
```

AST · строки 474–481

```
476 Под блокировкой — lock (s_lookAsideArray)
478   Записывает в buffer.NextBuffer значение s_lookAsideArray[buffer.Bucket]
479   Записывает в s_lookAsideArray[buffer.Bucket] значение buffer
```

<a id="sym-19074"></a>

## BorrowInternal

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 490 · method

```
BorrowInternal(int size, int bucket, int bucketSize)
```

AST · строки 490–503

```
492 Под блокировкой — lock (s_lookAsideArray)
494   Если s_lookAsideArray[bucket] != null
496     Объявляет — UhtByteBuffer buffer = s_lookAsideArray[bucket]!;
497     Записывает в s_lookAsideArray[bucket] значение buffer.NextBuffer
498     Вызывает buffer.Reset(size)
499     Возвращает buffer
502 Возвращает new UhtByteBuffer(size, bucket, bucketSize)
```

<a id="sym-19075"></a>

## UhtBorrowByteBuffer

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 522 · method

```
UhtBorrowByteBuffer(int size)
```

Границы Ctags · строки 522–525

```
524 Записывает в Buffer значение UhtByteBuffer.Borrow(size)
```

<a id="sym-19076"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtBuffer.cs, строка 530 · method

```
Dispose()
```

AST · строки 530–533

```
532 Вызывает UhtByteBuffer.Return(Buffer)
```

<a id="sym-19077"></a>

## RedirectTypeIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 180 · method

```
RedirectTypeIdentifier(ref UhtToken token)
```

Комментарий исходника

```
<summary>
If the token references a remapped identifier, update the value in the token
</summary>
<param name="token">Token to be remapped</param>
```

<a id="sym-19078"></a>

## RedirectMetaDataKey

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 188 · method

```
RedirectMetaDataKey(string key, out string newKey)
```

Комментарий исходника

```
<summary>
Return the remapped key or the existing key
</summary>
<param name="key">Key to be remapped.</param>
<param name="newKey">Resulting key name</param>
<returns>True if the key has been remapped and has changed.</returns>
```

<a id="sym-19079"></a>

## IsValidUnits

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 195 · method

```
IsValidUnits(StringView units)
```

Комментарий исходника

```
<summary>
Test to see if the given units are valid.
</summary>
<param name="units">Units to test</param>
<returns>True if the units are valid, false if not</returns>
```

<a id="sym-19080"></a>

## IsStructWithTPrefix

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 202 · method

```
IsStructWithTPrefix(StringView name)
```

Комментарий исходника

```
<summary>
Test to see if the structure name should be using a "T" prefix.
</summary>
<param name="name">Name of the structure to test without any prefix.</param>
<returns>True if the structure should have a "T" prefix.</returns>
```

<a id="sym-19081"></a>

## FindDelegateParameterCount

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 209 · method

```
FindDelegateParameterCount(StringView delegateMacro)
```

Комментарий исходника

```
<summary>
Test to see if the given macro has a parameter count as part of the name.
</summary>
<param name="delegateMacro">Macro to test</param>
<returns>-1 if the macro does not contain a parameter count.  The number of parameters minus one.</returns>
```

<a id="sym-19082"></a>

## GetDelegateParameterCountString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 216 · method

```
GetDelegateParameterCountString(int index)
```

Комментарий исходника

```
<summary>
Get the parameter count string associated with the given index
</summary>
<param name="index">Index from a prior call to FindDelegateParameterCount or -1.</param>
<returns>Parameter count string or an empty string if Index is -1.</returns>
```

<a id="sym-19083"></a>

## IsExporterEnabled

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 223 · method

```
IsExporterEnabled(string name)
```

Комментарий исходника

```
<summary>
Test to see if the exporter is enabled
</summary>
<param name="name">Name of the exporter</param>
<returns>True if the exporter is enabled, false if not</returns>
```

<a id="sym-19084"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtConfig.cs, строка 230 · method

```
Write(IMemoryWriter writer)
```

Комментарий исходника

```
<summary>
Write the current configuration to the given writer.  This is used to check and see if
the configuration has changed forcing sources to be parsed.
</summary>
<param name="writer">Destination writer</param>
```

<a id="sym-19085"></a>

## UhtCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 37 · method

```
UhtCppIdentifier(string name)
```

Границы Ctags · строки 37–40

```
39 Записывает в Name значение name
```

<a id="sym-19086"></a>

## UhtCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 48 · method

```
UhtCppIdentifier(string? prefix, string name, string? suffix)
```

Границы Ctags · строки 48–53

```
50 Записывает в Prefix значение prefix
51 Записывает в Name значение name
52 Записывает в Suffix значение suffix
```

<a id="sym-19087"></a>

## UhtCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 62 · method

```
UhtCppIdentifier(string? ns, string? prefix, string name, string? suffix)
```

Границы Ctags · строки 62–68

```
64 Записывает в Namespace значение ns
65 Записывает в Prefix значение prefix
66 Записывает в Name значение name
67 Записывает в Suffix значение suffix
```

<a id="sym-19088"></a>

## UhtCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 75 · method

```
UhtCppIdentifier(string ns, UhtCppIdentifier id)
```

Границы Ctags · строки 75–81

```
77 Записывает в Namespace значение ns
78 Записывает в Prefix значение id.Prefix
79 Записывает в Name значение id.Name
80 Записывает в Suffix значение id.Suffix
```

<a id="sym-19089"></a>

## MakeStatics

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 87 · method

```
MakeStatics()
```

AST · строки 87–90

```
89 Возвращает new(UhtNames.Statics, this)
```

<a id="sym-19090"></a>

## AppendSuffix

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 97 · method

```
AppendSuffix(string suffix)
```

AST · строки 97–100

```
99 Возвращает new(Namespace, Prefix, Name, String.IsNullOrEmpty(Suffix) ? suffix : $"{Suffix}{suffix}")
```

<a id="sym-19091"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 103 · method

```
ToString(string? format, IFormatProvider? formatProvider)
```

AST · строки 103–103

```
103 Результат выражения — $"{this}"
```

<a id="sym-19092"></a>

## TryFormat

Source/Programs/Shared/EpicGames.UHT/Utils/UhtCppIdentifier.cs, строка 106 · method

```
TryFormat(Span<char> destination, out int charsWritten, ReadOnlySpan<char> format, IFormatProvider? provider)
```

AST · строки 106–120

```
108 Если String.IsNullOrEmpty(Namespace)
110   Возвращает destination.TryWrite($"{Prefix}{Name}{Suffix}", out charsWritten)
112 Иначе
112   Если Namespace.EndsWith("::", StringComparison.Ordinal)
114     Возвращает destination.TryWrite($"{Namespace}{Prefix}{Name}{Suffix}", out charsWritten)
117   Иначе
118     Возвращает destination.TryWrite($"{Namespace}::{Prefix}{Name}{Suffix}", out charsWritten)
```

<a id="sym-19093"></a>

## UhtException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 22 · method

```
UhtException()
```

Границы Ctags · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-19094"></a>

## UhtException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 30 · method

```
UhtException(string message)
```

Границы Ctags · строки 30–33

```
32 Записывает в UhtMessage значение UhtMessage.MakeMessage(UhtMessageType.Error, null, null, 1, message)
```

<a id="sym-19095"></a>

## UhtException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 41 · method

```
UhtException(IUhtMessageSite messageSite, string message, object? extraContext = null)
```

Границы Ctags · строки 41–48

```
43 Если extraContext != null
45   Записывает в message значение $"{message} while parsing {UhtMessage.FormatContext(extraContext)}"
47 Записывает в UhtMessage значение UhtMessage.MakeMessage(UhtMessageType.Error, messageSite.MessageSource, null, messageSite.GetLineNumber(), message)
```

<a id="sym-19096"></a>

## UhtException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 57 · method

```
UhtException(IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

Границы Ctags · строки 57–64

```
59 Если extraContext != null
61   Записывает в message значение $"{message} while parsing {UhtMessage.FormatContext(extraContext)}"
63 Записывает в UhtMessage значение UhtMessage.MakeMessage(UhtMessageType.Error, messageSite.MessageSource, null, messageSite.GetLineNumber(lineNumber), message)
```

<a id="sym-19097"></a>

## UhtTokenException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 84 · method

```
UhtTokenException(IUhtMessageSite messageSite, UhtToken got, object? expected, object? extraContext = null)
```

Границы Ctags · строки 84–90

```
86 Объявляет — string message = expected != null ? $"Found {UhtMessage.FormatContext(got)} when expecting {UhtMessage.FormatContext(expected)}{FormatExtraContext(extraContext)}" : $"Found {UhtMessage.FormatContext(got)}{FormatExtraContext(extraContext)}";
89 Записывает в UhtMessage значение UhtMessage.MakeMessage(UhtMessageType.Error, messageSite.MessageSource, null, got.InputLine, message)
```

<a id="sym-19098"></a>

## UhtIceException

Source/Programs/Shared/EpicGames.UHT/Utils/UhtException.cs, строка 120 · method

```
UhtIceException(string message)
```

Границы Ctags · строки 120–123

```
122 Записывает в UhtMessage значение UhtMessage.MakeMessage(UhtMessageType.Ice, null, null, 1, message)
```

<a id="sym-19099"></a>

## UhtExportTaskDelegate

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 16 · method

```
UhtExportTaskDelegate(IUhtExportFactory factory)
```

Явное объявление · строки 16–16

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-19100"></a>

## CreateTask

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 47 · method

```
CreateTask(UhtExportTaskDelegate action)
```

Комментарий исходника

```
<summary>
Create a task
</summary>
<param name="action">Action to be invoked to generate the output(s)</param>
<returns>Task object or Task.CompletedTask if the task was immediately executed.</returns>
```

<a id="sym-19101"></a>

## CommitOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 56 · method

```
CommitOutput(string filePath, StringBuilder builder)
```

Комментарий исходника

```
<summary>
Commit the contents of the string builder as the output.
If you have a string builder, use this method so that a
temporary buffer can be used.
</summary>
<param name="filePath">Destination file path</param>
<param name="builder">Source for the content</param>
```

<a id="sym-19102"></a>

## CommitOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 63 · method

```
CommitOutput(string filePath, StringView output)
```

Комментарий исходника

```
<summary>
Commit the value of the string as the output
</summary>
<param name="filePath">Destination file path</param>
<param name="output">Output to commit</param>
```

<a id="sym-19103"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 71 · method

```
MakePath(UhtHeaderFile headerFile, string suffix)
```

Комментарий исходника

```
<summary>
Make a path for an output based on the header file name.
</summary>
<param name="headerFile">Header file being exported.</param>
<param name="suffix">Suffix to be added to the file name.</param>
<returns>Output file path</returns>
```

<a id="sym-19104"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 79 · method

```
MakePath(UhtModule moduleObj, string suffix)
```

Комментарий исходника

```
<summary>
Make a path for an output based on the module name.
</summary>
<param name="moduleObj">Module being exported</param>
<param name="suffix">Suffix to be added to the file name.</param>
<returns>Output file path</returns>
```

<a id="sym-19105"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 87 · method

```
MakePath(string fileName, string extension)
```

Комментарий исходника

```
<summary>
Make a path for the given file name and extension.  This is only valid for plugins.
</summary>
<param name="fileName">Name of the file</param>
<param name="extension">Extension to add to the file</param>
<returns>Output file path</returns>
```

<a id="sym-19106"></a>

## AddExternalDependency

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 93 · method

```
AddExternalDependency(string filePath)
```

Комментарий исходника

```
<summary>
Add an external dependency to the given file path
</summary>
<param name="filePath">External dependency to add</param>
```

<a id="sym-19107"></a>

## GetModuleShortestIncludePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 101 · method

```
GetModuleShortestIncludePath(UhtModule moduleObj, string filePath)
```

Комментарий исходника

```
<summary>
Return the shortest relative include path
</summary>
<param name="moduleObj">Module in question</param>
<param name="filePath">File path</param>
<returns>Shortest include path relative to the given file path</returns>
```

<a id="sym-19108"></a>

## GetPluginShortestIncludePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtExport.cs, строка 108 · method

```
GetPluginShortestIncludePath(string filePath)
```

Комментарий исходника

```
<summary>
Return the shortest relative include path
</summary>
<param name="filePath">File path</param>
<returns>Shortest include path relative to the given file path</returns>
```

<a id="sym-19109"></a>

## ToBool

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 26 · method

```
ToBool(StringView value)
```

AST · строки 26–51

```
28 Объявляет — ReadOnlySpan<char> span = value.Span;
29 Если span.Length == 0
31   Возвращает false
33 Иначе
33   Если span.Equals("true", StringComparison.OrdinalIgnoreCase) || span.Equals("yes", StringComparison.OrdinalIgnoreCase) || span.Equals("on", StringComparison.OrdinalIgnoreCase)
38     Возвращает true
40   Иначе
40     Если span.Equals("false", StringComparison.OrdinalIgnoreCase) || span.Equals("no", StringComparison.OrdinalIgnoreCase) || span.Equals("off", StringComparison.OrdinalIgnoreCase)
45       Возвращает false
48     Иначе
49       Возвращает Int32.TryParse(span, out int intValue) && intValue != 0
```

<a id="sym-19110"></a>

## ToBool

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 58 · method

```
ToBool(string? value)
```

AST · строки 58–80

```
60 Если String.IsNullOrEmpty(value)
62   Возвращает false
64 Иначе
64   Если String.Equals(value, "true", StringComparison.OrdinalIgnoreCase) || String.Equals(value, "yes", StringComparison.OrdinalIgnoreCase) || String.Equals(value, "on", StringComparison.OrdinalIgnoreCase)
68     Возвращает true
70   Иначе
70     Если String.Equals(value, "false", StringComparison.OrdinalIgnoreCase) || String.Equals(value, "no", StringComparison.OrdinalIgnoreCase) || String.Equals(value, "off", StringComparison.OrdinalIgnoreCase)
74       Возвращает false
77     Иначе
78       Возвращает Int32.TryParse(value, out int intValue) && intValue != 0
```

<a id="sym-19111"></a>

## IsDigit

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 87 · method

```
IsDigit(char c)
```

AST · строки 87–90

```
89 Возвращает c >= '0' && c <= '9'
```

<a id="sym-19112"></a>

## IsAlpha

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 97 · method

```
IsAlpha(char c)
```

AST · строки 97–100

```
99 Возвращает (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z')
```

<a id="sym-19113"></a>

## IsAlnum

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 107 · method

```
IsAlnum(char c)
```

AST · строки 107–110

```
109 Возвращает IsDigit(c) || IsAlpha(c)
```

<a id="sym-19114"></a>

## IsHexAlphaDigit

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 117 · method

```
IsHexAlphaDigit(char c)
```

AST · строки 117–120

```
119 Возвращает (c >= 'A' && c <= 'F') || (c >= 'a' && c <= 'f')
```

<a id="sym-19115"></a>

## IsHexDigit

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 127 · method

```
IsHexDigit(char c)
```

AST · строки 127–130

```
129 Возвращает IsDigit(c) || IsHexAlphaDigit(c)
```

<a id="sym-19116"></a>

## IsWhitespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 137 · method

```
IsWhitespace(char c)
```

AST · строки 137–140

```
139 Возвращает Char.IsWhiteSpace(c)
```

<a id="sym-19117"></a>

## IsSign

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 147 · method

```
IsSign(char c)
```

AST · строки 147–150

```
149 Возвращает c == '+' || c == '-'
```

<a id="sym-19118"></a>

## IsHexMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 157 · method

```
IsHexMarker(char c)
```

AST · строки 157–160

```
159 Возвращает c == 'x' || c == 'X'
```

<a id="sym-19119"></a>

## IsFloatMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 167 · method

```
IsFloatMarker(char c)
```

AST · строки 167–170

```
169 Возвращает c == 'f' || c == 'F'
```

<a id="sym-19120"></a>

## IsExponentMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 177 · method

```
IsExponentMarker(char c)
```

AST · строки 177–180

```
179 Возвращает c == 'e' || c == 'E'
```

<a id="sym-19121"></a>

## IsUnsignedMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 187 · method

```
IsUnsignedMarker(char c)
```

AST · строки 187–190

```
189 Возвращает c == 'u' || c == 'U'
```

<a id="sym-19122"></a>

## IsLongMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 197 · method

```
IsLongMarker(char c)
```

AST · строки 197–200

```
199 Возвращает c == 'l' || c == 'L'
```

<a id="sym-19123"></a>

## IsNumeric

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 207 · method

```
IsNumeric(ReadOnlySpan<char> span)
```

AST · строки 207–234

```
209 Объявляет — int index = 0;
210 Объявляет — char c = span[index];
211 Если c == '-' || c == '+'
213   Операция — ++index
216 Объявляет — bool hasDot = false;
217 Цикл — for (; index < span.Length; ++index)
219   Записывает в c значение span[index]
220   Если c == '.'
222     Если hasDot
224       Возвращает false
226     Записывает в hasDot значение true
228   Иначе
228     Если !IsDigit(c)
230       Возвращает false
233 Возвращает true
```

<a id="sym-19124"></a>

## IsLinebreak

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 241 · method

```
IsLinebreak(char c)
```

AST · строки 241–244

```
243 Возвращает (c >= 0x0a && c <= 0x0d) || c == 0x85 || c == 0x2028 || c == 0x2029
```

<a id="sym-19125"></a>

## UnescapeText

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 251 · method

```
UnescapeText(string text)
```

AST · строки 251–303

```
253 Объявляет — StringBuilder result = new();
254 Цикл — for (int idx = 0; idx < text.Length; idx++)
256   Если text[idx] == '\\' && idx + 1 < text.Length
258     Выбор ветви — switch (text[++idx])
259       Операция — { case 't': result.Append('\t'); break; case 'r': result.Append('\r'); break; case 'n': result.Append('\n'); break; case '\'': result.Append('\''); break; case '\"': result.Append('\"'); break; case 'u': bool parsed = false; if (idx + 4 < text.Length) { if (Int32.TryParse(text.Substring(idx + 1, 4), System.Globalization.NumberStyles.HexNumber, null, out int value)) { parsed = true; result.Append((char)value); idx += 4; } } if (!parsed) { result.Append('\\'); result.Append('u'); } break; default: result.Append(text[idx]); break; }
298   Иначе
299     Вызывает result.Append(text[idx])
302 Возвращает result.ToString()
```

<a id="sym-19126"></a>

## TabsToSpaces

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 312 · method

```
TabsToSpaces(ReadOnlyMemory<char> input, int tabSpacing, bool emulateCrBug)
```

AST · строки 312–324

```
315 Объявляет — int tabIndex = input.Span.IndexOf('\t');
316 Если tabIndex == -1
318   Возвращает input
320 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
321 Объявляет — StringBuilder builder = borrower.StringBuilder;
322 Вызывает TabsToSpaces(input.Span, tabSpacing, emulateCrBug, tabIndex, builder)
323 Возвращает builder.ToString().AsMemory()
```

<a id="sym-19127"></a>

## TabsToSpaces

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFCString.cs, строка 334 · method

```
TabsToSpaces(ReadOnlySpan<char> span, int tabSpacing, bool emulateCrBug, int tabIndex, StringBuilder builder)
```

AST · строки 334–373

```
337 Объявляет — int crPos = span[..tabIndex].LastIndexOf('\n') + 1;
339 Объявляет — int committed = 0;
340 Тело цикла — do
343   Вызывает builder.Append(span[..tabIndex])
344   Записывает в span значение span[(tabIndex + 1)..]
345   Обновляет committed операцией += с tabIndex
348   Объявляет — int adjustedCrPos = crPos;
349   Если emulateCrBug && adjustedCrPos > 0
351     Операция — --adjustedCrPos
353   Объявляет — int spacesToInsert = tabSpacing - (committed - adjustedCrPos) % tabSpacing;
354   Вызывает builder.AppendSpaces(spacesToInsert)
355   Обновляет committed операцией += с spacesToInsert
358   Цикл — for (tabIndex = 0; tabIndex < span.Length; ++tabIndex)
360     Если span[tabIndex] == '\n'
362       Записывает в crPos значение committed + tabIndex + 1
364     Иначе
364       Если span[tabIndex] == '\t'
366         Выходит из ближайшего цикла или switch — break;
340 Условие продолжения — tabIndex < span.Length
372 Вызывает builder.Append(span)
```

<a id="sym-19128"></a>

## GetFullFilePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 21 · method

```
GetFullFilePath(string filePath)
```

Комментарий исходника

```
<summary>
Return the full file path for a partial path
</summary>
<param name="filePath">The partial file path</param>
<returns>The full file path</returns>
```

<a id="sym-19129"></a>

## ReadSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 29 · method

```
ReadSource(string filePath, out UhtSourceFragment fragment)
```

Комментарий исходника

```
<summary>
Read the given source file
</summary>
<param name="filePath">File path</param>
<param name="fragment">Read fragment information</param>
<returns>True if the file was read</returns>
```

<a id="sym-19130"></a>

## ReadOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 37 · method

```
ReadOutput(string filePath, out UhtPoolBuffer<char> output)
```

Комментарий исходника

```
<summary>
Read the given source file
</summary>
<param name="filePath">File path</param>
<param name="output">Read output</param>
<returns>True if the file was read</returns>
```

<a id="sym-19131"></a>

## WriteOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 45 · method

```
WriteOutput(string filePath, ReadOnlySpan<char> contents)
```

Комментарий исходника

```
<summary>
Write the given contents to the file
</summary>
<param name="filePath">Path to write to</param>
<param name="contents">Contents to write</param>
<returns>True if the source was written</returns>
```

<a id="sym-19132"></a>

## RenameOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 53 · method

```
RenameOutput(string oldFilePath, string newFilePath)
```

Комментарий исходника

```
<summary>
Rename the given file
</summary>
<param name="oldFilePath">Old file path name</param>
<param name="newFilePath">New file path name</param>
<returns>True if the file was renamed</returns>
```

<a id="sym-19133"></a>

## UhtStdFileManager

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 64 · method

```
UhtStdFileManager()
```

Границы Ctags · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-19134"></a>

## GetFullFilePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 69 · method

```
GetFullFilePath(string filePath)
```

AST · строки 69–72

```
71 Возвращает filePath
```

<a id="sym-19135"></a>

## ReadSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 75 · method

```
ReadSource(string filePath, out UhtSourceFragment fragment)
```

AST · строки 75–84

```
77 Если ReadFile(filePath, out StringView data)
79   Записывает в fragment значение new UhtSourceFragment { SourceFile = null, FilePath = filePath, LineNumber = 0, Data = data }
80   Возвращает true
82 Записывает в fragment значение new UhtSourceFragment { SourceFile = null, FilePath = String.Empty, LineNumber = 0, Data = new StringView() }
83 Возвращает false
```

<a id="sym-19136"></a>

## ReadOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 87 · method

```
ReadOutput(string filePath, out UhtPoolBuffer<char> output)
```

AST · строки 87–117

```
90 Если !File.Exists(filePath)
92   Записывает в output значение default
93   Возвращает false
96 Защищённый блок — try
98   Объявляет — using FileStream fs = new(filePath, FileMode.Open, FileAccess.Read, FileShare.Read, 1, FileOptions.SequentialScan);
99   Объявляет — using UhtRentedPoolBuffer<byte> byteBuffer = new((int)fs.Length);
100   Объявляет — Span<byte> byteSpan = byteBuffer.Buffer.Memory.Span;
101   Объявляет — int readLength = fs.Read(byteSpan);
102   Записывает в byteSpan значение byteSpan[..readLength]
104   Объявляет — Encoding encoding = FileUtils.GetEncoding(byteSpan, out int skipBytes);
105   Записывает в byteSpan значение byteSpan[skipBytes..]
107   Объявляет — int charCount = encoding.GetCharCount(byteBuffer.Buffer.Memory.Span);
108   Записывает в output значение UhtPoolBuffers.Rent<char>(charCount)
109   Вызывает encoding.GetChars(byteBuffer.Buffer.Memory.Span, output.Memory.Span)
110   Возвращает true
112   Обработчик исключения — catch (IOException)
114     Записывает в output значение default
115     Возвращает false
```

<a id="sym-19137"></a>

## WriteOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 120 · method

```
WriteOutput(string filePath, ReadOnlySpan<char> contents)
```

AST · строки 120–137

```
122 Защищённый блок — try
124   Объявляет — string? fileDirectory = Path.GetDirectoryName(filePath);
125   Если !String.IsNullOrEmpty(fileDirectory)
127     Вызывает Directory.CreateDirectory(fileDirectory)
129   Объявляет — using StreamWriter writer = new(filePath, false, new UTF8Encoding(false, true), 16 * 1024);
130   Вызывает writer.Write(contents)
131   Возвращает true
133   Обработчик исключения — catch (Exception)
135     Возвращает false
```

<a id="sym-19138"></a>

## RenameOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 140 · method

```
RenameOutput(string oldFilePath, string newFilePath)
```

AST · строки 140–151

```
142 Защищённый блок — try
144   Вызывает File.Move(oldFilePath, newFilePath, true)
145   Возвращает true
147   Обработчик исключения — catch (Exception)
149     Возвращает false
```

<a id="sym-19139"></a>

## ReadFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtFileManager.cs, строка 159 · method

```
ReadFile(string filePath, out StringView contents)
```

AST · строки 159–190

```
162 Если !File.Exists(filePath)
164   Записывает в contents значение new StringView()
165   Возвращает false
168 Защищённый блок — try
170   Объявляет — using FileStream fs = new(filePath, FileMode.Open, FileAccess.Read, FileShare.Read, 1, FileOptions.SequentialScan);
171   Объявляет — using UhtRentedPoolBuffer<byte> byteBuffer = new((int)fs.Length);
172   Объявляет — Span<byte> byteSpan = byteBuffer.Buffer.Memory.Span;
173   Объявляет — int readLength = fs.Read(byteSpan);
174   Записывает в byteSpan значение byteSpan[..readLength]
176   Объявляет — Encoding encoding = FileUtils.GetEncoding(byteSpan, out int skipBytes);
177   Записывает в byteSpan значение byteSpan[skipBytes..]
179   Объявляет — int charCount = encoding.GetCharCount(byteSpan);
180   Объявляет — char[] initialBuffer = new char[charCount];
181   Вызывает encoding.GetChars(byteSpan, initialBuffer)
182   Записывает в contents значение new StringView(new ReadOnlyMemory<char>(initialBuffer, 0, charCount))
183   Возвращает true
185   Обработчик исключения — catch (IOException)
187     Записывает в contents значение new StringView()
188     Возвращает false
```

<a id="sym-19140"></a>

## UhtInputFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 57 · method

```
UhtInputFile(IMemoryReader reader)
```

Границы Ctags · строки 57–64

```
59 Записывает в FileName значение reader.ReadString()!
60 Записывает в LastWriteTimeUtc значение reader.ReadInt64()
61 Записывает в UncompressedSize значение reader.ReadInt32()
62 Записывает в CacheStart значение reader.ReadInt64()
63 Записывает в CacheEnd значение reader.ReadInt64()
```

<a id="sym-19141"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 70 · method

```
Write(IMemoryWriter writer)
```

AST · строки 70–77

```
72 Вызывает writer.WriteString(FileName)
73 Вызывает writer.WriteInt64(LastWriteTimeUtc)
74 Вызывает writer.WriteInt32(UncompressedSize)
75 Вызывает writer.WriteInt64(CacheStart)
76 Вызывает writer.WriteInt64(CacheEnd)
```

<a id="sym-19142"></a>

## UhtInputCacheReader

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 101 · method

```
UhtInputCacheReader(UhtHeaderFile header, UhtInputCacheEntry entry)
```

Границы Ctags · строки 101–115

```
103 Записывает в Header значение header
104 Записывает в _uncompressed значение ArrayPool<byte>.Shared.Rent(entry.UncompressedSize)
105 Объявляет — Span<byte> uncompressedSpan = _uncompressed.AsSpan()[..entry.UncompressedSize];
106 Если !BrotliDecoder.TryDecompress(entry.CompressedData.Span, uncompressedSpan, out int bytesWritten)
108   Выбрасывает исключение — throw new UhtException($"Error uncompressing input cache buffer for file '{Header.FilePath}'");
110 Если bytesWritten != entry.UncompressedSize
112   Выбрасывает исключение — throw new UhtException($"Input cache buffer uncompressed size mismatch for file '{Header.FilePath}'");
114 Записывает в _reader значение new(_uncompressed.AsMemory()[..entry.UncompressedSize])
```

<a id="sym-19143"></a>

## ReadBoolean

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 121 · method

```
ReadBoolean()
```

AST · строки 121–124

```
123 Возвращает _reader.ReadBoolean()
```

<a id="sym-19144"></a>

## ReadInt8

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 130 · method

```
ReadInt8()
```

AST · строки 130–133

```
132 Возвращает _reader.ReadInt8()
```

<a id="sym-19145"></a>

## ReadInt16

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 139 · method

```
ReadInt16()
```

AST · строки 139–142

```
141 Возвращает _reader.ReadInt16()
```

<a id="sym-19146"></a>

## ReadInt32

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 148 · method

```
ReadInt32()
```

AST · строки 148–151

```
150 Возвращает _reader.ReadInt32()
```

<a id="sym-19147"></a>

## ReadInt64

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 157 · method

```
ReadInt64()
```

AST · строки 157–160

```
159 Возвращает _reader.ReadInt64()
```

<a id="sym-19148"></a>

## ReadUInt8

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 166 · method

```
ReadUInt8()
```

AST · строки 166–169

```
168 Возвращает _reader.ReadUInt8()
```

<a id="sym-19149"></a>

## ReadUInt16

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 175 · method

```
ReadUInt16()
```

AST · строки 175–178

```
177 Возвращает _reader.ReadUInt16()
```

<a id="sym-19150"></a>

## ReadUInt32

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 184 · method

```
ReadUInt32()
```

AST · строки 184–187

```
186 Возвращает _reader.ReadUInt32()
```

<a id="sym-19151"></a>

## ReadUInt64

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 193 · method

```
ReadUInt64()
```

AST · строки 193–196

```
195 Возвращает _reader.ReadUInt64()
```

<a id="sym-19152"></a>

## ReadString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 202 · method

```
ReadString()
```

AST · строки 202–205

```
204 Возвращает _reader.ReadString()
```

<a id="sym-19153"></a>

## ReadOptionalString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 211 · method

```
ReadOptionalString()
```

AST · строки 211–214

```
213 Возвращает _reader.ReadBoolean() ? _reader.ReadString() : null
```

<a id="sym-19154"></a>

## ReadVariableLengthBytes

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 220 · method

```
ReadVariableLengthBytes()
```

AST · строки 220–223

```
222 Возвращает _reader.ReadVariableLengthBytes()
```

<a id="sym-19155"></a>

## ReadFixedLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 230 · method

```
ReadFixedLengthArray(int length, Func<UhtInputCacheReader, T> readItem)
```

AST · строки 230–243

```
232 Если length == 0
234   Возвращает []
237 Объявляет — T[] array = new T[length];
238 Цикл — for (int idx = 0; idx < length; idx++)
240   Записывает в array[idx] значение readItem(this)
242 Возвращает array
```

<a id="sym-19156"></a>

## ReadVariableLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 250 · method

```
ReadVariableLengthArray(Func<UhtInputCacheReader, T> readItem)
```

AST · строки 250–254

```
252 Объявляет — int length = _reader.ReadInt32();
253 Возвращает ReadFixedLengthArray(length, readItem)
```

<a id="sym-19157"></a>

## ReadOptionalVariableLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 261 · method

```
ReadOptionalVariableLengthArray(Func<UhtInputCacheReader, T> readItem)
```

AST · строки 261–269

```
263 Объявляет — int length = _reader.ReadInt32();
264 Если length == -1
266   Возвращает []
268 Возвращает ReadFixedLengthArray(length, readItem)
```

<a id="sym-19158"></a>

## ReadList

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 278 · method

```
ReadList(int length, Func<UhtInputCacheReader, T> readItem)
```

AST · строки 278–288

```
280 Объявляет — List<T> list = [];
281 Вызывает list.EnsureCapacity(list.Count + length)
283 Цикл — for (int idx = 0; idx < length; idx++)
285   Вызывает list.Add(readItem(this))
287 Возвращает list
```

<a id="sym-19159"></a>

## ReadList

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 296 · method

```
ReadList(Func<UhtInputCacheReader, T> readItem)
```

AST · строки 296–300

```
298 Объявляет — int length = (int)_reader.ReadInt32();
299 Возвращает ReadList(length, readItem)
```

<a id="sym-19160"></a>

## ReadOptionalList

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 308 · method

```
ReadOptionalList(Func<UhtInputCacheReader, T> readItem)
```

AST · строки 308–316

```
310 Объявляет — int length = (int)_reader.ReadInt32();
311 Если length == -1
313   Возвращает null
315 Возвращает ReadList(length, readItem)
```

<a id="sym-19161"></a>

## ReadTokenArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 333 · method

```
ReadTokenArray()
```

AST · строки 333–336

```
335 Возвращает ReadVariableLengthArray((writer) => new UhtToken(writer))
```

<a id="sym-19162"></a>

## ReadOptionalTokenArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 342 · method

```
ReadOptionalTokenArray()
```

AST · строки 342–345

```
344 Возвращает ReadOptionalVariableLengthArray((writer) => new UhtToken(writer))
```

<a id="sym-19163"></a>

## ReadTokenList

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 351 · method

```
ReadTokenList()
```

AST · строки 351–354

```
353 Возвращает ReadList((writer) => new UhtToken(writer))
```

<a id="sym-19164"></a>

## ReadOptionalTokenList

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 360 · method

```
ReadOptionalTokenList()
```

AST · строки 360–363

```
362 Возвращает ReadOptionalList((writer) => new UhtToken(writer))
```

<a id="sym-19165"></a>

## CheckMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 369 · method

```
CheckMarker(UhtInputCacheMarker marker)
```

AST · строки 369–376

```
371 Объявляет — UhtInputCacheMarker value = (UhtInputCacheMarker)_reader.ReadInt32();
372 Если value != marker
374   Выбрасывает исключение — throw new UhtException($"Input cache definition marker missing: Expected = {(int)marker}, Got = {(int)value}");
```

<a id="sym-19166"></a>

## ReadHeader

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 381 · method

```
ReadHeader()
```

AST · строки 381–391

```
383 Вызывает Header.Read(this)
385 Объявляет — int count = _reader.ReadInt32();
386 Цикл — for (int index = 0; index < count; index++)
388   Объявляет — UhtType type = ReadType()!;
389   Вызывает Header.AddChild(type)
```

<a id="sym-19167"></a>

## ReadNamespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 396 · method

```
ReadNamespace()
```

AST · строки 396–416

```
398 Объявляет — int index = _reader.ReadInt32();
399 Если index == -1
401   Возвращает Header.Session.GlobalNamespace
403 Если index < -1 || index > _namespaces.Count
405   Выбрасывает исключение — throw new UhtException("Unexpected index into namespace array");
407 Если index < _namespaces.Count
409   Возвращает _namespaces[index]
412 Объявляет — string fullName = _reader.ReadString();
413 Объявляет — UhtNamespace namespaceObj = Header.Session.GetNamespace(fullName);
414 Вызывает _namespaces.Add(namespaceObj)
415 Возвращает namespaceObj
```

<a id="sym-19168"></a>

## ReadPackage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 421 · method

```
ReadPackage()
```

AST · строки 421–442

```
423 Объявляет — int index = _reader.ReadInt32();
424 Если index == -1
426   Возвращает Header.Module.ScriptPackage
428 Если index < -1 || index > _packages.Count
430   Выбрасывает исключение — throw new UhtException("Unexpected index into package array");
432 Если index < _packages.Count
434   Возвращает _packages[index]
437 Объявляет — string packageName = _reader.ReadString();
438 Объявляет — EPackageFlags flags = (EPackageFlags)_reader.ReadUInt64();
439 Объявляет — UhtPackage package = Header.Module.CreatePackage(packageName, flags);
440 Вызывает _packages.Add(package)
441 Возвращает package
```

<a id="sym-19169"></a>

## ReadType

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 448 · method

```
ReadType()
```

AST · строки 448–498

```
450 Объявляет — int typeIndex = _reader.ReadInt32();
451 Если typeIndex == -1
453   Возвращает null
455 Если typeIndex < -1 || typeIndex > _objects.Count
457   Выбрасывает исключение — throw new UhtException("Unexpected index into object array");
459 Если typeIndex < _objects.Count
461   Возвращает _objects[typeIndex]
465 Объявляет — ConstructorInfo constructor = ReadTypeConstructor();
468 Объявляет — UhtType? outer = _reader.ReadBoolean() ? ReadPackage() : ReadType();
469 Если outer == null
471   Выбрасывает исключение — throw new UhtException("Unexpected to have read an outer type");
475 Объявляет — UhtType type = (UhtType)constructor.Invoke([this, outer]);
476 Если typeIndex >= _objects.Count || _objects[typeIndex] != type
478   Выбрасывает исключение — throw new UhtException("Unexpected entry in the object array");
480 Вызывает CheckMarker(UhtInputCacheMarker.EndOfTypeBase)
483 Если type is not UhtProperty
485   Объявляет — int count = _reader.ReadInt32();
486   Цикл — for (int childIndex = 0; childIndex < count; childIndex++)
488     Объявляет — UhtType child = ReadType()!;
489     Если child.Outer != type
491       Выбрасывает исключение — throw new UhtException("Mismatch in deserialized outer");
493     Вызывает type.AddChild(child)
496 Вызывает CheckMarker(UhtInputCacheMarker.EndOfType)
497 Возвращает type
```

<a id="sym-19170"></a>

## AddType

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 506 · method

```
AddType(UhtType type)
```

AST · строки 506–509

```
508 Вызывает _objects.Add(type)
```

<a id="sym-19171"></a>

## ReadTypeConstructor

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 511 · method

```
ReadTypeConstructor()
```

AST · строки 511–537

```
513 Объявляет — int index = _reader.ReadInt32();
514 Если index < 0 || index > _types.Count
516   Выбрасывает исключение — throw new UhtException("Unexpected index into types array");
518 Если index < _types.Count
520   Возвращает _types[index]
523 Объявляет — string typeName = _reader.ReadString();
524 Объявляет — Type? type = Type.GetType(typeName);
525 Если type == null
527   Выбрасывает исключение — throw new UhtException($"Unable to find type {type}");
530 Объявляет — ConstructorInfo? constructor = type.GetConstructor([typeof(UhtInputCacheReader), typeof(UhtType)]);
531 Если constructor == null
533   Выбрасывает исключение — throw new UhtException($"Unable to find constructor for type {type}");
535 Вызывает _types.Add(constructor)
536 Возвращает constructor
```

<a id="sym-19172"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 542 · method

```
Dispose()
```

AST · строки 542–545

```
544 Вызывает ArrayPool<byte>.Shared.Return(_uncompressed)
```

<a id="sym-19173"></a>

## UhtInputCacheWriter

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 567 · method

```
UhtInputCacheWriter(UhtHeaderFile header)
```

Границы Ctags · строки 567–571

```
569 Записывает в Header значение header
570 Записывает в _writer значение new ChunkedMemoryWriter(128 * 1024, 128 * 1024)
```

<a id="sym-19174"></a>

## WriteBoolean

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 577 · method

```
WriteBoolean(bool value)
```

AST · строки 577–580

```
579 Вызывает _writer.WriteBoolean(value)
```

<a id="sym-19175"></a>

## WriteInt8

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 586 · method

```
WriteInt8(sbyte value)
```

AST · строки 586–589

```
588 Вызывает _writer.WriteInt8(value)
```

<a id="sym-19176"></a>

## WriteInt16

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 595 · method

```
WriteInt16(short value)
```

AST · строки 595–598

```
597 Вызывает _writer.WriteInt16(value)
```

<a id="sym-19177"></a>

## WriteInt32

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 604 · method

```
WriteInt32(int value)
```

AST · строки 604–607

```
606 Вызывает _writer.WriteInt32(value)
```

<a id="sym-19178"></a>

## WriteInt64

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 613 · method

```
WriteInt64(long value)
```

AST · строки 613–616

```
615 Вызывает _writer.WriteInt64(value)
```

<a id="sym-19179"></a>

## WriteUInt8

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 622 · method

```
WriteUInt8(byte value)
```

AST · строки 622–625

```
624 Вызывает _writer.WriteUInt8(value)
```

<a id="sym-19180"></a>

## WriteUInt16

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 631 · method

```
WriteUInt16(ushort value)
```

AST · строки 631–634

```
633 Вызывает _writer.WriteUInt16(value)
```

<a id="sym-19181"></a>

## WriteUInt32

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 640 · method

```
WriteUInt32(ushort value)
```

AST · строки 640–643

```
642 Вызывает _writer.WriteUInt32(value)
```

<a id="sym-19182"></a>

## WriteUInt64

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 649 · method

```
WriteUInt64(ulong value)
```

AST · строки 649–652

```
651 Вызывает _writer.WriteUInt64(value)
```

<a id="sym-19183"></a>

## WriteString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 658 · method

```
WriteString(string value)
```

AST · строки 658–661

```
660 Вызывает _writer.WriteString(value)
```

<a id="sym-19184"></a>

## WriteOptionalString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 667 · method

```
WriteOptionalString(string? value)
```

AST · строки 667–678

```
669 Если value == null
671   Вызывает _writer.WriteBoolean(false)
674 Иначе
675   Вызывает _writer.WriteBoolean(true)
676   Вызывает _writer.WriteString(value)
```

<a id="sym-19185"></a>

## WriteString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 684 · method

```
WriteString(ReadOnlySpan<char> value)
```

AST · строки 684–695

```
686 Объявляет — Encoding encoding = Encoding.UTF8;
687 Объявляет — int stringBytes = encoding.GetByteCount(value);
688 Объявляет — int lengthBytes = VarInt.MeasureUnsigned(stringBytes);
690 Объявляет — Span<byte> span = _writer.GetSpan(lengthBytes + stringBytes);
691 Вызывает VarInt.WriteUnsigned(span, stringBytes)
692 Вызывает encoding.GetBytes(value, span[lengthBytes..])
694 Вызывает _writer.Advance(lengthBytes + stringBytes)
```

<a id="sym-19186"></a>

## WriteVariableLengthBytes

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 701 · method

```
WriteVariableLengthBytes(ReadOnlySpan<byte> data)
```

AST · строки 701–704

```
703 Вызывает _writer.WriteVariableLengthBytes(data)
```

<a id="sym-19187"></a>

## WriteFixedLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 711 · method

```
WriteFixedLengthArray(IReadOnlyList<T> list, Action<UhtInputCacheWriter, T> writeItem)
```

AST · строки 711–717

```
713 Цикл — for (int idx = 0; idx < list.Count; idx++)
715   Вызывает writeItem(this, list[idx])
```

<a id="sym-19188"></a>

## WriteFixedLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 724 · method

```
WriteFixedLengthArray(ReadOnlySpan<T> list, Action<UhtInputCacheWriter, T> writeItem)
```

AST · строки 724–730

```
726 Цикл — for (int idx = 0; idx < list.Length; idx++)
728   Вызывает writeItem(this, list[idx])
```

<a id="sym-19189"></a>

## WriteVariableLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 738 · method

```
WriteVariableLengthArray(IReadOnlyList<T> list, Action<UhtInputCacheWriter, T> writeItem)
```

AST · строки 738–742

```
740 Вызывает _writer.WriteInt32(list.Count)
741 Вызывает WriteFixedLengthArray<T>(list, writeItem)
```

<a id="sym-19190"></a>

## WriteVariableLengthArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 750 · method

```
WriteVariableLengthArray(ReadOnlySpan<T> list, Action<UhtInputCacheWriter, T> writeItem)
```

AST · строки 750–754

```
752 Вызывает _writer.WriteInt32(list.Length)
753 Вызывает WriteFixedLengthArray<T>(list, writeItem)
```

<a id="sym-19191"></a>

## WriteVariableLengthTokenArray

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 777 · method

```
WriteVariableLengthTokenArray(ReadOnlySpan<UhtToken> tokens)
```

AST · строки 777–780

```
779 Вызывает WriteVariableLengthArray(tokens, (writer, token) => token.Write(writer))
```

<a id="sym-19192"></a>

## WriteMarker

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 819 · method

```
WriteMarker(UhtInputCacheMarker marker)
```

AST · строки 819–822

```
821 Вызывает _writer.WriteInt32((int)marker)
```

<a id="sym-19193"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 828 · method

```
WriteHeader(DateTime lastWriteTimeUtc)
```

AST · строки 828–873

```
830 Вызывает Header.Write(this)
831 Вызывает WriteChildren(Header.Children)
833 Объявляет — int length = _writer.Length;
834 Объявляет — byte[]? writtenBytes = null;
835 Объявляет — byte[]? compressedBytes = null;
836 Защищённый блок — try
838   Записывает в writtenBytes значение ArrayPool<byte>.Shared.Rent(length)
839   Вызывает _writer.CopyTo(writtenBytes)
840   Объявляет — ReadOnlySpan<byte> writtenSpan = writtenBytes.AsSpan()[..length];
842   Объявляет — int maxSize = BrotliEncoder.GetMaxCompressedLength(length);
843   Записывает в compressedBytes значение ArrayPool<byte>.Shared.Rent(maxSize)
844   Объявляет — Span<byte> compressedSpan = compressedBytes.AsSpan();
846   Если BrotliEncoder.TryCompress(writtenSpan, compressedSpan, out int encodedLength, 0, 24)
848     Возвращает new() { LastWriteTimeUtc = lastWriteTimeUtc, UncompressedSize = length, CompressedData = compressedSpan[..encodedLength].ToArray().AsMemory(), }
855   Возвращает new() { LastWriteTimeUtc = DateTime.MinValue, UncompressedSize = -1, CompressedData = new(), }
862 finally
864   Если writtenBytes != null
866     Вызывает ArrayPool<byte>.Shared.Return(writtenBytes)
868   Если compressedBytes != null
870     Вызывает ArrayPool<byte>.Shared.Return(compressedBytes)
```

<a id="sym-19194"></a>

## WritePackage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 879 · method

```
WritePackage(UhtPackage package)
```

AST · строки 879–898

```
881 Если package == package.Module.ScriptPackage
883   Вызывает _writer.WriteInt32(-1)
884   Завершает вызов без значения
887 Если _packages.TryGetValue(package, out int index)
889   Вызывает _writer.WriteInt32(index)
890   Завершает вызов без значения
893 Записывает в index значение _packages.Count
894 Вызывает _packages.Add(package, index)
895 Вызывает _writer.WriteInt32(index)
896 Вызывает _writer.WriteString(package.SourceName)
897 Вызывает _writer.WriteUInt64((ulong)package.PackageFlags)
```

<a id="sym-19195"></a>

## WriteNamespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 904 · method

```
WriteNamespace(UhtNamespace namespaceObj)
```

AST · строки 904–922

```
906 Если namespaceObj.IsGlobal
908   Вызывает _writer.WriteInt32(-1)
909   Завершает вызов без значения
912 Если _namespaces.TryGetValue(namespaceObj, out int index)
914   Вызывает _writer.WriteInt32(index)
915   Завершает вызов без значения
918 Записывает в index значение _namespaces.Count
919 Вызывает _namespaces.Add(namespaceObj, index)
920 Вызывает _writer.WriteInt32(index)
921 Вызывает _writer.WriteString(namespaceObj.FullSourceName)
```

<a id="sym-19196"></a>

## WriteChildren

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1000 · method

```
WriteChildren(IReadOnlyList<UhtType> children)
```

AST · строки 1000–1007

```
1002 Вызывает WriteInt32(children.Count)
1003 Перебор — foreach (UhtType child in children)
1005   Вызывает WriteType(child)
```

<a id="sym-19197"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1012 · method

```
Dispose()
```

AST · строки 1012–1015

```
1014 Вызывает _writer.Dispose()
```

<a id="sym-19198"></a>

## UhtInputCache

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1054 · method

```
UhtInputCache()
```

Границы Ctags · строки 1054–1057

```
1056 Записывает в _data значение new()
```

<a id="sym-19199"></a>

## UhtInputCache

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1059 · method

```
UhtInputCache(List<UhtInputFile> cachedFiles, ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 1059–1066

```
1061 Перебор — foreach (UhtInputFile file in cachedFiles)
1063   Вызывает _files.Add(file.FileName, file)
1065 Записывает в _data значение data
```

<a id="sym-19200"></a>

## TryGetFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1074 · method

```
TryGetFile(string fileName, out UhtInputCacheEntry entry)
```

AST · строки 1074–1088

```
1076 Если _files.TryGetValue(fileName, out UhtInputFile value)
1078   Записывает в entry значение new() { LastWriteTimeUtc = new(value.LastWriteTimeUtc), UncompressedSize = value.UncompressedSize, CompressedData = _data[(int)value.CacheStart..(int)value.CacheEnd], }
1084   Возвращает true
1086 Записывает в entry значение new() { LastWriteTimeUtc = new(), UncompressedSize = 0, CompressedData = new(), }
1087 Возвращает false
```

<a id="sym-19201"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1096 · method

```
Read(UhtModule module, ReadOnlySpan<byte> configData)
```

AST · строки 1096–1161

```
1098 Если !module.Session.EnableInputCacheRead
1100   Возвращает new()
1102 Объявляет — FileReference cacheFile = GetCacheFileReference(module);
1103 Если !File.Exists(cacheFile.FullName)
1105   Вызывает module.Session.CacheFilesSkippedFNF.Increment()
1106   Возвращает new()
1109 Защищённый блок — try
1113   Объявляет — DateTime tocDateTime = File.GetLastAccessTimeUtc(cacheFile.FullName);
1114   Если tocDateTime < module.Session.AssemblyDateTime
1116     Вызывает module.Session.CacheFilesSkippedAssemblyDateTime.Increment()
1117     Возвращает new()
1120   Объявляет — byte[] headerData = File.ReadAllBytes(cacheFile.FullName);
1121   Объявляет — MemoryReader reader = new(headerData);
1122   Объявляет — int version = reader.ReadInt32();
1123   Если version != CacheVersion
1125     Вызывает module.Session.CacheFilesSkippedVersion.Increment()
1126     Возвращает new()
1129   Объявляет — ReadOnlyMemory<byte> cachedConfigData = reader.ReadVariableLengthBytes();
1130   Если !cachedConfigData.Span.SequenceEqual(configData)
1132     Вызывает module.Session.CacheFilesSkippedConfigChanged.Increment()
1133     Возвращает new()
1136   Объявляет — List<UhtInputFile> cachedFiles = [];
1137   Вызывает reader.ReadList(cachedFiles, () => new UhtInputFile(reader))
1139   Объявляет — ReadOnlyMemory<byte> data = reader.RemainingMemory;
1140   Перебор — foreach (UhtInputFile cachedFile in cachedFiles)
1142     Если cachedFile.CacheStart < 0 || cachedFile.CacheStart > data.Length || cachedFile.CacheEnd < 0 || cachedFile.CacheEnd > data.Length || cachedFile.CacheStart >= cachedFile.CacheEnd
1146       Вызывает module.Session.CacheFilesSkippedCorrupted.Increment()
1147       Возвращает new()
1151   Вызывает module.Session.CacheFilesRead.Increment()
1152   Возвращает new(cachedFiles, reader.RemainingMemory)
1154   Обработчик исключения — catch (Exception ex)
1156     Вызывает module.Session.Logger.LogTrace(ex, "Error reading input cache {Message}", ex.Message)
1157     Вызывает DeleteCache(module)
1158     Вызывает module.Session.CacheFilesSkippedCorrupted.Increment()
1159     Возвращает new()
```

<a id="sym-19202"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1168 · method

```
Write(UhtModule module, ReadOnlySpan<byte> configData)
```

AST · строки 1168–1219

```
1170 Объявляет — FileReference cacheFile = GetCacheFileReference(module);
1172 Защищённый блок — try
1174   Вызывает DirectoryReference.CreateDirectory(cacheFile.Directory)
1177   Объявляет — List<UhtInputFile> cachedFiles = [];
1178   Объявляет — long startPosition = 0;
1179   Перебор — foreach (UhtHeaderFile header in module.Headers)
1181     Если !header.InputCacheEntry.CompressedData.IsEmpty
1183       Объявляет — long endPosition = startPosition + header.InputCacheEntry.CompressedData.Length;
1184       Объявляет — UhtInputFile inputFile = new() { FileName = header.FilePath, LastWriteTimeUtc = header.InputCacheEntry.LastWriteTimeUtc.Ticks, UncompressedSize = header.InputCacheEntry.UncompressedSize, CacheStart = startPosition, CacheEnd = endPosition };
1192       Вызывает cachedFiles.Add(inputFile)
1193       Записывает в startPosition значение endPosition
1198   Объявляет — using Stream cacheStream = File.Open(cacheFile.FullName, FileMode.Create, FileAccess.Write, FileShare.Read);
1200   Объявляет — using ChunkedMemoryWriter headerWriter = new();
1201   Вызывает headerWriter.WriteInt32(CacheVersion)
1202   Вызывает headerWriter.WriteVariableLengthBytes(configData)
1203   Вызывает headerWriter.WriteList(cachedFiles, (writer, cachedFile) => cachedFile.Write(headerWriter))
1204   Вызывает cacheStream.Write(headerWriter.ToByteArray())
1206   Перебор — foreach (UhtHeaderFile header in module.Headers)
1208     Вызывает cacheStream.Write(header.InputCacheEntry.CompressedData.Span)
1212   Вызывает module.Session.CacheFilesWritten.Increment()
1214   Обработчик исключения — catch (Exception ex)
1216     Вызывает module.Session.Logger.LogTrace(ex, "Error creating input cache {Message}", ex.Message)
1217     Вызывает DeleteCache(module)
```

<a id="sym-19203"></a>

## DeleteCache

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1221 · method

```
DeleteCache(UhtModule module)
```

AST · строки 1221–1224

```
1223 Вызывает DeleteCacheFile(GetCacheFileReference(module))
```

<a id="sym-19204"></a>

## DeleteCacheFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1226 · method

```
DeleteCacheFile(FileReference file)
```

AST · строки 1226–1238

```
1228 Если File.Exists(file.FullName)
1230   Защищённый блок — try
1232     Вызывает File.Delete(file.FullName)
1234     Обработчик исключения — catch
```

<a id="sym-19205"></a>

## GetCacheFileReference

Source/Programs/Shared/EpicGames.UHT/Utils/UhtInputCache.cs, строка 1240 · method

```
GetCacheFileReference(UhtModule module)
```

AST · строки 1240–1243

```
1242 Возвращает FileReference.Combine(new(module.Module.OutputDirectory), CacheFilename)
```

<a id="sym-19206"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 25 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 25–28

```
27 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19207"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 36 · method

```
Write(Utf8JsonWriter writer, UhtMetaData type, JsonSerializerOptions options)
```

AST · строки 36–47

```
38 Вызывает writer.WriteStartArray()
39 Перебор — foreach (KeyValuePair<string, string> kvp in type.GetSorted())
41   Вызывает writer.WriteStartObject()
42   Вызывает writer.WriteString("Key", kvp.Key)
43   Вызывает writer.WriteString("Value", kvp.Value)
44   Вызывает writer.WriteEndObject()
46 Вызывает writer.WriteEndArray()
```

<a id="sym-19208"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 64 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 64–67

```
66 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19209"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 75 · method

```
Write(Utf8JsonWriter writer, T type, JsonSerializerOptions options)
```

AST · строки 75–78

```
77 Вызывает writer.WriteStringValue(type.SourceName)
```

<a id="sym-19210"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 95 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 95–98

```
97 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19211"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 106 · method

```
Write(Utf8JsonWriter writer, T? type, JsonSerializerOptions options)
```

AST · строки 106–112

```
108 Если type != null
110   Вызывает writer.WriteStringValue(type.SourceName)
```

<a id="sym-19212"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 129 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 129–132

```
131 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19213"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 140 · method

```
Write(Utf8JsonWriter writer, IReadOnlyList<T> collection, JsonSerializerOptions options)
```

AST · строки 140–148

```
142 Вызывает writer.WriteStartArray()
143 Перебор — foreach (UhtType type in collection)
145   Вызывает writer.WriteStringValue(type.SourceName)
147 Вызывает writer.WriteEndArray()
```

<a id="sym-19214"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 165 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 165–168

```
167 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19215"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 176 · method

```
Write(Utf8JsonWriter writer, List<T> collection, JsonSerializerOptions options)
```

AST · строки 176–184

```
178 Вызывает writer.WriteStartArray()
179 Перебор — foreach (UhtType type in collection)
181   Вызывает JsonSerializer.Serialize(writer, type, type.GetType(), options)
183 Вызывает writer.WriteEndArray()
```

<a id="sym-19216"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 201 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 201–204

```
203 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19217"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtJsonConverters.cs, строка 212 · method

```
Write(Utf8JsonWriter writer, List<T>? collection, JsonSerializerOptions options)
```

AST · строки 212–223

```
214 Вызывает writer.WriteStartArray()
215 Если collection != null
217   Перебор — foreach (UhtType type in collection)
219     Вызывает JsonSerializer.Serialize(writer, type, type.GetType(), options)
222 Вызывает writer.WriteEndArray()
```

<a id="sym-19218"></a>

## AddMessage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 58 · method

```
AddMessage(UhtMessage message)
```

Комментарий исходника

```
<summary>
Add the given message
</summary>
<param name="message">The message to be added</param>
```

<a id="sym-19219"></a>

## MakeMessage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 185 · method

```
MakeMessage(UhtMessageType messageType, IUhtMessageSource? messageSource, string? filePath, int lineNumber, string message)
```

AST · строки 185–195

```
187 Возвращает new UhtMessage { MessageType = messageType, MessageSource = messageSource, FilePath = filePath, LineNumber = lineNumber, Message = message }
```

<a id="sym-19220"></a>

## FormatContext

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 202 · method

```
FormatContext(object context)
```

AST · строки 202–240

```
204 Если context is IUhtMessageExtraContext extraContextInterface
206   Объявляет — StringBuilder builder = new();
207   Вызывает Append(builder, extraContextInterface, false)
208   Возвращает builder.ToString()
210 Иначе
210   Если context is UhtToken token
212     Выбор ветви — switch (token.TokenType)
213       Операция — { case UhtTokenType.EndOfFile: return "EOF"; case UhtTokenType.EndOfDefault: return "'end of default value'"; case UhtTokenType.EndOfType: return "'end of type'"; case UhtTokenType.EndOfDeclaration: return "'end of declaration'"; case UhtTokenType.StringConst: return "string constant"; default: return $"'{token.Value}'"; }
228   Иначе
228     Если context is char c
230       Возвращает $"'{c}'"
232     Иначе
232       Если context is IEnumerable<string> stringEnumerable
234         Возвращает UhtUtilities.MergeTypeNames(stringEnumerable, "or", true)
237       Иначе
238         Возвращает context.ToString() ?? String.Empty
```

<a id="sym-19221"></a>

## Append

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 248 · method

```
Append(StringBuilder builder, IUhtMessageExtraContext? messageExtraContextInterface, bool alwaysIncludeSeparator)
```

AST · строки 248–271

```
250 Если messageExtraContextInterface == null
252   Завершает вызов без значения
255 Объявляет — IEnumerable<object?>? extraContextList = messageExtraContextInterface.MessageExtraContext;
256 Если extraContextList != null
258   Объявляет — int startingLength = builder.Length;
259   Перебор — foreach (object? ec in extraContextList)
261     Если ec != null
263       Если builder.Length != startingLength || alwaysIncludeSeparator
265         Вызывает builder.Append(" in ")
267       Вызывает builder.Append(FormatContext(ec))
```

<a id="sym-19222"></a>

## UhtSimpleMessageSite

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 311 · method

```
UhtSimpleMessageSite(IUhtMessageSession messageSession, IUhtMessageSource? messageSource = null)
```

Границы Ctags · строки 311–315

```
313 Записывает в _messageSession значение messageSession
314 Записывает в _messageSource значение messageSource
```

<a id="sym-19223"></a>

## UhtSimpleFileMessageSite

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 345 · method

```
UhtSimpleFileMessageSite(IUhtMessageSession messageSession, string filePath)
```

Границы Ctags · строки 345–349

```
347 Записывает в _filePath значение filePath
348 Записывает в MessageSource значение this
```

<a id="sym-19224"></a>

## GetLineNumber

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 363 · method

```
GetLineNumber(this IUhtMessageSite messageSite, int lineNumber = -1)
```

AST · строки 363–377

```
365 Если lineNumber != -1
367   Возвращает lineNumber
369 Иначе
369   Если messageSite.MessageLineNumber != null
371     Возвращает messageSite.MessageLineNumber.MessageLineNumber
374   Иначе
375     Возвращает 1
```

<a id="sym-19225"></a>

## LogError

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 386 · method

```
LogError(this IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

AST · строки 386–389

```
388 Вызывает LogMessage(UhtMessageType.Error, messageSite, lineNumber, message, extraContext)
```

<a id="sym-19226"></a>

## LogError

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 397 · method

```
LogError(this IUhtMessageSite messageSite, string message, object? extraContext = null)
```

AST · строки 397–400

```
399 Вызывает LogMessage(UhtMessageType.Error, messageSite, -1, message, extraContext)
```

<a id="sym-19227"></a>

## LogWarning

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 409 · method

```
LogWarning(this IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

AST · строки 409–412

```
411 Вызывает LogMessage(UhtMessageType.Warning, messageSite, lineNumber, message, extraContext)
```

<a id="sym-19228"></a>

## LogWarning

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 420 · method

```
LogWarning(this IUhtMessageSite messageSite, string message, object? extraContext = null)
```

AST · строки 420–423

```
422 Вызывает LogMessage(UhtMessageType.Warning, messageSite, -1, message, extraContext)
```

<a id="sym-19229"></a>

## LogTrace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 432 · method

```
LogTrace(this IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

AST · строки 432–435

```
434 Вызывает LogMessage(UhtMessageType.Trace, messageSite, lineNumber, message, extraContext)
```

<a id="sym-19230"></a>

## LogTrace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 443 · method

```
LogTrace(this IUhtMessageSite messageSite, string message, object? extraContext = null)
```

AST · строки 443–446

```
445 Вызывает LogMessage(UhtMessageType.Trace, messageSite, -1, message, extraContext)
```

<a id="sym-19231"></a>

## LogInfo

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 455 · method

```
LogInfo(this IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

AST · строки 455–458

```
457 Вызывает LogMessage(UhtMessageType.Info, messageSite, lineNumber, message, extraContext)
```

<a id="sym-19232"></a>

## LogInfo

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 466 · method

```
LogInfo(this IUhtMessageSite messageSite, string message, object? extraContext = null)
```

AST · строки 466–469

```
468 Вызывает LogMessage(UhtMessageType.Info, messageSite, -1, message, extraContext)
```

<a id="sym-19233"></a>

## LogDeprecation

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 478 · method

```
LogDeprecation(this IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext = null)
```

AST · строки 478–481

```
480 Вызывает LogMessage(UhtMessageType.Deprecation, messageSite, lineNumber, message, extraContext)
```

<a id="sym-19234"></a>

## LogDeprecation

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 489 · method

```
LogDeprecation(this IUhtMessageSite messageSite, string message, object? extraContext = null)
```

AST · строки 489–492

```
491 Вызывает LogMessage(UhtMessageType.Deprecation, messageSite, -1, message, extraContext)
```

<a id="sym-19235"></a>

## LogMessage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 502 · method

```
LogMessage(UhtMessageType messageType, IUhtMessageSite messageSite, int lineNumber, string message, object? extraContext)
```

AST · строки 502–509

```
504 Если extraContext != null
506   Записывает в message значение $"{message} in {UhtMessage.FormatContext(extraContext)}"
508 Вызывает messageSite.MessageSession.AddMessage(UhtMessage.MakeMessage(messageType, messageSite.MessageSource, null, messageSite.GetLineNumber(lineNumber), message))
```

<a id="sym-19236"></a>

## PopExtraContext

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 537 · method

```
PopExtraContext()
```

AST · строки 537–540

```
539 Вызывает _extraContexts?.Pop()
```

<a id="sym-19237"></a>

## GetTls

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 546 · method

```
GetTls()
```

AST · строки 546–546

```
546 Возвращает s_tls.Value
```

<a id="sym-19238"></a>

## GetMessageExtraContext

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 552 · method

```
GetMessageExtraContext()
```

AST · строки 552–552

```
552 Возвращает s_tls.Value
```

<a id="sym-19239"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtMessage.cs, строка 589 · method

```
Dispose()
```

AST · строки 589–592

```
591 Вызывает _stack?.PopExtraContext()
```

<a id="sym-19240"></a>

## UhtPropertyResolveArgs

Source/Programs/Shared/EpicGames.UHT/Utils/UhtPropertyResolveArgs.cs, строка 56 · method

```
UhtPropertyResolveArgs(UhtPropertyResolvePhase ResolvePhase, UhtPropertySettings PropertySettings, IUhtTokenReader TokenReader)
```

Границы Ctags с фрагментами · строки 56–495

```
62 Объявляет — public readonly UhtSession Session => PropertySettings.Outer.Session;
67 Объявляет — public readonly IUhtConfig Config => Session.Config!;
72 Объявляет — public readonly UhtTypeTokensRef TypeTokens => PropertySettings.TypeTokens;
77 Объявляет — public readonly bool IsTemplate => TypeTokens.DeclarationSegmentIndex != 0;
83 Вложенное определение — public readonly bool SkipExpectedType()
105 Вложенное определение — public readonly UhtProperty? ResolveProperty()
128 Вложенное определение — public readonly UhtProperty? ParseTemplateParam(StringView paramName)
157 Вложенное определение — public readonly UhtProperty? ParseWrappedType()
188 Вложенное определение — public readonly UhtProperty? ParseWrappedType(EPropertyFlags additionalFlags, UhtPropertyExportFlags additionalExportFlags)
212 Вложенное определение — public readonly UhtClass? ParseTemplateObject(UhtTemplateObjectMode mode)
274 Вложенное определение — public readonly UhtProperty? ParseTemplateObjectProperty(UhtTemplateObjectMode mode, Func<UhtClass, int, UhtProperty?> propertyFactory)
290 Вложенное определение — public readonly UhtClass? ParseTemplateClass()
327 Вложенное определение — public readonly UhtScriptStruct? ParseTemplateScriptStruct()
363 Вложенное определение — public readonly void ConditionalLogPointerUsage(UhtIssueBehaviorSet behaviorSet, string pointerTypeDesc, int typeStartPos, string? alternativeTypeDesc)
422 Вложенное определение — private readonly bool ResolvePropertyType(out UhtPropertyType propertyType)
472 Вложенное определение — private readonly int GetTypeTokenSegment()
```

<a id="sym-19241"></a>

## AddDeclaration

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 34 · method

```
AddDeclaration(UhtObject obj, UhtSingletonType type)
```

Комментарий исходника

```
<summary>
Add an object declaration
</summary>
<param name="obj">Object in question</param>
<param name="type">Type of reference required</param>
```

<a id="sym-19242"></a>

## AddSingleton

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 40 · method

```
AddSingleton(UhtField field)
```

Комментарий исходника

```
<summary>
Add a field as a singleton for exporting
</summary>
<param name="field">Field to be added</param>
```

<a id="sym-19243"></a>

## AddExportType

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 46 · method

```
AddExportType(UhtField field)
```

Комментарий исходника

```
<summary>
Add a field as a type being exported
</summary>
<param name="field">Field to be added</param>
```

<a id="sym-19244"></a>

## AddForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 53 · method

```
AddForwardDeclaration(UhtField field)
```

Комментарий исходника

```
<summary>
Add a forward declaration.  This is the preferred way of adding a forward declaration since the exporter will
handle all the formatting requirements.
</summary>
<param name="field"></param>
```

<a id="sym-19245"></a>

## SortReferences

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 111 · method

```
SortReferences(UhtSingletonTypeFlag typesFilter)
```

AST · строки 111–118

```
113 Возвращает Uniques.Select((UhtObject Obj, UhtSingletonTypeFlag Matching) (p) => (p.Key, p.Value & typesFilter)) .Where(p => p.Matching != UhtSingletonTypeFlag.None) .Select(p => p.Obj) .OrderBy(o => o.Module.ShortName) .ThenBy(o => o.EngineName)
```

<a id="sym-19246"></a>

## GetSortedReferences

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 125 · method

```
GetSortedReferences(Func<int, UhtSingletonType, string?> referenceToString)
```

AST · строки 125–167

```
127 Вложенное определение — IEnumerable<string> GetStrings(int objIndex, UhtSingletonTypeFlag flags)
142 Объявляет — List<string> sorted = [.. Uniques.SelectMany(p => GetStrings(p.Key.ObjectTypeIndex, p.Value))];
145 Вызывает sorted.Sort(StringComparerUE.OrdinalIgnoreCase)
149 Если sorted.Count > 1
151   Объявляет — int priorOut = 0;
152   Цикл — for (int index = 1; index < sorted.Count; ++index)
154     Если sorted[index] != sorted[priorOut]
156       Операция — ++priorOut
157       Записывает в sorted[priorOut] значение sorted[index]
161   Если priorOut < sorted.Count - 1
163     Вызывает sorted.RemoveRange(priorOut + 1, sorted.Count - priorOut - 1)
166 Возвращает sorted
```

<a id="sym-19247"></a>

## UhtReferenceCollector

Source/Programs/Shared/EpicGames.UHT/Utils/UhtReferenceCollector.cs, строка 174 · method

```
UhtReferenceCollector(UhtModule thisModule)
```

Границы Ctags с фрагментами · строки 174–284

```
179 Объявляет — public HashSet<UhtModule> Modules
179 Фрагмент с неоднозначным синтаксисом — { get; } = []
179 Операция — ;
184 Объявляет — public UhtUniqueReferenceCollection InternalObjects
184 Фрагмент с неоднозначным синтаксисом — get
184 Операция — ;
184 Фрагмент с неоднозначным синтаксисом — set
184 Операция — ;
184 Записывает в  значение new()
189 Объявляет — public UhtUniqueReferenceCollection ExternalObjects
189 Фрагмент с неоднозначным синтаксисом — get
189 Операция — ;
189 Фрагмент с неоднозначным синтаксисом — set
189 Операция — ;
189 Записывает в  значение new()
194 Объявляет — public UhtUniqueReferenceCollection Declaration
194 Фрагмент с неоднозначным синтаксисом — get
194 Операция — ;
194 Фрагмент с неоднозначным синтаксисом — set
194 Операция — ;
194 Записывает в  значение new()
199 Объявляет — public List<UhtField> Singletons
199 Фрагмент с неоднозначным синтаксисом — { get; } = []
199 Операция — ;
204 Объявляет — public List<UhtField> ExportTypes
204 Фрагмент с неоднозначным синтаксисом — { get; } = []
204 Операция — ;
209 Объявляет — public HashSet<UhtField> ForwardDeclarations
209 Фрагмент с неоднозначным синтаксисом — { get; } = []
209 Операция — ;
214 Объявляет — public HashSet<string> ForwardDeclarationStrings
214 Фрагмент с неоднозначным синтаксисом — { get; } = []
214 Операция — ;
219 Объявляет — public HashSet<UhtHeaderFile> ReferencedHeaders
219 Фрагмент с неоднозначным синтаксисом — { get; } = []
219 Операция — ;
222 Вложенное определение — public void AddObjectReference(UhtObject? obj, UhtSingletonType type)
243 Вложенное определение — public void AddDeclaration(UhtObject obj, UhtSingletonType type)
249 Вложенное определение — public void AddSingleton(UhtField field)
255 Вложенное определение — public void AddExportType(UhtField field)
261 Вложенное определение — public void AddForwardDeclaration(UhtField field)
267 Вложенное определение — public void AddForwardDeclaration(UhtNamespace? namespaceObj, string? declaration)
```

<a id="sym-19248"></a>

## EngineVersion

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 75 · method

```
EngineVersion()
```

Границы Ctags · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-19249"></a>

## EngineVersion

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 80 · method

```
EngineVersion(int major, int minor, int patch)
```

Границы Ctags · строки 80–85

```
82 Записывает в MajorVersion значение major
83 Записывает в MinorVersion значение minor
84 Записывает в PatchVersion значение patch
```

<a id="sym-19250"></a>

## CompareTo

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 92 · method

```
CompareTo(EngineVersion other)
```

AST · строки 92–107

```
94 Если MajorVersion != other.MajorVersion
96   Возвращает MajorVersion.CompareTo(other.MajorVersion)
98 Если MinorVersion != other.MinorVersion
100   Возвращает MinorVersion.CompareTo(other.MinorVersion)
102 Если PatchVersion != other.PatchVersion
104   Возвращает PatchVersion.CompareTo(other.PatchVersion)
106 Возвращает 0
```

<a id="sym-19251"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 113 · method

```
ToString()
```

AST · строки 113–116

```
115 Возвращает String.Format("{0}.{1}.{2}", MajorVersion, MinorVersion, PatchVersion)
```

<a id="sym-19252"></a>

## UhtExportFactory

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 193 · method

```
UhtExportFactory(UhtSession session, UHTManifest.Module? pluginModule, UhtExporter exporter)
```

Границы Ctags · строки 193–204

```
195 Записывает в _session значение session
196 Записывает в _pluginModule значение pluginModule
197 Записывает в Exporter значение exporter
198 Если Session.ReferenceMode != UhtReferenceMode.None
200   Записывает в ReferenceDirectory значение Path.Combine(Session.ReferenceDirectory, Exporter.Name)
201   Записывает в VerifyDirectory значение Path.Combine(Session.VerifyDirectory, Exporter.Name)
202   Вызывает Directory.CreateDirectory(Session.ReferenceMode == UhtReferenceMode.Reference ? ReferenceDirectory : VerifyDirectory)
```

<a id="sym-19253"></a>

## CommitOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 213 · method

```
CommitOutput(string filePath, StringBuilder builder)
```

AST · строки 213–218

```
215 Объявляет — using UhtRentedPoolBuffer<char> borrowBuffer = builder.RentPoolBuffer();
216 Объявляет — string tempFilePath = filePath + ".tmp";
217 Вызывает SaveIfChanged(filePath, tempFilePath, new StringView(borrowBuffer.Buffer.Memory))
```

<a id="sym-19254"></a>

## CommitOutput

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 225 · method

```
CommitOutput(string filePath, StringView output)
```

AST · строки 225–229

```
227 Объявляет — string tempFilePath = filePath + ".tmp";
228 Вызывает SaveIfChanged(filePath, tempFilePath, output)
```

<a id="sym-19255"></a>

## CreateTask

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 263 · method

```
CreateTask(UhtExportTaskDelegate action)
```

AST · строки 263–266

```
265 Возвращает CreateTask(null, action)
```

<a id="sym-19256"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 274 · method

```
MakePath(UhtHeaderFile headerFile, string suffix)
```

AST · строки 274–277

```
276 Возвращает MakePath(headerFile.Module.Module, headerFile.FileNameWithoutExtension, suffix)
```

<a id="sym-19257"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 285 · method

```
MakePath(UhtModule module, string suffix)
```

AST · строки 285–288

```
287 Возвращает MakePath(module.Module, module.ShortName, suffix)
```

<a id="sym-19258"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 296 · method

```
MakePath(string fileName, string extension)
```

AST · строки 296–303

```
298 Если PluginModule == null
300   Выбрасывает исключение — throw new UhtIceException("MakePath with just a filename and extension can not be called from non-plugin exporters");
302 Возвращает MakePath(PluginModule, fileName, extension)
```

<a id="sym-19259"></a>

## AddExternalDependency

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 309 · method

```
AddExternalDependency(string filePath)
```

AST · строки 309–312

```
311 Вызывает ExternalDependencies.Add(filePath)
```

<a id="sym-19260"></a>

## GetModuleShortestIncludePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 315 · method

```
GetModuleShortestIncludePath(UhtModule moduleObj, string filePath)
```

AST · строки 315–318

```
317 Возвращает GetShortestIncludePath(moduleObj.Module, filePath)
```

<a id="sym-19261"></a>

## GetPluginShortestIncludePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 321 · method

```
GetPluginShortestIncludePath(string filePath)
```

AST · строки 321–328

```
323 Если PluginModule == null
325   Выбрасывает исключение — throw new UhtIceException("Made a request for the plugin's shortest include path but there is no plugin");
327 Возвращает GetShortestIncludePath(PluginModule, filePath)
```

<a id="sym-19262"></a>

## GetShortestIncludePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 330 · method

```
GetShortestIncludePath(UHTManifest.Module moduleObj, string filePath)
```

AST · строки 330–358

```
332 Объявляет — string? relativePath = null;
333 Объявляет — FileReference fileRef = new(filePath);
334 Перебор — foreach (string includePath in moduleObj.IncludePaths)
336   Объявляет — DirectoryReference includePathRef = new(includePath);
337   Если fileRef.IsUnderDirectory(new(includePath))
339     Если relativePath == null || (filePath.Length - includePath.Length - 1) < relativePath.Length
341       Записывает в relativePath значение fileRef.MakeRelativeTo(includePathRef)
347 Если relativePath == null
349   Объявляет — string? includePath = moduleObj.IncludePaths.Find(includePath => includePath.StartsWith(moduleObj.BaseDirectory, StringComparison.Ordinal));
350   Если includePath == null
352     Вызывает Session.Logger.LogWarning("There are no include paths in module {ModuleName} for {FileName}. It will be included by a \"../\" path external to the module.", moduleObj.Name, filePath)
353     Записывает в includePath значение moduleObj.IncludePaths.FirstOrDefault(".")
355   Записывает в relativePath значение Path.GetRelativePath(includePath!, filePath)
357 Возвращает relativePath!.Replace("\\", "/", StringComparison.Ordinal)
```

<a id="sym-19263"></a>

## MakePath

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 360 · method

```
MakePath(UHTManifest.Module module, string fileName, string suffix)
```

AST · строки 360–367

```
362 Если PluginModule != null
364   Записывает в module значение PluginModule
366 Возвращает Path.Combine(module.OutputDirectory, fileName) + suffix
```

<a id="sym-19264"></a>

## SaveIfChanged

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 375 · method

```
SaveIfChanged(string filePath, string tempFilePath, StringView exported)
```

AST · строки 375–476

```
378 Объявляет — ReadOnlySpan<char> exportedSpan = exported.Span;
380 Если Session.ReferenceMode != UhtReferenceMode.None
382   Объявляет — string fileName = Path.GetFileName(filePath);
385   Защищённый блок — try
387     Вызывает s_writeRefSemaphore.WaitOne()
389     Объявляет — string outPath = Path.Combine(Session.ReferenceMode == UhtReferenceMode.Reference ? ReferenceDirectory : VerifyDirectory, fileName);
390     Если !Session.WriteSource(outPath, exported.Span)
392       Вызывает new UhtSimpleFileMessageSite(Session, outPath).LogWarning($"Unable to write reference file {outPath}")
396   finally
398     Вызывает s_writeRefSemaphore.Release()
402   Если Session.ReferenceMode == UhtReferenceMode.Verify
404     Объявляет — string message = String.Empty;
405     Объявляет — string refPath = Path.Combine(ReferenceDirectory, fileName);
406     Если Session.ReadSource(refPath, out UhtPoolBuffer<char> existingRef)
408       Объявляет — ReadOnlySpan<char> existingSpan = existingRef.Memory.Span;
409       Если existingSpan.CompareTo(exportedSpan, StringComparison.Ordinal) != 0
411         Записывает в message значение $"********************************* {fileName} has changed."
413       Вызывает UhtPoolBuffers.Return<char>(existingRef)
416     Иначе
417       Записывает в message значение $"********************************* {fileName} appears to be a new generated file."
420     Если !String.IsNullOrEmpty(message)
422       Вызывает Session.Logger.LogInformation("{Message}", message)
423       Вызывает Session.SignalError()
424       Под блокировкой — lock (ReferenceErrorMessages)
426         Вызывает ReferenceErrorMessages.Add(message, true)
433 Объявляет — bool save = false;
434 Если !Session.NoOutput || Session.FailIfGeneratedCodeChanges
436   Если Session.ReadSource(filePath, out UhtPoolBuffer<char> original)
438     Объявляет — ReadOnlySpan<char> originalSpan = original.Memory.Span;
439     Если originalSpan.CompareTo(exportedSpan, StringComparison.Ordinal) != 0
441       Если Session.FailIfGeneratedCodeChanges
443         Объявляет — string conflictPath = filePath + ".conflict";
444         Если !Session.WriteSource(conflictPath, exported.Span)
446           Вызывает new UhtSimpleFileMessageSite(Session, filePath).LogError($"Changes to generated code are not allowed - conflicts written to '{conflictPath}'")
449       Записывает в save значение true
451     Вызывает UhtPoolBuffers.Return<char>(original)
454   Иначе
455     Записывает в save значение true
460 Обновляет save операцией &= с !Session.NoOutput
463 Если save
465   Если !Session.WriteSource(tempFilePath, exported.Span)
467     Вызывает new UhtSimpleFileMessageSite(Session, filePath).LogWarning($"Failed to save export file: '{tempFilePath}'")
472 Под блокировкой — lock (Outputs)
474   Вызывает Outputs.Add(new Output { FilePath = filePath, TempFilePath = tempFilePath, Saved = save })
```

<a id="sym-19265"></a>

## Run

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 481 · method

```
Run()
```

AST · строки 481–557

```
485 Вызывает Exporter.Delegate(this)
488 Объявляет — Dictionary<string, HashSet<string>> outputsByDirectory = new( Session.Modules.Where(x => x.Module.SaveExportedHeaders).Select(x => new KeyValuePair<string, HashSet<string>>(x.Module.OutputDirectory, new HashSet<string>(StringComparer.OrdinalIgnoreCase))), StringComparer.OrdinalIgnoreCase );
494 Если Outputs.Count > 0
496   Объявляет — List<UhtExportFactory.Output> saves = [];
499   Перебор — foreach (UhtExportFactory.Output output in Outputs)
503     Объявляет — string? fileDirectory = Path.GetDirectoryName(output.FilePath);
504     Если fileDirectory != null
506       Если !outputsByDirectory.TryGetValue(fileDirectory, out HashSet<string>? files)
508         Записывает в files значение new HashSet<string>(StringComparer.OrdinalIgnoreCase)
509         Вызывает outputsByDirectory.Add(fileDirectory, files)
511       Вызывает files.Add(Path.GetFileName(output.FilePath))
515     Если output.Saved
517       Вызывает saves.Add(output)
522   Если Session.GoWide
524     Вызывает Parallel2.ForEach(saves, output => { RenameSource(output); })
530   Иначе
531     Перебор — foreach (UhtExportFactory.Output output in saves)
533       Вызывает RenameSource(output)
539 Если Session.CullOutput && !Session.NoOutput && (Exporter.CppFilters != null || Exporter.HeaderFilters != null || Exporter.OtherFilters != null)
542   Если Session.GoWide
544     Вызывает Parallel2.ForEach(outputsByDirectory, kvp => { CullOutputDirectory(kvp.Key, kvp.Value); })
550   Иначе
551     Перебор — foreach (KeyValuePair<string, HashSet<string>> kvp in outputsByDirectory)
553       Вызывает CullOutputDirectory(kvp.Key, kvp.Value)
```

<a id="sym-19266"></a>

## RenameSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 564 · method

```
RenameSource(UhtExportFactory.Output output)
```

AST · строки 564–567

```
566 Вызывает Session.RenameSource(output.TempFilePath, output.FilePath)
```

<a id="sym-19267"></a>

## CullOutputDirectory

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 574 · method

```
CullOutputDirectory(string outputDirectory, HashSet<string> knownOutputs)
```

AST · строки 574–597

```
576 Перебор — foreach (string filePath in Directory.EnumerateFiles(outputDirectory))
578   Объявляет — string fileName = Path.GetFileName(filePath);
579   Если knownOutputs.Contains(fileName)
581     Переходит к следующей итерации — continue;
584   Если IsFilterMatch(fileName, Exporter.CppFilters) || IsFilterMatch(fileName, Exporter.HeaderFilters) || IsFilterMatch(fileName, Exporter.OtherFilters)
588     Защищённый блок — try
590       Вызывает File.Delete(filePath)
592       Обработчик исключения — catch (Exception)
```

<a id="sym-19268"></a>

## IsFilterMatch

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 605 · method

```
IsFilterMatch(string fileName, IEnumerable<string> filters)
```

AST · строки 605–615

```
607 Перебор — foreach (string filter in filters)
609   Если FileSystemName.MatchesSimpleExpression(filter, fileName, true)
611     Возвращает true
614 Возвращает false
```

<a id="sym-19269"></a>

## Increment

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 655 · method

```
Increment()
```

AST · строки 655–658

```
657 Вызывает Interlocked.Increment(ref _counter)
```

<a id="sym-19270"></a>

## ResolveWellKnownTypes

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1036 · method

```
ResolveWellKnownTypes()
```

AST · строки 1036–1058

```
1038 Записывает в _uobject значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UObject")
1039 Записывает в _upackage значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UPackage")
1040 Записывает в _uclass значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UClass")
1041 Записывает в _uverseclass значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UVerseClass")
1042 Записывает в _uscriptstruct значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UScriptStruct")
1043 Записывает в _uversestruct значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UVerseStruct")
1044 Записывает в _ufunction значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UFunction")
1045 Записывает в _uversefunction значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UVerseFunction")
1046 Записывает в _udelegatefunction значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UDelegateFunction")
1047 Записывает в _usparsedelegatefunction значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "USparseDelegateFunction")
1048 Записывает в _uenum значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UEnum")
1049 Записывает в _uverseenum значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UVerseEnum")
1050 Записывает в _uinterface значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "UInterface")
1051 Записывает в _iinterface значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "IInterface")
1052 Записывает в EVerseNativeCallResult значение (UhtEnum?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Enum, "EVerseNativeCallResult")
1053 Записывает в AActor значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "AActor")
1054 Записывает в INotifyFieldValueChanged значение (UhtClass?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, "INotifyFieldValueChanged")
1055 Записывает в FInstancedStruct значение (UhtScriptStruct?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.ScriptStruct, "FInstancedStruct")
1056 Записывает в FSubScriptStructOf значение (UhtScriptStruct?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.ScriptStruct, "FSubScriptStructOf")
1057 Записывает в FStateTreePropertyRef значение (UhtScriptStruct?)FindType(null, UhtFindOptions.SourceName | UhtFindOptions.ScriptStruct, "FStateTreePropertyRef")
```

<a id="sym-19271"></a>

## UhtSession

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1158 · method

```
UhtSession(ILogger logger)
```

Границы Ctags · строки 1158–1164

```
1160 Записывает в Logger значение logger
1162 Записывает в _engineVersion значение new Lazy<EngineVersion>(() => LoadEngineVersion(), true)
1163 Вызывает _namespaces.TryAdd(GlobalNamespace.SourceName, GlobalNamespace)
```

<a id="sym-19272"></a>

## GetNext

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1182 · method

```
GetNext()
```

AST · строки 1182–1185

```
1184 Возвращает Interlocked.Increment(ref _count) - 1
```

<a id="sym-19273"></a>

## GetNextTypeIndex

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1197 · method

```
GetNextTypeIndex()
```

AST · строки 1197–1200

```
1199 Возвращает _typeCounter.GetNext()
```

<a id="sym-19274"></a>

## GetNextHeaderFileTypeIndex

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1212 · method

```
GetNextHeaderFileTypeIndex()
```

AST · строки 1212–1215

```
1214 Возвращает _headerFileTypeCount.GetNext()
```

<a id="sym-19275"></a>

## GetNextPackageTypeIndex

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1227 · method

```
GetNextPackageTypeIndex()
```

AST · строки 1227–1230

```
1229 Возвращает _packageTypeCount.GetNext()
```

<a id="sym-19276"></a>

## GetNextObjectTypeIndex

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1242 · method

```
GetNextObjectTypeIndex()
```

AST · строки 1242–1245

```
1244 Возвращает _objectTypeCount.GetNext()
```

<a id="sym-19277"></a>

## GetKeywordTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1264 · method

```
GetKeywordTable(string tableName)
```

AST · строки 1264–1267

```
1266 Возвращает Tables!.KeywordTables.Get(tableName)
```

<a id="sym-19278"></a>

## GetSpecifierTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1274 · method

```
GetSpecifierTable(string tableName)
```

AST · строки 1274–1277

```
1276 Возвращает Tables!.SpecifierTables.Get(tableName)
```

<a id="sym-19279"></a>

## GetSpecifierValidatorTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1284 · method

```
GetSpecifierValidatorTable(string tableName)
```

AST · строки 1284–1287

```
1286 Возвращает Tables!.SpecifierValidatorTables.Get(tableName)
```

<a id="sym-19280"></a>

## LogUnhandledKeywordError

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1294 · method

```
LogUnhandledKeywordError(IUhtTokenReader tokenReader, UhtToken token)
```

AST · строки 1294–1297

```
1296 Вызывает Tables!.KeywordTables.LogUnhandledError(tokenReader, token)
```

<a id="sym-19281"></a>

## IsValidPropertyTypeName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1304 · method

```
IsValidPropertyTypeName(StringView name)
```

AST · строки 1304–1307

```
1306 Возвращает Tables!.EngineClassTable.IsValidPropertyTypeName(name)
```

<a id="sym-19282"></a>

## TryGetLocTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1315 · method

```
TryGetLocTextDefaultValue(StringView name, out UhtLocTextDefaultValue locTextDefaultValue)
```

AST · строки 1315–1318

```
1317 Возвращает Tables!.LocTextDefaultValueTable.TryGet(name, out locTextDefaultValue)
```

<a id="sym-19283"></a>

## TryGetPropertyType

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1331 · method

```
TryGetPropertyType(StringView name, out UhtPropertyType propertyType)
```

AST · строки 1331–1334

```
1333 Возвращает Tables!.PropertyTypeTable.TryGet(name, out propertyType)
```

<a id="sym-19284"></a>

## TryGetStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1347 · method

```
TryGetStructDefaultValue(StringView name, out UhtStructDefaultValue structDefaultValue)
```

AST · строки 1347–1350

```
1349 Возвращает Tables!.StructDefaultValueTable.TryGet(name, out structDefaultValue)
```

<a id="sym-19285"></a>

## Run

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1357 · method

```
Run(string manifestFilePath, CommandLineArguments? arguments = null)
```

AST · строки 1357–1485

```
1359 Если FileManager == null
1361   Вызывает SignalError()
1362   Вызывает Logger.LogError("No file manager supplied, aborting.")
1363   Завершает вызов без значения
1366 Если Config == null
1368   Вызывает SignalError()
1369   Вызывает Logger.LogError("No configuration supplied, aborting.")
1370   Завершает вызов без значения
1373 Если Tables == null
1375   Вызывает SignalError()
1376   Вызывает Logger.LogError("No parsing tables supplied, aborting.")
1377   Завершает вызов без значения
1380 Выбор ветви — switch (ReferenceMode)
1381   Операция — { case UhtReferenceMode.None: break; case UhtReferenceMode.Reference: if (String.IsNullOrEmpty(ReferenceDirectory)) { Logger.LogError("WRITEREF requested but directory not set, ignoring"); ReferenceMode = UhtReferenceMode.None; } break; case UhtReferenceMode.Verify: if (String.IsNullOrEmpty(ReferenceDirectory) || String.IsNullOrEmpty(VerifyDirectory)) { Logger.LogError("VERIFYREF requested but directories not set, ignoring"); ReferenceMode = UhtReferenceMode.None; } break; }
1403 Объявляет — string defaultPolicyName = Config.DefaultDocumentationPolicy;
1404 Если !String.IsNullOrEmpty(defaultPolicyName)
1406   Если !Config.DocumentationPolicies.TryGetValue(defaultPolicyName, out UhtDocumentationPolicy? policy)
1408     Вызывает Logger.LogError("The default documentation policy '{DefaultPolicyName}' isn't known", defaultPolicyName)
1409     Завершает вызов без значения
1414 Если ReferenceMode != UhtReferenceMode.None
1416   Объявляет — string directoryToDelete = ReferenceMode == UhtReferenceMode.Reference ? ReferenceDirectory : VerifyDirectory;
1417   Записывает в _referenceDeleteTask значение Task.Factory.StartNew(() => { try { Directory.Delete(directoryToDelete, true); } catch (Exception) { } }, CancellationToken.None, TaskCreationOptions.None, TaskScheduler.Default)
1428 Вызывает StepReadManifestFile(manifestFilePath)
1432 Объявляет — using ChunkedMemoryWriter writer = new();
1433 Вызывает Config!.Write(writer)
1434 Вызывает Manifest!.TargetSettings.Write(writer)
1435 Записывает в ConfigData значение writer.ToByteArray()
1438 Если arguments != null
1440   Перебор — foreach (UhtExporter exporter in ExporterTable)
1442     Если arguments.HasOption($"-{exporter.Name}")
1444       Вызывает SetExporterStatus(exporter.Name, true)
1446     Иначе
1446       Если arguments.HasOption($"-no{exporter.Name}")
1448         Вызывает SetExporterStatus(exporter.Name, false)
1453 Вызывает StepPrepareModules()
1454 Вызывает StepPrepareHeaders()
1455 Вызывает StepParseHeaders()
1456 Вызывает StepWriteInputCache()
1457 Вызывает StepPopulateTypeTable()
1458 Вызывает StepResolveInvalidCheck()
1459 Вызывает StepBindSuperAndBases()
1460 Вызывает RecursiveStructCheck()
1461 Вызывает StepResolveBases()
1462 Вызывает StepResolveProperties()
1463 Вызывает StepResolveFinal()
1464 Вызывает StepResolveValidate()
1465 Вызывает StepCollectReferences()
1466 Вызывает StepLinkModules()
1467 Вызывает TopologicalSortHeaderFiles()
1470 Если _referenceDeleteTask != null
1472   Вызывает Logger.LogTrace("Step - Waiting for reference output to be cleared.")
1473   Вызывает _referenceDeleteTask.Wait()
1476 Вызывает Logger.LogTrace("Step - Starting exporters.")
1477 Вызывает StepExport()
1480 Если _inputCacheWriteTasks != null
1482   Вызывает Logger.LogTrace("Step - Waiting input cache files to be written.")
1483   Вызывает Task.WaitAll(_inputCacheWriteTasks)
```

<a id="sym-19286"></a>

## ForEachHeader

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1525 · method

```
ForEachHeader(Action<UhtHeaderFile> action, bool allowGoWide)
```

AST · строки 1525–1531

```
1527 Если !HasErrors
1529   Вызывает ForEachHeaderNoErrorCheck(action, allowGoWide)
```

<a id="sym-19287"></a>

## ForEachHeaderNoErrorCheck

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1538 · method

```
ForEachHeaderNoErrorCheck(Action<UhtHeaderFile> action, bool allowGoWide)
```

AST · строки 1538–1554

```
1540 Если GoWide && allowGoWide
1542   Вызывает Parallel2.ForEach(_headerFiles, headerFile => { TryHeader(action, headerFile); })
1548 Иначе
1549   Перебор — foreach (UhtHeaderFile headerFile in _headerFiles)
1551     Вызывает TryHeader(action, headerFile)
```

<a id="sym-19288"></a>

## ReadSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1562 · method

```
ReadSource(string filePath)
```

AST · строки 1562–1569

```
1564 Если FileManager!.ReadSource(filePath, out UhtSourceFragment fragment)
1566   Возвращает fragment
1568 Выбрасывает исключение — throw new UhtException($"File not found '{filePath}'");
```

<a id="sym-19289"></a>

## ReadSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1577 · method

```
ReadSource(string filePath, out UhtPoolBuffer<char> output)
```

AST · строки 1577–1580

```
1579 Возвращает FileManager!.ReadOutput(filePath, out output)
```

<a id="sym-19290"></a>

## WriteSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1588 · method

```
WriteSource(string filePath, ReadOnlySpan<char> contents)
```

AST · строки 1588–1591

```
1590 Возвращает FileManager!.WriteOutput(filePath, contents)
```

<a id="sym-19291"></a>

## RenameSource

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1598 · method

```
RenameSource(string oldFilePath, string newFilePath)
```

AST · строки 1598–1604

```
1600 Если !FileManager!.RenameOutput(oldFilePath, newFilePath)
1602   Вызывает new UhtSimpleFileMessageSite(this, newFilePath).LogError($"Failed to rename exported file: '{oldFilePath}'")
```

<a id="sym-19292"></a>

## FindHeaderFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1612 · method

```
FindHeaderFile(string name)
```

AST · строки 1612–1619

```
1614 Если _headerFileDictionary.TryGetValue(name, out UhtHeaderFile? headerFile)
1616   Возвращает headerFile
1618 Возвращает null
```

<a id="sym-19293"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1639 · method

```
GetNamespace(List<UhtNamespaceElement> namespaceElements, Dictionary<string, UhtNamespace> headerNamespaceLookupCache)
```

AST · строки 1639–1668

```
1641 Если namespaceElements.Count == 0
1643   Выбрасывает исключение — throw new UhtIceException("Namespace stack must have at least one element");
1646 Объявляет — int index = namespaceElements.Count - 1;
1647 Если namespaceElements[index].Namespace != null
1649   Возвращает namespaceElements[index].Namespace!
1652 Объявляет — int firstUnresolved = namespaceElements.FindIndex(x => x.Namespace == null);
1653 Объявляет — StringBuilder builder = new();
1654 Вызывает builder.Append(namespaceElements[firstUnresolved - 1].Namespace!.FullSourceName)
1655 Перебор — foreach (UhtNamespaceElement namespaceElement in namespaceElements[firstUnresolved..])
1657   Вызывает builder.Append(namespaceElement.Name)
1658   Вызывает builder.Append("::")
1661 Объявляет — string fullName = builder.ToString();
1662 Если headerNamespaceLookupCache.TryGetValue(fullName, out UhtNamespace? namespaceObj)
1664   Возвращает namespaceObj
1667 Возвращает GetNamespace(namespaceElements, index, builder.ToString(), headerNamespaceLookupCache)
```

<a id="sym-19294"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1675 · method

```
GetNamespace(string fullName)
```

AST · строки 1675–1702

```
1677 Если String.IsNullOrEmpty(fullName)
1679   Возвращает GlobalNamespace
1682 Объявляет — List<UhtNamespaceElement> elements = [];
1683 Вызывает elements.Add(new("", GlobalNamespace))
1685 Объявляет — StringView parts = new(fullName);
1686 Цикл с условием — while (parts.Length > 0)
1688   Объявляет — int sep = parts.Span.IndexOf("::", StringComparison.Ordinal);
1689   Если sep == -1
1691     Записывает в sep значение parts.Length
1693   Вызывает elements.Add(new(new(parts.Memory[..sep]), null))
1694   Если sep == parts.Length
1696     Выходит из ближайшего цикла или switch — break;
1698   Записывает в parts значение new(parts.Memory[(sep + 2)..])
1701 Возвращает GetNamespace(elements, elements.Count - 1, fullName, null)
```

<a id="sym-19295"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1704 · method

```
GetNamespace(List<UhtNamespaceElement> namespaceElements, int index, string fullName, Dictionary<string, UhtNamespace>? headerNamespaceLookupCache)
```

AST · строки 1704–1720

```
1706 Если !_namespaces.TryGetValue(fullName, out UhtNamespace? namespaceObj)
1708   Если namespaceElements[index - 1].Namespace == null
1710     Вызывает GetNamespace(namespaceElements, index - 1, fullName.Substring(0, fullName.Length - 2 - namespaceElements[index].Name.Length), headerNamespaceLookupCache)
1712   Записывает в namespaceObj значение _namespaces.GetOrAdd(fullName, (x) => { return new(namespaceElements[index - 1].Namespace, namespaceElements[index].Name.ToString(), fullName, false); })
1717 Вызывает headerNamespaceLookupCache?.TryAdd(fullName, namespaceObj)
1718 Записывает в namespaceElements[index] значение new(namespaceElements[index].Name, namespaceObj)
1719 Возвращает namespaceObj
```

<a id="sym-19296"></a>

## AddMessage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1731 · method

```
AddMessage(UhtMessage message)
```

AST · строки 1731–1766

```
1733 Если message.MessageType == UhtMessageType.Deprecation && !Config!.ShowDeprecations
1735   Завершает вызов без значения
1738 Под блокировкой — lock (_messages)
1740   Вызывает _messages.Add(message)
1744   Если !CacheMessages && _messageTask == null
1746     Записывает в _messageTask значение Task.Factory.StartNew(() => FlushMessages(), CancellationToken.None, TaskCreationOptions.None, TaskScheduler.Default)
1750 Выбор ветви — switch (message.MessageType)
1751   Операция — { case UhtMessageType.Error: case UhtMessageType.Ice: SignalError(); break; case UhtMessageType.Warning: WarningCount.Increment(); break; case UhtMessageType.Info: case UhtMessageType.Trace: case UhtMessageType.Deprecation: break; }
```

<a id="sym-19297"></a>

## SignalError

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1773 · method

```
SignalError()
```

AST · строки 1773–1776

```
1775 Вызывает ErrorCount.Increment()
```

<a id="sym-19298"></a>

## LogMessages

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1784 · method

```
LogMessages()
```

AST · строки 1784–1797

```
1786 Объявляет — Task? messageTask = null;
1787 Под блокировкой — lock (_messages)
1789   Записывает в messageTask значение _messageTask
1791 Вызывает messageTask?.Wait()
1793 Перебор — foreach (UhtMessage message in FetchOrderedMessages())
1795   Вызывает LogMessage(message)
```

<a id="sym-19299"></a>

## FlushMessages

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1802 · method

```
FlushMessages()
```

AST · строки 1802–1823

```
1804 Цикл с условием — while (true)
1806   Объявляет — UhtMessage[]? messageArray = null;
1807   Под блокировкой — lock (_messages)
1809     Записывает в messageArray значение [.. _messages]
1810     Вызывает _messages.Clear()
1811     Если messageArray.Length == 0
1813       Записывает в _messageTask значение null
1814       Завершает вызов без значения
1818   Перебор — foreach (UhtMessage message in messageArray)
1820     Вызывает LogMessage(message)
```

<a id="sym-19300"></a>

## LogMessage

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1829 · method

```
LogMessage(UhtMessage msg)
```

AST · строки 1829–1864

```
1831 Объявляет — LogLevel logLevel;
1832 Выбор ветви — switch (msg.MessageType)
1833   Операция — { default: case UhtMessageType.Error: case UhtMessageType.Ice: logLevel = LogLevel.Error; break; case UhtMessageType.Warning: logLevel = LogLevel.Warning; break; case UhtMessageType.Deprecation: logLevel = LogLevel.Information; break; case UhtMessageType.Info: logLevel = LogLevel.Information; break; case UhtMessageType.Trace: logLevel = LogLevel.Trace; break; }
1857 Вызывает GetMessageParts(msg, out string filePath, out int lineNumber, out string fragmentPath, out string severity, out string message)
1858 Вызывает Logger.Log(logLevel, KnownLogEvents.UHT, "{File}({Line}){FileFragment}: {Severity}: {Message}", new FileReference(filePath), new LogValue(LogValueType.LineNumber, lineNumber.ToString()), fragmentPath, new LogValue(LogValueType.Severity, severity), new LogValue(LogValueType.Message, message))
```

<a id="sym-19301"></a>

## CollectMessages

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1870 · method

```
CollectMessages()
```

AST · строки 1870–1879

```
1872 Объявляет — List<string> messages = [];
1873 Перебор — foreach (UhtMessage msg in FetchOrderedMessages())
1875   Вызывает GetMessageParts(msg, out string filePath, out int lineNumber, out string fragmentPath, out string severity, out string message)
1876   Вызывает messages.Add($"{filePath}({lineNumber}){fragmentPath}: {severity}: {message}")
1878 Возвращает messages
```

<a id="sym-19302"></a>

## FetchOrderedMessages

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1885 · method

```
FetchOrderedMessages()
```

AST · строки 1885–1894

```
1887 Объявляет — List<UhtMessage> messages = [];
1888 Под блокировкой — lock (_messages)
1890   Вызывает messages.AddRange(_messages)
1891   Вызывает _messages.Clear()
1893 Возвращает messages.OrderBy(context => context.FilePath).ThenBy(context => context.LineNumber + context.MessageSource?.MessageFragmentLineNumber)
```

<a id="sym-19303"></a>

## GetMessageParts

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 1905 · method

```
GetMessageParts(UhtMessage msg, out string filePath, out int lineNumber, out string fragmentPath, out string severity, out string message)
```

AST · строки 1905–1971

```
1907 Записывает в filePath значение ""
1908 Записывает в fragmentPath значение ""
1909 Записывает в lineNumber значение msg.LineNumber
1910 Если msg.FilePath != null
1912   Записывает в filePath значение msg.FilePath
1914 Иначе
1914   Если msg.MessageSource != null
1916     Если msg.MessageSource.MessageIsFragment
1918       Если RelativePathInLog
1920         Записывает в filePath значение msg.MessageSource.MessageFragmentFilePath
1923       Иначе
1924         Записывает в filePath значение msg.MessageSource.MessageFragmentFullFilePath
1926       Записывает в fragmentPath значение $"[{msg.MessageSource.MessageFilePath}]"
1927       Обновляет lineNumber операцией += с msg.MessageSource.MessageFragmentLineNumber
1930     Иначе
1931       Если RelativePathInLog
1933         Записывает в filePath значение msg.MessageSource.MessageFilePath
1936       Иначе
1937         Записывает в filePath значение msg.MessageSource.MessageFullFilePath
1942 Если String.IsNullOrEmpty(filePath)
1944   Записывает в filePath значение "UnknownSource"
1947 Выбор ветви — switch (msg.MessageType)
1948   Операция — { case UhtMessageType.Error: severity = "Error"; break; case UhtMessageType.Warning: severity = "Warning"; break; case UhtMessageType.Info: severity = "Info"; break; case UhtMessageType.Trace: severity = "Trace"; break; case UhtMessageType.Deprecation: severity = "Deprecation"; break; default: case UhtMessageType.Ice: severity = "Internal Compiler Error"; break; }
1970 Записывает в message значение msg.Message
```

<a id="sym-19304"></a>

## GetEngineVersionFragmentRegex

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2001 · method

```
GetEngineVersionFragmentRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-19304)

<a id="sym-19305"></a>

## LoadEngineVersion

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2003 · method

```
LoadEngineVersion()
```

AST · строки 2003–2061

```
2005 Если EngineDirectory == null
2007   Выбрасывает исключение — throw new UhtException("Can't parse engine version without an engine directory");
2010 Объявляет — string versionHeader = Path.Combine(EngineDirectory, "Source", "Runtime", "Launch", "Resources", "Version.h");
2011 Вызывает Logger.LogDebug("Reading engine version from file: {VersionHeader}", versionHeader)
2012 Объявляет — string[] lines;
2013 Защищённый блок — try
2015   Записывает в lines значение File.ReadAllLines(versionHeader)
2017   Обработчик исключения — catch (Exception ex)
2019     Выбрасывает исключение — throw new UhtException(String.Format("Error reading engine version header '{0}': {1}", versionHeader, ex));
2022 Объявляет — EngineVersion loadedVersion = new();
2023 Объявляет — bool gotMajor = false, gotMinor = false, gotPatch = false;
2024 Объявляет — Regex versionRegex = GetEngineVersionFragmentRegex();
2025 Перебор — foreach (string line in lines)
2027   Объявляет — Match match = versionRegex.Match(line);
2028   Если match.Success
2030     Объявляет — int matchNumber = Int32.Parse(match.Groups["Number"].Value);
2031     Выбор ветви — switch (match.Groups["Name"].Value)
2032       Операция — { case "MAJOR": loadedVersion.MajorVersion = matchNumber; gotMajor = true; break; case "MINOR": loadedVersion.MinorVersion = matchNumber; gotMinor = true; break; case "PATCH": loadedVersion.PatchVersion = matchNumber; gotPatch = true; break; }
2047     Если gotMajor && gotMinor && gotPatch
2049       Выходит из ближайшего цикла или switch — break;
2054 Если !gotMajor || !gotMinor || !gotPatch
2056   Выбрасывает исключение — throw new UhtException(String.Format("Got incomplete engine version {0}", loadedVersion));
2059 Вызывает Logger.LogDebug("Got engine version {EngineVersion}", loadedVersion)
2060 Возвращает loadedVersion
```

<a id="sym-19306"></a>

## StepReadManifestFile

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2064 · method

```
StepReadManifestFile(string manifestFilePath)
```

AST · строки 2064–2092

```
2066 Записывает в ManifestFile значение new UhtManifestFile(this, manifestFilePath)
2068 Вызывает Try(ManifestFile.MessageSource, () => { Logger.LogTrace("Step - Read Manifest File"); ManifestFile.Read(); if (Tables != null) { if (Manifest != null) { Tables.AddPlugins(Manifest.UhtPlugins); } if (EnableInputCacheRead || EnableInputCacheWrite) { Tables.ValidateCacheableTypes(Logger); } } if (Manifest != null) { AssemblyDateTime = UhtUtilities.GetLatestAssemblyDateTime(Manifest.UhtPlugins); } Logger.LogInformation("UHT compiled-in object format {CompiledInObjectFormat}", CompiledInObjectFormat); })
```

<a id="sym-19307"></a>

## StepPrepareModules

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2094 · method

```
StepPrepareModules()
```

AST · строки 2094–2111

```
2096 Если ManifestFile == null || ManifestFile.Manifest == null
2098   Завершает вызов без значения
2101 Вызывает Try(ManifestFile.MessageSource, () => { Logger.LogTrace("Step - Prepare Modules"); foreach (UHTManifest.Module manifestModule in ManifestFile.Manifest.Modules) { UhtModule module = new(this, manifestModule); _modules.Add(module); } })
```

<a id="sym-19308"></a>

## StepPrepareHeaders

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2113 · method

```
StepPrepareHeaders()
```

AST · строки 2113–2139

```
2115 Если ManifestFile == null
2117   Завершает вызов без значения
2120 Вызывает Try(ManifestFile.MessageSource, () => { Logger.LogTrace("Step - Prepare Headers"); foreach (UhtModule module in Modules) { module.PrepareHeaders(headerFile => { _headerFiles.Add(headerFile); _headerFileDictionary.Add(Path.GetFileName(headerFile.FilePath), headerFile); }); } // Locate the NoExportTypes.h file if (_headerFileDictionary.TryGetValue("NoExportTypes.h", out UhtHeaderFile? noExportTypes)) { NoExportTypesHeader = noExportTypes; } })
```

<a id="sym-19309"></a>

## StepParseHeaders

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2141 · method

```
StepParseHeaders()
```

AST · строки 2141–2178

```
2143 Если HasErrors
2145   Завершает вызов без значения
2148 Вызывает Logger.LogDebug("Step - Parse Headers")
2149 Вызывает ForEachHeader(headerFile => { headerFile.ReadFromCache(); if (!headerFile.WasCached) { headerFile.Read(); UhtHeaderFileParser.Parse(headerFile); if (EnableInputCacheWrite && !headerFile.WasCached) { try { //using MemoryStream stream = new MemoryStream(); using UhtInputCacheWriter writer = new(headerFile); headerFile.InputCacheEntry = writer.WriteHeader(headerFile.InputCacheEntry.LastWriteTimeUtc); } catch (Exception ex) { Logger.LogInformation(ex, "File {Filename} failed to serialize to input cache: {Message}", headerFile.FilePath, ex.Message); FilesCacheWriteErrors.Increment(); } } if (ReportEmptyHeaders) { Logger.LogWarning("Header '{Filename}' was parsed but contains no definitions.", headerFile.FilePath); } } }, true)
```

<a id="sym-19310"></a>

## StepWriteInputCache

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2180 · method

```
StepWriteInputCache()
```

AST · строки 2180–2209

```
2182 Если HasErrors
2184   Завершает вызов без значения
2187 Если EnableInputCacheWrite
2189   Вызывает Logger.LogDebug("Step - Write Input Caches")
2190   Объявляет — List<Task> tasks = [];
2191   Перебор — foreach (UhtModule module in Modules)
2193     Объявляет — bool isDirty = false;
2194     Перебор — foreach (UhtHeaderFile header in module.Headers)
2196       Если !header.WasCached
2198         Записывает в isDirty значение true
2199         Выходит из ближайшего цикла или switch — break;
2202     Если isDirty
2204       Вызывает tasks.Add(Task.Factory.StartNew(() => { UhtInputCache.Write(module, ConfigData.Span); }, CancellationToken.None, TaskCreationOptions.None, TaskScheduler.Default))
2207   Записывает в _inputCacheWriteTasks значение [.. tasks]
```

<a id="sym-19311"></a>

## StepPopulateTypeTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2211 · method

```
StepPopulateTypeTable()
```

AST · строки 2211–2224

```
2213 Вызывает Try(null, () => { Logger.LogDebug("Step - Populate symbol table"); _sourceNameSymbolTable = new UhtSymbolTable(TypeCount); _engineNameSymbolTable = new UhtSymbolTable(TypeCount); PopulateSymbolTable(); ResolveWellKnownTypes(); })
```

<a id="sym-19312"></a>

## StepBindSuperAndBases

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2226 · method

```
StepBindSuperAndBases()
```

AST · строки 2226–2230

```
2228 Вызывает Logger.LogTrace("Step - Bind super and bases")
2229 Вызывает ForEachHeader(headerFile => headerFile.BindSuperAndBases(), true)
```

<a id="sym-19313"></a>

## StepResolveBases

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2232 · method

```
StepResolveBases()
```

AST · строки 2232–2236

```
2234 Вызывает Logger.LogTrace("Step - Resolve bases")
2235 Вызывает ResolveAllHeaders(UhtResolvePhase.Bases)
```

<a id="sym-19314"></a>

## StepResolveInvalidCheck

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2238 · method

```
StepResolveInvalidCheck()
```

AST · строки 2238–2242

```
2240 Вызывает Logger.LogTrace("Step - Resolve invalid check")
2241 Вызывает ResolveAllHeaders(UhtResolvePhase.InvalidCheck)
```

<a id="sym-19315"></a>

## StepResolveProperties

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2244 · method

```
StepResolveProperties()
```

AST · строки 2244–2248

```
2246 Вызывает Logger.LogTrace("Step - Resolve properties")
2247 Вызывает ResolveAllHeaders(UhtResolvePhase.Properties)
```

<a id="sym-19316"></a>

## StepResolveFinal

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2250 · method

```
StepResolveFinal()
```

AST · строки 2250–2254

```
2252 Вызывает Logger.LogTrace("Step - Resolve final")
2253 Вызывает ResolveAllHeaders(UhtResolvePhase.Final)
```

<a id="sym-19317"></a>

## StepResolveValidate

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2256 · method

```
StepResolveValidate()
```

AST · строки 2256–2260

```
2258 Вызывает Logger.LogTrace("Step - Resolve validate")
2259 Вызывает ForEachHeader(headerFile => headerFile.Validate(UhtValidationOptions.None), true)
```

<a id="sym-19318"></a>

## StepCollectReferences

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2262 · method

```
StepCollectReferences()
```

AST · строки 2262–2266

```
2264 Вызывает Logger.LogTrace("Step - Collect references")
2265 Вызывает ForEachHeader(headerFile => headerFile.CollectReferences(), true)
```

<a id="sym-19319"></a>

## StepLinkModules

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2268 · method

```
StepLinkModules()
```

AST · строки 2268–2301

```
2270 Вызывает Log.Logger.LogTrace("Step - Link modules")
2272 Перебор — foreach (UhtModule module in Modules)
2274   Объявляет — Dictionary<UhtModule, int> referencedModules = module.Headers.SelectMany(h => h.References.Modules) .Distinct() .OrderBy(m => m.ShortName) .Select((module, index) => (module, index)) .ToDictionary();
2280   Если TargetSettings?.ValidateModuleDependencies is true && IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
2282     Перебор — foreach (UhtModule otherModule in referencedModules.Keys)
2284       Если !module.UBTModuleDependencies.Contains(otherModule.ShortName)
2286         Вызывает this.LogError($"Module {module.ShortName} needs a link dependency on module {otherModule.ShortName} to link UObjects, but it does not have one.")
2292   Объявляет — Dictionary<UhtObject, int> linkableObjects = module.Packages.SelectMany(p => p.Children.OfType<UhtObject>().Where(o => o.AlternateObject is null && o is not UhtPartial)) // Objects whose outer is not a package but which need to be registered .Concat(module.Headers.SelectMany(h => h.References.Singletons).Where(o => o.Package != o.Outer)) .OrderBy(o => (o.LinkOrder, o.SourceName, o.Outer!.SourceName)) .Select((obj, index) => (obj, index)) .ToDictionary();
2299   Записывает в module.Linking значение new UhtModuleLinking(referencedModules, linkableObjects)
```

<a id="sym-19320"></a>

## ResolveAllHeaders

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2303 · method

```
ResolveAllHeaders(UhtResolvePhase resolvePhase)
```

AST · строки 2303–2316

```
2305 Вызывает ForEachHeader(headerFile => headerFile.Resolve(resolvePhase), resolvePhase.IsMultiThreadedResolvePhase())
2306 Если resolvePhase == UhtResolvePhase.InvalidCheck
2308   Перебор — foreach (UhtModule module in Modules)
2310     Перебор — foreach (UhtPackage package in module.Packages)
2312       Вызывает package.RemoveInvalidChildren()
```

<a id="sym-19321"></a>

## TryHeader

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2318 · method

```
TryHeader(Action<UhtHeaderFile> action, UhtHeaderFile headerFile)
```

AST · строки 2318–2328

```
2320 Защищённый блок — try
2322   Вызывает action(headerFile)
2324   Обработчик исключения — catch (Exception e)
2326     Вызывает HandleException(headerFile.MessageSource, e)
```

<a id="sym-19322"></a>

## FindRegularEnumValue

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2357 · method

```
FindRegularEnumValue(string name)
```

AST · строки 2357–2378

```
2364 Если _fullEnumValueLookup.TryGetValue(name, out EnumAndValue value)
2366   Если value.Value != -1
2368     Возвращает value.Enum
2372 Если !name.Contains("::", StringComparison.Ordinal) && _shortEnumValueLookup.TryGetValue(name, out UhtEnum? enumObj)
2374   Возвращает enumObj
2377 Возвращает null
```

<a id="sym-19323"></a>

## ValidateFindOptions

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2586 · method

```
ValidateFindOptions(UhtFindOptions options)
```

AST · строки 2586–2608

```
2588 Если !options.HasAnyFlags(UhtFindOptions.EngineName | UhtFindOptions.SourceName)
2590   Выбрасывает исключение — throw new UhtIceException("Either EngineName or SourceName must be specified in the options");
2593 Если options.HasAnyFlags(UhtFindOptions.CaseCompare) && options.HasAnyFlags(UhtFindOptions.CaselessCompare)
2595   Выбрасывает исключение — throw new UhtIceException("Both CaseCompare and CaselessCompare can't be specified as FindType options");
2598 Объявляет — UhtFindOptions typeOptions = options & UhtFindOptions.TypesMask;
2599 Если typeOptions == 0
2601   Выбрасывает исключение — throw new UhtIceException("No type options specified");
2604 Если !_symbolTablePopulated
2606   Выбрасывает исключение — throw new UhtIceException("Symbol table has not been populated, don't call FindType until headers are parsed.");
```

<a id="sym-19324"></a>

## FindTypeError

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2617 · method

```
FindTypeError(IUhtMessageSite messageSite, int lineNumber, UhtFindOptions options, string name)
```

AST · строки 2617–2646

```
2619 Объявляет — List<string> types = [];
2620 Если options.HasAnyFlags(UhtFindOptions.Enum)
2622   Вызывает types.Add("'enum'")
2624 Если options.HasAnyFlags(UhtFindOptions.ScriptStruct)
2626   Вызывает types.Add("'struct'")
2628 Если options.HasAnyFlags(UhtFindOptions.Class)
2630   Вызывает types.Add("'class'")
2632 Если options.HasAnyFlags(UhtFindOptions.DelegateFunction)
2634   Вызывает types.Add("'delegate'")
2636 Если options.HasAnyFlags(UhtFindOptions.Function)
2638   Вызывает types.Add("'function'")
2640 Если options.HasAnyFlags(UhtFindOptions.Property)
2642   Вызывает types.Add("'property'")
2645 Вызывает messageSite.LogError(lineNumber, $"Unable to find {UhtUtilities.MergeTypeNames(types, "or")} with name '{name}'")
```

<a id="sym-19325"></a>

## ReplaceTypeInSymbolTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2655 · method

```
ReplaceTypeInSymbolTable(UhtType oldType, UhtType newType)
```

AST · строки 2655–2662

```
2657 Вызывает _sourceNameSymbolTable.Replace(oldType, newType, oldType.SourceName)
2658 Если oldType.EngineType.HasEngineName()
2660   Вызывает _engineNameSymbolTable.Replace(oldType, newType, oldType.EngineName)
```

<a id="sym-19326"></a>

## HideTypeInSymbolTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2668 · method

```
HideTypeInSymbolTable(UhtType typeToHide)
```

AST · строки 2668–2675

```
2670 Вызывает _sourceNameSymbolTable.Hide(typeToHide, typeToHide.SourceName)
2671 Если typeToHide.EngineType.HasEngineName()
2673   Вызывает _engineNameSymbolTable.Hide(typeToHide, typeToHide.EngineName)
```

<a id="sym-19327"></a>

## PopulateSymbolTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2677 · method

```
PopulateSymbolTable()
```

AST · строки 2677–2695

```
2679 Перебор — foreach (UhtHeaderFile headerFile in _headerFiles)
2681   Перебор — foreach (UhtType child in headerFile.Children)
2683     Если child.Outer is UhtPackage package
2685       Вызывает package.AddChildDirectly(child)
2688     Иначе
2689       Выбрасывает исключение — throw new UhtIceException($"Type \"{child.SourceName}\" is a root level type but does not have a package outer");
2691     Вызывает AddTypeToSymbolTable(child)
2694 Записывает в _symbolTablePopulated значение true
```

<a id="sym-19328"></a>

## AddTypeToSymbolTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2697 · method

```
AddTypeToSymbolTable(UhtType type)
```

AST · строки 2697–2772

```
2699 Объявляет — UhtEngineType engineExtendedType = type.EngineType;
2701 Если type is UhtEnum enumObj
2719   Объявляет — bool addShortNames = enumObj.CppForm == UhtEnumCppForm.Namespaced || enumObj.CppForm == UhtEnumCppForm.EnumClass;
2720   Объявляет — string checkName = $"{enumObj.SourceName}::";
2721   Перебор — foreach (UhtEnumValue value in enumObj.EnumValues)
2723     Если !_fullEnumValueLookup.TryAdd(value.Name, new EnumAndValue { Enum = enumObj, Value = value.Value })
2727     Если addShortNames
2729       Если value.Name.StartsWith(checkName, StringComparison.Ordinal)
2731         Вызывает _shortEnumValueLookup.TryAdd(value.Name[checkName.Length..], enumObj)
2737 Если engineExtendedType.FindOptions() != 0
2739   Если engineExtendedType.MustNotBeReserved()
2741     Если s_reservedNames.Contains(type.EngineName)
2743       Вызывает type.HeaderFile.LogError(type.LineNumber, $"{engineExtendedType.CapitalizedText()} '{type.EngineName}' uses a reserved type name.")
2747   Если engineExtendedType.HasEngineName() && engineExtendedType.MustBeUnique()
2749     Объявляет — UhtType? existingType = _engineNameSymbolTable.FindCaselessType(null, engineExtendedType.MustBeUniqueFindOptions(), type.EngineName);
2750     Если existingType != null
2752       Вызывает type.HeaderFile.LogError(type.LineNumber, $"{engineExtendedType.CapitalizedText()} '{type.SourceName}' shares engine name '{type.EngineName}' with " + $"{existingType.EngineType.LowercaseText()} '{existingType.SourceName}' in {existingType.HeaderFile.FilePath}({existingType.LineNumber})")
2758   Вызывает _sourceNameSymbolTable.Add(type, type.SourceName)
2759   Если engineExtendedType.HasEngineName()
2761     Вызывает _engineNameSymbolTable.Add(type, type.EngineName)
2765 Если engineExtendedType.AddChildrenToSymbolTable()
2767   Перебор — foreach (UhtType child in type.Children)
2769     Вызывает AddTypeToSymbolTable(child)
```

<a id="sym-19329"></a>

## TopologicalHeaderVisit

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2783 · method

```
TopologicalHeaderVisit(List<TopologicalState> states, UhtHeaderFile visit, List<UhtHeaderFile> headerStack)
```

AST · строки 2783–2824

```
2785 Вызывает headerStack.Add(visit)
2786 Выбор ветви — switch (states[visit.HeaderFileTypeIndex])
2787   Операция — { case TopologicalState.Unmarked: states[visit.HeaderFileTypeIndex] = TopologicalState.Temporary; foreach (UhtHeaderFile referenced in visit.ReferencedHeadersNoLock) { TopologicalHeaderVisit(states, referenced, headerStack); } states[visit.HeaderFileTypeIndex] = TopologicalState.Permanent; _sortedHeaderFiles.Add(visit); break; case TopologicalState.Temporary: { int index = headerStack.IndexOf(visit); if (index == -1 || index == headerStack.Count - 1) { throw new UhtIceException("Error locating include file loop"); } index++; visit.LogError("Circular dependency detected:"); UhtHeaderFile previous = visit; for (int loopIndex = index; loopIndex < headerStack.Count; loopIndex++) { UhtHeaderFile next = headerStack[loopIndex]; previous.LogError($"includes/requires '{next.FilePath}'"); previous = next; } } break; case TopologicalState.Permanent: break; default: throw new UhtIceException("Unknown topological state"); }
2823 Вызывает headerStack.RemoveAt(headerStack.Count - 1)
```

<a id="sym-19330"></a>

## TopologicalSortHeaderFiles

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2826 · method

```
TopologicalSortHeaderFiles()
```

AST · строки 2826–2849

```
2828 Вызывает Try(null, () => { Logger.LogTrace("Step - Topological Sort Header Files"); // Initialize a scratch table for topological states _sortedHeaderFiles.Capacity = HeaderFileTypeCount; List<TopologicalState> states = new(HeaderFileTypeCount); for (int index = 0; index < HeaderFileTypeCount; ++index) { states.Add(TopologicalState.Unmarked); } List<UhtHeaderFile> headerStack = new(32); // arbitrary capacity foreach (UhtHeaderFile headerFile in HeaderFiles) { if (states[headerFile.HeaderFileTypeIndex] == TopologicalState.Unmarked) { TopologicalHeaderVisit(states, headerFile, headerStack); } } })
```

<a id="sym-19331"></a>

## TopologicalStructVisitChildren

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2851 · method

```
TopologicalStructVisitChildren(List<TopologicalState> states, UhtHeaderFile visit, List<UhtStruct> structStack)
```

AST · строки 2851–2860

```
2853 Перебор — foreach (UhtType child in visit.Children)
2855   Если child is UhtStruct childStruct
2857     Вызывает TopologicalStructVisit(states, childStruct, structStack)
```

<a id="sym-19332"></a>

## TopologicalStructVisitChildren

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2862 · method

```
TopologicalStructVisitChildren(List<TopologicalState> states, UhtType visit, List<UhtStruct> structStack)
```

AST · строки 2862–2871

```
2864 Перебор — foreach (UhtType child in visit.Children)
2866   Если child is UhtStruct childStruct
2868     Вызывает TopologicalStructVisit(states, childStruct, structStack)
```

<a id="sym-19333"></a>

## TopologicalStructVisit

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2873 · method

```
TopologicalStructVisit(List<TopologicalState> states, UhtStruct visit, List<UhtStruct> structStack)
```

AST · строки 2873–2925

```
2875 Вызывает structStack.Add(visit)
2876 Выбор ветви — switch (states[visit.ObjectTypeIndex])
2877   Операция — { case TopologicalState.Unmarked: states[visit.ObjectTypeIndex] = TopologicalState.Temporary; if (visit.Super != null) { TopologicalStructVisit(states, visit.Super, structStack); } foreach (UhtStruct baseStruct in visit.Bases) { TopologicalStructVisit(states, baseStruct, structStack); } if (visit is UhtClass classObj) { foreach (UhtStruct verseInterface in classObj.VerseInterfaces) { TopologicalStructVisit(states, verseInterface, structStack); } } TopologicalStructVisitChildren(states, visit, structStack); states[visit.ObjectTypeIndex] = TopologicalState.Permanent; break; case TopologicalState.Temporary: { int index = structStack.IndexOf(visit); if (index == -1 || index == structStack.Count - 1) { throw new UhtIceException("Error locating struct loop"); } index++; visit.LogError("Recursive class/struct definition:"); UhtStruct previous = visit; for (int loopIndex = index; loopIndex < structStack.Count; loopIndex++) { UhtStruct next = structStack[loopIndex]; previous.LogError($"'{previous.SourceName}' inherits '{next.SourceName}'"); previous = next; } } break; case TopologicalState.Permanent: break; default: throw new UhtIceException("Unknown topological state"); }
2924 Вызывает structStack.RemoveAt(structStack.Count - 1)
```

<a id="sym-19334"></a>

## RecursiveStructCheck

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2927 · method

```
RecursiveStructCheck()
```

AST · строки 2927–2946

```
2929 Вызывает Try(null, () => { Logger.LogTrace("Step - Check for recursive structs"); // Initialize a scratch table for topological states List<TopologicalState> states = new(ObjectTypeCount); for (int index = 0; index < ObjectTypeCount; ++index) { states.Add(TopologicalState.Unmarked); } List<UhtStruct> structStack = new(32); // arbitrary capacity foreach (UhtHeaderFile headerFile in HeaderFiles) { TopologicalStructVisitChildren(states, headerFile, structStack); } })
```

<a id="sym-19335"></a>

## ValidateScriptStructOkForNet

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 2960 · method

```
ValidateScriptStructOkForNet(UhtProperty referencingProperty, UhtScriptStruct referencedScriptStruct)
```

AST · строки 2960–3003

```
2964 Под блокировкой — lock (_scriptStructsValidForNet)
2966   Если _scriptStructsValidForNet.Contains(referencedScriptStruct)
2968     Возвращает true
2972 Объявляет — bool isStructValid = true;
2975 Объявляет — UhtScriptStruct? superScriptStruct = referencedScriptStruct.SuperScriptStruct;
2976 Если superScriptStruct != null
2978   Если !ValidateScriptStructOkForNet(referencingProperty, superScriptStruct)
2980     Записывает в isStructValid значение false
2985 Перебор — foreach (UhtProperty property in referencedScriptStruct.Properties)
2987   Если !property.ValidateStructPropertyOkForNet(referencingProperty)
2989     Записывает в isStructValid значение false
2990     Выходит из ближайшего цикла или switch — break;
2995 Если isStructValid
2997   Под блокировкой — lock (_scriptStructsValidForNet)
2999     Вызывает _scriptStructsValidForNet.Add(referencedScriptStruct)
3002 Возвращает isStructValid
```

<a id="sym-19336"></a>

## SetExporterStatus

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 3013 · method

```
SetExporterStatus(string name, bool enabled)
```

AST · строки 3013–3016

```
3015 Записывает в _exporterStates[name] значение enabled
```

<a id="sym-19337"></a>

## IsPluginEnabled

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 3024 · method

```
IsPluginEnabled(string pluginName, bool includeTargetCheck)
```

AST · строки 3024–3074

```
3026 Если _projectJson == null && ProjectDirectory != null && ProjectFile != null
3028   Если ReadSource(ProjectFile, out UhtPoolBuffer<char> contents)
3030     Записывает в _projectJson значение JsonDocument.Parse(contents.Memory)
3031     Вызывает UhtPoolBuffers.Return<char>(contents)
3035 Если _projectJson == null
3037   Возвращает false
3040 Объявляет — JsonObject rootObject = new(_projectJson.RootElement);
3041 Если rootObject.TryGetObjectArrayField("Plugins", out JsonObject[]? plugins)
3043   Перебор — foreach (JsonObject plugin in plugins)
3045     Если !plugin.TryGetStringField("Name", out string? testPluginName) || !String.Equals(pluginName, testPluginName, StringComparison.OrdinalIgnoreCase)
3047       Переходит к следующей итерации — continue;
3049     Если !plugin.TryGetBoolField("Enabled", out bool enabled) || !enabled
3051       Возвращает false
3053     Если includeTargetCheck && Manifest != null
3055       Если plugin.TryGetStringArrayField("TargetAllowList", out string[]? allowList)
3057         Если allowList.Contains(Manifest.TargetName, StringComparer.OrdinalIgnoreCase)
3059           Возвращает true
3062       Если plugin.TryGetStringArrayField("TargetDenyList", out string[]? denyList)
3064         Если denyList.Contains(Manifest.TargetName, StringComparer.OrdinalIgnoreCase)
3066           Возвращает false
3070     Возвращает true
3073 Возвращает false
```

<a id="sym-19338"></a>

## StepExport

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSession.cs, строка 3076 · method

```
StepExport()
```

AST · строки 3076–3145

```
3078 Объявляет — HashSet<string> externalDependencies = [];
3079 Вызывает Try(null, () => { Logger.LogDebug("Step - Exports"); foreach (UhtExporter exporter in ExporterTable) { if (!_exporterStates.TryGetValue(exporter.Name, out bool run)) { run = Config!.IsExporterEnabled(exporter.Name) || (exporter.Options.HasAnyFlags(UhtExporterOptions.Default) && !NoDefaultExporters); } UHTManifest.Module? pluginModule = null; if (!String.IsNullOrEmpty(exporter.ModuleName)) { foreach (UHTManifest.Module module in Manifest!.Modules) { if (String.Equals(module.Name, exporter.ModuleName, StringComparison.OrdinalIgnoreCase)) { pluginModule = module; break; } } if (pluginModule == null) { // Downgraded from a warning, due to the inability to override // the exporter via .ini per build configuration, and due to FN Cook // Process this has been downgraded from warn to info. Logger.LogInformation("Exporter \"{ExporterName}\" skipped because module \"{ModuleName}\" was not found in manifest", exporter.Name, exporter.ModuleName); continue; } } if (run) { Logger.LogDebug("       Running exporter {ExporterName}", exporter.Name); UhtExportFactory factory = new(this, pluginModule, exporter); factory.Run(); foreach (UhtExportFactory.Output output in factory.Outputs) { if (output.Saved) { FilesWritten.Increment(); } } foreach (string dep in factory.ExternalDependencies) { externalDependencies.Add(dep); } } else { Logger.LogDebug("       Exporter {ExporterName} skipped", exporter.Name); } } // Save the collected external dependencies if (!String.IsNullOrEmpty(Manifest!.ExternalDependenciesFile)) { using StreamWriter output = new(Manifest!.ExternalDependenciesFile); foreach (string dep in externalDependencies) { output.WriteLine(dep); } } })
```

<a id="sym-19339"></a>

## AppendTabs

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 31 · method

```
AppendTabs(this StringBuilder builder, int tabs)
```

AST · строки 31–42

```
33 Если tabs < 0 || tabs > TabsString.Length
35   Выбрасывает исключение — throw new ArgumentOutOfRangeException($"Number of tabs specified must be between 0 and {TabsString.Length - 1} inclusive");
37 Иначе
37   Если tabs > 0
39     Вызывает builder.Append(TabsString.Span[..tabs])
41 Возвращает builder
```

<a id="sym-19340"></a>

## AppendSpaces

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 51 · method

```
AppendSpaces(this StringBuilder builder, int spaces)
```

AST · строки 51–62

```
53 Если spaces < 0 || spaces > SpacesString.Length
55   Выбрасывает исключение — throw new ArgumentOutOfRangeException($"Number of spaces specified must be between 0 and {SpacesString.Length - 1} inclusive");
57 Иначе
57   Если spaces > 0
59     Вызывает builder.Append(SpacesString.Span[..spaces])
61 Возвращает builder
```

<a id="sym-19341"></a>

## AppendEach

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 72 · method

```
AppendEach(this StringBuilder builder, IReadOnlyCollection<T> items, Action<StringBuilder, T> transform)
```

AST · строки 72–79

```
74 Перебор — foreach (T item in items)
76   Вызывает transform(builder, item)
78 Возвращает builder
```

<a id="sym-19342"></a>

## AppendEach

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 91 · method

```
AppendEach(this StringBuilder builder, IReadOnlyCollection<T> items, Action<StringBuilder> prefix, Action<StringBuilder, T> transform, Action<StringBuilder> suffix)
```

AST · строки 91–104

```
93 Если items.Count == 0
95   Возвращает builder
97 Вызывает prefix(builder)
98 Перебор — foreach (T item in items)
100   Вызывает transform(builder, item)
102 Вызывает suffix(builder)
103 Возвращает builder
```

<a id="sym-19343"></a>

## AppendArrayView

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 114 · method

```
AppendArrayView(this StringBuilder builder, UhtCppIdentifier identifier, int tabs, string? endl)
```

AST · строки 114–117

```
116 Возвращает builder.AppendTabs(tabs).Append($"MakeArrayView({identifier}){endl}")
```

<a id="sym-19344"></a>

## AppendUTF8LiteralString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 126 · method

```
AppendUTF8LiteralString(this StringBuilder builder, bool useText, string? text)
```

AST · строки 126–141

```
128 Если !useText
130   Вызывает builder.Append("nullptr")
132 Иначе
132   Если text == null
134     Вызывает builder.Append("")
137   Иначе
138     Вызывает builder.AppendUTF8LiteralString(text)
140 Возвращает builder
```

<a id="sym-19345"></a>

## AppendUTF8LiteralString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 149 · method

```
AppendUTF8LiteralString(this StringBuilder builder, string? text)
```

AST · строки 149–160

```
151 Если text == null
153   Вызывает builder.Append("\"\"")
156 Иначе
157   Вызывает builder.AppendUTF8LiteralString(new StringView(text))
159 Возвращает builder
```

<a id="sym-19346"></a>

## AppendUTF8LiteralString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 168 · method

```
AppendUTF8LiteralString(this StringBuilder builder, StringView text)
```

AST · строки 168–276

```
170 Вызывает builder.Append('\"')
172 Объявляет — ReadOnlySpan<char> span = text.Span;
173 Объявляет — int length = span.Length;
175 Если length > 0
178   Объявляет — bool trailingHex = false;
179   Объявляет — int index = 0;
180   Цикл с условием — while (true)
183     Объявляет — int startIndex = index;
184     Цикл с условием — while (index < length)
186       Объявляет — char cskip = span[index];
187       Если cskip < 31 || cskip > 127 || cskip == '"' || cskip == '\\'
189         Выходит из ближайшего цикла или switch — break;
191       Операция — ++index
195     Если startIndex < index
198       Если trailingHex && UhtFCString.IsHexDigit(span[startIndex])
200         Вызывает builder.Append("\"\"")
202       Вызывает builder.Append(span[startIndex..index])
206     Если index == length
208       Выходит из ближайшего цикла или switch — break;
212     Объявляет — char c = span[index++];
213     Выбор ветви — switch (c)
214       Операция — { case '\r': trailingHex = false; break; case '\n': trailingHex = false; builder.Append("\\n"); break; case '\\': trailingHex = false; builder.Append("\\\\"); break; case '\"': trailingHex = false; builder.Append("\\\""); break; default: if (c < 31) { trailingHex = true; builder.Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", (uint)c); } else { trailingHex = false; if (Char.IsHighSurrogate(c)) { if (index == length) { builder.Append('?'); break; } char clow = span[index]; if (Char.IsLowSurrogate(clow)) { ++index; builder.AppendEscapedUtf32((ulong)Char.ConvertToUtf32(c, clow)); trailingHex = true; } else { builder.Append('?'); } } else if (Char.IsLowSurrogate(c)) { builder.Append('?'); } else { builder.AppendEscapedUtf32(c); trailingHex = true; } } break; }
274 Вызывает builder.Append('\"')
275 Возвращает builder
```

<a id="sym-19347"></a>

## AppendEscapedUtf32

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 284 · method

```
AppendEscapedUtf32(this StringBuilder builder, ulong c)
```

AST · строки 284–313

```
286 Если c < 0x80
288   Вызывает builder .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", c)
291 Иначе
291   Если c < 0x800
293     Вызывает builder .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0xC0 + (c >> 6)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + (c & 0x3f))
297   Иначе
297     Если c < 0x10000
299       Вызывает builder .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0xE0 + (c >> 12)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + ((c >> 6) & 0x3f)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + (c & 0x3f))
305     Иначе
306       Вызывает builder .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0xF0 + (c >> 18)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + ((c >> 12) & 0x3f)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + ((c >> 6) & 0x3f)) .Append("\\x").AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", 0x80 + (c & 0x3f))
312 Возвращает builder
```

<a id="sym-19348"></a>

## AppendClassSourceNameOrInterfaceName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 322 · method

```
AppendClassSourceNameOrInterfaceName(this StringBuilder builder, UhtClass classObj)
```

AST · строки 322–325

```
324 Возвращает builder.Append(classObj.Namespace.FullSourceName).Append(classObj.NativeFunctionCallName)
```

<a id="sym-19349"></a>

## AppendClassSourceNameOrInterfaceProxyName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 334 · method

```
AppendClassSourceNameOrInterfaceProxyName(this StringBuilder builder, UhtClass classObj)
```

AST · строки 334–348

```
336 Выбор ветви — switch (classObj.ClassType)
337   Операция — { case UhtClassType.Class: case UhtClassType.VModule: return builder.Append(classObj.SourceName); case UhtClassType.NativeInterface: return builder.Append(classObj.SourceName).Append(UhtNames.VerseProxySuffix); case UhtClassType.Interface: return builder.Append('I').Append(classObj.SourceName[1..]).Append(UhtNames.VerseProxySuffix); default: throw new NotImplementedException(); }
```

<a id="sym-19350"></a>

## AppendEncodedVerseName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 356 · method

```
AppendEncodedVerseName(this StringBuilder builder, ReadOnlySpan<char> name)
```

AST · строки 356–420

```
358 Объявляет — bool isFirstChar = true;
359 Цикл с условием — while (!name.IsEmpty)
361   Объявляет — char c = name[0];
362   Записывает в name значение name[1..]
364   Если (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9' && !isFirstChar)
368     Вызывает builder.Append(c)
370   Иначе
370     Если c == '[' && !name.IsEmpty && name[0] == ']'
372       Записывает в name значение name[1..]
373       Вызывает builder.Append("_K")
375     Иначе
375       Если c == '-' && !name.IsEmpty && name[0] == '>'
377         Записывает в name значение name[1..]
378         Вызывает builder.Append("_T")
380       Иначе
380         Если c == '_'
382           Вызывает builder.Append("__")
384         Иначе
384           Если c == '('
386             Вызывает builder.Append("_L")
388           Иначе
388             Если c == ','
390               Вызывает builder.Append("_M")
392             Иначе
392               Если c == ':'
394                 Вызывает builder.Append("_N")
396               Иначе
396                 Если c == '^'
398                   Вызывает builder.Append("_P")
400                 Иначе
400                   Если c == '?'
402                     Вызывает builder.Append("_Q")
404                   Иначе
404                     Если c == ')'
406                       Вызывает builder.Append("_R")
408                     Иначе
408                       Если c == '\''
410                         Вызывает builder.Append("_U")
413                       Иначе
414                         Вызывает builder.Append('_').AppendFormat(CultureInfo.InvariantCulture, "{0:x2}", (uint)c)
417   Записывает в isFirstChar значение false
419 Возвращает builder
```

<a id="sym-19351"></a>

## StringBuilderCache

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 460 · method

```
StringBuilderCache(int capacity, int initialBufferSize)
```

Границы Ctags · строки 460–465

```
462 Записывает в _capacity значение capacity
463 Записывает в _initialBufferSize значение initialBufferSize
464 Записывает в _stack значение new Stack<StringBuilder>(_capacity)
```

<a id="sym-19352"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 471 · method

```
Borrow()
```

AST · строки 471–482

```
473 Под блокировкой — lock (_stack)
475   Если _stack.Count > 0
477     Возвращает _stack.Pop()
481 Возвращает new StringBuilder(_initialBufferSize)
```

<a id="sym-19353"></a>

## Return

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 488 · method

```
Return(StringBuilder builder)
```

AST · строки 488–499

```
491 Вызывает builder.Clear()
492 Под блокировкой — lock (_stack)
494   Если _stack.Count < _capacity
496     Вызывает _stack.Push(builder)
```

<a id="sym-19354"></a>

## BorrowStringBuilder

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 523 · method

```
BorrowStringBuilder(StringBuilderCache cache)
```

Границы Ctags · строки 523–527

```
525 Записывает в Cache значение cache
526 Записывает в StringBuilder значение Cache.Borrow()
```

<a id="sym-19355"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderExtensions.cs, строка 532 · method

```
Dispose()
```

AST · строки 532–535

```
534 Вызывает Cache.Return(StringBuilder)
```

<a id="sym-19356"></a>

## AppendMetaDataArrayView

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 29 · method

```
AppendMetaDataArrayView(this StringBuilder builder, UhtMetaData metaData, UhtCppIdentifier identifier, int tabs, string endl)
```

AST · строки 29–36

```
31 Если metaData.IsEmpty()
33   Возвращает builder.AppendTabs(tabs).Append("{}").Append(endl)
35 Возвращает builder.AppendTabs(tabs).Append($"MakeArrayView({identifier}_MetaData)").Append(endl)
```

<a id="sym-19357"></a>

## AppendMetaDataParams

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 45 · method

```
AppendMetaDataParams(this StringBuilder builder, UhtType type, UhtCppIdentifier identifier)
```

AST · строки 45–48

```
47 Возвращает AppendMetaDataParams(builder, type.MetaData, identifier)
```

<a id="sym-19358"></a>

## AppendMetaDataParams

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 57 · method

```
AppendMetaDataParams(this StringBuilder builder, UhtMetaData? metaData, UhtCppIdentifier identifier)
```

AST · строки 57–67

```
59 Если metaData != null && !metaData.IsEmpty()
61   Возвращает builder.Append($"METADATA_PARAMS(UE_ARRAY_COUNT({identifier}_MetaData), {identifier}_MetaData)")
64 Иначе
65   Возвращает builder.Append("METADATA_PARAMS(0, nullptr)")
```

<a id="sym-19359"></a>

## AppendMetaData

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 77 · method

```
AppendMetaData(this StringBuilder builder, UhtType type, UhtCppIdentifier identifier, int tabs)
```

AST · строки 77–94

```
79 Если !type.MetaData.IsEmpty()
81   Объявляет — UhtSession session = type.Session;
82   Если session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
84     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", session.IsUsingMultipleCompiledInObjectFormats);
85     Вызывает builder.AppendMetaData(type, identifier, "UE::CodeGen::ConstInit::FMetaData", tabs)
87   Если session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
89     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", session.IsUsingMultipleCompiledInObjectFormats);
90     Вызывает builder.AppendMetaData(type, identifier, "UECodeGen_Private::FMetaDataPairParam", tabs)
93 Возвращает builder
```

<a id="sym-19360"></a>

## AppendMetaData

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 96 · method

```
AppendMetaData(this StringBuilder builder, UhtType type, UhtCppIdentifier identifier, string declType, int tabs)
```

AST · строки 96–117

```
98 Объявляет — bool isPartOfEngine = type.Module.IsPartOfEngine;
99 Объявляет — List<KeyValuePair<string, string>> sortedMetaData = type.MetaData.GetSorted();
100 Вызывает builder.AppendTabs(tabs).Append($"static constexpr {declType} {identifier}_MetaData[] = {{\r\n")
101 Перебор — foreach (KeyValuePair<string, string> kvp in sortedMetaData)
103   Объявляет — bool restricted = !isPartOfEngine && s_hiddenMetaDataNames.Contains(kvp.Key);
104   Если restricted
106     Вызывает builder.Append("#if !UE_BUILD_SHIPPING\r\n")
109   Вызывает builder.AppendTabs(tabs + 1).Append("{ ").AppendUTF8LiteralString(kvp.Key).Append(", ").AppendUTF8LiteralString(kvp.Value).Append(" },\r\n")
110   Если restricted
112     Вызывает builder.Append("#endif\r\n")
115 Вызывает builder.AppendTabs(tabs).Append("};\r\n")
116 Возвращает builder
```

<a id="sym-19361"></a>

## AppendConditionalMetaData

Source/Programs/Shared/EpicGames.UHT/Utils/UhtStringBuilderMetaDataExtensions.cs, строка 129 · method

```
AppendConditionalMetaData(this StringBuilder builder, UhtType type, UhtCppIdentifier identifier, IUhtPropertyMemberContext? propertyContext, UhtUsedDefineScopes<UhtProperty>? properties, int tabs)
```

AST · строки 129–146

```
131 Если !type.MetaData.IsEmpty() || (propertyContext != null && properties != null && properties.Instances.Any(x => !x.MetaData.IsEmpty()))
133   Вызывает builder.Append("#if WITH_METADATA\r\n")
134   Вызывает builder.AppendMetaData(type, identifier, tabs)
135   Если propertyContext != null && properties != null
137     Вызывает builder.AppendInstances(properties, (builder, property) => { property.AppendMetaData(builder, propertyContext, UhtNames.GetPropertyIdentifier(property), tabs); })
143   Вызывает builder.Append("#endif // WITH_METADATA\r\n")
145 Возвращает builder
```

<a id="sym-19362"></a>

## UhtSymbolTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 92 · method

```
UhtSymbolTable(int typeCount)
```

Границы Ctags · строки 92–95

```
94 Записывает в _symbols значение new Symbol[typeCount]
```

<a id="sym-19363"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 102 · method

```
Add(UhtType type, string name)
```

AST · строки 102–123

```
104 Если _casedDictionary.TryGetValue(name, out Lookup existing)
106   Вызывает AddExisting(type, existing.CasedIndex, existing.SymbolIndex)
107   Завершает вызов без значения
110 Объявляет — int casedIndex = ++_casedCount;
112 Если _caselessDictionary.TryGetValue(name, out int symbolIndex)
114   Вызывает _casedDictionary.Add(name, new Lookup { SymbolIndex = symbolIndex, CasedIndex = casedIndex })
115   Вызывает AddExisting(type, casedIndex, symbolIndex)
116   Завершает вызов без значения
119 Записывает в symbolIndex значение type.TypeIndex
120 Записывает в _symbols[symbolIndex] значение new Symbol { Type = type, MatchOptions = type.EngineType.FindOptions(), CasedIndex = casedIndex, NextIndex = 0, LastIndex = symbolIndex }
121 Вызывает _caselessDictionary.Add(name, symbolIndex)
122 Вызывает _casedDictionary.Add(name, new Lookup { SymbolIndex = symbolIndex, CasedIndex = casedIndex })
```

<a id="sym-19364"></a>

## Replace

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 134 · method

```
Replace(UhtType oldType, UhtType newType, string name)
```

AST · строки 134–148

```
136 Если _caselessDictionary.TryGetValue(name, out int symbolIndex)
138   Цикл — for (; symbolIndex != 0; symbolIndex = _symbols[symbolIndex].NextIndex)
140     Если _symbols[symbolIndex].Type == oldType
142       Записывает в _symbols[symbolIndex].Type значение newType
143       Завершает вызов без значения
147 Выбрасывает исключение — throw new UhtIceException("Attempt to replace a type that wasn't found");
```

<a id="sym-19365"></a>

## Hide

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 156 · method

```
Hide(UhtType typeToHide, string name)
```

AST · строки 156–170

```
158 Если _caselessDictionary.TryGetValue(name, out int symbolIndex)
160   Цикл — for (; symbolIndex != 0; symbolIndex = _symbols[symbolIndex].NextIndex)
162     Если _symbols[symbolIndex].Type == typeToHide
164       Записывает в _symbols[symbolIndex].MatchOptions значение 0
165       Завершает вызов без значения
169 Выбрасывает исключение — throw new UhtIceException("Attempt to hide a type that wasn't found");
```

<a id="sym-19366"></a>

## FindTypeSuperChain

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 268 · method

```
FindTypeSuperChain(UhtType startingType, UhtFindOptions options, ref Lookup lookup)
```

AST · строки 268–321

```
270 Объявляет — UhtType? currentType = startingType;
273 Цикл — for (; currentType != null; currentType = currentType.Outer)
275   Если currentType is UhtStruct structObj && structObj.EngineType.AddChildrenToSymbolTable()
277     Выходит из ближайшего цикла или switch — break;
282 Если currentType == null
284   Возвращает null
288 Если options.HasAnyFlags(UhtFindOptions.NoSelf) && currentType == startingType
290   Если currentType is UhtFunction
292     Если currentType.Outer is UhtStruct outerStructType
294       Записывает в currentType значение outerStructType
297     Иначе
298       Записывает в currentType значение null
302   Иначе
303     Записывает в currentType значение ((UhtStruct)currentType).Super
308 Цикл — for (; currentType != null; currentType = ((UhtStruct)currentType).Super)
310   Объявляет — UhtType? foundType = FindSymbolChain(currentType, options, ref lookup);
311   Если foundType != null
313     Возвращает foundType
315   Если options.HasAnyFlags(UhtFindOptions.NoParents)
317     Возвращает null
320 Возвращает null
```

<a id="sym-19367"></a>

## FindTypeOuterChain

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 330 · method

```
FindTypeOuterChain(UhtType startingType, UhtFindOptions options, ref Lookup lookup)
```

AST · строки 330–361

```
332 Объявляет — UhtType? currentType = startingType;
335 Если options.HasAnyFlags(UhtFindOptions.NoSelf) && currentType == startingType
337   Записывает в currentType значение currentType.Outer
341 Цикл — for (; currentType != null; currentType = currentType.Outer)
346   Если currentType is UhtPackage
348     Возвращает startingType != currentType ? FindSymbolChain(startingType.HeaderFile, options, ref lookup) : null
350   Объявляет — UhtType? foundType = FindSymbolChain(currentType, options, ref lookup);
351   Если foundType != null
353     Возвращает foundType
355   Если options.HasAnyFlags(UhtFindOptions.NoOuter)
357     Возвращает null
360 Возвращает null
```

<a id="sym-19368"></a>

## FindSymbolChain

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 370 · method

```
FindSymbolChain(UhtType owner, UhtFindOptions options, ref Lookup lookup)
```

AST · строки 370–380

```
372 Цикл — for (int index = lookup.SymbolIndex; index != 0; index = _symbols[index].NextIndex)
374   Если IsMatch(options, index, lookup.CasedIndex) && _symbols[index].Type.Outer == owner
376     Возвращает _symbols[index].Type
379 Возвращает null
```

<a id="sym-19369"></a>

## FindSymbolChain

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 389 · method

```
FindSymbolChain(UhtHeaderFile header, UhtFindOptions options, ref Lookup lookup)
```

AST · строки 389–400

```
391 Цикл — for (int index = lookup.SymbolIndex; index != 0; index = _symbols[index].NextIndex)
394   Если IsMatch(options, index, lookup.CasedIndex) && _symbols[index].Type.HeaderFile == header && _symbols[index].Type.Outer is UhtPackage
396     Возвращает _symbols[index].Type
399 Возвращает null
```

<a id="sym-19370"></a>

## AddExisting

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 408 · method

```
AddExisting(UhtType type, int casedIndex, int symbolIndex)
```

AST · строки 408–414

```
410 Объявляет — int typeIndex = type.TypeIndex;
411 Записывает в _symbols[typeIndex] значение new Symbol { Type = type, MatchOptions = type.EngineType.FindOptions(), CasedIndex = casedIndex, NextIndex = 0, LastIndex = 0 }
412 Записывает в _symbols[_symbols[symbolIndex].LastIndex].NextIndex значение typeIndex
413 Записывает в _symbols[symbolIndex].LastIndex значение typeIndex
```

<a id="sym-19371"></a>

## IsMatch

Source/Programs/Shared/EpicGames.UHT/Utils/UhtSymbolTable.cs, строка 423 · method

```
IsMatch(UhtFindOptions options, int symbolIndex, int casedIndex)
```

AST · строки 423–427

```
425 Возвращает (casedIndex == 0 || casedIndex == _symbols[symbolIndex].CasedIndex) && (_symbols[symbolIndex].MatchOptions & options) != 0
```

<a id="sym-19372"></a>

## Merge

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 147 · method

```
Merge(UhtLookupTableBase baseTable)
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-19373"></a>

## GetSuffixedName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 159 · method

```
GetSuffixedName(Type classType, MethodInfo methodInfo, string? inName, string suffix)
```

AST · строки 159–174

```
161 Объявляет — string name = inName ?? String.Empty;
162 Если String.IsNullOrEmpty(name)
164   Если methodInfo.Name.EndsWith(suffix, StringComparison.Ordinal)
166     Записывает в name значение methodInfo.Name[..^suffix.Length]
169   Иначе
170     Выбрасывает исключение — throw new UhtIceException($"The '{suffix}' attribute on the {classType.Name}.{methodInfo.Name} method doesn't have a name specified or the method name doesn't end in '{suffix}'.");
173 Возвращает name
```

<a id="sym-19374"></a>

## UhtLookupTable

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 192 · method

```
UhtLookupTable(StringViewComparer comparer)
```

Границы Ctags · строки 192–195

```
194 Записывает в _lookup значение new Dictionary<StringView, TValue>(comparer)
```

<a id="sym-19375"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 202 · method

```
Add(string key, TValue value)
```

AST · строки 202–206

```
204 Вызывает _lookup.Add(key, value)
205 Возвращает this
```

<a id="sym-19376"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 214 · method

```
TryGetValue(StringView key, [MaybeNullWhen(false)] out TValue value)
```

AST · строки 214–217

```
216 Возвращает _lookup.TryGetValue(key, out value)
```

<a id="sym-19377"></a>

## Merge

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 223 · method

```
Merge(UhtLookupTableBase baseTable)
```

AST · строки 223–229

```
225 Перебор — foreach (KeyValuePair<StringView, TValue> kvp in ((UhtLookupTable<TValue>)baseTable)._lookup)
227   Вызывает _lookup.TryAdd(kvp.Key, kvp.Value)
```

<a id="sym-19378"></a>

## UhtLookupTables

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 253 · method

```
UhtLookupTables(string name)
```

Границы Ctags · строки 253–256

```
255 Записывает в Name значение name
```

<a id="sym-19379"></a>

## Get

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 263 · method

```
Get(string tableName)
```

AST · строки 263–272

```
265 Если !Tables.TryGetValue(tableName, out TTable? table)
267   Записывает в table значение new TTable()
268   Записывает в table.TableName значение tableName
269   Вызывает Tables.Add(tableName, table)
271 Возвращает table
```

<a id="sym-19380"></a>

## Create

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 282 · method

```
Create(string tableName, string userName, string? parentTableName, bool tableIsInternal = false)
```

AST · строки 282–293

```
284 Объявляет — TTable table = Get(tableName);
285 Записывает в table.UserName значение userName
286 Записывает в table.Internal значение tableIsInternal
287 Записывает в table.Implemented значение true
288 Если !String.IsNullOrEmpty(parentTableName)
290   Записывает в table.ParentTable значение Get(parentTableName)
292 Возвращает table
```

<a id="sym-19381"></a>

## Merge

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 300 · method

```
Merge()
```

AST · строки 300–350

```
302 Объявляет — List<TTable> orderedList = new(Tables.Count);
303 Объявляет — List<TTable> remainingList = new(Tables.Count);
304 Объявляет — HashSet<UhtLookupTableBase> doneTables = [];
307 Перебор — foreach (KeyValuePair<string, TTable> kvp in Tables)
309   Если !kvp.Value.Implemented
311     Выбрасывает исключение — throw new UhtIceException($"{Name} table '{kvp.Value.TableName}' has been referenced but not implemented");
313   Вызывает remainingList.Add(kvp.Value)
317 Цикл с условием — while (remainingList.Count != 0)
319   Объявляет — bool addedOne = false;
320   Цикл — for (int i = 0; i < remainingList.Count;)
322     Объявляет — TTable table = remainingList[i];
323     Если table.ParentTable == null || doneTables.Contains(table.ParentTable)
325       Вызывает orderedList.Add(table)
326       Вызывает doneTables.Add(table)
327       Записывает в remainingList[i] значение remainingList[^1]
328       Вызывает remainingList.RemoveAt(remainingList.Count - 1)
329       Записывает в addedOne значение true
332     Иначе
333       Операция — ++i
336   Если !addedOne
338     Выбрасывает исключение — throw new UhtIceException($"Circular dependency in {GetType().Name}.{Name} tables detected");
343 Перебор — foreach (TTable table in orderedList)
345   Если table.ParentTable != null
347     Вызывает table.Merge((TTable)table.ParentTable)
```

<a id="sym-19382"></a>

## InitStandardTables

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 380 · method

```
InitStandardTables(UhtTables tables)
```

AST · строки 380–398

```
382 Вызывает CreateTables(tables, UhtTableNames.Default, "Default", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, null, true)
383 Вызывает CreateTables(tables, UhtTableNames.Global, "Global", EUhtCreateTablesFlags.Keyword, UhtTableNames.Default, false)
384 Вызывает CreateTables(tables, UhtTableNames.PropertyArgument, "Argument/Return", EUhtCreateTablesFlags.Specifiers, UhtTableNames.Default, false)
385 Вызывает CreateTables(tables, UhtTableNames.PropertyMember, "Member", EUhtCreateTablesFlags.Specifiers, UhtTableNames.Default, false)
386 Вызывает CreateTables(tables, UhtTableNames.Object, "Object", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Default, true)
387 Вызывает CreateTables(tables, UhtTableNames.Field, "Field", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Object, true)
388 Вызывает CreateTables(tables, UhtTableNames.Enum, "Enum", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Field, false)
389 Вызывает CreateTables(tables, UhtTableNames.Struct, "Struct", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Field, true)
390 Вызывает CreateTables(tables, UhtTableNames.ClassBase, "ClassBase", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Struct, true)
391 Вызывает CreateTables(tables, UhtTableNames.Class, "Class", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.ClassBase, false)
392 Вызывает CreateTables(tables, UhtTableNames.Interface, "Interface", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.ClassBase, false)
393 Вызывает CreateTables(tables, UhtTableNames.NativeInterface, "IInterface", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.ClassBase, false)
394 Вызывает CreateTables(tables, UhtTableNames.Function, "Function", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Struct, false)
395 Вызывает CreateTables(tables, UhtTableNames.ScriptStruct, "Struct", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Struct, false)
396 Вызывает CreateTables(tables, UhtTableNames.VModule, "VModule", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.Field, false)
397 Вызывает CreateTables(tables, UhtTableNames.Partial, "Partial", EUhtCreateTablesFlags.Specifiers | EUhtCreateTablesFlags.Keyword, UhtTableNames.ScriptStruct, false)
```

<a id="sym-19383"></a>

## CreateTables

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 409 · method

```
CreateTables(UhtTables tables, string tableName, string tableUserName, EUhtCreateTablesFlags createTables, string? parentTableName, bool tableIsInternal = false)
```

AST · строки 409–421

```
412 Если createTables.HasFlag(EUhtCreateTablesFlags.Keyword)
414   Вызывает tables.KeywordTables.Create(tableName, tableUserName, parentTableName, tableIsInternal)
416 Если createTables.HasFlag(EUhtCreateTablesFlags.Specifiers)
418   Вызывает tables.SpecifierTables.Create(tableName, tableUserName, parentTableName, tableIsInternal)
419   Вызывает tables.SpecifierValidatorTables.Create(tableName, tableUserName, parentTableName, tableIsInternal)
```

<a id="sym-19384"></a>

## UhtTables

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 520 · method

```
UhtTables()
```

Границы Ctags · строки 520–525

```
522 Вызывает UhtStandardTables.InitStandardTables(this)
523 Вызывает CheckForAttributes(Assembly.GetExecutingAssembly())
524 Вызывает PerformPostInitialization()
```

<a id="sym-19385"></a>

## AddPlugins

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 531 · method

```
AddPlugins(IEnumerable<string> pluginAssembliesFilePaths)
```

AST · строки 531–538

```
533 Перебор — foreach (string assemblyFilePath in pluginAssembliesFilePaths)
535   Вызывает CheckForAttributes(LoadAssembly(assemblyFilePath))
537 Вызывает PerformPostInitialization()
```

<a id="sym-19386"></a>

## IsUhtPlugin

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 545 · method

```
IsUhtPlugin(string assemblyFilePath)
```

AST · строки 545–565

```
547 Объявляет — Assembly? assembly = LoadAssembly(assemblyFilePath);
548 Если assembly != null
550   Перебор — foreach (Type type in assembly.SafeGetLoadedTypes())
552     Если type.IsClass
554       Перебор — foreach (Attribute classAttribute in type.GetCustomAttributes(false).Cast<Attribute>())
556         Если classAttribute is UnrealHeaderToolAttribute || classAttribute is UhtEngineClassAttribute
558           Возвращает true
564 Возвращает false
```

<a id="sym-19387"></a>

## LoadAssembly

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 572 · method

```
LoadAssembly(string assemblyFilePath)
```

AST · строки 572–580

```
574 Объявляет — Assembly? assembly = FindAssemblyByName(Path.GetFileNameWithoutExtension(assemblyFilePath));
575 Если assembly == null
577   Записывает в assembly значение Assembly.LoadFile(assemblyFilePath)
579 Возвращает assembly
```

<a id="sym-19388"></a>

## FindAssemblyByName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 587 · method

```
FindAssemblyByName(string? name)
```

AST · строки 587–601

```
589 Если name != null
591   Перебор — foreach (Assembly assembly in AppDomain.CurrentDomain.GetAssemblies())
593     Объявляет — AssemblyName assemblyName = assembly.GetName();
594     Если assemblyName.Name != null && String.Equals(assemblyName.Name, name, StringComparison.OrdinalIgnoreCase)
596       Возвращает assembly
600 Возвращает null
```

<a id="sym-19389"></a>

## ValidateCacheableTypes

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 627 · method

```
ValidateCacheableTypes(ILogger logger)
```

AST · строки 627–652

```
629 Объявляет — bool hasBadType = false;
630 Перебор — foreach (Type type in _knownTypes)
632   Если type != typeof(UhtPackage) && !type.IsAbstract
634     Объявляет — ConstructorInfo? constructor = type.GetConstructor([typeof(UhtInputCacheReader), typeof(UhtType)]);
635     Если constructor == null
637       Вызывает logger.LogError("The UhtType '{TypeName}' must defined the constructor '{ConstructorName}(UhtInputCacheReader reader, UhtType outer)'", type.Name, type.Name)
638       Записывает в hasBadType значение true
640     Объявляет — MethodInfo? method = type.GetMethod("Write", [typeof(UhtInputCacheWriter)]);
641     Если method == null || method.DeclaringType != type
643       Вызывает logger.LogError("The UhtType '{TypeName}' must defined the method 'public override void Write(UhtInputCacheWriter writer)'", type.Name)
644       Записывает в hasBadType значение true
648 Если hasBadType
650   Выбрасывает исключение — throw new UhtIceException("Not all types implement the expect input cache methods");
```

<a id="sym-19390"></a>

## CheckForAttributes

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 658 · method

```
CheckForAttributes(Type type)
```

AST · строки 658–675

```
660 Если type.IsClass
663   Перебор — foreach (Attribute classAttribute in type.GetCustomAttributes(false).Cast<Attribute>())
665     Если classAttribute is UnrealHeaderToolAttribute parserAttribute
667       Вызывает HandleUnrealHeaderToolAttribute(type, parserAttribute)
669     Иначе
669       Если classAttribute is UhtEngineClassAttribute engineClassAttribute
671         Вызывает EngineClassTable.OnEngineClassAttribute(engineClassAttribute)
```

<a id="sym-19391"></a>

## PerformPostInitialization

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 677 · method

```
PerformPostInitialization()
```

AST · строки 677–687

```
679 Вызывает KeywordTables.Merge()
680 Вызывает SpecifierTables.Merge()
681 Вызывает SpecifierValidatorTables.Merge()
682 Вызывает CodeGeneratorInjectorTable.Sort()
685 Записывает в _ значение PropertyTypeTable.Default
686 Записывает в _ значение StructDefaultValueTable.Default
```

<a id="sym-19392"></a>

## HandleUnrealHeaderToolAttribute

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTables.cs, строка 689 · method

```
HandleUnrealHeaderToolAttribute(Type type, UnrealHeaderToolAttribute parserAttribute)
```

AST · строки 689–746

```
691 Если !String.IsNullOrEmpty(parserAttribute.InitMethod)
693   Объявляет — MethodInfo? initInfo = type.GetMethod(parserAttribute.InitMethod, BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic);
694   Если initInfo == null
696     Выбрасывает исключение — throw new Exception($"Unable to find UnrealHeaderTool attribute InitMethod {parserAttribute.InitMethod}");
698   Вызывает initInfo.Invoke(null, [])
702 Перебор — foreach (MethodInfo methodInfo in type.GetMethods(BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic))
706   Перебор — foreach (Attribute methodAttribute in methodInfo.GetCustomAttributes())
708     Если methodAttribute is UhtSpecifierAttribute specifierAttribute
710       Вызывает SpecifierTables.OnSpecifierAttribute(type, methodInfo, specifierAttribute)
712     Иначе
712       Если methodAttribute is UhtSpecifierValidatorAttribute specifierValidatorAttribute
714         Вызывает SpecifierValidatorTables.OnSpecifierValidatorAttribute(type, methodInfo, specifierValidatorAttribute)
716       Иначе
716         Если methodAttribute is UhtKeywordCatchAllAttribute keywordCatchAllAttribute
718           Вызывает KeywordTables.OnKeywordCatchAllAttribute(type, methodInfo, keywordCatchAllAttribute)
720         Иначе
720           Если methodAttribute is UhtKeywordAttribute keywordAttribute
722             Вызывает KeywordTables.OnKeywordAttribute(type, methodInfo, keywordAttribute)
724           Иначе
724             Если methodAttribute is UhtPropertyTypeAttribute propertyTypeAttribute
726               Вызывает PropertyTypeTable.OnPropertyTypeAttribute(methodInfo, propertyTypeAttribute)
728             Иначе
728               Если methodAttribute is UhtStructDefaultValueAttribute structDefaultValueAttribute
730                 Вызывает StructDefaultValueTable.OnStructDefaultValueAttribute(methodInfo, structDefaultValueAttribute)
732               Иначе
732                 Если methodAttribute is UhtExporterAttribute exporterAttribute
734                   Вызывает ExporterTable.OnExporterAttribute(type, methodInfo, exporterAttribute)
736                 Иначе
736                   Если methodAttribute is UhtLocTextDefaultValueAttribute locTextDefaultValueAttribute
738                     Вызывает LocTextDefaultValueTable.OnLocTextDefaultValueAttribute(methodInfo, locTextDefaultValueAttribute)
740                   Иначе
740                     Если methodAttribute is UhtCodeGeneratorInjectorAttribute codeGeneratorInjectorAttribute
742                       Вызывает CodeGeneratorInjectorTable.OnUhtCodeGeneratorInjectorAttribute(methodInfo, codeGeneratorInjectorAttribute)
```

<a id="sym-19393"></a>

## UhtTypeSegment

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 46 · method

```
UhtTypeSegment()
```

Границы Ctags · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-19394"></a>

## UhtTypeSegment

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 54 · method

```
UhtTypeSegment(UhtInputCacheReader reader)
```

Границы Ctags · строки 54–61

```
56 Записывает в Start значение reader.ReadInt32()
57 Записывает в End значение reader.ReadInt32()
58 Записывает в TypeStart значение reader.ReadInt32()
59 Записывает в TypeEnd значение reader.ReadInt32()
60 Записывает в FindFilter значение (UhtFindOptions)reader.ReadUInt64()
```

<a id="sym-19395"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 67 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 67–74

```
69 Вызывает writer.WriteInt32(Start)
70 Вызывает writer.WriteInt32(End)
71 Вызывает writer.WriteInt32(TypeStart)
72 Вызывает writer.WriteInt32(TypeEnd)
73 Вызывает writer.WriteUInt64((ulong)FindFilter)
```

<a id="sym-19396"></a>

## UhtTypeTokens

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 94 · method

```
UhtTypeTokens(ReadOnlyMemory<UhtToken> typeTokens, Memory<UhtTypeSegment> segments)
```

Границы Ctags · строки 94–98

```
96 Записывает в AllTokens значение typeTokens
97 Записывает в _segments значение segments
```

<a id="sym-19397"></a>

## Gather

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 105 · method

```
Gather(IUhtTokenReader tokenReader)
```

AST · строки 105–112

```
107 Объявляет — List<UhtToken> typeTokens = [];
108 Объявляет — List<UhtTypeSegment> segments = [];
110 Вызывает Gather(typeTokens, segments, tokenReader, 0)
111 Возвращает new UhtTypeTokens(typeTokens.ToArray().AsMemory(), segments.ToArray().AsMemory())
```

<a id="sym-19398"></a>

## ExtractTrailingIdentifier

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 121 · method

```
ExtractTrailingIdentifier(IUhtMessageSite messageSite, UhtPropertySettings propertySettings)
```

AST · строки 121–136

```
124 Если AllTokens.Length < 2 || !AllTokens.Span[^1].IsIdentifier()
126   Выбрасывает исключение — throw new UhtException(messageSite, $"{propertySettings.PropertyCategory.GetHintText()}: Expected name");
129 Вызывает Debug.Assert(_segments.Span[0].End == AllTokens.Length)
130 Объявляет — UhtToken nameToken = AllTokens.Span[^1];
131 Записывает в AllTokens значение AllTokens[..^1]
132 Объявляет — ref UhtTypeSegment segment = ref _segments.Span[0];
133 Записывает в segment.End значение AllTokens.Length
134 Записывает в segment.TypeEnd значение Math.Min(segment.TypeEnd, segment.End)
135 Возвращает nameToken
```

<a id="sym-19399"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 139 · method

```
ToString()
```

AST · строки 139–142

```
141 Возвращает ToString(AllTokens.Span)
```

<a id="sym-19400"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 149 · method

```
ToString(ReadOnlySpan<UhtToken> tokens)
```

AST · строки 149–154

```
151 Объявляет — StringBuilder builder = new();
152 Вызывает builder.AppendTokens(tokens)
153 Возвращает builder.ToString()
```

<a id="sym-19401"></a>

## Gather

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 156 · method

```
Gather(List<UhtToken> typeTokens, List<UhtTypeSegment> segments, IUhtTokenReader tokenReader, int depth)
```

AST · строки 156–268

```
158 Объявляет — int argumentCount = 1;
159 Объявляет — int segmentIndex = segments.Count;
160 Объявляет — UhtTypeSegment segment = new();
161 Записывает в segment.Start значение typeTokens.Count
162 Вызывает segments.Add(segment)
164 Цикл с условием — while (true)
166   Если tokenReader.IsEOF
168     Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), null, null);
170   Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
172   Объявляет — char symbolChar = token.IsSymbol() && token.Value.Length == 1 ? token.Value.Span[0] : '\0';
173   Выбор ветви — switch (symbolChar)
174     Операция — { case '(': case ')': case ';': case '[': case ':': case '=': case '{': case ',': if (depth == 0) { // Don't consume the token
							segment.End = typeTokens.Count;
							segments[segmentIndex] = segment;
							return argumentCount;
						}
						else if (symbolChar == ',')
						{
							segment.End = typeTokens.Count;
							segments[segmentIndex] = segment;

							tokenReader.ConsumeToken();
							typeTokens.Add(token);

							segment = new();
							segment.Start = typeTokens.Count;
							segmentIndex = segments.Count;
							segments.Add(segment);
							argumentCount++;
						}
						else
						{
							tokenReader.ConsumeToken();
							typeTokens.Add(token);
						}
						break;

					case '>':
						if (depth == 0)
						{
							throw new UhtTokenException(tokenReader, token, "',' or ')'");
						}
						else
						{
							segment.End = typeTokens.Count;
							segments[segmentIndex] = segment;
							tokenReader.ConsumeToken(); // go on ahead and add the closing '>' to the token stream but not included in current segment
							typeTokens.Add(token);
							return argumentCount;
						}

					case '<':
						tokenReader.ConsumeToken();
						typeTokens.Add(token);
						Gather(typeTokens, segments, tokenReader, depth + 1);
						break;

					default:
						tokenReader.ConsumeToken();
						typeTokens.Add(token);
						if (token.IsIdentifier("UPARAM"))
						{
							tokenReader.SkipBrackets('(', ')', 0, x => typeTokens.Add(x)); } else if (token.IsIdentifier("const")) { } else if (token.IsSymbol("::") || token.IsIdentifier()) { if (segment.TypeEnd == -1) { if (token.IsIdentifier("class")) { segment.FindFilter = UhtFindOptions.Class; } else if (token.IsIdentifier("struct")) { segment.FindFilter = UhtFindOptions.ScriptStruct; } else if (token.IsIdentifier("enum")) { segment.FindFilter = UhtFindOptions.Enum; } segment.TypeStart = typeTokens.Count - 1; segment.TypeEnd = typeTokens.Count; } else if (segment.TypeEnd == typeTokens.Count - 1) { segment.TypeEnd = typeTokens.Count; } } break; }
```

<a id="sym-19402"></a>

## UhtTypeTokensRef

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 356 · method

```
UhtTypeTokensRef(UhtTypeTokens typeTokens, int declarationSegmentIndex)
```

Границы Ctags · строки 356–362

```
358 Записывает в AllTokens значение typeTokens.AllTokens
359 Записывает в Segments значение typeTokens.Segments
360 Записывает в DeclarationSegmentIndex значение declarationSegmentIndex
361 Записывает в FullDeclarationSegmentIndex значение declarationSegmentIndex
```

<a id="sym-19403"></a>

## UhtTypeTokensRef

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 369 · method

```
UhtTypeTokensRef(UhtTypeTokensRef typeTokens, int declarationSegmentIndex)
```

Границы Ctags · строки 369–375

```
371 Записывает в AllTokens значение typeTokens.AllTokens
372 Записывает в Segments значение typeTokens.Segments
373 Записывает в DeclarationSegmentIndex значение declarationSegmentIndex
374 Записывает в FullDeclarationSegmentIndex значение declarationSegmentIndex
```

<a id="sym-19404"></a>

## UhtTypeTokensRef

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 383 · method

```
UhtTypeTokensRef(UhtTypeTokensRef typeTokens, int declarationSegmentIndex, int fullDeclarationSegmentIndex)
```

Границы Ctags · строки 383–389

```
385 Записывает в AllTokens значение typeTokens.AllTokens
386 Записывает в Segments значение typeTokens.Segments
387 Записывает в DeclarationSegmentIndex значение declarationSegmentIndex
388 Записывает в FullDeclarationSegmentIndex значение fullDeclarationSegmentIndex
```

<a id="sym-19405"></a>

## UhtTypeTokensRef

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 397 · method

```
UhtTypeTokensRef(ReadOnlyMemory<UhtToken> allTokens, ReadOnlyMemory<UhtTypeSegment> segments, UhtInputCacheReader reader)
```

Границы Ctags · строки 397–403

```
399 Записывает в AllTokens значение allTokens
400 Записывает в Segments значение segments
401 Записывает в DeclarationSegmentIndex значение reader.ReadInt32()
402 Записывает в FullDeclarationSegmentIndex значение reader.ReadInt32()
```

<a id="sym-19406"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 409 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 409–413

```
411 Вызывает writer.WriteInt32(DeclarationSegmentIndex)
412 Вызывает writer.WriteInt32(FullDeclarationSegmentIndex)
```

<a id="sym-19407"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 416 · method

```
ToString()
```

AST · строки 416–419

```
418 Возвращает UhtTypeTokens.ToString(DeclarationTokens.Span)
```

<a id="sym-19408"></a>

## AppendTokens

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 434 · method

```
AppendTokens(this StringBuilder builder, ReadOnlySpan<UhtToken> tokens)
```

AST · строки 434–459

```
436 Если tokens.IsEmpty
438   Вызывает builder.Append("(empty type)")
441 Иначе
442   Объявляет — bool priorIsIdentifier = false;
443   Перебор — foreach (UhtToken token in tokens)
445     Объявляет — bool isIdentifier = token.IsIdentifier();
446     Если priorIsIdentifier && token.IsIdentifier()
448       Вызывает builder.Append(' ')
450     Вызывает builder.Append(token.ToString())
451     Если token.IsSymbol(',')
453       Вызывает builder.Append(' ')
455     Записывает в priorIsIdentifier значение isIdentifier
458 Возвращает builder
```

<a id="sym-19409"></a>

## AppendTokens

Source/Programs/Shared/EpicGames.UHT/Utils/UhtTypeTokens.cs, строка 467 · method

```
AppendTokens(this StringBuilder builder, ReadOnlyMemory<UhtToken> tokens)
```

AST · строки 467–470

```
469 Возвращает builder.AppendTokens(tokens.Span)
```

<a id="sym-19410"></a>

## AddUnique

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 28 · method

```
AddUnique(this List<string> container, string value)
```

AST · строки 28–36

```
30 Если container.Contains(value, StringComparer.OrdinalIgnoreCase)
32   Возвращает false
34 Вызывает container.Add(value)
35 Возвращает true
```

<a id="sym-19411"></a>

## AddUniqueRange

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 43 · method

```
AddUniqueRange(this List<string> container, IEnumerable<StringView>? values)
```

AST · строки 43–52

```
45 Если values != null
47   Перебор — foreach (StringView value in values)
49     Вызывает AddUnique(container, value.ToString())
```

<a id="sym-19412"></a>

## RemoveSwap

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 60 · method

```
RemoveSwap(this List<string> container, string value)
```

AST · строки 60–73

```
62 Объявляет — int index = container.FindIndex(n => value.Equals(n, StringComparison.OrdinalIgnoreCase));
63 Если index >= 0
65   Если index != container.Count - 1
67     Записывает в container[index] значение container[^1]
69   Вызывает container.RemoveAt(container.Count - 1)
70   Возвращает true
72 Возвращает false
```

<a id="sym-19413"></a>

## RemoveSwapRange

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 80 · method

```
RemoveSwapRange(this List<string> container, IEnumerable<StringView>? values)
```

AST · строки 80–89

```
82 Если values != null
84   Перебор — foreach (StringView value in values)
86     Вызывает RemoveSwap(container, value.ToString())
```

<a id="sym-19414"></a>

## LatestDateTime

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 127 · method

```
LatestDateTime(DateTime lhs, DateTime rhs)
```

AST · строки 127–130

```
129 Возвращает lhs > rhs ? lhs : rhs
```

<a id="sym-19415"></a>

## MergeTypeNames

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 161 · method

```
MergeTypeNames(IEnumerable<string> typeNames, string andOr, bool quote = false)
```

AST · строки 161–196

```
163 Объявляет — List<string> local = [.. typeNames];
165 Если local.Count == 0
167   Возвращает ""
170 Вызывает local.Sort()
172 Объявляет — StringBuilder builder = new();
173 Цикл — for (int index = 0; index < local.Count; ++index)
175   Если index != 0
177     Вызывает builder.Append(", ")
178     Если index == local.Count - 1
180       Вызывает builder.Append(andOr)
181       Вызывает builder.Append(' ')
184   Если quote
186     Вызывает builder.Append('\'')
187     Вызывает builder.Append(local[index])
188     Вызывает builder.Append('\'')
191   Иначе
192     Вызывает builder.Append(local[index])
195 Возвращает builder.ToString()
```

<a id="sym-19416"></a>

## GetEngineNameParts

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 203 · method

```
GetEngineNameParts(StringView sourceName)
```

AST · строки 203–234

```
205 Если sourceName.Span.Length == 0
207   Возвращает new UhtEngineNameParts { Prefix = new StringView(String.Empty), EngineName = new StringView(String.Empty), IsDeprecated = false }
210 Выбор ветви — switch (sourceName.Span[0])
211   Операция — { case 'I': case 'A': case 'U': // If it is a class prefix, check for deprecated class prefix also if (sourceName.Span.Length > 12 && sourceName.Span[1..].StartsWith("DEPRECATED_", StringComparison.Ordinal)) { return new UhtEngineNameParts { Prefix = new StringView(sourceName, 0, 12), EngineName = new StringView(sourceName, 12), IsDeprecated = true }; } else { return new UhtEngineNameParts { Prefix = new StringView(sourceName, 0, 1), EngineName = new StringView(sourceName, 1), IsDeprecated = false }; } case 'F': case 'T': // Struct prefixes are also fine. return new UhtEngineNameParts { Prefix = new StringView(sourceName, 0, 1), EngineName = new StringView(sourceName, 1), IsDeprecated = false }; default: // If it's not a class or struct prefix, it's invalid return new UhtEngineNameParts { Prefix = new StringView(String.Empty), EngineName = new StringView(sourceName), IsDeprecated = false }; }
```

<a id="sym-19417"></a>

## IsValidLongPathName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 245 · method

```
IsValidLongPathName(StringView name)
```

AST · строки 245–273

```
247 Если name.Span.Length < 1 || name.Span[0] != '/'
249   Возвращает false
251 Если !name.Span.ContainsAny(s_pathNameDelimiters)
253   Возвращает false
257 Цикл — for (ReadOnlySpan<char> spanIt = name.Span; !spanIt.IsEmpty;)
259   Объявляет — int index = spanIt.IndexOfAny(s_pathNameDelimiters);
260   Если index < 0
262     Выходит из ближайшего цикла или switch — break;
265   Если index + 1 < spanIt.Length && s_pathNameDelimiters.Contains(spanIt[index + 1])
267     Возвращает false
269   Записывает в spanIt значение spanIt[(index + 1)..]
272 Возвращает true
```

<a id="sym-19418"></a>

## IsValidLongPathName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 282 · method

```
IsValidLongPathName(string name)
```

AST · строки 282–285

```
284 Возвращает IsValidLongPathName(new StringView(name))
```

<a id="sym-19419"></a>

## ToStringView

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 332 · method

```
ToStringView()
```

AST · строки 332–335

```
334 Возвращает _useStringBuilder ? new StringView(_stringBuilder!.ToString()) : _stringView
```

<a id="sym-19420"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 341 · method

```
ToString()
```

AST · строки 341–344

```
343 Возвращает _useStringBuilder ? _stringBuilder!.ToString() : _stringView.ToString()
```

<a id="sym-19421"></a>

## Append

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 351 · method

```
Append(StringView text)
```

AST · строки 351–367

```
353 Если _useStringBuilder
355   Вызывает _stringBuilder!.Append(text.Span)
357 Иначе
357   Если _stringView.Span.Length > 0
359     Вызывает SwitchToStringBuilder()
360     Вызывает _stringBuilder!.Append(text.Span)
363   Иначе
364     Записывает в _stringView значение text
366 Возвращает this
```

<a id="sym-19422"></a>

## Append

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 374 · method

```
Append(char c)
```

AST · строки 374–379

```
376 Вызывает SwitchToStringBuilder()
377 Вызывает _stringBuilder!.Append(c)
378 Возвращает this
```

<a id="sym-19423"></a>

## SwitchToStringBuilder

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 384 · method

```
SwitchToStringBuilder()
```

AST · строки 384–392

```
386 Если !_useStringBuilder
388   Обновляет _stringBuilder операцией ??= с new StringBuilder()
389   Записывает в _useStringBuilder значение true
390   Вызывает _stringBuilder.Append(_stringView.Span)
```

<a id="sym-19424"></a>

## StriHash

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 445 · method

```
StriHash(string text, uint crc = 0)
```

AST · строки 445–454

```
447 Объявляет — string upper = text.ToUpperInvariant();
448 Перебор — foreach (char c in upper)
450   Записывает в crc значение (crc >> 8) ^ s_striHashTable[(crc ^ c) & 0xFF]
451   Записывает в crc значение (crc >> 8) ^ s_striHashTable[(crc ^ (c >> 8)) & 0xFF]
453 Возвращает crc
```

<a id="sym-19425"></a>

## Compute

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 462 · method

```
Compute(byte[] text, uint crc = 0)
```

AST · строки 462–473

```
464 Записывает в crc значение ~crc
465 Перебор — foreach (byte c in text)
467   Записывает в crc значение (crc >> 8) ^ s_table[(crc ^ c) & 0xFF]
468   Записывает в crc значение (crc >> 8) ^ s_table[(crc) & 0xFF]
469   Записывает в crc значение (crc >> 8) ^ s_table[(crc) & 0xFF]
470   Записывает в crc значение (crc >> 8) ^ s_table[(crc) & 0xFF]
472 Возвращает ~crc
```

<a id="sym-19426"></a>

## ShouldMangleCasedName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 484 · method

```
ShouldMangleCasedName(string name)
```

AST · строки 484–487

```
486 Возвращает !s_internalNames.Any(x => name.StartsWith(x, StringComparison.Ordinal))
```

<a id="sym-19427"></a>

## MangleCasedName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 494 · method

```
MangleCasedName(string name)
```

AST · строки 494–506

```
496 Если ShouldMangleCasedName(name)
498   Объявляет — byte[] utf8Name = Encoding.UTF8.GetBytes(name);
499   Объявляет — uint crc = BinaryPrimitives.ReverseEndianness(Crc.Compute(utf8Name));
500   Возвращает (true, $"{MangledPrefix}{crc:X8}_{name}")
503 Иначе
504   Возвращает (false, name)
```

<a id="sym-19428"></a>

## EncodeVerseName

Source/Programs/Shared/EpicGames.UHT/Utils/UhtUtilities.cs, строка 513 · method

```
EncodeVerseName(string name)
```

AST · строки 513–518

```
515 Объявляет — StringBuilder builder = new();
516 Вызывает builder.AppendEncodedVerseName(name)
517 Возвращает builder.ToString()
```

<a id="sym-19429"></a>

## Action

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 378 · method

```
Action(ActionType InActionType)
```

Границы Ctags · строки 378–387

```
380 Записывает в ActionType значение InActionType
383 Если ActionType == ActionType.Link
385   Записывает в bCanExecuteRemotelyWithSNDBS значение false
```

<a id="sym-19430"></a>

## Action

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 389 · method

```
Action(IExternalAction InOther)
```

Границы Ctags · строки 389–420

```
391 Записывает в ActionType значение InOther.ActionType
392 Записывает в ArtifactMode значение InOther.ArtifactMode
393 Записывает в PrerequisiteItems значение new (InOther.PrerequisiteItems, FileItem.SortByPath)
394 Записывает в ProducedItems значение new(InOther.ProducedItems, FileItem.SortByPath)
395 Записывает в DeleteItems значение new(InOther.DeleteItems, FileItem.SortByPath)
396 Записывает в RootPaths значение new(InOther.RootPaths)
397 Записывает в DependencyListFile значение InOther.DependencyListFile
398 Записывает в WorkingDirectory значение InOther.WorkingDirectory
399 Записывает в CommandPath значение InOther.CommandPath
400 Записывает в CommandArguments значение InOther.CommandArguments
401 Записывает в ResponseFileContents значение InOther.ResponseFileContents
402 Записывает в CommandVersion значение InOther.CommandVersion
403 Записывает в CommandDescription значение InOther.CommandDescription
404 Записывает в StatusDescription значение InOther.StatusDescription
405 Записывает в bCanExecuteRemotely значение InOther.bCanExecuteRemotely
406 Записывает в bCanExecuteRemotelyWithSNDBS значение InOther.bCanExecuteRemotelyWithSNDBS
407 Записывает в bCanExecuteRemotelyWithXGE значение InOther.bCanExecuteRemotelyWithXGE
408 Записывает в bCanExecuteInUBA значение InOther.bCanExecuteInUBA
409 Записывает в bCanExecuteInUBACrossArchitecture значение InOther.bCanExecuteInUBACrossArchitecture
410 Записывает в bIsClangCompiler значение InOther.bIsClangCompiler
411 Записывает в bDeleteProducedItemsOnError значение InOther.bDeleteProducedItemsOnError
412 Записывает в bForceWarningsAsError значение InOther.bForceWarningsAsError
413 Записывает в bShouldOutputStatusDescription значение InOther.bShouldOutputStatusDescription
414 Записывает в bShouldOutputLog значение InOther.bShouldOutputLog
415 Записывает в bProducesImportLibrary значение InOther.bProducesImportLibrary
416 Записывает в bUseActionHistory значение InOther.bUseActionHistory
417 Записывает в bIsHighPriority значение InOther.bIsHighPriority
418 Записывает в Weight значение InOther.Weight
419 Записывает в CacheBucket значение InOther.CacheBucket
```

<a id="sym-19431"></a>

## Action

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 422 · method

```
Action(BinaryArchiveReader Reader)
```

Границы Ctags · строки 422–453

```
424 Записывает в ActionType значение (ActionType)Reader.ReadByte()
425 Записывает в ArtifactMode значение (ArtifactMode)Reader.ReadByte()
426 Записывает в WorkingDirectory значение Reader.ReadDirectoryReferenceNotNull()
427 Записывает в CommandPath значение Reader.ReadFileReference()
428 Записывает в CommandArguments значение Reader.ReadString()!
429 Записывает в ResponseFileContents значение [.. Reader.ReadList(() => Reader.ReadString()!)!]
430 Записывает в CommandVersion значение Reader.ReadString()!
431 Записывает в CommandDescription значение Reader.ReadString()!
432 Записывает в StatusDescription значение Reader.ReadString()!
433 Записывает в bCanExecuteRemotely значение Reader.ReadBool()
434 Записывает в bCanExecuteRemotelyWithSNDBS значение Reader.ReadBool()
435 Записывает в bCanExecuteRemotelyWithXGE значение Reader.ReadBool()
436 Записывает в bCanExecuteInUBA значение Reader.ReadBool()
437 Записывает в bCanExecuteInUBACrossArchitecture значение Reader.ReadBool()
438 Записывает в bIsClangCompiler значение Reader.ReadBool()
439 Записывает в bDeleteProducedItemsOnError значение Reader.ReadBool()
440 Записывает в bForceWarningsAsError значение Reader.ReadBool()
441 Записывает в bShouldOutputStatusDescription значение Reader.ReadBool()
442 Записывает в bShouldOutputLog значение Reader.ReadBool()
443 Записывает в bProducesImportLibrary значение Reader.ReadBool()
444 Записывает в PrerequisiteItems значение Reader.ReadSortedSet(() => Reader.ReadFileItem(), FileItem.SortByPath)!
445 Записывает в ProducedItems значение Reader.ReadSortedSet(() => Reader.ReadFileItem(), FileItem.SortByPath)!
446 Записывает в DeleteItems значение Reader.ReadSortedSet(() => Reader.ReadFileItem(), FileItem.SortByPath)!
447 Записывает в RootPaths значение new(Reader)
448 Записывает в DependencyListFile значение Reader.ReadFileItem()
449 Записывает в bUseActionHistory значение Reader.ReadBool()
450 Записывает в bIsHighPriority значение Reader.ReadBool()
451 Записывает в Weight значение Reader.ReadDouble()
452 Записывает в CacheBucket значение Reader.ReadUnsignedInt()
```

<a id="sym-19432"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 458 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 458–489

```
460 Вызывает Writer.WriteByte((byte)ActionType)
461 Вызывает Writer.WriteByte((byte)ArtifactMode)
462 Вызывает Writer.WriteDirectoryReference(WorkingDirectory)
463 Вызывает Writer.WriteFileReference(CommandPath)
464 Вызывает Writer.WriteString(CommandArguments)
465 Вызывает Writer.WriteList(ResponseFileContents, Writer.WriteString)
466 Вызывает Writer.WriteString(CommandVersion)
467 Вызывает Writer.WriteString(CommandDescription)
468 Вызывает Writer.WriteString(StatusDescription)
469 Вызывает Writer.WriteBool(bCanExecuteRemotely)
470 Вызывает Writer.WriteBool(bCanExecuteRemotelyWithSNDBS)
471 Вызывает Writer.WriteBool(bCanExecuteRemotelyWithXGE)
472 Вызывает Writer.WriteBool(bCanExecuteInUBA)
473 Вызывает Writer.WriteBool(bCanExecuteInUBACrossArchitecture)
474 Вызывает Writer.WriteBool(bIsClangCompiler)
475 Вызывает Writer.WriteBool(bDeleteProducedItemsOnError)
476 Вызывает Writer.WriteBool(bForceWarningsAsError)
477 Вызывает Writer.WriteBool(bShouldOutputStatusDescription)
478 Вызывает Writer.WriteBool(bShouldOutputLog)
479 Вызывает Writer.WriteBool(bProducesImportLibrary)
480 Вызывает Writer.WriteSortedSet(PrerequisiteItems, Item => Writer.WriteFileItem(Item))
481 Вызывает Writer.WriteSortedSet(ProducedItems, Item => Writer.WriteFileItem(Item))
482 Вызывает Writer.WriteSortedSet(DeleteItems, Item => Writer.WriteFileItem(Item))
483 Вызывает RootPaths.Write(Writer)
484 Вызывает Writer.WriteFileItem(DependencyListFile)
485 Вызывает Writer.WriteBool(bUseActionHistory)
486 Вызывает Writer.WriteBool(bIsHighPriority)
487 Вызывает Writer.WriteDouble(Weight)
488 Вызывает Writer.WriteUnsignedInt(CacheBucket)
```

<a id="sym-19433"></a>

## ImportJson

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 495 · method

```
ImportJson(JsonObject Object)
```

AST · строки 495–630

```
497 Объявляет — Action Action = new(Object.GetEnumField<ActionType>("Type"));
499 Если Object.TryGetEnumField("ArtifactMode", out ArtifactMode ArtifactMode)
501   Записывает в Action.ArtifactMode значение ArtifactMode
504 Если Object.TryGetStringField("WorkingDirectory", out string? WorkingDirectory)
506   Записывает в Action.WorkingDirectory значение new DirectoryReference(WorkingDirectory)
509 Если Object.TryGetStringField("CommandPath", out string? CommandPath)
511   Записывает в Action.CommandPath значение new FileReference(CommandPath)
514 Если Object.TryGetStringField("CommandArguments", out string? CommandArguments)
516   Записывает в Action.CommandArguments значение CommandArguments
519 Если Object.TryGetStringArrayField("ResponseFileContents", out string[]? ResponseFileContents)
521   Записывает в Action.ResponseFileContents значение [.. ResponseFileContents]
524 Если Object.TryGetStringField("CommandVersion", out string? CommandVersion)
526   Записывает в Action.CommandVersion значение CommandVersion
529 Если Object.TryGetStringField("CommandDescription", out string? CommandDescription)
531   Записывает в Action.CommandDescription значение CommandDescription
534 Если Object.TryGetStringField("StatusDescription", out string? StatusDescription)
536   Записывает в Action.StatusDescription значение StatusDescription
539 Если Object.TryGetBoolField("bCanExecuteRemotely", out bool bCanExecuteRemotely)
541   Записывает в Action.bCanExecuteRemotely значение bCanExecuteRemotely
544 Если Object.TryGetBoolField("bCanExecuteRemotelyWithSNDBS", out bool bCanExecuteRemotelyWithSNDBS)
546   Записывает в Action.bCanExecuteRemotelyWithSNDBS значение bCanExecuteRemotelyWithSNDBS
549 Если Object.TryGetBoolField("bCanExecuteRemotelyWithXGE", out bool bCanExecuteRemotelyWithXGE)
551   Записывает в Action.bCanExecuteRemotelyWithXGE значение bCanExecuteRemotelyWithXGE
554 Если Object.TryGetBoolField("bCanExecuteInUBA", out bool bCanExecuteInUBA)
556   Записывает в Action.bCanExecuteInUBA значение bCanExecuteInUBA
559 Если Object.TryGetBoolField("bCanExecuteInUBACrossArchitecture", out bool bCanExecuteInUBACrossArchitecture)
561   Записывает в Action.bCanExecuteInUBACrossArchitecture значение bCanExecuteInUBACrossArchitecture
564 Если Object.TryGetBoolField("bIsClangCompiler", out bool bIsClangCompiler)
566   Записывает в Action.bIsClangCompiler значение bIsClangCompiler
569 Если Object.TryGetBoolField("bDeleteProducedItemsOnError", out bool bDeleteProducedItemsOnError)
571   Записывает в Action.bDeleteProducedItemsOnError значение bDeleteProducedItemsOnError
574 Если Object.TryGetBoolField("bForceWarningsAsError", out bool bForceWarningsAsError)
576   Записывает в Action.bForceWarningsAsError значение bForceWarningsAsError
579 Если Object.TryGetBoolField("bShouldOutputStatusDescription", out bool bShouldOutputStatusDescription)
581   Записывает в Action.bShouldOutputStatusDescription значение bShouldOutputStatusDescription
584 Если Object.TryGetBoolField("bShouldOutputLog", out bool bShouldOutputLog)
586   Записывает в Action.bShouldOutputLog значение bShouldOutputLog
589 Если Object.TryGetBoolField("bProducesImportLibrary", out bool bProducesImportLibrary)
591   Записывает в Action.bProducesImportLibrary значение bProducesImportLibrary
594 Если Object.TryGetStringArrayField("PrerequisiteItems", out string[]? PrerequisiteItems)
596   Вызывает Action.PrerequisiteItems.UnionWith(PrerequisiteItems.Select(x => FileItem.GetItemByPath(x)))
599 Если Object.TryGetStringArrayField("ProducedItems", out string[]? ProducedItems)
601   Вызывает Action.ProducedItems.UnionWith(ProducedItems.Select(x => FileItem.GetItemByPath(x)))
604 Если Object.TryGetStringArrayField("DeleteItems", out string[]? DeleteItems)
606   Вызывает Action.DeleteItems.UnionWith(DeleteItems.Select(x => FileItem.GetItemByPath(x)))
609 Если Object.TryGetObjectField("RootPaths", out JsonObject? RootPaths)
611   Вызывает Action.RootPaths.Read(RootPaths)
614 Если Object.TryGetStringField("DependencyListFile", out string? DependencyListFile)
616   Записывает в Action.DependencyListFile значение FileItem.GetItemByPath(DependencyListFile)
619 Если Object.TryGetDoubleField("Weight", out double Weight)
621   Записывает в Action.Weight значение Weight
624 Если Object.TryGetUnsignedIntegerField("CacheBucket", out uint CacheBucket)
626   Записывает в Action.CacheBucket значение CacheBucket
629 Возвращает Action
```

<a id="sym-19434"></a>

## ToString

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 632 · method

```
ToString()
```

AST · строки 632–644

```
634 Объявляет — string ReturnString = "";
635 Если CommandPath != null
637   Обновляет ReturnString операцией += с CommandPath + " - "
639 Если CommandArguments != null
641   Обновляет ReturnString операцией += с CommandArguments
643 Возвращает ReturnString
```

<a id="sym-19435"></a>

## CreateAction

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 661 · method

```
CreateAction(FileItem SourceFile, ILogger Logger)
```

Комментарий исходника

```
<summary>
Creates an action for a specific file. It can return null if for example file extension is not handled
</summary>
```

<a id="sym-19436"></a>

## ExportJson

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 675 · method

```
ExportJson(this LinkedAction Action, Dictionary<LinkedAction, int> LinkedActionToId, JsonWriter Writer)
```

AST · строки 675–730

```
677 Вызывает Writer.WriteValue("Id", LinkedActionToId[Action])
678 Вызывает Writer.WriteEnumValue("Type", Action.ActionType)
679 Вызывает Writer.WriteEnumValue("ArtifactMode", Action.ArtifactMode)
680 Вызывает Writer.WriteValue("WorkingDirectory", Action.WorkingDirectory.FullName)
681 Вызывает Writer.WriteValue("CommandPath", Action.CommandPath.FullName)
682 Вызывает Writer.WriteValue("CommandArguments", Action.CommandArguments)
683 Вызывает Writer.WriteStringArrayField("ResponseFileContents", Action.ResponseFileContents)
684 Вызывает Writer.WriteValue("CommandVersion", Action.CommandVersion)
685 Вызывает Writer.WriteValue("CommandDescription", Action.CommandDescription)
686 Вызывает Writer.WriteValue("StatusDescription", Action.StatusDescription)
687 Вызывает Writer.WriteValue("bCanExecuteRemotely", Action.bCanExecuteRemotely)
688 Вызывает Writer.WriteValue("bCanExecuteRemotelyWithSNDBS", Action.bCanExecuteRemotelyWithSNDBS)
689 Вызывает Writer.WriteValue("bCanExecuteRemotelyWithXGE", Action.bCanExecuteRemotelyWithXGE)
690 Вызывает Writer.WriteValue("bCanExecuteInUBA", Action.bCanExecuteInUBA)
691 Вызывает Writer.WriteValue("bCanExecuteInUBACrossArchitecture", Action.bCanExecuteInUBACrossArchitecture)
692 Вызывает Writer.WriteValue("bIsClangCompiler", Action.bIsClangCompiler)
693 Вызывает Writer.WriteValue("bDeleteProducedItemsOnError", Action.bDeleteProducedItemsOnError)
694 Вызывает Writer.WriteValue("bForceWarningsAsError", Action.bForceWarningsAsError)
695 Вызывает Writer.WriteValue("bShouldOutputStatusDescription", Action.bShouldOutputStatusDescription)
696 Вызывает Writer.WriteValue("bShouldOutputLog", Action.bShouldOutputLog)
697 Вызывает Writer.WriteValue("bProducesImportLibrary", Action.bProducesImportLibrary)
698 Вызывает Writer.WriteValue("Weight", Action.Weight)
699 Вызывает Writer.WriteValue("CacheBucket", Action.CacheBucket)
701 Вызывает Writer.WriteArrayStart("PrerequisiteActions")
702 Перебор — foreach (LinkedAction PrerequisiteAction in Action.PrerequisiteActions)
704   Вызывает Writer.WriteValue(LinkedActionToId[PrerequisiteAction])
706 Вызывает Writer.WriteArrayEnd()
708 Вызывает Writer.WriteArrayStart("ProducedItems")
709 Перебор — foreach (FileItem ProducedItem in Action.ProducedItems)
711   Вызывает Writer.WriteValue(ProducedItem.AbsolutePath)
713 Вызывает Writer.WriteArrayEnd()
715 Вызывает Writer.WriteArrayStart("DeleteItems")
716 Перебор — foreach (FileItem DeleteItem in Action.DeleteItems)
718   Вызывает Writer.WriteValue(DeleteItem.AbsolutePath)
720 Вызывает Writer.WriteArrayEnd()
722 Вызывает Writer.WriteObjectStart("RootPaths")
723 Вызывает Action.RootPaths.Write(Writer)
724 Вызывает Writer.WriteObjectEnd()
726 Если Action.DependencyListFile != null
728   Вызывает Writer.WriteValue("DependencyListFile", Action.DependencyListFile.AbsolutePath)
```

<a id="sym-19437"></a>

## IgnoreConflicts

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 737 · method

```
IgnoreConflicts(this IExternalAction Action)
```

AST · строки 737–739

```
737 Результат выражения — Action.ActionType == ActionType.WriteMetadata || Action.ActionType == ActionType.CreateAppBundle
```

<a id="sym-19438"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 751 · method

```
Write(BinaryArchiveWriter Writer, Action Action)
```

AST · строки 751–751

```
751 Результат выражения — Action.Write(Writer)
```

<a id="sym-19439"></a>

## LinkedAction

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 835 · method

```
LinkedAction(IExternalAction Inner, TargetDescriptor? Target)
```

Границы Ctags · строки 835–840

```
837 Записывает в this.Inner значение Inner
838 Записывает в this.Target значение Target
839 Записывает в IsHighPriority значение Inner.bIsHighPriority ? 1 : 0
```

<a id="sym-19440"></a>

## IncrementDependentCount

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 847 · method

```
IncrementDependentCount(HashSet<LinkedAction> VisitedActions, bool bIsHighPriority)
```

AST · строки 847–862

```
849 Если VisitedActions.Add(this)
851   Если bIsHighPriority
853     Вызывает Interlocked.Exchange(ref IsHighPriority, 1)
856   Вызывает Interlocked.Increment(ref NumTotalDependentActions)
857   Перебор — foreach (LinkedAction PrerequisiteAction in PrerequisiteActions)
859     Вызывает PrerequisiteAction.IncrementDependentCount(VisitedActions, bIsHighPriority)
```

<a id="sym-19441"></a>

## Compare

Source/Programs/UnrealBuildTool/Actions/Action.cs, строка 869 · method

```
Compare(LinkedAction A, LinkedAction B)
```

AST · строки 869–899

```
871 Если A.SortIndex != B.SortIndex
873   Возвращает Math.Sign(A.SortIndex - B.SortIndex)
876 Если A.IsHighPriority != B.IsHighPriority
878   Возвращает B.IsHighPriority - A.IsHighPriority
882 Если B.NumTotalDependentActions != A.NumTotalDependentActions
884   Возвращает Math.Sign(B.NumTotalDependentActions - A.NumTotalDependentActions)
891 Объявляет — int Result = String.Compare(A.ProducedItems.FirstOrDefault()?.FullName, B.ProducedItems.FirstOrDefault()?.FullName, StringComparison.Ordinal);
892 Если Result != 0
894   Возвращает Math.Sign(Result)
898 Возвращает Math.Sign(B.PrerequisiteItems.Count() - A.PrerequisiteItems.Count())
```

<a id="sym-19442"></a>

## ActionExecutor

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 27 · method

```
ActionExecutor(ILogger Logger)
```

Границы Ctags · строки 27–31

```
29 Записывает в Parser значение new LogEventParser(Logger)
30 Вызывает Parser.AddMatchers(LogMatcherCollections.UBTMatchers)
```

<a id="sym-19443"></a>

## Dispose

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 33 · method

```
Dispose()
```

AST · строки 33–37

```
35 Вызывает Dispose(true)
36 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-19444"></a>

## Dispose

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 39 · method

```
Dispose(bool disposing)
```

AST · строки 39–45

```
41 Если disposing
43   Вызывает Parser.Dispose()
```

<a id="sym-19445"></a>

## SetMemoryPerActionOverride

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 52 · method

```
SetMemoryPerActionOverride(double MemoryPerActionOverrideGB)
```

AST · строки 52–55

```
54 Записывает в MemoryPerActionBytesOverride значение Math.Max(MemoryPerActionBytesOverride, MemoryPerActionOverrideGB * 1024 * 1024 * 1024)
```

<a id="sym-19446"></a>

## ExecuteActionsAsync

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 63 · method

```
ExecuteActionsAsync(IEnumerable<LinkedAction> ActionsToExecute, ILogger Logger)
```

Явное объявление · строки 63–63

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-19447"></a>

## GetTelemetryEvent

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 69 · method

```
GetTelemetryEvent()
```

Явное объявление · строки 69–69

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-19448"></a>

## PostTelemetryEvent

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 74 · method

```
PostTelemetryEvent()
```

AST · строки 74–81

```
76 Объявляет — TelemetryExecutorEvent? telemetryEvent = GetTelemetryEvent();
77 Если telemetryEvent != null
79   Вызывает TelemetryService.Get().RecordEvent(telemetryEvent)
```

<a id="sym-19449"></a>

## WriteToolOutput

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 88 · method

```
WriteToolOutput(string Line)
```

AST · строки 88–94

```
90 Под блокировкой — lock (Parser)
92   Вызывает Parser.WriteLine(Line)
```

<a id="sym-19450"></a>

## FlushToolOutput

Source/Programs/UnrealBuildTool/Actions/ActionExecutor.cs, строка 96 · method

```
FlushToolOutput()
```

AST · строки 96–102

```
98 Под блокировкой — lock (Parser)
100   Вызывает Parser.Flush()
```

<a id="sym-19451"></a>

## Link

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 48 · method

```
Link(List<LinkedAction> Actions, ILogger Logger, bool Sort = true)
```

AST · строки 48–83

```
50 Объявляет — using ITimelineEvent _ = Timeline.ScopeEvent($"LinkActions");
53 Объявляет — Dictionary<FileItem, LinkedAction> ItemToProducingAction = new (Actions.Count * 3);
54 Перебор — foreach (LinkedAction Action in Actions)
56   Перебор — foreach (FileItem ProducedItem in Action.ProducedItems)
58     Записывает в ItemToProducingAction[ProducedItem] значение Action
63 Вызывает DetectActionGraphCycles(Actions, ItemToProducingAction, Logger)
66 Перебор — foreach (LinkedAction Action in Actions)
68   Записывает в Action.PrerequisiteActions значение new HashSet<LinkedAction>()
69   Перебор — foreach (FileItem PrerequisiteItem in Action.PrerequisiteItems)
71     Если ItemToProducingAction.TryGetValue(PrerequisiteItem, out LinkedAction? PrerequisiteAction)
73       Вызывает Action.PrerequisiteActions.Add(PrerequisiteAction)
79 Если Sort
81   Вызывает SortActionList(Actions)
```

<a id="sym-19452"></a>

## CheckForConflicts

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 90 · method

```
CheckForConflicts(IEnumerable<IExternalAction> Actions, ILogger Logger)
```

AST · строки 90–119

```
92 Объявляет — bool bResult = true;
94 Объявляет — Dictionary<FileItem, IExternalAction> ItemToProducingAction = new Dictionary<FileItem, IExternalAction>();
95 Перебор — foreach (IExternalAction Action in Actions)
97   Объявляет — HashSet<IExternalAction> Conflicted = new HashSet<IExternalAction>();
98   Перебор — foreach (FileItem ProducedItem in Action.ProducedItems)
100     Если ItemToProducingAction.TryGetValue(ProducedItem, out IExternalAction? ExistingAction)
102       Если !Conflicted.Contains(ExistingAction)
104         Обновляет bResult операцией &= с CheckForConflicts(ExistingAction, Action, Logger)
105         Вызывает Conflicted.Add(ExistingAction)
109     Иначе
110       Вызывает ItemToProducingAction.Add(ProducedItem, Action)
115 Если !bResult
117   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.ActionGraphInvalid, "Action graph is invalid; unable to continue. See log for additional details.");
```

<a id="sym-19453"></a>

## CheckForConflicts

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 128 · method

```
CheckForConflicts(IExternalAction A, IExternalAction B, ILogger Logger)
```

AST · строки 128–173

```
130 Объявляет — ActionConflictReasonFlags Reason = ActionConflictReasonFlags.None;
131 Если A.ActionType != B.ActionType
133   Обновляет Reason операцией |= с ActionConflictReasonFlags.ActionType
136 Если !A.PrerequisiteItems.SequenceEqual(B.PrerequisiteItems)
138   Обновляет Reason операцией |= с ActionConflictReasonFlags.PrerequisiteItems
141 Если !A.DeleteItems.SequenceEqual(B.DeleteItems)
143   Обновляет Reason операцией |= с ActionConflictReasonFlags.DeleteItems
146 Если A.DependencyListFile != B.DependencyListFile
148   Обновляет Reason операцией |= с ActionConflictReasonFlags.DependencyListFile
151 Если A.WorkingDirectory != B.WorkingDirectory
153   Обновляет Reason операцией |= с ActionConflictReasonFlags.WorkingDirectory
156 Если A.CommandPath != B.CommandPath
158   Обновляет Reason операцией |= с ActionConflictReasonFlags.CommandPath
161 Если A.CommandArguments != B.CommandArguments
163   Обновляет Reason операцией |= с ActionConflictReasonFlags.CommandArguments
166 Если Reason != ActionConflictReasonFlags.None
168   Вызывает LogConflict(A, B, Reason, Logger)
169   Возвращает false
172 Возвращает true
```

<a id="sym-19454"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 177 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 177–180

```
179 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19455"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 182 · method

```
Write(Utf8JsonWriter Writer, ActionType Value, JsonSerializerOptions Options)
```

AST · строки 182–185

```
184 Вызывает Writer.WriteStringValue(Value.ToString())
```

<a id="sym-19456"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 190 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 190–193

```
192 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19457"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 195 · method

```
Write(Utf8JsonWriter Writer, FileItem Value, JsonSerializerOptions Options)
```

AST · строки 195–198

```
197 Вызывает Writer.WriteStringValue(Value.FullName)
```

<a id="sym-19458"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 203 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 203–206

```
205 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19459"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 208 · method

```
Write(Utf8JsonWriter Writer, DirectoryReference Value, JsonSerializerOptions Options)
```

AST · строки 208–211

```
210 Вызывает Writer.WriteStringValue(Value.FullName)
```

<a id="sym-19460"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 216 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 216–219

```
218 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-19461"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 221 · method

```
Write(Utf8JsonWriter Writer, FileReference Value, JsonSerializerOptions Options)
```

AST · строки 221–224

```
223 Вызывает Writer.WriteStringValue(Value.FullName)
```

<a id="sym-19462"></a>

## LogConflict

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 234 · method

```
LogConflict(IExternalAction A, IExternalAction B, ActionConflictReasonFlags Reason, ILogger Logger)
```

AST · строки 234–264

```
237 Объявляет — JsonSerializerOptions Options = new JsonSerializerOptions { WriteIndented = true, DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull, Converters = { new LogActionActionTypeConverter(), new LogActionFileItemConverter(), new LogActionDirectoryReferenceConverter(), new LogActionFileReferenceConverter(), }, };
250 Объявляет — string AJson = JsonSerializer.Serialize(A, Options);
251 Объявляет — string BJson = JsonSerializer.Serialize(B, Options);
252 Объявляет — string AJsonPath = Path.Combine(Path.GetTempPath(), "UnrealBuildTool", $"{IoHash.Compute(Encoding.Default.GetBytes(AJson)).GetHashCode():X}") + ".json";
253 Объявляет — string BJsonPath = Path.Combine(Path.GetTempPath(), "UnrealBuildTool", $"{IoHash.Compute(Encoding.Default.GetBytes(BJson)).GetHashCode():X}") + ".json";
255 Вызывает Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), "UnrealBuildTool"))
256 Вызывает File.WriteAllText(AJsonPath, AJson)
257 Вызывает File.WriteAllText(BJsonPath, BJson)
259 Вызывает Logger.LogError("Unable to merge actions '{StatusA}' and '{StatusB}': {Reason} are different", A.StatusDescription, B.StatusDescription, Reason)
260 Вызывает Logger.LogInformation("  First Action: {AJson}", AJson)
261 Вызывает Logger.LogInformation("  Second Action: {BJson}", BJson)
262 Вызывает Logger.LogInformation("  First Action json written to '{AJsonPath}'", AJsonPath)
263 Вызывает Logger.LogInformation("  Second Action json written to '{BJsonPath}'", BJsonPath)
```

<a id="sym-19463"></a>

## GetActionsToExecute

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 269 · method

```
GetActionsToExecute(List<LinkedAction> Actions, CppDependencyCache CppDependencies, ActionHistory History, bool bIgnoreOutdatedImportLibraries, ILogger Logger)
```

AST · строки 269–281

```
272 Область использования — using (GlobalTracer.Instance.BuildSpan("ActionGraph.GetActionsToExecute()").StartActive())
275   Объявляет — ConcurrentDictionary<LinkedAction, bool> OutdatedActionDictionary = new ConcurrentDictionary<LinkedAction, bool>();
276   Вызывает GatherAllOutdatedActions(Actions, History, OutdatedActionDictionary, CppDependencies, bIgnoreOutdatedImportLibraries, Logger)
279   Возвращает Actions.Where(Action => OutdatedActionDictionary[Action]).ToList()
```

<a id="sym-19464"></a>

## CheckPathLengths

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 289 · method

```
CheckPathLengths(BuildConfiguration BuildConfiguration, IEnumerable<IExternalAction> Actions, ILogger Logger)
```

AST · строки 289–390

```
291 Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64
293   Объявляет — const int MAX_PATH = 260;
295   Вложенное определение — bool ShouldFail(FileItem item)
301   Вложенное определение — bool ShouldWarn(FileItem item)
334   Объявляет — HashSet<FileReference> FailPaths = new();
335   Объявляет — HashSet<FileReference> WarnPaths = new();
336   Перебор — foreach (IExternalAction Action in Actions)
338     Перебор — foreach (FileItem PrerequisiteItem in Action.PrerequisiteItems)
340       Если ShouldFail(PrerequisiteItem)
342         Вызывает FailPaths.Add(PrerequisiteItem.Location)
345       Если ShouldWarn(PrerequisiteItem)
347         Вызывает WarnPaths.Add(PrerequisiteItem.Location)
351     Перебор — foreach (FileItem ProducedItem in Action.ProducedItems)
353       Если ShouldFail(ProducedItem)
355         Вызывает FailPaths.Add(ProducedItem.Location)
358       Если ShouldWarn(ProducedItem)
360         Вызывает WarnPaths.Add(ProducedItem.Location)
365   Если FailPaths.Count > 0
367     Объявляет — StringBuilder Message = new StringBuilder();
368     Вызывает Message.Append($"The following action paths are longer than {MAX_PATH} characters. Please move the engine to a directory with a shorter path.")
369     Перебор — foreach (FileReference Path in FailPaths.OrderBy(x => x.FullName))
371       Вызывает Message.Append($"\n[{Path.FullName.Length.ToString()} characters] {Path}")
374     Выбрасывает исключение — throw new BuildException(Message.ToString());
376   Если WarnPaths.Count > 0
378     Объявляет — StringBuilder Message = new StringBuilder();
379     Вызывает Message.Append($"Detected paths more than {BuildConfiguration.MaxNestedPathLength.ToString()} characters below UE root directory. This may cause portability issues due to the {MAX_PATH.ToString()} character maximum path length on Windows:\n")
380     Перебор — foreach (FileReference Path in WarnPaths.OrderBy(x => x.FullName))
382       Объявляет — string RelativePath = Path.MakeRelativeTo(Unreal.RootDirectory);
383       Вызывает Message.Append($"\n[{RelativePath.Length.ToString()} characters] {RelativePath}")
386     Вызывает Message.Append($"\n\nConsider setting {nameof(ModuleRules.ShortName)} = ... in module *.Build.cs files to use alternative names for intermediate paths.")
387     Вызывает Logger.LogWarning("{Message}", Message.ToString())
```

<a id="sym-19465"></a>

## ExecuteActionsAsync

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 395 · method

```
ExecuteActionsAsync(BuildConfiguration BuildConfiguration, List<LinkedAction> ActionsToExecute, List<TargetDescriptor> TargetDescriptors, ILogger Logger, ActionExecutor? executor = null)
```

AST · строки 395–420

```
397 Если ActionsToExecute.Count == 0
399   Вызывает Logger.LogInformation("Target is up to date")
401   Если executor != null
404     Операция — await InternalExecuteActions(executor, ActionsToExecute, Logger)
408 Иначе
410   Если executor == null
412     Объявляет — using ActionExecutor SelectedExecutor = ExecutorFactory.Instance.GetExecutor(BuildConfiguration, ActionsToExecute.Count, TargetDescriptors, Logger);
413     Операция — await InternalExecuteActions(SelectedExecutor, ActionsToExecute, Logger)
416   Иначе
417     Операция — await InternalExecuteActions(executor, ActionsToExecute, Logger)
```

<a id="sym-19466"></a>

## InternalExecuteActions

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 422 · method

```
InternalExecuteActions(ActionExecutor Executor, List<LinkedAction> ActionsToExecute, ILogger Logger)
```

AST · строки 422–471

```
424 Вызывает Logger.LogInformation("Using {ExecutorName} executor to run {ActionCount} action(s)", Executor.Name, ActionsToExecute.Count)
427 Объявляет — Task gcTask = Task.Run(() => { using ITimelineEvent _ = Timeline.ScopeEvent("GarbageCollect"); GCSettings.LargeObjectHeapCompactionMode = GCLargeObjectHeapCompactionMode.CompactOnce; GC.Collect(GC.MaxGeneration, GCCollectionMode.Aggressive, true, true); });
434 Объявляет — Stopwatch Timer = Stopwatch.StartNew();
435 Объявляет — bool Result = await Executor.ExecuteActionsAsync(ActionsToExecute, Logger);
436 Вызывает Executor.PostTelemetryEvent()
438 Вызывает Logger.LogInformation("Total time in {ExecutorName} executor: {TotalSeconds:0.00} seconds", Executor.Name, Timer.Elapsed.TotalSeconds)
440 Если !Result
442   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.OtherCompilationError);
446 Перебор — foreach (LinkedAction BuildAction in ActionsToExecute)
448   Перебор — foreach (FileItem ProducedItem in BuildAction.ProducedItems)
450     Вызывает ProducedItem.ResetCachedInfo()
455 Если Executor.VerifyOutputs
457   Перебор — foreach (LinkedAction BuildAction in ActionsToExecute)
459     Если BuildAction.ActionType == ActionType.Link
461       Перебор — foreach (FileItem Item in BuildAction.ProducedItems)
463         Если !Item.Exists
465           Выбрасывает исключение — throw new BuildException($"Failed to produce item: {Item.AbsolutePath}");
```

<a id="sym-19467"></a>

## SortActionList

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 475 · method

```
SortActionList(List<LinkedAction> Actions)
```

AST · строки 475–512

```
478 Перебор — foreach (LinkedAction Action in Actions)
480   Записывает в Action.NumTotalDependentActions значение 0
481   Записывает в Action.SortIndex значение 0
485 Вызывает Parallel.ForEach(Actions, (Action) => { Action.IncrementDependentCount(new HashSet<LinkedAction>(), Action.bIsHighPriority); })
491 Вызывает Actions.Sort(LinkedAction.Compare)
495 Объявляет — int I = 0;
496 Перебор — foreach (LinkedAction Action in Actions)
498   Записывает в Action.SortIndex значение ++I
499   Если (!Action.bCanExecuteRemotely || Action.ActionType == ActionType.Link) && Action.PrerequisiteActions.Count > 0
501     Объявляет — int LastSortIndex = 0;
502     Перебор — foreach (LinkedAction Prereq in Action.PrerequisiteActions)
504       Записывает в LastSortIndex значение Math.Max(LastSortIndex, Prereq.SortIndex)
506     Записывает в Action.SortIndex значение LastSortIndex
511 Вызывает Actions.Sort(LinkedAction.Compare)
```

<a id="sym-19468"></a>

## DetectActionGraphCycles

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 517 · method

```
DetectActionGraphCycles(List<LinkedAction> Actions, Dictionary<FileItem, LinkedAction> ItemToProducingAction, ILogger Logger)
```

AST · строки 517–639

```
519 Объявляет — using ITimelineEvent _ = Timeline.ScopeEvent($"DetectActionGraphCycles");
523 Объявляет — Dictionary<LinkedAction, bool> ActionIsNonCyclical = new Dictionary<LinkedAction, bool>();
524 Объявляет — Dictionary<LinkedAction, List<LinkedAction>> CyclicActions = new Dictionary<LinkedAction, List<LinkedAction>>();
525 Цикл с условием — while (true)
527   Объявляет — bool bFoundNewNonCyclicalAction = false;
529   Перебор — foreach (LinkedAction Action in Actions)
531     Если !ActionIsNonCyclical.ContainsKey(Action)
534       Объявляет — bool bActionOnlyDependsOnNonCyclicalActions = true;
535       Перебор — foreach (FileItem PrerequisiteItem in Action.PrerequisiteItems)
537         Если ItemToProducingAction.TryGetValue(PrerequisiteItem, out LinkedAction? ProducingAction)
539           Если !ActionIsNonCyclical.ContainsKey(ProducingAction)
541             Записывает в bActionOnlyDependsOnNonCyclicalActions значение false
542             Если !CyclicActions.ContainsKey(Action)
544               Вызывает CyclicActions.Add(Action, new List<LinkedAction>())
547             Объявляет — List<LinkedAction> CyclicPrerequisite = CyclicActions[Action];
548             Если !CyclicPrerequisite.Contains(ProducingAction)
550               Вызывает CyclicPrerequisite.Add(ProducingAction)
557       Если bActionOnlyDependsOnNonCyclicalActions
559         Вызывает ActionIsNonCyclical.Add(Action, true)
560         Записывает в bFoundNewNonCyclicalAction значение true
561         Вызывает CyclicActions.Remove(Action)
568   Если !bFoundNewNonCyclicalAction
570     Выходит из ближайшего цикла или switch — break;
575 Если ActionIsNonCyclical.Count < Actions.Count
578   Объявляет — Dictionary<LinkedAction, int> ActionToIndex = new Dictionary<LinkedAction, int>();
579   Цикл — for (int Idx = 0; Idx < Actions.Count; Idx++)
581     Записывает в ActionToIndex[Actions[Idx]] значение Idx
585   Перебор — foreach (LinkedAction Action in Actions)
587     Если !ActionIsNonCyclical.ContainsKey(Action)
589       Объявляет — string CycleDescription = "";
590       Обновляет CycleDescription операцией += с $"Action #{ActionToIndex[Action]}: {Action.CommandPath}\n"
591       Обновляет CycleDescription операцией += с $"\twith arguments: {Action.CommandArguments}\n"
592       Перебор — foreach (FileItem PrerequisiteItem in Action.PrerequisiteItems)
594         Обновляет CycleDescription операцией += с $"\tdepends on: {PrerequisiteItem.AbsolutePath}\n"
597       Перебор — foreach (FileItem ProducedItem in Action.ProducedItems)
599         Обновляет CycleDescription операцией += с $"\tproduces:   {ProducedItem.AbsolutePath}\n"
602       Обновляет CycleDescription операцией += с "\tDepends on cyclic actions:\n"
603       Если CyclicActions.ContainsKey(Action)
605         Перебор — foreach (LinkedAction CyclicPrerequisiteAction in CyclicActions[Action])
607           Если CyclicActions.ContainsKey(CyclicPrerequisiteAction)
609             Объявляет — List<FileItem> CyclicProducedItems = CyclicPrerequisiteAction.ProducedItems.ToList();
611             Если CyclicProducedItems.Count == 1
613               Обновляет CycleDescription операцией += с $"\t\t{ActionToIndex[CyclicPrerequisiteAction]} (produces: {CyclicProducedItems[0].AbsolutePath})\n"
616             Иначе
617               Обновляет CycleDescription операцией += с $"\t\t{ActionToIndex[CyclicPrerequisiteAction]}\n"
618               Перебор — foreach (FileItem CyclicProducedItem in CyclicProducedItems)
620                 Обновляет CycleDescription операцией += с $"\t\t\tproduces:   {CyclicProducedItem.AbsolutePath}\n"
626         Обновляет CycleDescription операцией += с "\n"
629       Иначе
630         Обновляет CycleDescription операцией += с "\t\tNone?? Coding error!\n"
633       Вызывает Logger.LogInformation("{CycleDescription}", CycleDescription)
637   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.ActionGraphInvalid, "Action graph contains cycle!");
```

<a id="sym-19469"></a>

## GatherPrerequisiteActions

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 647 · method

```
GatherPrerequisiteActions(List<LinkedAction> Actions, HashSet<FileItem> OutputItems)
```

AST · строки 647–661

```
649 Объявляет — using ITimelineEvent _ = Timeline.ScopeEvent($"GatherPrerequisiteActions");
651 Объявляет — HashSet<LinkedAction> PrerequisiteActions = new HashSet<LinkedAction>();
652 Перебор — foreach (LinkedAction Action in Actions)
654   Если Action.ProducedItems.Any(OutputItems.Contains)
656     Вызывает GatherPrerequisiteActions(Action, PrerequisiteActions)
660 Возвращает PrerequisiteActions.ToList()
```

<a id="sym-19470"></a>

## GatherPrerequisiteActions

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 668 · method

```
GatherPrerequisiteActions(LinkedAction Action, HashSet<LinkedAction> PrerequisiteActions)
```

AST · строки 668–677

```
670 Если PrerequisiteActions.Add(Action)
672   Перебор — foreach (LinkedAction PrerequisiteAction in Action.PrerequisiteActions)
674     Вызывает GatherPrerequisiteActions(PrerequisiteAction, PrerequisiteActions)
```

<a id="sym-19471"></a>

## IsIndividualActionOutdated

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 692 · method

```
IsIndividualActionOutdated(LinkedAction RootAction, ConcurrentDictionary<LinkedAction, bool> OutdatedActionDictionary, ActionHistory ActionHistory, CppDependencyCache CppDependencies, bool bIgnoreOutdatedImportLibraries, ILogger Logger)
```

AST · строки 692–824

```
697 Объявляет — bool bIsOutdated = false;
700 Если OutdatedActionDictionary.ContainsKey(RootAction)
702   Завершает вызов без значения
707 Объявляет — DateTimeOffset LastExecutionTimeUtc = DateTimeOffset.MaxValue;
708 Объявляет — string NewProducingAttributes = $"{RootAction.CommandPath.FullName} {RootAction.CommandArguments} (ver {RootAction.CommandVersion})";
709 Перебор — foreach (FileItem ProducedItem in RootAction.ProducedItems)
711   Вызывает ProducedItem.Directory.CacheFiles()
713   Если !ProducedItem.HasInfo
719   Если ActionHistory.UpdateProducingAttributes(ProducedItem, NewProducingAttributes, Logger) && RootAction.bUseActionHistory
721     Если ProducedItem.Exists
723       Вызывает Logger.LogTrace("{StatusDescription}: Produced item \"{ProducedItem}\" was produced by outdated attributes.", RootAction.StatusDescription, ProducedItem.Location)
724       Вызывает Logger.LogTrace("  New attributes: {NewProducingAttributes}", NewProducingAttributes)
727     Записывает в bIsOutdated значение true
733   Если ProducedItem.Exists && (RootAction.ActionType != ActionType.Compile || ProducedItem.Length > 0 || (!ProducedItem.Location.HasExtension(".obj") && !ProducedItem.Location.HasExtension(".o")))
737     Объявляет — DateTime ExecutionTimeUtc = ProducedItem.LastWriteTimeUtc > ProducedItem.CreationTimeUtc ? ProducedItem.LastWriteTimeUtc : ProducedItem.CreationTimeUtc;
739     Если ExecutionTimeUtc < LastExecutionTimeUtc
741       Записывает в LastExecutionTimeUtc значение ExecutionTimeUtc
745   Иначе
747     Вызывает Logger.LogTrace("{StatusDescription}: Produced item \"{ProducedItem}\" doesn't exist.", RootAction.StatusDescription, ProducedItem.Location)
748     Записывает в bIsOutdated значение true
753 Если !bIsOutdated
755   Перебор — foreach (FileItem PrerequisiteItem in RootAction.PrerequisiteItems)
758     Если bIgnoreOutdatedImportLibraries && IsImportLibraryDependency(RootAction, PrerequisiteItem)
760       Переходит к следующей итерации — continue;
763     Вызывает PrerequisiteItem.Directory.CacheFiles()
765     Если PrerequisiteItem.Exists
768       Объявляет — TimeSpan TimeDifference = PrerequisiteItem.LastWriteTimeUtc - LastExecutionTimeUtc;
769       Объявляет — bool bPrerequisiteItemIsNewerThanLastExecution = TimeDifference.TotalSeconds > 1;
770       Если bPrerequisiteItemIsNewerThanLastExecution
772         Вызывает Logger.LogTrace("{StatusDescription}: Prerequisite {PrerequisiteItem} is newer than the last execution of the action: {Message}", RootAction.StatusDescription, PrerequisiteItem.Location, $"{PrerequisiteItem.LastWriteTimeUtc.ToLocalTime().ToString(CultureInfo.CurrentCulture)} vs {LastExecutionTimeUtc.LocalDateTime.ToString(CultureInfo.CurrentCulture)}")
774         Записывает в bIsOutdated значение true
775         Выходит из ближайшего цикла или switch — break;
779     Иначе
782       Вызывает Logger.LogTrace("{StatusDescription}: Prerequisite {PrerequisiteItem} doesn't exist.", RootAction.StatusDescription, PrerequisiteItem.Location)
783       Записывает в bIsOutdated значение true
784       Выходит из ближайшего цикла или switch — break;
790 Если !bIsOutdated && RootAction.DependencyListFile != null
792   Если !CppDependencies.TryGetDependencies(RootAction.DependencyListFile, Logger, out List<FileItem>? DependencyFiles)
794     Вызывает Logger.LogTrace("{StatusDescription}: Missing dependency list file \"{DependencyListFile}\"", RootAction.StatusDescription, RootAction.DependencyListFile)
795     Записывает в bIsOutdated значение true
798   Иначе
799     Перебор — foreach (FileItem DependencyFile in DependencyFiles.Except(RootAction.PrerequisiteItems))
801       Если !DependencyFile.Exists
803         Вызывает Logger.LogTrace("{StatusDescription}: Dependency {DependencyFile} doesn't exist", RootAction.StatusDescription, DependencyFile.AbsolutePath)
804         Записывает в bIsOutdated значение true
805         Выходит из ближайшего цикла или switch — break;
807       Иначе
807         Если DependencyFile.LastWriteTimeUtc > LastExecutionTimeUtc
809           Вызывает Logger.LogTrace("{StatusDescription}: Dependency {DependencyFile} is newer than the last execution of the action: {Message}", RootAction.StatusDescription, DependencyFile.AbsolutePath, $"{DependencyFile.LastWriteTimeUtc.ToLocalTime().ToString(CultureInfo.CurrentCulture)} vs {LastExecutionTimeUtc.LocalDateTime.ToString(CultureInfo.CurrentCulture)}")
811           Записывает в bIsOutdated значение true
812           Выходит из ближайшего цикла или switch — break;
820 Если bIsOutdated
822   Вызывает OutdatedActionDictionary.TryAdd(RootAction, bIsOutdated)
```

<a id="sym-19472"></a>

## IsActionOutdatedDueToPrerequisites

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 835 · method

```
IsActionOutdatedDueToPrerequisites(LinkedAction RootAction, ConcurrentDictionary<LinkedAction, bool> OutdatedActionDictionary, bool bIgnoreOutdatedImportLibraries, ILogger Logger)
```

AST · строки 835–865

```
838 Если OutdatedActionDictionary.TryGetValue(RootAction, out bool bIsOutdated)
840   Возвращает bIsOutdated
844 Перебор — foreach (LinkedAction PrerequisiteAction in RootAction.PrerequisiteActions)
846   Если IsActionOutdatedDueToPrerequisites(PrerequisiteAction, OutdatedActionDictionary, bIgnoreOutdatedImportLibraries, Logger)
852     Если !bIgnoreOutdatedImportLibraries || !IsImportLibraryDependency(RootAction, PrerequisiteAction)
854       Вызывает Logger.LogTrace("{StatusDescription}: Prerequisite {PrereqStatusDescription} is produced by outdated action.", RootAction.StatusDescription, PrerequisiteAction.StatusDescription)
855       Записывает в bIsOutdated значение true
856       Выходит из ближайшего цикла или switch — break;
862 Вызывает OutdatedActionDictionary.TryAdd(RootAction, bIsOutdated)
864 Возвращает bIsOutdated
```

<a id="sym-19473"></a>

## IsImportLibraryDependency

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 873 · method

```
IsImportLibraryDependency(LinkedAction RootAction, LinkedAction PrerequisiteAction)
```

AST · строки 873–883

```
875 Если PrerequisiteAction.bProducesImportLibrary
877   Возвращает PrerequisiteAction.ProducedItems.All(I => IsLibraryFile(I.Location) || !RootAction.PrerequisiteItems.Contains(I))
880 Иначе
881   Возвращает false
```

<a id="sym-19474"></a>

## IsImportLibraryDependency

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 891 · method

```
IsImportLibraryDependency(LinkedAction RootAction, FileItem PrerequisiteItem)
```

AST · строки 891–905

```
893 Если IsLibraryFile(PrerequisiteItem.Location)
895   Перебор — foreach (LinkedAction PrerequisiteAction in RootAction.PrerequisiteActions)
897     Если PrerequisiteAction.bProducesImportLibrary && PrerequisiteAction.ProducedItems.Contains(PrerequisiteItem)
899       Возвращает true
904 Возвращает false
```

<a id="sym-19475"></a>

## IsLibraryFile

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 912 · method

```
IsLibraryFile(FileReference Location)
```

AST · строки 912–915

```
914 Возвращает Location.HasExtension(".lib") || Location.HasExtension(".so") || Location.HasExtension(".dylib")
```

<a id="sym-19476"></a>

## GatherAllOutdatedActions

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 921 · method

```
GatherAllOutdatedActions(IReadOnlyList<LinkedAction> Actions, ActionHistory ActionHistory, ConcurrentDictionary<LinkedAction, bool> OutdatedActions, CppDependencyCache CppDependencies, bool bIgnoreOutdatedImportLibraries, ILogger Logger)
```

AST · строки 921–941

```
925 Объявляет — using ITimelineEvent __ = Timeline.ScopeEvent($"GatherOutdatedActions");
927 Область использования — using (GlobalTracer.Instance.BuildSpan("Cache individual outdated actions").StartActive())
929   Вызывает Parallel2.ForEach(Actions, Action => IsIndividualActionOutdated(Action, OutdatedActions, ActionHistory, CppDependencies, bIgnoreOutdatedImportLibraries, Logger))
934 Область использования — using (GlobalTracer.Instance.BuildSpan("Cache outdated actions based on recursive prerequisites").StartActive())
936   Перебор — foreach (LinkedAction Action in Actions)
938     Вызывает IsActionOutdatedDueToPrerequisites(Action, OutdatedActions, bIgnoreOutdatedImportLibraries, Logger)
```

<a id="sym-19477"></a>

## DeleteOutdatedProducedItems

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 948 · method

```
DeleteOutdatedProducedItems(List<LinkedAction> OutdatedActions, ILogger Logger)
```

AST · строки 948–960

```
950 Объявляет — using ITimelineEvent __ = Timeline.ScopeEvent($"DeleteOutdatedProducedItems");
952 Вызывает Parallel2.ForEach(OutdatedActions.SelectMany(oa => oa.DeleteItems), DeleteItem => { if (DeleteItem.Exists) { Logger.LogDebug("Deleting outdated item: {DeleteItem}", DeleteItem.Location); DeleteItem.Delete(Logger); } })
```

<a id="sym-19478"></a>

## CreateDirectoriesForProducedItems

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 966 · method

```
CreateDirectoriesForProducedItems(List<LinkedAction> OutdatedActions)
```

AST · строки 966–986

```
968 Объявляет — using ITimelineEvent __ = Timeline.ScopeEvent($"CreateDirectoriesForProducedItems");
970 Объявляет — HashSet<DirectoryReference> OutputDirectories = new HashSet<DirectoryReference>();
971 Перебор — foreach (LinkedAction OutdatedAction in OutdatedActions)
973   Перебор — foreach (FileItem ProducedItem in OutdatedAction.ProducedItems)
975     Вызывает OutputDirectories.Add(ProducedItem.Location.Directory)
979 Перебор — foreach (DirectoryReference OutputDirectory in OutputDirectories)
981   Если !DirectoryReference.Exists(OutputDirectory)
983     Вызывает DirectoryReference.CreateDirectory(OutputDirectory)
```

<a id="sym-19479"></a>

## ImportJson

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 993 · method

```
ImportJson(FileReference InputFile)
```

AST · строки 993–1010

```
995 Объявляет — JsonObject Object = JsonObject.Read(InputFile);
997 Объявляет — JsonObject EnvironmentObject = Object.GetObjectField("Environment");
998 Перебор — foreach (string KeyName in EnvironmentObject.KeyNames)
1000   Вызывает Environment.SetEnvironmentVariable(KeyName, EnvironmentObject.GetStringField(KeyName))
1003 Объявляет — List<Action> Actions = new List<Action>();
1004 Перебор — foreach (JsonObject ActionObject in Object.GetObjectArrayField("Actions"))
1006   Вызывает Actions.Add(Action.ImportJson(ActionObject))
1009 Возвращает Actions
```

<a id="sym-19480"></a>

## ExportJson

Source/Programs/UnrealBuildTool/Actions/ActionGraph.cs, строка 1017 · method

```
ExportJson(IReadOnlyList<LinkedAction> Actions, FileReference OutputFile)
```

AST · строки 1017–1052

```
1019 Вызывает DirectoryReference.CreateDirectory(OutputFile.Directory)
1020 Объявляет — using JsonWriter Writer = new JsonWriter(OutputFile);
1021 Вызывает Writer.WriteObjectStart()
1023 Вызывает Writer.WriteObjectStart("Environment")
1024 Перебор — foreach (object? Object in Environment.GetEnvironmentVariables())
1026   Объявляет — System.Collections.DictionaryEntry Pair = (System.Collections.DictionaryEntry)Object!;
1027   Если !UnrealBuildTool.InitialEnvironment!.Contains(Pair.Key) || (string)(UnrealBuildTool.InitialEnvironment[Pair.Key]!) != (string)(Pair.Value!)
1030     Вызывает Writer.WriteValue((string)Pair.Key, (string)Pair.Value!)
1034 Вызывает Writer.WriteObjectEnd()
1036 Объявляет — Dictionary<LinkedAction, int> ActionToId = new Dictionary<LinkedAction, int>();
1037 Перебор — foreach (LinkedAction Action in Actions)
1039   Записывает в ActionToId[Action] значение ActionToId.Count
1042 Вызывает Writer.WriteArrayStart("Actions")
1043 Перебор — foreach (LinkedAction Action in Actions)
1045   Вызывает Writer.WriteObjectStart()
1046   Вызывает Action.ExportJson(ActionToId, Writer)
1047   Вызывает Writer.WriteObjectEnd()
1050 Вызывает Writer.WriteArrayEnd()
1051 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19481"></a>

## AddAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 20 · method

```
AddAction(IExternalAction Action)
```

Комментарий исходника

```
<summary>
Adds an action to this graph
</summary>
<param name="Action">Action to add</param>
```

<a id="sym-19482"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 29 · method

```
CreateIntermediateTextFile(FileItem Location, string Contents, bool AllowAsync = true)
```

Комментарий исходника

```
<summary>
Creates a response file for use in the action graph
</summary>
<param name="Location">Location of the response file</param>
<param name="Contents">Contents of the file</param>
<param name="AllowAsync">Allows the backend to write the file in a separate task.</param>
<returns>New file item</returns>
```

<a id="sym-19483"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 38 · method

```
CreateIntermediateTextFile(FileItem Location, IEnumerable<string> ContentLines, bool AllowAsync = true)
```

Комментарий исходника

```
<summary>
Creates a response file for use in the action graph, with a newline between each string in ContentLines
</summary>
<param name="Location">Location of the response file</param>
<param name="ContentLines">Contents of the file</param>
<param name="AllowAsync">Allows the backend to write the file in a separate task.</param>
<returns>New file item</returns>
```

<a id="sym-19484"></a>

## AddFileToWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 44 · method

```
AddFileToWorkingSet(FileItem File)
```

Комментарий исходника

```
<summary>
Adds a file which is in the non-unity working set
</summary>
<param name="File">The file to add to the working set</param>
```

<a id="sym-19485"></a>

## AddCandidateForWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 50 · method

```
AddCandidateForWorkingSet(FileItem File)
```

Комментарий исходника

```
<summary>
Adds a file which is a candidate for being in the non-unity working set
</summary>
<param name="File">The file to add to the working set</param>
```

<a id="sym-19486"></a>

## AddSourceDir

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 56 · method

```
AddSourceDir(DirectoryItem SourceDir)
```

Комментарий исходника

```
<summary>
Adds a source directory. These folders are scanned recursively for C++ source files.
</summary>
<param name="SourceDir">Base source directory</param>
```

<a id="sym-19487"></a>

## AddSourceFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 63 · method

```
AddSourceFiles(DirectoryItem SourceDir, FileItem[] SourceFiles)
```

Комментарий исходника

```
<summary>
Adds the given source files as dependencies
</summary>
<param name="SourceDir">Source directory containing files to build</param>
<param name="SourceFiles">Contents of the directory</param>
```

<a id="sym-19488"></a>

## AddHeaderFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 69 · method

```
AddHeaderFiles(FileItem[] HeaderFiles)
```

Комментарий исходника

```
<summary>
Adds a list of known header files
</summary>
<param name="HeaderFiles">List of header files to track</param>
```

<a id="sym-19489"></a>

## SetOutputItemsForModule

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 76 · method

```
SetOutputItemsForModule(string ModuleName, FileItem[] OutputItems)
```

Комментарий исходника

```
<summary>
Sets the output items which belong to a particular module
</summary>
<param name="ModuleName">Name of the module</param>
<param name="OutputItems">Array of output items for this module</param>
```

<a id="sym-19490"></a>

## AddDiagnostic

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 82 · method

```
AddDiagnostic(string Message)
```

Комментарий исходника

```
<summary>
Adds a diagnostic message
</summary>
<param name="Message">Message to display</param>
```

<a id="sym-19491"></a>

## NullActionGraphBuilder

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 96 · method

```
NullActionGraphBuilder(ILogger InLogger, FileHashCache? fileHashCache = null)
```

Границы Ctags · строки 96–100

```
98 Записывает в Logger значение InLogger
99 Записывает в _fileHashCache значение fileHashCache
```

<a id="sym-19492"></a>

## AddAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 103 · method

```
AddAction(IExternalAction Action)
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-19493"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 108 · method

```
CreateIntermediateTextFile(FileItem FileItem, string Contents, bool AllowAsync = true)
```

AST · строки 108–118

```
110 Если _fileHashCache != null
112   Вызывает _fileHashCache.WriteFileIfChanged(FileItem, Contents, Logger, false)
115 Иначе
116   Вызывает Utils.WriteFileIfChanged(FileItem, Contents, Logger)
```

<a id="sym-19494"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 121 · method

```
CreateIntermediateTextFile(FileItem FileItem, IEnumerable<string> ContentLines, bool AllowAsync = true)
```

AST · строки 121–131

```
123 Если _fileHashCache != null
125   Вызывает _fileHashCache.WriteFileIfChanged(FileItem, ContentLines, Logger, false)
128 Иначе
129   Вызывает Utils.WriteFileIfChanged(FileItem, ContentLines, Logger)
```

<a id="sym-19495"></a>

## AddSourceDir

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 134 · method

```
AddSourceDir(DirectoryItem SourceDir)
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-19496"></a>

## AddSourceFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 139 · method

```
AddSourceFiles(DirectoryItem SourceDir, FileItem[] SourceFiles)
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-19497"></a>

## AddHeaderFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 144 · method

```
AddHeaderFiles(FileItem[] HeaderFiles)
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-19498"></a>

## AddFileToWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 149 · method

```
AddFileToWorkingSet(FileItem File)
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-19499"></a>

## AddCandidateForWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 154 · method

```
AddCandidateForWorkingSet(FileItem File)
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-19500"></a>

## AddDiagnostic

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 159 · method

```
AddDiagnostic(string Message)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-19501"></a>

## SetOutputItemsForModule

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 164 · method

```
SetOutputItemsForModule(string ModuleName, FileItem[] OutputItems)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-19502"></a>

## ForwardingActionGraphBuilder

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 183 · method

```
ForwardingActionGraphBuilder(IActionGraphBuilder Inner)
```

Границы Ctags · строки 183–186

```
185 Записывает в this.Inner значение Inner
```

<a id="sym-19503"></a>

## AddAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 189 · method

```
AddAction(IExternalAction Action)
```

AST · строки 189–192

```
191 Вызывает Inner.AddAction(Action)
```

<a id="sym-19504"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 195 · method

```
CreateIntermediateTextFile(FileItem FileItem, string Contents, bool AllowAsync = true)
```

AST · строки 195–198

```
197 Вызывает Inner.CreateIntermediateTextFile(FileItem, Contents, AllowAsync)
```

<a id="sym-19505"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 201 · method

```
CreateIntermediateTextFile(FileItem FileItem, IEnumerable<string> ContentLines, bool AllowAsync = true)
```

AST · строки 201–204

```
203 Вызывает Inner.CreateIntermediateTextFile(FileItem, ContentLines, AllowAsync)
```

<a id="sym-19506"></a>

## AddSourceDir

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 207 · method

```
AddSourceDir(DirectoryItem SourceDir)
```

AST · строки 207–210

```
209 Вызывает Inner.AddSourceDir(SourceDir)
```

<a id="sym-19507"></a>

## AddSourceFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 213 · method

```
AddSourceFiles(DirectoryItem SourceDir, FileItem[] SourceFiles)
```

AST · строки 213–216

```
215 Вызывает Inner.AddSourceFiles(SourceDir, SourceFiles)
```

<a id="sym-19508"></a>

## AddHeaderFiles

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 219 · method

```
AddHeaderFiles(FileItem[] HeaderFiles)
```

AST · строки 219–222

```
221 Вызывает Inner.AddHeaderFiles(HeaderFiles)
```

<a id="sym-19509"></a>

## AddFileToWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 225 · method

```
AddFileToWorkingSet(FileItem File)
```

AST · строки 225–228

```
227 Вызывает Inner.AddFileToWorkingSet(File)
```

<a id="sym-19510"></a>

## AddCandidateForWorkingSet

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 231 · method

```
AddCandidateForWorkingSet(FileItem File)
```

AST · строки 231–234

```
233 Вызывает Inner.AddCandidateForWorkingSet(File)
```

<a id="sym-19511"></a>

## AddDiagnostic

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 237 · method

```
AddDiagnostic(string Message)
```

AST · строки 237–240

```
239 Вызывает Inner.AddDiagnostic(Message)
```

<a id="sym-19512"></a>

## SetOutputItemsForModule

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 243 · method

```
SetOutputItemsForModule(string ModuleName, FileItem[] OutputItems)
```

AST · строки 243–246

```
245 Вызывает Inner.SetOutputItemsForModule(ModuleName, OutputItems)
```

<a id="sym-19513"></a>

## CreateAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 260 · method

```
CreateAction(this IActionGraphBuilder Graph, ActionType Type)
```

AST · строки 260–265

```
262 Объявляет — Action Action = new Action(Type);
263 Вызывает Graph.AddAction(Action)
264 Возвращает Action
```

<a id="sym-19514"></a>

## CreateCopyAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 274 · method

```
CreateCopyAction(this IActionGraphBuilder Graph, FileItem SourceFile, FileItem TargetFile)
```

AST · строки 274–294

```
276 Объявляет — Action CopyAction = Graph.CreateAction(ActionType.BuildProject);
277 Записывает в CopyAction.CommandDescription значение "Copy"
278 Записывает в CopyAction.CommandPath значение BuildHostPlatform.Current.Shell
279 Если BuildHostPlatform.Current.ShellType == ShellType.Cmd
281   Записывает в CopyAction.CommandArguments значение String.Format("/C \"copy /Y \"{0}\" \"{1}\" 1>nul\"", SourceFile.AbsolutePath, TargetFile.AbsolutePath)
284 Иначе
285   Записывает в CopyAction.CommandArguments значение String.Format("-c \"cp -f \\\"{0}\\\" \\\"{1}\\\"\"", SourceFile.AbsolutePath, TargetFile.AbsolutePath)
287 Записывает в CopyAction.WorkingDirectory значение Unreal.EngineSourceDirectory
288 Вызывает CopyAction.PrerequisiteItems.Add(SourceFile)
289 Вызывает CopyAction.ProducedItems.Add(TargetFile)
290 Вызывает CopyAction.DeleteItems.Add(TargetFile)
291 Записывает в CopyAction.StatusDescription значение TargetFile.Location.GetFileName()
292 Записывает в CopyAction.bCanExecuteRemotely значение false
293 Возвращает CopyAction
```

<a id="sym-19515"></a>

## CreateCopyAction

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 303 · method

```
CreateCopyAction(this IActionGraphBuilder Graph, FileReference SourceFile, FileReference TargetFile)
```

AST · строки 303–311

```
305 Объявляет — FileItem SourceFileItem = FileItem.GetItemByFileReference(SourceFile);
306 Объявляет — FileItem TargetFileItem = FileItem.GetItemByFileReference(TargetFile);
308 Вызывает Graph.CreateCopyAction(SourceFileItem, TargetFileItem)
310 Возвращает TargetFileItem
```

<a id="sym-19516"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 342 · method

```
CreateIntermediateTextFile(this IActionGraphBuilder Graph, FileReference AbsolutePath, string Contents, bool AllowAsync = true)
```

AST · строки 342–347

```
344 Объявляет — FileItem FileItem = FileItem.GetItemByFileReference(AbsolutePath);
345 Вызывает Graph.CreateIntermediateTextFile(FileItem, Contents, AllowAsync)
346 Возвращает FileItem
```

<a id="sym-19517"></a>

## CreateIntermediateTextFile

Source/Programs/UnrealBuildTool/Actions/ActionGraphBuilder.cs, строка 358 · method

```
CreateIntermediateTextFile(this IActionGraphBuilder Graph, FileReference AbsolutePath, IEnumerable<string> ContentLines, bool AllowAsync = true)
```

AST · строки 358–363

```
360 Объявляет — FileItem FileItem = UnrealBuildBase.FileItem.GetItemByFileReference(AbsolutePath);
361 Вызывает Graph.CreateIntermediateTextFile(FileItem, ContentLines, AllowAsync)
362 Возвращает FileItem
```

<a id="sym-19518"></a>

## ActionHistoryLayer

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 51 · method

```
ActionHistoryLayer(FileReference Location, ILogger Logger)
```

Границы Ctags · строки 51–59

```
53 Записывает в this.Location значение Location
55 Если FileReference.Exists(Location)
57   Вызывает Load(Logger)
```

<a id="sym-19519"></a>

## Load

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 64 · method

```
Load(ILogger Logger)
```

AST · строки 64–85

```
66 Защищённый блок — try
68   Область использования — using (BinaryArchiveReader Reader = new BinaryArchiveReader(Location))
70     Объявляет — int Version = Reader.ReadInt();
71     Если Version != CurrentVersion
73       Вызывает Logger.LogDebug("Unable to read action history from {Location}; version {Version} vs current {CurrentVersion}", Location, Version, CurrentVersion)
74       Завершает вызов без значения
77     Записывает в OutputItemToAttributeHash значение new ConcurrentDictionary<FileItem, IoHash>(Reader.ReadDictionary(() => Reader.ReadFileItem()!, () => Reader.ReadIoHash() ?? IoHash.Zero)!)
80   Обработчик исключения — catch (Exception Ex)
82     Вызывает Logger.LogWarning("Unable to read {Location}. See log for additional information.", Location)
83     Вызывает Logger.LogDebug("{Ex}", ExceptionUtils.FormatExceptionDetails(Ex))
```

<a id="sym-19520"></a>

## Save

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 90 · method

```
Save()
```

AST · строки 90–102

```
92 Если bModified
94   Вызывает DirectoryReference.CreateDirectory(Location.Directory)
95   Область использования — using (BinaryArchiveWriter Writer = new BinaryArchiveWriter(Location))
97     Вызывает Writer.WriteInt(CurrentVersion)
98     Вызывает Writer.WriteDictionary(OutputItemToAttributeHash, Key => Writer.WriteFileItem(Key), Value => Writer.WriteIoHash(Value))
100   Записывает в bModified значение false
```

<a id="sym-19521"></a>

## ComputeHash

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 109 · method

```
ComputeHash(string Text)
```

AST · строки 109–109

```
109 Результат выражения — IoHash.Compute(Encoding.Unicode.GetBytes(Text.ToUpperInvariant()))
```

<a id="sym-19522"></a>

## UpdateProducingCommandLine

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 117 · method

```
UpdateProducingCommandLine(FileItem File, string Attributes)
```

AST · строки 117–150

```
119 Объявляет — IoHash NewHash = ComputeHash(Attributes);
121 Цикл — for (; ; )
123   Если OutputItemToAttributeHash.TryAdd(File, NewHash)
126     Записывает в bModified значение true
127     Возвращает true
130   Иначе
131     Если OutputItemToAttributeHash.TryGetValue(File, out IoHash OldHash)
133       Если NewHash == OldHash
136         Возвращает false
139       Иначе
141         Если OutputItemToAttributeHash.TryUpdate(File, NewHash, OldHash)
143           Записывает в bModified значение true
144           Возвращает true
```

<a id="sym-19523"></a>

## GetEngineLocation

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 160 · method

```
GetEngineLocation(string TargetName, UnrealTargetPlatform Platform, TargetType TargetType, UnrealArchitectures Architectures)
```

AST · строки 160–173

```
162 Объявляет — string AppName;
163 Если TargetType == TargetType.Program
165   Записывает в AppName значение TargetName
168 Иначе
169   Записывает в AppName значение UEBuildTarget.GetAppNameForTargetType(TargetType)
172 Возвращает FileReference.Combine(Unreal.EngineDirectory, UEBuildTarget.GetPlatformIntermediateFolder(Platform, Architectures, false), AppName, "ActionHistory.bin")
```

<a id="sym-19524"></a>

## GetProjectLocation

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 183 · method

```
GetProjectLocation(FileReference ProjectFile, string TargetName, UnrealTargetPlatform Platform, UnrealArchitectures Architectures)
```

AST · строки 183–186

```
185 Возвращает FileReference.Combine(ProjectFile.Directory, UEBuildTarget.GetPlatformIntermediateFolder(Platform, Architectures, false), TargetName, "ActionHistory.dat")
```

<a id="sym-19525"></a>

## GetFilesToClean

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 197 · method

```
GetFilesToClean(FileReference ProjectFile, string TargetName, UnrealTargetPlatform Platform, TargetType TargetType, UnrealArchitectures Architectures)
```

AST · строки 197–207

```
199 Если ProjectFile == null || !Unreal.IsEngineInstalled()
201   Передаёт управление итератору — yield return GetEngineLocation(TargetName, Platform, TargetType, Architectures);
203 Если ProjectFile != null
205   Передаёт управление итератору — yield return GetProjectLocation(ProjectFile, TargetName, Platform, Architectures);
```

<a id="sym-19526"></a>

## ActionHistoryPartition

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 235 · method

```
ActionHistoryPartition(DirectoryReference BaseDir)
```

Границы Ctags · строки 235–238

```
237 Записывает в this.BaseDir значение BaseDir
```

<a id="sym-19527"></a>

## UpdateProducingAttributes

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 247 · method

```
UpdateProducingAttributes(FileItem File, string Attributes, ILogger Logger)
```

AST · строки 247–268

```
249 Объявляет — FileReference LayerLocation = GetLayerLocationForFile(File.Location);
251 Объявляет — ActionHistoryLayer? Layer = Layers.FirstOrDefault(x => x.Location == LayerLocation);
252 Если Layer == null
254   Под блокировкой — lock (LockObject)
256     Записывает в Layer значение Layers.FirstOrDefault(x => x.Location == LayerLocation)
257     Если Layer == null
259       Записывает в Layer значение new ActionHistoryLayer(LayerLocation, Logger)
261       Объявляет — List<ActionHistoryLayer> NewLayers = new List<ActionHistoryLayer>(Layers);
262       Вызывает NewLayers.Add(Layer)
263       Записывает в Layers значение NewLayers
267 Возвращает Layer.UpdateProducingCommandLine(File, Attributes)
```

<a id="sym-19528"></a>

## GetLayerLocationForFile

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 275 · method

```
GetLayerLocationForFile(FileReference Location)
```

AST · строки 275–329

```
277 Объявляет — int Offset = BaseDir.FullName.Length;
278 Цикл — for (; ; )
280   Объявляет — int NameOffset = Offset + 1;
283   Записывает в Offset значение Location.FullName.IndexOf(Path.DirectorySeparatorChar, NameOffset + 1)
284   Если Offset == -1
286     Выходит из ближайшего цикла или switch — break;
290   Объявляет — int NameLength = Offset - NameOffset;
293   Если MatchPathFragment(Location, NameOffset, NameLength, "Binaries")
295     Объявляет — int PlatformOffset = Offset + 1;
296     Объявляет — int PlatformEndOffset = Location.FullName.IndexOf(Path.DirectorySeparatorChar, PlatformOffset);
297     Если PlatformEndOffset != -1
299       Объявляет — string PlatformName = Location.FullName.Substring(PlatformOffset, PlatformEndOffset - PlatformOffset);
300       Возвращает FileReference.Combine(BaseDir, "Intermediate", "Build", PlatformName, "ActionHistory.bin")
305   Если MatchPathFragment(Location, NameOffset, NameLength, "Intermediate")
307     Объявляет — int BuildOffset = Offset + 1;
308     Объявляет — int BuildEndOffset = Location.FullName.IndexOf(Path.DirectorySeparatorChar, BuildOffset);
309     Если BuildEndOffset != -1 && MatchPathFragment(Location, BuildOffset, BuildEndOffset - BuildOffset, "Build")
312       Объявляет — int EndOffset = BuildEndOffset;
313       Цикл — for (int Idx = 0; ; Idx++)
315         Записывает в EndOffset значение Location.FullName.IndexOf(Path.DirectorySeparatorChar, EndOffset + 1)
316         Если EndOffset == -1
318           Выходит из ближайшего цикла или switch — break;
320         Если Idx == 2
322           Возвращает FileReference.Combine(BaseDir, Location.FullName.Substring(NameOffset, EndOffset - NameOffset), "ActionHistory.bin")
328 Возвращает FileReference.Combine(BaseDir, "Intermediate", "Build", "ActionHistory.bin")
```

<a id="sym-19529"></a>

## MatchPathFragment

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 339 · method

```
MatchPathFragment(FileReference Location, int Offset, int Length, string Fragment)
```

AST · строки 339–342

```
341 Возвращает Length == Fragment.Length && String.Compare(Location.FullName, Offset, Fragment, 0, Fragment.Length, FileReference.Comparison) == 0
```

<a id="sym-19530"></a>

## Save

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 347 · method

```
Save()
```

AST · строки 347–353

```
349 Перебор — foreach (ActionHistoryLayer Layer in Layers)
351   Вызывает Layer.Save()
```

<a id="sym-19531"></a>

## ActionHistory

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 374 · method

```
ActionHistory()
```

Границы Ctags · строки 374–377

```
376 Вызывает Partitions.Add(new ActionHistoryPartition(Unreal.EngineDirectory))
```

<a id="sym-19532"></a>

## Mount

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 384 · method

```
Mount(DirectoryReference BaseDir)
```

AST · строки 384–395

```
386 Под блокировкой — lock (LockObject)
388   Объявляет — ActionHistoryPartition? Partition = Partitions.FirstOrDefault(x => x.BaseDir == BaseDir);
389   Если Partition == null
391     Записывает в Partition значение new ActionHistoryPartition(BaseDir)
392     Вызывает Partitions.Add(Partition)
```

<a id="sym-19533"></a>

## UpdateProducingAttributes

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 404 · method

```
UpdateProducingAttributes(FileItem File, string Attributes, ILogger Logger)
```

AST · строки 404–416

```
406 Перебор — foreach (ActionHistoryPartition Partition in Partitions)
408   Если File.Location.IsUnderDirectory(Partition.BaseDir)
410     Возвращает Partition.UpdateProducingAttributes(File, Attributes, Logger)
414 Вызывает Logger.LogWarning("File {FileLocation} is not under any action history root directory", File.Location)
415 Возвращает false
```

<a id="sym-19534"></a>

## Save

Source/Programs/UnrealBuildTool/Actions/ActionHistory.cs, строка 421 · method

```
Save()
```

AST · строки 421–430

```
423 Под блокировкой — lock (LockObject)
425   Перебор — foreach (ActionHistoryPartition Partition in Partitions)
427     Вызывает Partition.Save()
```

<a id="sym-19535"></a>

## ActionMetrics

Source/Programs/UnrealBuildTool/Actions/ActionMetrics.cs, строка 13 · method

```
ActionMetrics(TimeSpan ExecutionTime, TimeSpan ProcessorTime, ulong PeakMemoryBytes)
```

Комментарий исходника

```
<summary>
Metrics for the execution of an action.
</summary>
<param name="ExecutionTime">The wall-clock time the action took to execute.</param>
<param name="ProcessorTime">The amount of CPU time the action took to execute.</param>
<param name="PeakMemoryBytes">The peak amount of memory, in bytes, used by the action.</param>
```

<a id="sym-19536"></a>

## ActionResult

Source/Programs/UnrealBuildTool/Actions/ActionResult.cs, строка 21 · method

```
ActionResult( FileReference CommandPath, string CommandArguments, ImmutableArray<string> ResponseFileContents, string CommandVersion, string Description, int ExitCode, bool Success, IReadOnlyList<string> Output, ActionMetrics Metrics)
```

Границы Ctags · строки 21–46

```
32 Вложенное определение — public static ActionResult From(ExecuteResults executeResults)
```

<a id="sym-19537"></a>

## ActionResultManifest

Source/Programs/UnrealBuildTool/Actions/ActionResultManifest.cs, строка 7 · method

```
ActionResultManifest(OriginalTargetDescriptor TargetDescriptor, ImmutableArray<ActionResult> Results)
```

Явное объявление · строки 7–7

```
7 Первичный конструктор типа ActionResultManifest. При создании экземпляра передаются параметры (OriginalTargetDescriptor TargetDescriptor, ImmutableArray<ActionResult> Results). Вид объявления — record_declaration.
```

<a id="sym-19538"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 25 · method

```
Read(BinaryArchiveReader Reader)
```

Комментарий исходника

```
<summary>
Read the action from an archive
</summary>
<param name="Reader">Reader for the action</param>
<returns>New action</returns>
```

<a id="sym-19539"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 32 · method

```
Write(BinaryArchiveWriter Writer, IExternalAction Action)
```

Комментарий исходника

```
<summary>
Writes an action to an archive
</summary>
<param name="Writer">Writer for the archive</param>
<param name="Action">The action to write</param>
```

<a id="sym-19540"></a>

## IActionSerializer.Write

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 48 · method

```
IActionSerializer.Write(BinaryArchiveWriter Writer, IExternalAction Action)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-19541"></a>

## Read

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 55 · method

```
Read(BinaryArchiveReader Reader)
```

Явное объявление · строки 55–55

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-19542"></a>

## Write

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 62 · method

```
Write(BinaryArchiveWriter Writer, TAction Action)
```

Явное объявление · строки 62–62

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-19543"></a>

## ActionSerialization

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 85 · method

```
ActionSerialization()
```

Границы Ctags · строки 85–103

```
87 Объявляет — Dictionary<Type, IActionSerializer> TypeToSerializerDict = new Dictionary<Type, IActionSerializer>();
88 Объявляет — Dictionary<string, IActionSerializer> NameToSerializerDict = new Dictionary<string, IActionSerializer>(StringComparer.Ordinal);
90 Объявляет — Type[] Types = Assembly.GetExecutingAssembly().GetTypes();
91 Перебор — foreach (Type Type in Types)
93   Если Type.IsClass && !Type.IsAbstract && typeof(IActionSerializer).IsAssignableFrom(Type)
95     Объявляет — IActionSerializer Serializer = (IActionSerializer)Activator.CreateInstance(Type)!;
96     Записывает в TypeToSerializerDict[Serializer.Type] значение Serializer
97     Записывает в NameToSerializerDict[Type.Name] значение Serializer
101 Записывает в TypeToSerializer значение TypeToSerializerDict
102 Записывает в NameToSerializer значение NameToSerializerDict
```

<a id="sym-19544"></a>

## ReadAction

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 111 · method

```
ReadAction(this BinaryArchiveReader Reader)
```

AST · строки 111–115

```
113 Объявляет — IActionSerializer Serializer = Reader.ReadObjectReference(() => ReadSerializer(Reader))!;
114 Возвращает Serializer.Read(Reader)
```

<a id="sym-19545"></a>

## ReadSerializer

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 122 · method

```
ReadSerializer(BinaryArchiveReader Reader)
```

AST · строки 122–133

```
124 Объявляет — string Name = Reader.ReadString()!;
126 Объявляет — IActionSerializer? Serializer;
127 Если !NameToSerializer.TryGetValue(Name, out Serializer)
129   Выбрасывает исключение — throw new BuildException("Unable to find action type '{0}'", Name);
132 Возвращает Serializer
```

<a id="sym-19546"></a>

## WriteAction

Source/Programs/UnrealBuildTool/Actions/ActionSerializer.cs, строка 140 · method

```
WriteAction(this BinaryArchiveWriter Writer, IExternalAction Action)
```

AST · строки 140–152

```
142 Объявляет — Type Type = Action.GetType();
144 Объявляет — IActionSerializer? Serializer;
145 Если !TypeToSerializer.TryGetValue(Type, out Serializer)
147   Выбрасывает исключение — throw new BuildException("Unable to find serializer for action type '{0}'", Type.Name);
150 Вызывает Writer.WriteObjectReference(Serializer, () => Writer.WriteString(Serializer.GetType().Name))
151 Вызывает Serializer.Write(Writer, Action)
```

<a id="sym-19547"></a>

## ContentAddressableActionResultStore

Source/Programs/UnrealBuildTool/Actions/ResultStore/ContentAddressableActionResultStore.cs, строка 18 · method

```
ContentAddressableActionResultStore(IStorageProvider storageProvider, ILogger logger)
```

Границы Ctags с фрагментами · строки 18–149

```
22 Вложенное определение — public async Task<ActionResult?> LoadResultAsync(LinkedAction action, CancellationToken cancellationToken)
29 Вложенное определение — public async Task<ActionResultManifest?> LoadManifestAsync(OriginalTargetDescriptor targetDescriptor, CancellationToken cancellationToken)
51 Вложенное определение — public async Task StoreResultAsync(LinkedAction action, ActionResult result, CancellationToken cancellationToken)
72 Вложенное определение — public async ValueTask DisposeAsync()
78 Объявляет — private readonly ConcurrentDictionary<OriginalTargetDescriptor, IoHash> _targetToHash = new(ReferenceEqualityComparer.Instance);
80 Объявляет — private readonly ConcurrentDictionary<IoHash, Lazy<ManifestBuilder>> _targetHashToStream = [];
82 Объявляет — private static readonly JsonSerializerOptions _jsonSerializerOptions = new() { PreferredObjectCreationHandling = System.Text.Json.Serialization.JsonObjectCreationHandling.Populate, IncludeFields = true, };
88 Вложенное определение — private async Task<ActionResult?> LoadResultImplAsync(IoHash actionHash, CancellationToken cancellationToken)
99 Вложенное определение — private static IoHash GetActionHash(LinkedAction action)
108 Вложенное определение — private IoHash GetTargetHash(OriginalTargetDescriptor targetDescriptor)
117 Вложенное определение — private record class PartialActionResultManifest(OriginalTargetDescriptor Target, ImmutableList<IoHash> Actions);
122 Вложенное определение — private class ManifestBuilder(
```

<a id="sym-19548"></a>

## LoadResultAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/IActionResultStore.cs, строка 20 · method

```
LoadResultAsync(LinkedAction action, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Load the result of executing a given action.
</summary>
<param name="action">The action to check results of.</param>
<param name="cancellationToken">A token to allow cancelling the operation.</param>
<returns>The result of the action, if it was previously persisted, otherwise null.</returns>
```

<a id="sym-19549"></a>

## LoadManifestAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/IActionResultStore.cs, строка 29 · method

```
LoadManifestAsync(OriginalTargetDescriptor targetDescriptor, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Load an action result manifest for a given target descriptor.
This will only exist if the target descriptor has been built previously.
</summary>
<param name="targetDescriptor">The target descriptor for which to load the manifest.</param>
<param name="cancellationToken">A token to allow cancelling the operation.</param>
<returns>The action result manifest, if it exists and is valid, otherwise null.</returns>
```

<a id="sym-19550"></a>

## StoreResultAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/IActionResultStore.cs, строка 37 · method

```
StoreResultAsync(LinkedAction action, ActionResult result, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Store the result of executing a given action.
</summary>
<param name="action">The action to store results of.</param>
<param name="result">The result of the action to store.</param>
<param name="cancellationToken">A token to allow cancelling the operation.</param>
```

<a id="sym-19551"></a>

## LoadResultAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/NullActionResultStore.cs, строка 12 · method

```
LoadResultAsync(LinkedAction action, CancellationToken cancellationToken)
```

AST · строки 12–15

```
14 Возвращает Task.FromResult<ActionResult?>(null)
```

<a id="sym-19552"></a>

## LoadManifestAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/NullActionResultStore.cs, строка 17 · method

```
LoadManifestAsync(OriginalTargetDescriptor targetDescriptor, CancellationToken cancellationToken = default)
```

AST · строки 17–20

```
19 Возвращает Task.FromResult<ActionResultManifest?>(null)
```

<a id="sym-19553"></a>

## StoreResultAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/NullActionResultStore.cs, строка 23 · method

```
StoreResultAsync(LinkedAction action, ActionResult result, CancellationToken cancellationToken)
```

AST · строки 23–26

```
25 Возвращает Task.CompletedTask
```

<a id="sym-19554"></a>

## DisposeAsync

Source/Programs/UnrealBuildTool/Actions/ResultStore/NullActionResultStore.cs, строка 29 · method

```
DisposeAsync()
```

AST · строки 29–32

```
31 Возвращает ValueTask.CompletedTask
```

<a id="sym-19555"></a>

## ApplyWarningsAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 48 · method

```
ApplyWarningsAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? applicableFilters = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 48–55

```
50 Записывает в _offArgs значение offArgs
51 Записывает в _warningArgs значение warningArgs
52 Записывает в _errorArgs значение errorArgs
53 Вызывает AppendNewFilters(applicableFilters)
54 Записывает в Position значение argPosition
```

<a id="sym-19556"></a>

## ApplyWarningsToArguments

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 63 · method

```
ApplyWarningsToArguments(WarningLevel level, CompilerWarningsToolChainContext toolChainContext, List<string> arguments)
```

AST · строки 63–66

```
65 Вызывает ApplyWarningsToArgumentsInternal(level, toolChainContext, arguments)
```

<a id="sym-19557"></a>

## ApplyWarningsToArgumentsInternal

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 75 · method

```
ApplyWarningsToArgumentsInternal(WarningLevel level, CompilerWarningsToolChainContext toolChainContext, List<string> arguments)
```

AST · строки 75–98

```
77 Выбор ветви — switch (level)
78   Операция — { case WarningLevel.Off: if (_offArgs != null) { arguments.AddRange(_offArgs); } break; case WarningLevel.Warning: if (_warningArgs != null) { arguments.AddRange(_warningArgs); } break; case WarningLevel.Error: if (_errorArgs != null) { arguments.AddRange(_errorArgs); } break; }
```

<a id="sym-19558"></a>

## CanApplyToContext

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 105 · method

```
CanApplyToContext(CompilerWarningsToolChainContext toolChainContext)
```

AST · строки 105–108

```
107 Возвращает (ActiveFilters == null || (ActiveFilters.TrueForAll(x => x.CanApply(toolChainContext))))
```

<a id="sym-19559"></a>

## TryAppendNewFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 110 · method

```
TryAppendNewFilter(string rawFilterName, List<IApplyWarningsFilter> container)
```

AST · строки 110–120

```
112 Объявляет — IApplyWarningsFilter? filter = ApplyWarningsFilterRegistry.RequestFilter(rawFilterName);
113 Если filter != null && !container.Contains(filter)
115   Вызывает container.Add(filter)
116   Возвращает true
119 Возвращает false
```

<a id="sym-19560"></a>

## WarningsVCToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 167 · method

```
WarningsVCToolChainAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? filterNames = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 167–170

```
169 Вызывает AppendNewFilters([nameof(FilterID.VCToolChain)])
```

<a id="sym-19561"></a>

## WarningsClangToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 178 · method

```
WarningsClangToolChainAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? filterNames = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 178–181

```
180 Вызывает AppendNewFilters([nameof(FilterID.ClangToolChain)])
```

<a id="sym-19562"></a>

## WarningsIntelCompilerAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 189 · method

```
WarningsIntelCompilerAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? filterNames = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 189–192

```
191 Вызывает AppendNewFilters([nameof(StandardFilters.IntelCompilerFilter)])
```

<a id="sym-19563"></a>

## NonVCClangWarningsClangToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 204 · method

```
NonVCClangWarningsClangToolChainAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? filterNames = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 204–207

```
206 Вызывает AppendNewFilters([nameof(StandardFilters.NonVCClangCompilerFilter)])
```

<a id="sym-19564"></a>

## WarningsMSCVAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 216 · method

```
WarningsMSCVAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, string[]? filterNames = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 216–219

```
218 Вызывает AppendNewFilters([nameof(StandardFilters.MSVCCompilerFilter)])
```

<a id="sym-19565"></a>

## WarningsVCClangAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 228 · method

```
WarningsVCClangAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null, ArgPosition argPosition = ArgPosition.Middle)
```

Границы Ctags · строки 228–231

```
230 Вызывает AppendNewFilters([nameof(StandardFilters.VCClangCompilerFilter)])
```

<a id="sym-19566"></a>

## UnusedValueClangToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 244 · method

```
UnusedValueClangToolChainAttribute(string[]? offArgs = null, string[]? warningArgs = null, string[]? errorArgs = null)
```

Границы Ctags · строки 244–247

```
246 Вызывает AppendNewFilters([FilterID.ConfigShipping])
```

<a id="sym-19567"></a>

## CanApplyToContext

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 250 · method

```
CanApplyToContext(CompilerWarningsToolChainContext toolChainContext)
```

AST · строки 250–253

```
252 Возвращает base.CanApplyToContext(toolChainContext) || (toolChainContext._analyzer != StaticAnalyzer.None)
```

<a id="sym-19568"></a>

## ShadowVariableWarningsClangToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 262 · method

```
ShadowVariableWarningsClangToolChainAttribute(string[]? offArgs, string[]? warningArgs, string[]? errorArgs)
```

Границы Ctags · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-19569"></a>

## ApplyWarningsToArgumentsInternal

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 266 · method

```
ApplyWarningsToArgumentsInternal(WarningLevel level, CompilerWarningsToolChainContext toolChainContext, List<string> arguments)
```

AST · строки 266–294

```
268 Если toolChainContext._toolChainVersion == null || (toolChainContext._toolChainVersion >= new EpicGames.Core.VersionNumber(17) && toolChainContext._toolChainVersion < new VersionNumber(18, 1, 3))
270   Если OffArgs != null
272     Вызывает arguments.AddRange(OffArgs)
276 Иначе
278   Выбор ветви — switch (level)
279     Операция — { case WarningLevel.Warning: if (WarningArgs != null) { arguments.AddRange(WarningArgs); } break; case WarningLevel.Error: if (ErrorArgs != null) { arguments.AddRange(ErrorArgs); } break; }
```

<a id="sym-19570"></a>

## UndefinedIdentifierWarningsVCToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 303 · method

```
UndefinedIdentifierWarningsVCToolChainAttribute(string[]? offArgs, string[]? warningArgs, string[]? errorArgs)
```

Границы Ctags · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-19571"></a>

## ApplyWarningsToArgumentsInternal

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 306 · method

```
ApplyWarningsToArgumentsInternal(WarningLevel level, CompilerWarningsToolChainContext toolChainContext, List<string> arguments)
```

AST · строки 306–312

```
308 Если !toolChainContext._compileEnvironment.bPreprocessOnly
310   Вызывает base.ApplyWarningsToArgumentsInternal(level, toolChainContext, arguments)
```

<a id="sym-19572"></a>

## UnsafeTypeCastWarningsVCToolChainAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 321 · method

```
UnsafeTypeCastWarningsVCToolChainAttribute(string[] offArgs, string[] warningArgs, string[] errorArgs)
```

Границы Ctags · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-19573"></a>

## ApplyWarningsToArgumentsInternal

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsAttribute.cs, строка 324 · method

```
ApplyWarningsToArgumentsInternal(WarningLevel level, CompilerWarningsToolChainContext toolChainContext, List<string> arguments)
```

AST · строки 324–328

```
326 Объявляет — WarningLevel effectiveCastWarningLevel = (toolChainContext._buildSystemContext.GetReadOnlyTargetRules()?.Platform == UnrealTargetPlatform.Win64) ? level : WarningLevel.Off;
327 Вызывает base.ApplyWarningsToArgumentsInternal(effectiveCastWarningLevel, toolChainContext, arguments)
```

<a id="sym-19574"></a>

## ApplyWarningsFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 87 · method

```
ApplyWarningsFilterAttribute(FilterID filterID)
```

Границы Ctags · строки 87–91

```
90 Записывает в _filterName значение filterID.ToString()
```

<a id="sym-19575"></a>

## ApplyWarningsFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 97 · method

```
ApplyWarningsFilterAttribute(string filterName)
```

Границы Ctags · строки 97–100

```
99 Записывает в _filterName значение filterName
```

<a id="sym-19576"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 103 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

Явное объявление · строки 103–103

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-19577"></a>

## ConfigurationFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 120 · method

```
ConfigurationFilterAttribute(FilterID filterID, CppConfiguration config)
```

Границы Ctags · строки 120–124

```
123 Записывает в _config значение config
```

<a id="sym-19578"></a>

## ConfigurationFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 129 · method

```
ConfigurationFilterAttribute(string filterName, CppConfiguration config)
```

Границы Ctags · строки 129–132

```
131 Записывает в _config значение config
```

<a id="sym-19579"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 135 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

AST · строки 135–138

```
137 Возвращает _config == context._compileEnvironment.Configuration
```

<a id="sym-19580"></a>

## ToolChainVersionConstrainedFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 160 · method

```
ToolChainVersionConstrainedFilterAttribute(FilterID filterID, int[]? lowerBoundVersionComponents = null, int[]? upperBoundVersionComponents = null)
```

Границы Ctags · строки 160–165

```
163 Записывает в _lowerBound значение lowerBoundVersionComponents == null ? null : new VersionNumber(lowerBoundVersionComponents)
164 Записывает в _upperBound значение upperBoundVersionComponents == null ? null : new VersionNumber(upperBoundVersionComponents)
```

<a id="sym-19581"></a>

## ToolChainVersionConstrainedFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 174 · method

```
ToolChainVersionConstrainedFilterAttribute(string filterName, int[]? lowerBoundVersionComponents = null, int[]? upperBoundVersionComponents = null)
```

Границы Ctags · строки 174–178

```
176 Записывает в _lowerBound значение lowerBoundVersionComponents == null ? null : new VersionNumber(lowerBoundVersionComponents)
177 Записывает в _upperBound значение upperBoundVersionComponents == null ? null : new VersionNumber(upperBoundVersionComponents)
```

<a id="sym-19582"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 181 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

AST · строки 181–193

```
184 Если context._toolChainVersion == null
186   Возвращает false
189 Объявляет — bool isAboveLowerBound = _lowerBound == null || context._toolChainVersion >= _lowerBound;
190 Объявляет — bool isBelowUpperBound = _upperBound == null || context._toolChainVersion <= _upperBound;
192 Возвращает isAboveLowerBound && isBelowUpperBound
```

<a id="sym-19583"></a>

## CppStandardConstrainedFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 214 · method

```
CppStandardConstrainedFilterAttribute(FilterID filterID, CppStandardVersion lowerBound = CppStandardVersion.Minimum, CppStandardVersion upperBound = CppStandardVersion.Latest)
```

Границы Ctags · строки 214–219

```
217 Записывает в _lowerBound значение lowerBound
218 Записывает в _upperBound значение upperBound
```

<a id="sym-19584"></a>

## CppStandardConstrainedFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 227 · method

```
CppStandardConstrainedFilterAttribute(string filterName, CppStandardVersion lowerBound = CppStandardVersion.Minimum, CppStandardVersion upperBound = CppStandardVersion.Latest)
```

Границы Ctags · строки 227–231

```
229 Записывает в _lowerBound значение lowerBound
230 Записывает в _upperBound значение upperBound
```

<a id="sym-19585"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 234 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

AST · строки 234–240

```
236 Объявляет — bool isAboveLowerBound = context._compileEnvironment.CppStandard >= _lowerBound;
237 Объявляет — bool isBelowUpperBound = context._compileEnvironment.CppStandard <= _upperBound;
239 Возвращает isAboveLowerBound && isBelowUpperBound
```

<a id="sym-19586"></a>

## ToolChainFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 258 · method

```
ToolChainFilterAttribute(FilterID filterID, Type toolChainType)
```

Границы Ctags · строки 258–267

```
261 Если !typeof(UEToolChain).IsAssignableFrom(toolChainType)
263   Выбрасывает исключение — throw new ArgumentException($"Invalid type provided for toolchain: {toolChainType.ToString()}");
266 Записывает в _toolChainType значение toolChainType
```

<a id="sym-19587"></a>

## ToolChainFilterAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 275 · method

```
ToolChainFilterAttribute(string filterName, Type toolChainType)
```

Границы Ctags · строки 275–283

```
277 Если !typeof(UEToolChain).IsAssignableFrom(toolChainType)
279   Выбрасывает исключение — throw new ArgumentException($"Invalid type provided for toolchain: {toolChainType}");
282 Записывает в _toolChainType значение toolChainType
```

<a id="sym-19588"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterAttribute.cs, строка 286 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

AST · строки 286–289

```
288 Возвращает _toolChainType == context._toolChainType
```

<a id="sym-19589"></a>

## ApplyWarningsFilterDelegateAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterDelegateAttribute.cs, строка 24 · method

```
ApplyWarningsFilterDelegateAttribute(string filterName)
```

Границы Ctags · строки 24–27

```
26 Записывает в _filterName значение filterName
```

<a id="sym-19590"></a>

## ApplyWarningsFilterWrapper

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterDelegateAttribute.cs, строка 46 · method

```
ApplyWarningsFilterWrapper(ApplyWarningsFilterDelegateAttribute filterAttribute, MethodInfo method)
```

Границы Ctags · строки 46–50

```
48 Записывает в _applyWarningsFilterDelegateAttribute значение filterAttribute
49 Записывает в _method значение method
```

<a id="sym-19591"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterDelegateAttribute.cs, строка 53 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

AST · строки 53–71

```
55 Объявляет — bool canApply = _method != null;
57 Если canApply
59   Защищённый блок — try
61     Объявляет — object? result = _method?.Invoke(null, [context]);
62     Записывает в canApply значение result != null ? (bool)result : false
64     Обработчик исключения — catch (Exception e)
66       Вызывает _logger?.LogWarning("Have failed to reflectively invoke (name:{MethodName}) in the CanApply context. Exception: {Exception}.", _method?.Name, e.Message)
70 Возвращает canApply
```

<a id="sym-19592"></a>

## CanApply

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterRegistry.cs, строка 23 · method

```
CanApply(CompilerWarningsToolChainContext context)
```

Комментарий исходника

```
<summary>
Determines whether the <see cref="IApplyWarningsFilter"/> should be applied for the given <see cref="CompilerWarningsToolChainContext"/>.
</summary>
<param name="context">The context in which to evaluate the applicability of the filter.</param>
<returns>True if the filter should be applied, false otherwise.</returns>
```

<a id="sym-19593"></a>

## RequestFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterRegistry.cs, строка 68 · method

```
RequestFilter(string filterName)
```

AST · строки 68–74

```
70 Объявляет — IApplyWarningsFilter? returnFilter;
71 Вызывает Filters.TryGetValue(filterName, out returnFilter)
73 Возвращает returnFilter
```

<a id="sym-19594"></a>

## ApplyWarningsFilterRegistry

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/ApplyWarningsFilterRegistry.cs, строка 76 · method

```
ApplyWarningsFilterRegistry()
```

Границы Ctags · строки 76–151

```
79 Объявляет — Type filterRegistryType = typeof(ApplyWarningsFilterRegistry);
81 Объявляет — IEnumerable<ApplyWarningsFilterAttribute> attributes = filterRegistryType .GetCustomAttributes(typeof(ApplyWarningsFilterAttribute), inherit: false) .Cast<ApplyWarningsFilterAttribute>();
85 Перебор — foreach (ApplyWarningsFilterAttribute attribute in attributes)
87   Если !_filterNameToBehaviour.TryAdd(attribute.FilterName, attribute)
89     Вызывает _logger?.LogWarning("Duplicate filter names ({DuplicateName}) encountered when building the ApplyWarningsFilterRegistry.", attribute.FilterName)
95 Объявляет — MethodInfo? reflectiveInterfaceMethodInfo = typeof(IApplyWarningsFilter).GetMethod(nameof(IApplyWarningsFilter.CanApply));
97 Если reflectiveInterfaceMethodInfo != null
99   Объявляет — Assembly assembly = Assembly.GetExecutingAssembly();
100   Объявляет — Type[] allTypes = assembly.GetTypes();
101   Объявляет — List<MethodInfo> delegatesForConsideration = new List<MethodInfo>();
103   Перебор — foreach (Type type in allTypes)
107     Объявляет — IEnumerable<MethodInfo> methodsWithAttribute = type .GetMethods(BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic) .Where(m => m.GetCustomAttributes(typeof(ApplyWarningsFilterDelegateAttribute), false).Length > 0);
111     Вызывает delegatesForConsideration.AddRange(methodsWithAttribute)
115   Перебор — foreach (MethodInfo mi in delegatesForConsideration)
117     Если mi.ReturnType != reflectiveInterfaceMethodInfo.ReturnType
119       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with ApplyWarningsFilterDelegateAttribute as it doesn't return {ReturnType}.", mi.Name, reflectiveInterfaceMethodInfo.ReturnType.Name)
120       Переходит к следующей итерации — continue;
123     Если mi.GetParameters().Length != reflectiveInterfaceMethodInfo.GetParameters().Length
125       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with ApplyWarningsFilterDelegateAttribute as it doesn't contain the same number of parameters as the base method interface ({Count})", mi.Name, reflectiveInterfaceMethodInfo.GetParameters().Length)
126       Переходит к следующей итерации — continue;
128     Если !mi.GetParameters().SequenceEqual(reflectiveInterfaceMethodInfo.GetParameters(), EqualityComparer<ParameterInfo>.Create((a, b) => a?.ParameterType == b?.ParameterType))
130       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with ApplyWarningsFilterDelegateAttribute it's parameters don't match the base method interface.", mi.Name)
131       Переходит к следующей итерации — continue;
134     Объявляет — ApplyWarningsFilterDelegateAttribute? attributeInstance = mi.GetCustomAttribute<ApplyWarningsFilterDelegateAttribute>();
135     Если attributeInstance == null
137       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with ApplyWarningsFilterDelegateAttribute as reflection has failed to obtain the attribute instance.", mi.Name)
138       Переходит к следующей итерации — continue;
141     Если !_filterNameToBehaviour.TryAdd(attributeInstance.FilterName, new ApplyWarningsFilterWrapper(attributeInstance, mi))
143       Вызывает _logger?.LogWarning("Duplicate filter names ({DuplicateName}) encountered when building the ApplyWarningsFilterRegistry.", attributeInstance.FilterName)
148 Иначе
149   Вызывает _logger?.LogWarning("Base method interface was null. Ignoring all method reflective methods used for filters.")
```

<a id="sym-19595"></a>

## CompilerWarningsToolChainContext

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/CompilerWarningsToolChainContext.cs, строка 22 · method

```
CompilerWarningsToolChainContext(CppCompileEnvironment compileEnvironment, BuildSystemContext buildSystemContext, Type toolChainType, VersionNumber? toolChainVersion, StaticAnalyzer analyzer = StaticAnalyzer.None)
```

Границы Ctags · строки 22–29

```
24 Записывает в _compileEnvironment значение compileEnvironment
25 Записывает в _buildSystemContext значение buildSystemContext
26 Записывает в _toolChainType значение toolChainType
27 Записывает в _toolChainVersion значение toolChainVersion
28 Записывает в _analyzer значение analyzer
```

<a id="sym-19596"></a>

## AndroidNDKR26ToolChainVersionExclusion

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/SpecializedApplyWarningsFilterDelegates.cs, строка 18 · method

```
AndroidNDKR26ToolChainVersionExclusion(CompilerWarningsToolChainContext context)
```

AST · строки 18–29

```
20 Если context._toolChainVersion == null
22   Возвращает false
25 Объявляет — bool versionMin = context._toolChainVersion >= new VersionNumber(17);
26 Объявляет — bool bIsAndroidClang17 = context._toolChainVersion == new VersionNumber(17, 0, 2) && context._compileEnvironment.Platform == UnrealTargetPlatform.Android;
28 Возвращает versionMin && !bIsAndroidClang17 && context._compileEnvironment.CppStandard < CppStandardVersion.Latest
```

<a id="sym-19597"></a>

## AndroidNDKR28ToolChainVersionExclusion

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/SpecializedApplyWarningsFilterDelegates.cs, строка 37 · method

```
AndroidNDKR28ToolChainVersionExclusion(CompilerWarningsToolChainContext context)
```

AST · строки 37–49

```
39 Если context._toolChainVersion == null
41   Возвращает false
44 Объявляет — bool versionMin = context._toolChainVersion >= new VersionNumber(19);
45 Объявляет — bool isExcludedVersion = context._toolChainVersion == new VersionNumber(19, 0, 0);
46 Объявляет — bool bIsAndroidClang19 = isExcludedVersion && context._compileEnvironment.Platform == UnrealTargetPlatform.Android;
48 Возвращает versionMin && !bIsAndroidClang19
```

<a id="sym-19598"></a>

## DeterministcFlagSetFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 16 · method

```
DeterministcFlagSetFilter(CompilerWarningsToolChainContext context)
```

AST · строки 16–19

```
18 Возвращает context._compileEnvironment.bDeterministic
```

<a id="sym-19599"></a>

## PGOOptimizedFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 27 · method

```
PGOOptimizedFilter(CompilerWarningsToolChainContext context)
```

AST · строки 27–30

```
29 Возвращает context._compileEnvironment.bPGOOptimize
```

<a id="sym-19600"></a>

## MSVCCompilerFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 38 · method

```
MSVCCompilerFilter(CompilerWarningsToolChainContext context)
```

AST · строки 38–43

```
40 Объявляет — ReadOnlyTargetRules? readOnlyTargetRules = context._buildSystemContext.GetReadOnlyTargetRules();
42 Возвращает readOnlyTargetRules?.WindowsPlatform?.Compiler.IsMSVC() == true
```

<a id="sym-19601"></a>

## IntelCompilerFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 51 · method

```
IntelCompilerFilter(CompilerWarningsToolChainContext context)
```

AST · строки 51–56

```
53 Объявляет — ReadOnlyTargetRules? readOnlyTargetRules = context._buildSystemContext.GetReadOnlyTargetRules();
55 Возвращает readOnlyTargetRules?.WindowsPlatform?.Compiler.IsIntel() == true
```

<a id="sym-19602"></a>

## VCClangCompilerFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 64 · method

```
VCClangCompilerFilter(CompilerWarningsToolChainContext context)
```

AST · строки 64–69

```
66 Объявляет — ReadOnlyTargetRules? readOnlyTargetRules = context._buildSystemContext.GetReadOnlyTargetRules();
68 Возвращает readOnlyTargetRules?.WindowsPlatform?.Compiler.IsClang() == true
```

<a id="sym-19603"></a>

## NonVCClangCompilerFilter

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/StandardApplyWarningsFilterDelegates.cs, строка 77 · method

```
NonVCClangCompilerFilter(CompilerWarningsToolChainContext context)
```

AST · строки 77–80

```
79 Возвращает !VCClangCompilerFilter(context)
```

<a id="sym-19604"></a>

## CastWarningLevelDefaultAttirbuteToTarget

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 32 · method

```
CastWarningLevelDefaultAttirbuteToTarget(IList<WarningLevelDefaultAttribute> uncastedAttributes, ILogger? logger)
```

AST · строки 32–45

```
34 Объявляет — List<T>? castedAttributes = null;
35 Защищённый блок — try
37   Записывает в castedAttributes значение uncastedAttributes.Cast<T>().ToList()
39   Обработчик исключения — catch (Exception ex)
41     Вызывает logger?.LogError("Exception occurred {ExMessage}. Received a set of attributes that weren't of the correct warning attribute type ({Type})", ex.Message, nameof(T))
44 Возвращает castedAttributes
```

<a id="sym-19605"></a>

## WarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 60 · method

```
WarningLevelDefaultAttribute(InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 60–63

```
62 Записывает в Context значение context
```

<a id="sym-19606"></a>

## BasicWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 93 · method

```
BasicWarningLevelDefaultAttribute(WarningLevel defaultLevel = WarningLevel.Default, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 93–97

```
96 Записывает в DefaultLevel значение defaultLevel
```

<a id="sym-19607"></a>

## ResolveWarningLevelDefault

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 115 · method

```
ResolveWarningLevelDefault(IList<WarningLevelDefaultAttribute> unsortedDefaultValueAttributes, BuildSystemContext? buildSystemContext)
```

AST · строки 115–124

```
117 Если unsortedDefaultValueAttributes.Count != 1
119   Вызывает Logger?.LogError("Invalid attribute definition for {Name}.", nameof(WarningLevelDefaultAttribute))
120   Возвращает WarningLevel.Default
123 Возвращает unsortedDefaultValueAttributes[0].GetDefaultLevel(buildSystemContext)
```

<a id="sym-19608"></a>

## CompilerWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 145 · method

```
CompilerWarningLevelDefaultAttribute(WindowsCompiler compiler, WarningLevel defaultLevel = WarningLevel.Default, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 145–149

```
148 Записывает в Compiler значение compiler
```

<a id="sym-19609"></a>

## ResolveVersionWarningLevelDefault

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 159 · method

```
ResolveVersionWarningLevelDefault(IList<WarningLevelDefaultAttribute> unsortedDefaultValueAttributes, BuildSystemContext? buildSystemContext)
```

AST · строки 159–184

```
162 Объявляет — IList<CompilerWarningLevelDefaultAttribute>? castedAttributes = WarningLevelDefaultHelpers.CastWarningLevelDefaultAttirbuteToTarget<CompilerWarningLevelDefaultAttribute>(unsortedDefaultValueAttributes, Logger);
164 Если castedAttributes == null
166   Вызывает Logger?.LogWarning("Unable to discern default warning level through resolution. Defaulting to WarningLevel.Default.")
167   Возвращает WarningLevel.Default
170 Объявляет — int nonDefaultCount = castedAttributes.Select(x => x.GetDefaultLevel(buildSystemContext) != WarningLevel.Default).Count();
172 Если nonDefaultCount > 1
174   Вызывает Logger?.LogWarning("Unable to disambiguate the warning level through resolution. Too many CompilerWarningLevelDefaultAttribute returned a resolved value. Defaulting to WarningLevel.Default.")
175   Возвращает WarningLevel.Default
178 Если nonDefaultCount == 1
180   Возвращает castedAttributes.Where(x => x.GetDefaultLevel(buildSystemContext) != WarningLevel.Default).Select(x => x.GetDefaultLevel(buildSystemContext)).First()
183 Возвращает WarningLevel.Default
```

<a id="sym-19610"></a>

## IntelCompilerWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 199 · method

```
IntelCompilerWarningLevelDefaultAttribute(WarningLevel defaultLevel = WarningLevel.Default, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-19611"></a>

## MSVCCompilerWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 232 · method

```
MSVCCompilerWarningLevelDefaultAttribute(WarningLevel defaultLevel = WarningLevel.Default, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-19612"></a>

## ClangNonIntelSpecializedCompilerWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 266 · method

```
ClangNonIntelSpecializedCompilerWarningLevelDefaultAttribute(WarningLevel defaultLevel = WarningLevel.Default, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-19613"></a>

## VersionWarningLevelDefaultAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 313 · method

```
VersionWarningLevelDefaultAttribute(WarningLevel defaultLevel = WarningLevel.Default, BuildSettingsVersion minVersion = BuildSettingsVersion.V1, BuildSettingsVersion maxVersion = BuildSettingsVersion.Latest, InitializationContext context = InitializationContext.Any)
```

Границы Ctags · строки 313–318

```
316 Записывает в MinVersion значение minVersion
317 Записывает в MaxVersion значение maxVersion
```

<a id="sym-19614"></a>

## ResolveVersionWarningLevelDefault

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 328 · method

```
ResolveVersionWarningLevelDefault(IList<WarningLevelDefaultAttribute> unsortedDefaultValueAttributes, BuildSystemContext? buildSystemContext)
```

AST · строки 328–354

```
330 Объявляет — IList<VersionWarningLevelDefaultAttribute>? castedAttributes = WarningLevelDefaultHelpers.CastWarningLevelDefaultAttirbuteToTarget<VersionWarningLevelDefaultAttribute>(unsortedDefaultValueAttributes, Logger);
332 Если castedAttributes == null
334   Вызывает Logger?.LogWarning("Unable to discern default warning level through resolution. Defaulting to WarningLevel.Default.")
335   Возвращает WarningLevel.Default
338 Объявляет — BuildSettingsVersion activeVersion = buildSystemContext != null ? buildSystemContext._buildContext.GetBuildSettings() : BuildSettingsVersion.V1;
339 Объявляет — List<VersionWarningLevelDefaultAttribute> sortedAndMerged = EnsureWarningLevelDefaultBounds(castedAttributes);
341 Объявляет — WarningLevel returnWarningLevel = WarningLevel.Default;
343 Перебор — foreach (VersionWarningLevelDefaultAttribute attr in sortedAndMerged)
346   Если attr.MinVersion <= activeVersion && activeVersion <= attr.MaxVersion
348     Записывает в returnWarningLevel значение attr.GetDefaultLevel(buildSystemContext)
349     Выходит из ближайшего цикла или switch — break;
353 Возвращает returnWarningLevel
```

<a id="sym-19615"></a>

## EnsureWarningLevelDefaultBounds

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelDefaultAttribute.cs, строка 361 · method

```
EnsureWarningLevelDefaultBounds(IList<VersionWarningLevelDefaultAttribute> attributes)
```

AST · строки 361–403

```
363 Объявляет — List<VersionWarningLevelDefaultAttribute> sorted = attributes.OrderBy(a => a.MinVersion).ToList();
364 Объявляет — List<VersionWarningLevelDefaultAttribute> merged = new List<VersionWarningLevelDefaultAttribute>(sorted.Count);
366 Цикл — for (int i = 0; i < sorted.Count - 1; i++)
368   Объявляет — VersionWarningLevelDefaultAttribute current = sorted[i];
369   Объявляет — VersionWarningLevelDefaultAttribute next = sorted[i + 1];
371   Если current.MaxVersion < next.MinVersion - 1
373     Вызывает Logger?.LogWarning("Malformed VersionWarningLevelDefaultAttribute collection; taking corrective action to address gap in range (CurrentMax: {CurrentMax} NextMin: {NextMin}-1).", next.MinVersion, current.MaxVersion)
376     Записывает в current значение new VersionWarningLevelDefaultAttribute( current.DefaultLevel, current.MinVersion, next.MinVersion - 1 )
382   Иначе
382     Если next.MinVersion <= current.MaxVersion
384       Вызывает Logger?.LogWarning("Malformed VersionWarningLevelDefaultAttribute collection; taking corrective action to address overlap in range (NextMin: {NextMin} <= CurrentMax: {CurrentMax}).", next.MinVersion, current.MaxVersion)
387       Записывает в next значение new VersionWarningLevelDefaultAttribute( next.DefaultLevel, current.MaxVersion + 1, next.MaxVersion )
394       Записывает в sorted[i + 1] значение next
397   Вызывает merged.Add(current)
400 Вызывает merged.Add(sorted.Last())
402 Возвращает merged
```

<a id="sym-19616"></a>

## WarningLevelResolverWrapper

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverDelegateAttribute.cs, строка 29 · method

```
WarningLevelResolverWrapper(WarningLevelResolverDelegateAttribute filterAttribute, MethodInfo method)
```

Границы Ctags · строки 29–33

```
31 Записывает в _applyWarningsFilterDelegateAttribute значение filterAttribute
32 Записывает в _method значение method
```

<a id="sym-19617"></a>

## ResolveWarningLevelDefault

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverDelegateAttribute.cs, строка 36 · method

```
ResolveWarningLevelDefault(IList<WarningLevelDefaultAttribute> unsortedDefaultValueAttributes, BuildSystemContext? buildSystemContext)
```

AST · строки 36–53

```
38 Объявляет — WarningLevel defaultWarningLevel = WarningLevel.Default;
41 Защищённый блок — try
43   Объявляет — object? result = _method?.Invoke(null, [unsortedDefaultValueAttributes, buildSystemContext]);
44   Записывает в defaultWarningLevel значение result != null ? (WarningLevel)result : WarningLevel.Default
46   Обработчик исключения — catch (Exception e)
48     Вызывает _logger?.LogWarning("Have failed to reflectively invoke (name:{MethodName}) in the CanApply context. Exception: {Exception}.", _method?.Name, e.Message)
51 Возвращает defaultWarningLevel
```

<a id="sym-19618"></a>

## WarningLevelResolverDelegateAttribute

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverDelegateAttribute.cs, строка 66 · method

```
WarningLevelResolverDelegateAttribute(string resolverName)
```

Границы Ctags · строки 66–69

```
68 Записывает в _resolverName значение resolverName
```

<a id="sym-19619"></a>

## ResolveWarningLevelDefault

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverRegistry.cs, строка 25 · method

```
ResolveWarningLevelDefault(IList<WarningLevelDefaultAttribute> unsortedDefaultValueAttributes, BuildSystemContext? buildSystemContext)
```

Комментарий исходника

```
<summary>
Resolves a <see cref="WarningLevel"/> given a set of <see cref="WarningLevelDefaultAttribute"/>.
</summary>
<param name="unsortedDefaultValueAttributes">The set of attributes to consider in resolution.</param>
<param name="buildSystemContext">The build system context to evaluate these under.</param>
<returns>The resolved warning level.</returns>
```

<a id="sym-19620"></a>

## RequestResolver

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverRegistry.cs, строка 48 · method

```
RequestResolver(string resolverName)
```

AST · строки 48–54

```
50 Объявляет — IWarningLevelResolver? returnResolver;
51 Вызывает Resolvers.TryGetValue(resolverName, out returnResolver)
53 Возвращает returnResolver
```

<a id="sym-19621"></a>

## WarningLevelResolverRegistry

Source/Programs/UnrealBuildTool/Configuration/CompileWarnings/WarningLevelResolverRegistry.cs, строка 56 · method

```
WarningLevelResolverRegistry()
```

Границы Ctags · строки 56–113

```
60 Объявляет — MethodInfo? reflectiveInterfaceMethodInfo = typeof(IWarningLevelResolver).GetMethod(nameof(IWarningLevelResolver.ResolveWarningLevelDefault));
62 Если reflectiveInterfaceMethodInfo != null
64   Объявляет — Assembly assembly = Assembly.GetExecutingAssembly();
65   Объявляет — Type[] allTypes = assembly.GetTypes();
66   Объявляет — List<MethodInfo> delegatesForConsideration = new List<MethodInfo>();
68   Перебор — foreach (Type type in allTypes)
70     Объявляет — IEnumerable<MethodInfo> methodsWithAttribute = type .GetMethods(BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic) .Where(m => m.GetCustomAttributes(typeof(WarningLevelResolverDelegateAttribute), false).Length > 0);
74     Вызывает delegatesForConsideration.AddRange(methodsWithAttribute)
77   Перебор — foreach (MethodInfo mi in delegatesForConsideration)
79     Если mi.ReturnType != reflectiveInterfaceMethodInfo.ReturnType
81       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with WarningLevelResolverDelegateAttribute as it doesn't return {ReturnType}.", mi.Name, reflectiveInterfaceMethodInfo.ReturnType.Name)
82       Переходит к следующей итерации — continue;
85     Если mi.GetParameters().Length != reflectiveInterfaceMethodInfo.GetParameters().Length
87       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with WarningLevelResolverDelegateAttribute as it doesn't contain the same number of parameters as the base method interface ({Count})", mi.Name, reflectiveInterfaceMethodInfo.GetParameters().Length)
88       Переходит к следующей итерации — continue;
90     Если !mi.GetParameters().SequenceEqual(reflectiveInterfaceMethodInfo.GetParameters(), EqualityComparer<ParameterInfo>.Create((a, b) => a?.ParameterType == b?.ParameterType))
92       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with WarningLevelResolverDelegateAttribute it's parameters don't match the base method interface.", mi.Name)
93       Переходит к следующей итерации — continue;
96     Объявляет — WarningLevelResolverDelegateAttribute? attributeInstance = mi.GetCustomAttribute<WarningLevelResolverDelegateAttribute>();
97     Если attributeInstance == null
99       Вызывает _logger?.LogWarning("Skipping MethodInfo (name:{MethodName}) annotated with WarningLevelResolverDelegateAttribute as reflection has failed to obtain the attribute instance.", mi.Name)
100       Переходит к следующей итерации — continue;
103     Если !_attributeNameToBehaviour.TryAdd(attributeInstance.ResolverName, new WarningLevelResolverWrapper(attributeInstance, mi))
105       Вызывает _logger?.LogWarning("Duplicate resolver names ({DuplicateName}) encountered when building the WarningLevelResolverRegistry.", attributeInstance.ResolverName)
110 Иначе
111   Вызывает _logger?.LogWarning("Base method interface was null. Ignoring all method reflective methods used for resolvers.")
```

<a id="sym-19622"></a>

## LocalizationTargetDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 89 · method

```
LocalizationTargetDescriptor(string InName, LocalizationTargetDescriptorLoadingPolicy InLoadingPolicy)
```

Границы Ctags · строки 89–95

```
91 Записывает в Name значение InName
92 Записывает в LoadingPolicy значение InLoadingPolicy
94 Записывает в ConfigGenerationPolicy значение LocalizationConfigGenerationPolicy.Never
```

<a id="sym-19623"></a>

## LocalizationTargetDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 103 · method

```
LocalizationTargetDescriptor(string InName, LocalizationTargetDescriptorLoadingPolicy InLoadingPolicy, LocalizationConfigGenerationPolicy InGenerationPolicy)
```

Границы Ctags · строки 103–108

```
105 Записывает в Name значение InName
106 Записывает в LoadingPolicy значение InLoadingPolicy
107 Записывает в ConfigGenerationPolicy значение InGenerationPolicy
```

<a id="sym-19624"></a>

## FromJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 115 · method

```
FromJsonObject(JsonObject InObject)
```

AST · строки 115–124

```
117 Объявляет — LocalizationTargetDescriptor descriptor = new LocalizationTargetDescriptor(InObject.GetStringField("Name"), InObject.GetEnumField<LocalizationTargetDescriptorLoadingPolicy>("LoadingPolicy"));
118 Объявляет — LocalizationConfigGenerationPolicy policy;
119 Если InObject.TryGetEnumField<LocalizationConfigGenerationPolicy>("ConfigGenerationPolicy", out policy)
121   Записывает в descriptor.ConfigGenerationPolicy значение policy
123 Возвращает descriptor
```

<a id="sym-19625"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 130 · method

```
Write(JsonWriter Writer)
```

AST · строки 130–137

```
132 Вызывает Writer.WriteObjectStart()
133 Вызывает Writer.WriteValue("Name", Name)
134 Вызывает Writer.WriteValue("LoadingPolicy", LoadingPolicy.ToString())
135 Вызывает Writer.WriteValue("ConfigGenerationPolicy", ConfigGenerationPolicy.ToString())
136 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19626"></a>

## ToJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 139 · method

```
ToJsonObject()
```

AST · строки 139–147

```
141 Объявляет — JsonObject localizationTargetObject = new JsonObject();
142 Вызывает localizationTargetObject.AddOrSetFieldValue("Name", Name)
143 Вызывает localizationTargetObject.AddOrSetFieldValue("LoadingPolicy", LoadingPolicy.ToString())
144 Вызывает localizationTargetObject.AddOrSetFieldValue("ConfigGenerationPolicy", ConfigGenerationPolicy.ToString())
146 Возвращает localizationTargetObject
```

<a id="sym-19627"></a>

## WriteArray

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 155 · method

```
WriteArray(JsonWriter Writer, string Name, LocalizationTargetDescriptor[]? Targets)
```

AST · строки 155–166

```
157 Если Targets != null && Targets.Length > 0
159   Вызывает Writer.WriteArrayStart(Name)
160   Перебор — foreach (LocalizationTargetDescriptor Target in Targets)
162     Вызывает Target.Write(Writer)
164   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-19628"></a>

## UpdateJson

Source/Programs/UnrealBuildTool/Configuration/Descriptors/LocalizationDescriptor.cs, строка 174 · method

```
UpdateJson(JsonObject InObject, string Name, LocalizationTargetDescriptor[]? Targets)
```

AST · строки 174–187

```
176 Если Targets != null && Targets.Length > 0
178   Объявляет — JsonObject[] JsonObjects = Targets.Select(X => X.ToJsonObject()).ToArray();
179   Вызывает InObject.AddOrSetFieldValue(Name, JsonObjects)
182 Иначе
185   Вызывает InObject.RemoveField(Name)
```

<a id="sym-19629"></a>

## ModuleDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 251 · method

```
ModuleDescriptor(string InName, ModuleHostType InType)
```

Границы Ctags · строки 251–255

```
253 Записывает в Name значение InName
254 Записывает в Type значение InType
```

<a id="sym-19630"></a>

## FromJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 263 · method

```
FromJsonObject(JsonObject InObject, FileReference JsonFilePath)
```

AST · строки 263–417

```
265 Объявляет — ModuleDescriptor Module = new ModuleDescriptor(InObject.GetStringField("Name"), InObject.GetEnumField<ModuleHostType>("Type"));
267 Объявляет — ModuleLoadingPhase LoadingPhase;
268 Если InObject.TryGetEnumField<ModuleLoadingPhase>("LoadingPhase", out LoadingPhase)
270   Записывает в Module.LoadingPhase значение LoadingPhase
273 Защищённый блок — try
275   Объявляет — string[]? PlatformAllowList;
278   Записывает в Module.PlatformAllowList значение null
279   Если InObject.TryGetStringArrayFieldWithDeprecatedFallback("PlatformAllowList", "WhitelistPlatforms", out PlatformAllowList)
281     Записывает в Module.PlatformAllowList значение new List<UnrealTargetPlatform>()
282     Перебор — foreach (string TargetPlatformName in PlatformAllowList)
284       Объявляет — UnrealTargetPlatform Platform;
285       Если UnrealTargetPlatform.TryParse(TargetPlatformName, out Platform)
287         Вызывает Module.PlatformAllowList.Add(Platform)
289       Иначе
289         Если !PluginDescriptor.IsAllowableMissingPlatform(TargetPlatformName, JsonFilePath.Directory)
291           Вызывает Log.TraceWarningTask(JsonFilePath, $"Unknown platform {TargetPlatformName} while parsing allow list for module descriptor {Module.Name}")
296   Объявляет — string[]? PlatformDenyList;
297   Если InObject.TryGetStringArrayFieldWithDeprecatedFallback("PlatformDenyList", "BlacklistPlatforms", out PlatformDenyList)
299     Записывает в Module.PlatformDenyList значение new List<UnrealTargetPlatform>()
300     Перебор — foreach (string TargetPlatformName in PlatformDenyList)
302       Объявляет — UnrealTargetPlatform Platform;
303       Если UnrealTargetPlatform.TryParse(TargetPlatformName, out Platform)
305         Вызывает Module.PlatformDenyList.Add(Platform)
307       Иначе
307         Если !PluginDescriptor.IsAllowableMissingPlatform(TargetPlatformName, JsonFilePath.Directory)
309           Вызывает Log.TraceWarningTask(JsonFilePath, $"Unknown platform {TargetPlatformName} while parsing deny list for module descriptor {Module.Name}")
315   Вложенное определение — Dictionary<UnrealTargetPlatform,List<UnrealArch>> ParsePlatformArchitectureList( string[] PlatformArchitectureList )
359   Если InObject.TryGetStringArrayField("PlatformArchitectureAllowList", out string[]? PlatformArchitectureAllowList )
361     Записывает в Module.PlatformArchitectureAllowList значение ParsePlatformArchitectureList(PlatformArchitectureAllowList)
364   Если InObject.TryGetStringArrayField("PlatformArchitectureDenyList", out string[]? PlatformArchitectureDenyList )
366     Записывает в Module.PlatformArchitectureDenyList значение ParsePlatformArchitectureList(PlatformArchitectureDenyList)
369   Записывает в Module.TargetAllowList значение InObject.GetEnumArrayFieldWithDeprecatedFallback<TargetType>("TargetAllowList", "WhitelistTargets")
370   Записывает в Module.TargetDenyList значение InObject.GetEnumArrayFieldWithDeprecatedFallback<TargetType>("TargetDenyList", "BlacklistTargets")
371   Записывает в Module.TargetConfigurationAllowList значение InObject.GetEnumArrayFieldWithDeprecatedFallback<UnrealTargetConfiguration>("TargetConfigurationAllowList", "WhitelistTargetConfigurations")
372   Записывает в Module.TargetConfigurationDenyList значение InObject.GetEnumArrayFieldWithDeprecatedFallback<UnrealTargetConfiguration>("TargetConfigurationDenyList", "BlacklistTargetConfigurations")
374   Обработчик исключения — catch (BuildException Ex)
376     Вызывает ExceptionUtils.AddContext(Ex, "while parsing module descriptor '{0}'", Module.Name)
377     Выбрасывает исключение — throw;
380 Объявляет — string[]? ProgramAllowList;
381 Если InObject.TryGetStringArrayFieldWithDeprecatedFallback("ProgramAllowList", "WhitelistPrograms", out ProgramAllowList)
383   Записывает в Module.ProgramAllowList значение ProgramAllowList
386 Объявляет — string[]? ProgramDenyList;
387 Если InObject.TryGetStringArrayFieldWithDeprecatedFallback("ProgramDenyList", "BlacklistPrograms", out ProgramDenyList)
389   Записывает в Module.ProgramDenyList значение ProgramDenyList
392 Объявляет — string[]? GameTargetAllowList;
393 Если InObject.TryGetStringArrayField("GameTargetAllowList", out GameTargetAllowList)
395   Записывает в Module.GameTargetAllowList значение GameTargetAllowList
398 Объявляет — string[]? GameTargetDenyList;
399 Если InObject.TryGetStringArrayField("GameTargetDenyList", out GameTargetDenyList)
401   Записывает в Module.GameTargetDenyList значение GameTargetDenyList
404 Объявляет — string[]? AdditionalDependencies;
405 Если InObject.TryGetStringArrayField("AdditionalDependencies", out AdditionalDependencies)
407   Записывает в Module.AdditionalDependencies значение AdditionalDependencies
410 Объявляет — bool bHasExplicitPlatforms;
411 Если InObject.TryGetBoolField("HasExplicitPlatforms", out bHasExplicitPlatforms)
413   Записывает в Module.bHasExplicitPlatforms значение bHasExplicitPlatforms
416 Возвращает Module
```

<a id="sym-19631"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 423 · method

```
Write(JsonWriter Writer)
```

AST · строки 423–534

```
425 Вызывает Writer.WriteObjectStart()
426 Вызывает Writer.WriteValue("Name", Name)
427 Вызывает Writer.WriteValue("Type", Type.ToString())
428 Вызывает Writer.WriteValue("LoadingPhase", LoadingPhase.ToString())
432 Если PlatformAllowList != null
434   Вызывает Writer.WriteArrayStart("PlatformAllowList")
435   Перебор — foreach (UnrealTargetPlatform Platform in PlatformAllowList)
437     Вызывает Writer.WriteValue(Platform.ToString())
439   Вызывает Writer.WriteArrayEnd()
441 Если PlatformDenyList != null && PlatformDenyList.Count > 0
443   Вызывает Writer.WriteArrayStart("PlatformDenyList")
444   Перебор — foreach (UnrealTargetPlatform Platform in PlatformDenyList)
446     Вызывает Writer.WriteValue(Platform.ToString())
448   Вызывает Writer.WriteArrayEnd()
450 Если PlatformArchitectureAllowList != null && PlatformArchitectureAllowList.Count > 0
452   Вызывает Writer.WriteArrayStart("PlatformArchitectureAllowList")
453   Перебор — foreach (string PlatformArchitecture in PlatformArchitectureAllowList.SelectMany( Pair => Pair.Value.Select( Arch => $"{Pair.Key}:{Arch}" ) ))
455     Вызывает Writer.WriteValue(PlatformArchitecture)
457   Вызывает Writer.WriteArrayEnd()
459 Если PlatformArchitectureDenyList != null && PlatformArchitectureDenyList.Count > 0
461   Вызывает Writer.WriteArrayStart("PlatformArchitectureDenyList")
462   Перебор — foreach (string PlatformArchitecture in PlatformArchitectureDenyList.SelectMany( Pair => Pair.Value.Select( Arch => $"{Pair.Key}:{Arch}" ) ))
464     Вызывает Writer.WriteValue(PlatformArchitecture)
466   Вызывает Writer.WriteArrayEnd()
468 Если TargetAllowList != null && TargetAllowList.Length > 0
470   Вызывает Writer.WriteArrayStart("TargetAllowList")
471   Перебор — foreach (TargetType Target in TargetAllowList)
473     Вызывает Writer.WriteValue(Target.ToString())
475   Вызывает Writer.WriteArrayEnd()
477 Если TargetDenyList != null && TargetDenyList.Length > 0
479   Вызывает Writer.WriteArrayStart("TargetDenyList")
480   Перебор — foreach (TargetType Target in TargetDenyList)
482     Вызывает Writer.WriteValue(Target.ToString())
484   Вызывает Writer.WriteArrayEnd()
486 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0
488   Вызывает Writer.WriteArrayStart("TargetConfigurationAllowList")
489   Перебор — foreach (UnrealTargetConfiguration Config in TargetConfigurationAllowList)
491     Вызывает Writer.WriteValue(Config.ToString())
493   Вызывает Writer.WriteArrayEnd()
495 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Length > 0
497   Вызывает Writer.WriteArrayStart("TargetConfigurationDenyList")
498   Перебор — foreach (UnrealTargetConfiguration Config in TargetConfigurationDenyList)
500     Вызывает Writer.WriteValue(Config.ToString())
502   Вызывает Writer.WriteArrayEnd()
504 Если ProgramAllowList != null && ProgramAllowList.Length > 0
506   Вызывает Writer.WriteStringArrayField("ProgramAllowList", ProgramAllowList)
508 Если ProgramDenyList != null && ProgramDenyList.Length > 0
510   Вызывает Writer.WriteStringArrayField("ProgramDenyList", ProgramDenyList)
512 Если GameTargetAllowList != null && GameTargetAllowList.Length > 0
514   Вызывает Writer.WriteStringArrayField("GameTargetAllowList", GameTargetAllowList)
516 Если GameTargetDenyList != null && GameTargetDenyList.Length > 0
518   Вызывает Writer.WriteStringArrayField("GameTargetDenyList", GameTargetDenyList)
520 Если AdditionalDependencies != null && AdditionalDependencies.Length > 0
522   Вызывает Writer.WriteArrayStart("AdditionalDependencies")
523   Перебор — foreach (string AdditionalDependency in AdditionalDependencies)
525     Вызывает Writer.WriteValue(AdditionalDependency)
527   Вызывает Writer.WriteArrayEnd()
529 Если bHasExplicitPlatforms
531   Вызывает Writer.WriteValue("HasExplicitPlatforms", bHasExplicitPlatforms)
533 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19632"></a>

## ToJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 536 · method

```
ToJsonObject()
```

AST · строки 536–602

```
538 Объявляет — JsonObject ModuleObject = new JsonObject();
539 Вызывает ModuleObject.AddOrSetFieldValue("Name", Name)
540 Вызывает ModuleObject.AddOrSetFieldValue("Type", Type.ToString())
541 Вызывает ModuleObject.AddOrSetFieldValue("LoadingPhase", LoadingPhase.ToString())
545 Если PlatformAllowList != null
547   Объявляет — string[] PlatformAllowListStringArray = PlatformAllowList.Select(X => X.ToString()).ToArray();
548   Вызывает ModuleObject.AddOrSetFieldValue("PlatformAllowList", PlatformAllowListStringArray)
550 Если PlatformDenyList != null && PlatformDenyList.Count > 0
552   Объявляет — string[] PlatformDenyListStringArray = PlatformDenyList.Select(X => X.ToString()).ToArray();
553   Вызывает ModuleObject.AddOrSetFieldValue("PlatformDenyList", PlatformDenyListStringArray)
555 Если PlatformArchitectureAllowList != null && PlatformArchitectureAllowList.Count > 0
557   Объявляет — string[] PlatformArchitectureStringArray = PlatformArchitectureAllowList.SelectMany( Pair => Pair.Value.Select( Arch => $"{Pair.Key}:{Arch}" ) ).ToArray();
558   Вызывает ModuleObject.AddOrSetFieldValue("PlatformArchitectureAllowList", PlatformArchitectureStringArray)
560 Если PlatformArchitectureDenyList != null
562   Объявляет — string[] PlatformArchitectureStringArray = PlatformArchitectureDenyList.SelectMany( Pair => Pair.Value.Select( Arch => $"{Pair.Key}:{Arch}" ) ).ToArray();
563   Вызывает ModuleObject.AddOrSetFieldValue("PlatformArchitectureDenyList", PlatformArchitectureStringArray)
565 Если TargetAllowList != null && TargetAllowList.Length > 0
567   Объявляет — string[] TargetAllowListStringArray = TargetAllowList.Select(X => X.ToString()).ToArray();
568   Вызывает ModuleObject.AddOrSetFieldValue("TargetAllowList", TargetAllowListStringArray)
570 Если TargetDenyList != null && TargetDenyList.Length > 0
572   Объявляет — string[] TargetDenyListStringArray = TargetDenyList.Select(X => X.ToString()).ToArray();
573   Вызывает ModuleObject.AddOrSetFieldValue("TargetDenyList", TargetDenyListStringArray)
575 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0
577   Объявляет — string[] TargetConfigurationAllowListStringArray = TargetConfigurationAllowList.Select(X => X.ToString()).ToArray();
578   Вызывает ModuleObject.AddOrSetFieldValue("TargetConfigurationAllowList", TargetConfigurationAllowListStringArray)
580 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Length > 0
582   Объявляет — string[] TargetConfigurationDenyListStringArray = TargetConfigurationDenyList.Select(X => X.ToString()).ToArray();
583   Вызывает ModuleObject.AddOrSetFieldValue("TargetConfigurationDenyList", TargetConfigurationDenyListStringArray)
585 Если ProgramAllowList != null && ProgramAllowList.Length > 0
587   Вызывает ModuleObject.AddOrSetFieldValue("ProgramAllowList", ProgramAllowList)
589 Если ProgramDenyList != null && ProgramDenyList.Length > 0
591   Вызывает ModuleObject.AddOrSetFieldValue("ProgramDenyList", ProgramDenyList)
593 Если AdditionalDependencies != null && AdditionalDependencies.Length > 0
595   Вызывает ModuleObject.AddOrSetFieldValue("AdditionalDependencies", AdditionalDependencies)
597 Если bHasExplicitPlatforms
599   Вызывает ModuleObject.AddOrSetFieldValue("HasExplicitPlatforms", bHasExplicitPlatforms)
601 Возвращает ModuleObject
```

<a id="sym-19633"></a>

## WriteArray

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 610 · method

```
WriteArray(JsonWriter Writer, string Name, ModuleDescriptor[]? Modules)
```

AST · строки 610–621

```
612 Если Modules != null && Modules.Length > 0
614   Вызывает Writer.WriteArrayStart(Name)
615   Перебор — foreach (ModuleDescriptor Module in Modules)
617     Вызывает Module.Write(Writer)
619   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-19634"></a>

## UpdateJson

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 629 · method

```
UpdateJson(JsonObject InObject, string Name, ModuleDescriptor[]? Modules)
```

AST · строки 629–636

```
631 Если Modules != null && Modules.Length > 0
633   Объявляет — JsonObject[] JsonObjects = Modules.Select(X => X.ToJsonObject()).ToArray();
634   Вызывает InObject.AddOrSetFieldValue(Name, JsonObjects)
```

<a id="sym-19635"></a>

## Validate

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 642 · method

```
Validate(FileReference File)
```

AST · строки 642–649

```
644 Если Type == ModuleHostType.Developer
646   Вызывает Log.TraceWarningOnce("The 'Developer' module type has been deprecated in 4.24. Use 'DeveloperTool' for modules that can be loaded by game/client/server targets in non-shipping configurations, or 'UncookedOnly' for modules that should only be loaded by uncooked editor and program targets (eg. modules containing blueprint nodes)")
647   Вызывает Log.TraceWarningOnce(File, "The 'Developer' module type has been deprecated in 4.24.")
```

<a id="sym-19636"></a>

## IsCompiledInConfiguration

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 661 · method

```
IsCompiledInConfiguration(UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, string TargetName, TargetType TargetType, bool bBuildDeveloperTools, bool bBuildRequiresCookedData, UnrealArchitectures? Architectures = null)
```

AST · строки 661–664

```
663 Возвращает IsCompiledInConfiguration(Platform, Configuration, TargetName, TargetType, bBuildDeveloperTools, bBuildRequiresCookedData, Architectures, out string? _)
```

<a id="sym-19637"></a>

## IsCompiledInConfiguration

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ModuleDescriptor.cs, строка 677 · method

```
IsCompiledInConfiguration(UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, string TargetName, TargetType TargetType, bool bBuildDeveloperTools, bool bBuildRequiresCookedData, UnrealArchitectures? Architectures, [NotNullWhen(false)] out string? invalidReason)
```

AST · строки 677–813

```
684 Если PlatformAllowList != null && !PlatformAllowList.Contains(Platform)
686   Записывает в invalidReason значение $"PlatformAllowList does not include {Platform}"
687   Возвращает false
691 Если PlatformDenyList != null && PlatformDenyList.Contains(Platform)
693   Записывает в invalidReason значение $"PlatformDenyList includes {Platform}"
694   Возвращает false
698 Если Architectures != null && !Architectures.bIsMultiArch && PlatformArchitectureAllowList != null && PlatformArchitectureAllowList.TryGetValue(Platform, out List<UnrealArch>? AllowedArchitectures) && !AllowedArchitectures.Contains(Architectures.SingleArchitecture)
700   Записывает в invalidReason значение $"PlatformArchitectureAllowList does not include {Platform}:{Architectures.SingleArchitecture}"
701   Возвращает false
705 Если Architectures != null && Architectures.bIsMultiArch && PlatformArchitectureDenyList != null && PlatformArchitectureDenyList.ContainsKey(Platform)
707   Выбрасывает исключение — throw new Exception($"PlatformArchitectureDenyList does not support {Platform} Multi-architecture builds ({Name})");
709 Если Architectures != null && !Architectures.bIsMultiArch && PlatformArchitectureDenyList != null && PlatformArchitectureDenyList.TryGetValue(Platform, out List<UnrealArch>? DeniedArchitectures) && DeniedArchitectures.Contains(Architectures.SingleArchitecture)
711   Записывает в invalidReason значение $"PlatformArchitectureDenyList includes {Platform}:{Architectures.SingleArchitecture}"
712   Возвращает false
716 Если TargetAllowList != null && TargetAllowList.Length > 0 && !TargetAllowList.Contains(TargetType)
718   Записывает в invalidReason значение $"TargetAllowList does not include {TargetType}"
719   Возвращает false
723 Если TargetDenyList != null && TargetDenyList.Contains(TargetType)
725   Записывает в invalidReason значение $"PlatformDenyList includes {TargetType}"
726   Возвращает false
730 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0 && !TargetConfigurationAllowList.Contains(Configuration)
732   Записывает в invalidReason значение $"TargetConfigurationAllowList does not include {Configuration}"
733   Возвращает false
737 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Contains(Configuration)
739   Записывает в invalidReason значение $"TargetConfigurationDenyList includes {Configuration}"
740   Возвращает false
743 Если TargetType == TargetType.Program
746   Если ProgramAllowList != null && ProgramAllowList.Length > 0
748     Если !ProgramAllowList.Contains(TargetName)
750       Записывает в invalidReason значение $"ProgramAllowList does not include {TargetName}"
751       Возвращает false
753     Записывает в invalidReason значение null
754     Возвращает true
758   Если ProgramDenyList != null && ProgramDenyList.Contains(TargetName)
760     Записывает в invalidReason значение $"ProgramDenyList includes {TargetName}"
761     Возвращает false
765 Иначе
767   Если GameTargetAllowList != null && GameTargetAllowList.Length > 0 && !GameTargetAllowList.Contains(TargetName)
769     Записывает в invalidReason значение $"GameTargetAllowList does not include {TargetName}"
770     Возвращает false
774   Если GameTargetDenyList != null && GameTargetDenyList.Contains(TargetName)
776     Записывает в invalidReason значение $"GameTargetDenyList includes {TargetName}"
777     Возвращает false
782 Записывает в invalidReason значение $"Module Type {Type} not supported for Target Type {TargetType}"
783 Выбор ветви — switch (Type)
784   Операция — { case ModuleHostType.Runtime: case ModuleHostType.RuntimeNoCommandlet: return TargetType != TargetType.Program; case ModuleHostType.RuntimeAndProgram: return true; case ModuleHostType.CookedOnly: return bBuildRequiresCookedData; case ModuleHostType.UncookedOnly: return !bBuildRequiresCookedData; case ModuleHostType.Developer: return TargetType == TargetType.Editor || TargetType == TargetType.Program; case ModuleHostType.DeveloperTool: return bBuildDeveloperTools; case ModuleHostType.Editor: case ModuleHostType.EditorNoCommandlet: return TargetType == TargetType.Editor; case ModuleHostType.EditorAndProgram: return TargetType == TargetType.Editor || TargetType == TargetType.Program; case ModuleHostType.Program: return TargetType == TargetType.Program; case ModuleHostType.ServerOnly: return TargetType != TargetType.Program && TargetType != TargetType.Client; case ModuleHostType.ClientOnly: case ModuleHostType.ClientOnlyNoCommandlet: return TargetType != TargetType.Program && TargetType != TargetType.Server; }
812 Возвращает false
```

<a id="sym-19638"></a>

## From

Source/Programs/UnrealBuildTool/Configuration/Descriptors/OriginalTargetDescriptor.cs, строка 104 · method

```
From(TargetDescriptor targetDescriptor)
```

AST · строки 104–142

```
106 Объявляет — Span<FileReference> fileLists = CollectionsMarshal.AsSpan(targetDescriptor.FileLists);
107 Объявляет — Span<FileReference> specificFilesToCompile = CollectionsMarshal.AsSpan(targetDescriptor.SpecificFilesToCompile);
108 Объявляет — Span<string> relativePathsToSpecificFiles = CollectionsMarshal.AsSpan(targetDescriptor.RelativePathsToSpecificFilesToCompile);
109 Возвращает new() { ProjectFile = targetDescriptor.ProjectFile, Name = targetDescriptor.Name, Platform = targetDescriptor.Platform, Configuration = targetDescriptor.Configuration, Architectures = new(targetDescriptor.Architectures), AdditionalArguments = targetDescriptor.AdditionalArguments, IsTestsTarget = targetDescriptor.IsTestsTarget, ForeignPlugin = targetDescriptor.ForeignPlugin, bBuildPluginAsLocal = targetDescriptor.bBuildPluginAsLocal, bBuildDependantPlugins = targetDescriptor.bBuildDependantPlugins, OnlyModuleNames = ImmutableHashSet.Create(targetDescriptor.OnlyModuleNames.Comparer, [.. targetDescriptor.OnlyModuleNames]), FileLists = ImmutableArray.Create(fileLists), SpecificFilesToCompile = ImmutableArray.Create(specificFilesToCompile), RelativePathsToSpecificFilesToCompile = ImmutableArray.Create(relativePathsToSpecificFiles), WorkingDir = targetDescriptor.WorkingDir, bSingleFileBuildDependents = targetDescriptor.bSingleFileBuildDependents, HotReloadMode = targetDescriptor.HotReloadMode, HotReloadModuleNameToSuffix = ImmutableDictionary.CreateRange<string, int>( targetDescriptor.HotReloadModuleNameToSuffix.Comparer, [.. targetDescriptor.HotReloadModuleNameToSuffix]), LiveCodingModules = targetDescriptor.LiveCodingModules, LiveCodingManifest = targetDescriptor.LiveCodingManifest, LiveCodingLimit = targetDescriptor.LiveCodingLimit, bQuiet = targetDescriptor.bQuiet, bRebuild = targetDescriptor.bRebuild, bUseUnityBuild = targetDescriptor.bUseUnityBuild, bForceUnityBuild = targetDescriptor.bForceUnityBuild, bIWYU = targetDescriptor.bIWYU, bProfilingCompile = targetDescriptor.bProfilingCompile, IntermediateEnvironment = targetDescriptor.IntermediateEnvironment, }
```

<a id="sym-19639"></a>

## PluginDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 280 · method

```
PluginDescriptor(JsonObject RawObject, FileReference PluginPath)
```

Границы Ctags · строки 280–434

```
282 Записывает в CachedJson значение RawObject
284 Если !RawObject.TryGetIntegerField("FileVersion", out FileVersion)
286   Если !RawObject.TryGetIntegerField("PluginFileVersion", out FileVersion)
288     Выбрасывает исключение — throw new BuildException("Plugin descriptor does not contain a valid FileVersion entry");
293 Если FileVersion > (int)PluginDescriptorVersion.Latest
295   Выбрасывает исключение — throw new BuildException("Plugin descriptor appears to be in a newer version ({0}) of the file format that we can load (max version: {1}).", FileVersion, (int)PluginDescriptorVersion.Latest);
299 Вызывает RawObject.TryGetIntegerField("Version", out Version)
300 Вызывает RawObject.TryGetStringField("VersionName", out VersionName)
301 Вызывает RawObject.TryGetStringField("FriendlyName", out FriendlyName)
302 Вызывает RawObject.TryGetStringField("Description", out Description)
304 Если !RawObject.TryGetStringField("Category", out Category)
307   Вызывает RawObject.TryGetStringField("CategoryPath", out Category)
312 Если Category != null && Category.Length >= 2 && Category.StartsWith("\"", StringComparison.Ordinal) && Category.EndsWith("\"", StringComparison.Ordinal)
314   Записывает в Category значение Category.Substring(1, Category.Length - 2)
317 Вызывает RawObject.TryGetStringField("CreatedBy", out CreatedBy)
318 Вызывает RawObject.TryGetStringField("CreatedByURL", out CreatedByURL)
319 Вызывает RawObject.TryGetStringField("DocsURL", out DocsURL)
320 Вызывает RawObject.TryGetStringField("MarketplaceURL", out MarketplaceURL)
321 Вызывает RawObject.TryGetStringField("SupportURL", out SupportURL)
322 Вызывает RawObject.TryGetStringField("EngineVersion", out EngineVersion)
323 Вызывает RawObject.TryGetStringField("DeprecatedEngineVersion", out DeprecatedEngineVersion)
324 Вызывает RawObject.TryGetStringArrayField("SupportedPrograms", out SupportedPrograms)
325 Вызывает RawObject.TryGetBoolField("bIsPluginExtension", out bIsPluginExtension)
327 Объявляет — string[]? SupportedTargetPlatformNames;
328 Если RawObject.TryGetStringArrayField("SupportedTargetPlatforms", out SupportedTargetPlatformNames)
330   Записывает в SupportedTargetPlatforms значение new List<UnrealTargetPlatform>()
331   Перебор — foreach (string TargetPlatformName in SupportedTargetPlatformNames)
333     Объявляет — UnrealTargetPlatform Platform;
334     Если UnrealTargetPlatform.TryParse(TargetPlatformName, out Platform)
336       Вызывает SupportedTargetPlatforms.Add(Platform)
338     Иначе
338       Если !IsAllowableMissingPlatform(TargetPlatformName, PluginPath.Directory)
340         Вызывает Log.TraceWarningTask(PluginPath, $"Unknown platform {TargetPlatformName} listed in plugin with FriendlyName \"{FriendlyName}\"")
345 Объявляет — JsonObject[]? ModulesArray;
346 Если RawObject.TryGetObjectArrayField("Modules", out ModulesArray)
348   Записывает в Modules значение Array.ConvertAll(ModulesArray, x => ModuleDescriptor.FromJsonObject(x, PluginPath)).ToList()
351 Объявляет — JsonObject[]? LocalizationTargetsArray;
352 Если RawObject.TryGetObjectArrayField("LocalizationTargets", out LocalizationTargetsArray)
354   Записывает в LocalizationTargets значение Array.ConvertAll(LocalizationTargetsArray, x => LocalizationTargetDescriptor.FromJsonObject(x))
357 Вызывает RawObject.TryGetStringField("VersePath", out VersePath)
359 Объявляет — VerseScope PluginVerseScope;
360 Если RawObject.TryGetEnumField<VerseScope>("VerseScope", out PluginVerseScope)
362   Записывает в VerseScope значение PluginVerseScope
365 Объявляет — uint PluginVerseVersion;
366 Если RawObject.TryGetUnsignedIntegerField("VerseVersion", out PluginVerseVersion)
368   Записывает в VerseVersion значение PluginVerseVersion
371 Объявляет — bool bPluginEnableSceneGraph;
372 Если RawObject.TryGetBoolField("EnableSceneGraph", out bPluginEnableSceneGraph)
374   Записывает в bEnableSceneGraph значение bPluginEnableSceneGraph
377 Объявляет — bool bPluginEnableSceneGraphAnimation;
378 Если RawObject.TryGetBoolField("EnableSceneGraphAnimation", out bPluginEnableSceneGraphAnimation)
380   Записывает в bEnableSceneGraphAnimation значение bPluginEnableSceneGraphAnimation
383 Объявляет — bool bPluginEnableVerseAssetReflection;
384 Если RawObject.TryGetBoolField("EnableVerseAssetReflection", out bPluginEnableVerseAssetReflection)
386   Записывает в bEnableVerseAssetReflection значение bPluginEnableVerseAssetReflection
389 Объявляет — bool bEnabledByDefaultValue;
390 Если RawObject.TryGetBoolField("EnabledByDefault", out bEnabledByDefaultValue)
392   Записывает в bEnabledByDefault значение bEnabledByDefaultValue
395 Вызывает RawObject.TryGetBoolField("CanContainContent", out bCanContainContent)
396 Вызывает RawObject.TryGetBoolField("CanContainVerse", out bCanContainVerse)
397 Вызывает RawObject.TryGetBoolField("IsBetaVersion", out bIsBetaVersion)
398 Вызывает RawObject.TryGetBoolField("IsExperimentalVersion", out bIsExperimentalVersion)
399 Вызывает RawObject.TryGetBoolField("Installed", out bInstalled)
401 Объявляет — bool bCanBeUsedWithUnrealHeaderTool;
402 Если RawObject.TryGetBoolField("CanBeUsedWithUnrealHeaderTool", out bCanBeUsedWithUnrealHeaderTool) && bCanBeUsedWithUnrealHeaderTool
404   Вызывает Array.Resize(ref SupportedPrograms, (SupportedPrograms == null) ? 1 : SupportedPrograms.Length + 1)
405   Записывает в SupportedPrograms[^1] значение "UnrealHeaderTool"
408 Вызывает RawObject.TryGetBoolField("RequiresBuildPlatform", out bRequiresBuildPlatform)
409 Вызывает RawObject.TryGetBoolField("Sealed", out bIsSealed)
410 Вызывает RawObject.TryGetBoolField("NoCode", out bNoCode)
411 Вызывает RawObject.TryGetBoolField("NoGameFeatureContent", out bNoGameFeatureContent)
412 Вызывает RawObject.TryGetBoolField("ExplicitlyLoaded", out bExplicitlyLoaded)
413 Вызывает RawObject.TryGetBoolField("HasExplicitPlatforms", out bHasExplicitPlatforms)
415 Вызывает CustomBuildSteps.TryRead(RawObject, "PreBuildSteps", out PreBuildSteps)
416 Вызывает CustomBuildSteps.TryRead(RawObject, "PostBuildSteps", out PostBuildSteps)
418 Объявляет — JsonObject[]? PluginsArray;
419 Если RawObject.TryGetObjectArrayField("Plugins", out PluginsArray)
421   Записывает в Plugins значение Array.ConvertAll(PluginsArray, x => PluginReferenceDescriptor.FromJsonObject(x)).ToList()
424 Объявляет — JsonObject[]? DisallowedPluginsArray;
425 Если RawObject.TryGetObjectArrayField("DisallowedPlugins", out DisallowedPluginsArray)
427   Записывает в DisallowedPlugins значение Array.ConvertAll(DisallowedPluginsArray, x => x.GetStringField("Name"))
430 Иначе
432   Вызывает RawObject.TryGetStringArrayField("DisallowedPlugins", out DisallowedPlugins)
```

<a id="sym-19640"></a>

## FromFile

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 441 · method

```
FromFile(FileReference FileName)
```

AST · строки 441–455

```
443 Защищённый блок — try
445   Объявляет — JsonObject RawObject = JsonObject.Read(FileName);
447   Объявляет — PluginDescriptor Descriptor = new PluginDescriptor(RawObject, FileName);
448   Вызывает Descriptor.Validate(FileName)
449   Возвращает Descriptor
451   Обработчик исключения — catch (JsonException ex)
453     Выбрасывает исключение — throw new JsonException($"{ex.Message} (in {FileName})", FileName.FullName, ex.LineNumber, ex.BytePositionInLine, ex);
```

<a id="sym-19641"></a>

## Save

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 461 · method

```
Save(string FileName)
```

AST · строки 461–469

```
463 Область использования — using (JsonWriter Writer = new JsonWriter(FileName))
465   Вызывает Writer.WriteObjectStart()
466   Вызывает Write(Writer)
467   Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19642"></a>

## Save2

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 475 · method

```
Save2(string fileName)
```

AST · строки 475–481

```
478 Вызывает UpdateJson()
479 Объявляет — string jsonString = CachedJson.ToJsonString();
480 Вызывает File.WriteAllText(fileName, jsonString)
```

<a id="sym-19643"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 487 · method

```
Write(JsonWriter Writer)
```

AST · строки 487–606

```
489 Вызывает Writer.WriteValue("FileVersion", (int)ProjectDescriptorVersion.Latest)
490 Вызывает Writer.WriteValue("Version", Version)
491 Вызывает Writer.WriteValue("VersionName", VersionName)
492 Вызывает Writer.WriteValue("FriendlyName", FriendlyName)
493 Вызывает Writer.WriteValue("Description", Description)
494 Вызывает Writer.WriteValue("Category", Category)
495 Вызывает Writer.WriteValue("CreatedBy", CreatedBy)
496 Вызывает Writer.WriteValue("CreatedByURL", CreatedByURL)
497 Вызывает Writer.WriteValue("DocsURL", DocsURL)
498 Вызывает Writer.WriteValue("MarketplaceURL", MarketplaceURL)
499 Вызывает Writer.WriteValue("SupportURL", SupportURL)
500 Если !String.IsNullOrEmpty(EngineVersion)
502   Вызывает Writer.WriteValue("EngineVersion", EngineVersion)
504 Если !String.IsNullOrEmpty(DeprecatedEngineVersion)
506   Вызывает Writer.WriteValue("DeprecatedEngineVersion", DeprecatedEngineVersion)
508 Если !String.IsNullOrEmpty(VersePath)
510   Вызывает Writer.WriteValue("VersePath", VersePath)
512 Если VerseScope != VerseScope.PublicUser
514   Вызывает Writer.WriteValue("VerseScope", VerseScope.ToString())
516 Если VerseVersion.HasValue
518   Вызывает Writer.WriteValue("VerseVersion", VerseVersion.Value)
520 Если bEnabledByDefault.HasValue
522   Вызывает Writer.WriteValue("EnabledByDefault", bEnabledByDefault.Value)
524 Вызывает Writer.WriteValue("CanContainContent", bCanContainContent)
525 Если bCanContainVerse
527   Вызывает Writer.WriteValue("CanContainVerse", bCanContainVerse)
529 Если bIsBetaVersion
531   Вызывает Writer.WriteValue("IsBetaVersion", bIsBetaVersion)
533 Если bIsExperimentalVersion
535   Вызывает Writer.WriteValue("IsExperimentalVersion", bIsExperimentalVersion)
537 Если bInstalled
539   Вызывает Writer.WriteValue("Installed", bInstalled)
542 Если bRequiresBuildPlatform
544   Вызывает Writer.WriteValue("RequiresBuildPlatform", bRequiresBuildPlatform)
547 Если bIsSealed
549   Вызывает Writer.WriteValue("Sealed", bIsSealed)
552 Если bNoCode
554   Вызывает Writer.WriteValue("NoCode", bNoCode)
557 Если bNoGameFeatureContent
559   Вызывает Writer.WriteValue("NoGameFeatureContent", bNoGameFeatureContent)
562 Если bExplicitlyLoaded
564   Вызывает Writer.WriteValue("ExplicitlyLoaded", bExplicitlyLoaded)
567 Если bHasExplicitPlatforms
569   Вызывает Writer.WriteValue("HasExplicitPlatforms", bHasExplicitPlatforms)
572 Если SupportedTargetPlatforms != null && SupportedTargetPlatforms.Count > 0
574   Вызывает Writer.WriteStringArrayField("SupportedTargetPlatforms", SupportedTargetPlatforms.Select<UnrealTargetPlatform, string>(x => x.ToString()).ToArray())
577 Если SupportedPrograms != null && SupportedPrograms.Length > 0
579   Вызывает Writer.WriteStringArrayField("SupportedPrograms", SupportedPrograms)
581 Если bIsPluginExtension
583   Вызывает Writer.WriteValue("bIsPluginExtension", bIsPluginExtension)
586 Если Modules != null && Modules.Count > 0
588   Вызывает ModuleDescriptor.WriteArray(Writer, "Modules", Modules.ToArray())
591 Вызывает LocalizationTargetDescriptor.WriteArray(Writer, "LocalizationTargets", LocalizationTargets)
593 Вызывает PreBuildSteps?.Write(Writer, "PreBuildSteps")
595 Вызывает PostBuildSteps?.Write(Writer, "PostBuildSteps")
597 Если Plugins != null && Plugins.Count > 0
599   Вызывает PluginReferenceDescriptor.WriteArray(Writer, "Plugins", Plugins.ToArray())
602 Если DisallowedPlugins != null && DisallowedPlugins.Length > 0
604   Вызывает Writer.WriteStringArrayField("DisallowedPlugins", DisallowedPlugins)
```

<a id="sym-19644"></a>

## UpdateJson

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 608 · method

```
UpdateJson()
```

AST · строки 608–718

```
610 Вызывает CachedJson.AddOrSetFieldValue("FileVersion", (int)ProjectDescriptorVersion.Latest)
611 Вызывает CachedJson.AddOrSetFieldValue("Version", Version)
612 Вызывает CachedJson.AddOrSetFieldValue("VersionName", VersionName)
613 Вызывает CachedJson.AddOrSetFieldValue("FriendlyName", FriendlyName)
614 Вызывает CachedJson.AddOrSetFieldValue("Description", Description)
615 Вызывает CachedJson.AddOrSetFieldValue("Category", Category)
616 Вызывает CachedJson.AddOrSetFieldValue("CreatedBy", CreatedBy)
617 Вызывает CachedJson.AddOrSetFieldValue("CreatedByURL", CreatedByURL)
618 Вызывает CachedJson.AddOrSetFieldValue("DocsURL", DocsURL)
619 Вызывает CachedJson.AddOrSetFieldValue("MarketplaceURL", MarketplaceURL)
620 Вызывает CachedJson.AddOrSetFieldValue("SupportURL", SupportURL)
621 Если !String.IsNullOrEmpty(EngineVersion)
623   Вызывает CachedJson.AddOrSetFieldValue("EngineVersion", EngineVersion)
625 Если !String.IsNullOrEmpty(DeprecatedEngineVersion)
627   Вызывает CachedJson.AddOrSetFieldValue("DeprecatedEngineVersion", DeprecatedEngineVersion)
629 Если !String.IsNullOrEmpty(VersePath)
631   Вызывает CachedJson.AddOrSetFieldValue("VersePath", VersePath)
633 Если VerseScope != VerseScope.PublicUser
635   Вызывает CachedJson.AddOrSetFieldValue("VerseScope", VerseScope.ToString())
637 Если bEnabledByDefault.HasValue
639   Вызывает CachedJson.AddOrSetFieldValue("EnabledByDefault", bEnabledByDefault.Value)
641 Вызывает CachedJson.AddOrSetFieldValue("CanContainContent", bCanContainContent)
642 Если bCanContainVerse
644   Вызывает CachedJson.AddOrSetFieldValue("CanContainVerse", bCanContainVerse)
646 Если bIsBetaVersion
648   Вызывает CachedJson.AddOrSetFieldValue("IsBetaVersion", bIsBetaVersion)
650 Если bIsExperimentalVersion
652   Вызывает CachedJson.AddOrSetFieldValue("IsExperimentalVersion", bIsExperimentalVersion)
654 Если bInstalled
656   Вызывает CachedJson.AddOrSetFieldValue("Installed", bInstalled)
659 Если bRequiresBuildPlatform
661   Вызывает CachedJson.AddOrSetFieldValue("RequiresBuildPlatform", bRequiresBuildPlatform)
664 Если bIsSealed
666   Вызывает CachedJson.AddOrSetFieldValue("Sealed", bIsSealed)
669 Если bExplicitlyLoaded
671   Вызывает CachedJson.AddOrSetFieldValue("ExplicitlyLoaded", bExplicitlyLoaded)
674 Если bHasExplicitPlatforms
676   Вызывает CachedJson.AddOrSetFieldValue("HasExplicitPlatforms", bHasExplicitPlatforms)
679 Если SupportedTargetPlatforms != null && SupportedTargetPlatforms.Count > 0
681   Вызывает CachedJson.AddOrSetFieldValue("SupportedTargetPlatforms", SupportedTargetPlatforms.Select<UnrealTargetPlatform, string>(x => x.ToString()).ToArray())
684 Если SupportedPrograms != null && SupportedPrograms.Length > 0
686   Вызывает CachedJson.AddOrSetFieldValue("SupportedPrograms", SupportedPrograms)
688 Если bIsPluginExtension
690   Вызывает CachedJson.AddOrSetFieldValue("bIsPluginExtension", bIsPluginExtension)
693 Если Modules != null && Modules.Count > 0
695   Вызывает ModuleDescriptor.UpdateJson(CachedJson, "Modules", Modules.ToArray())
698 Вызывает LocalizationTargetDescriptor.UpdateJson(CachedJson, "LocalizationTargets", LocalizationTargets)
700 Если PreBuildSteps != null
702   Вызывает CachedJson.AddOrSetFieldValue("PreBuildSteps", PreBuildSteps.ToJsonObject())
705 Если PostBuildSteps != null
707   Вызывает CachedJson.AddOrSetFieldValue("PostBuildSteps", PostBuildSteps.ToJsonObject())
710 Если Plugins != null && Plugins.Count > 0
712   Вызывает PluginReferenceDescriptor.UpdateJson(CachedJson, "Plugins", Plugins.ToArray())
714 Если DisallowedPlugins != null && DisallowedPlugins.Length > 0
716   Вызывает CachedJson.AddOrSetFieldValue("DisallowedPlugins", DisallowedPlugins)
```

<a id="sym-19645"></a>

## Validate

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 724 · method

```
Validate(FileReference FileName)
```

AST · строки 724–746

```
726 Если Modules != null
728   Перебор — foreach (ModuleDescriptor Module in Modules)
730     Вызывает Module.Validate(FileName)
733   Если bIsPluginExtension
735     Перебор — foreach (ModuleDescriptor ChildModule in Modules)
737       Если ChildModule.bHasExplicitPlatforms && ChildModule.PlatformAllowList != null && ChildModule.PlatformAllowList.Count == 0
741         Вызывает Log.TraceWarningOnce(FileName, $"Plugin extensions should not declare HasExplicitPlatforms with an empty PlatformAllowList. (module {ChildModule.Name})")
```

<a id="sym-19646"></a>

## SupportsTargetPlatform

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 753 · method

```
SupportsTargetPlatform(UnrealTargetPlatform Platform)
```

AST · строки 753–763

```
755 Если bHasExplicitPlatforms
757   Возвращает SupportedTargetPlatforms != null && SupportedTargetPlatforms.Contains(Platform)
760 Иначе
761   Возвращает SupportedTargetPlatforms == null || SupportedTargetPlatforms.Count == 0 || SupportedTargetPlatforms.Contains(Platform)
```

<a id="sym-19647"></a>

## GetSupportedTargetPlatformNames

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 769 · method

```
GetSupportedTargetPlatformNames()
```

AST · строки 769–772

```
771 Возвращает SupportedTargetPlatforms?.Select(P => P.ToString()).ToArray()
```

<a id="sym-19648"></a>

## IsAllowableMissingPlatform

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 780 · method

```
IsAllowableMissingPlatform(string Platform, DirectoryReference PluginFolder)
```

AST · строки 780–799

```
783 Объявляет — DirectoryReference[] EnforcedDirectories = new DirectoryReference[] { DirectoryReference.Combine(UnrealBuildBase.Unreal.EngineDirectory, "Plugins"), DirectoryReference.Combine(UnrealBuildBase.Unreal.RootDirectory, "Samples"), };
788 Если EnforcedDirectories.Any( X => PluginFolder.IsUnderDirectory(X) )
790   Возвращает false
794 Объявляет — string[] AllowedMissingPlatforms = new string[] { "WinGDK", };
798 Возвращает AllowedMissingPlatforms.Contains(Platform)
```

<a id="sym-19649"></a>

## IsModuleCompiledInConfiguration

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginDescriptor.cs, строка 813 · method

```
IsModuleCompiledInConfiguration(string Name, UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, string TargetName, TargetType TargetType, bool bBuildDeveloperTools, bool bBuildRequiresCookedData, UnrealArchitectures? Architectures, [NotNullWhen(false)] out string? invalidReason)
```

AST · строки 813–839

```
815 Объявляет — IEnumerable<ModuleDescriptor>? Descriptors = Modules?.Where(x => x.Name == Name);
816 Если Descriptors == null
818   Записывает в invalidReason значение null
819   Возвращает true
822 Объявляет — HashSet<string> invalidReasons = new();
824 Перебор — foreach (ModuleDescriptor ModuleInfo in Descriptors)
826   Если !ModuleInfo.IsCompiledInConfiguration(Platform, Configuration, TargetName, TargetType, bBuildDeveloperTools, bBuildRequiresCookedData, Architectures, out string? InvalidReason)
828     Вызывает invalidReasons.Add(InvalidReason)
831   Иначе
832     Записывает в invalidReason значение null
833     Возвращает true
837 Записывает в invalidReason значение invalidReasons.Any() ? String.Join(", ", invalidReasons.Order()) : null
838 Возвращает invalidReason == null
```

<a id="sym-19650"></a>

## PluginReferenceDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 104 · method

```
PluginReferenceDescriptor(string InName, string? InMarketplaceURL, bool bInEnabled)
```

Границы Ctags · строки 104–110

```
107 Записывает в Name значение InName
108 Записывает в MarketplaceURL значение InMarketplaceURL
109 Записывает в bEnabled значение bInEnabled
```

<a id="sym-19651"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 116 · method

```
Write(JsonWriter Writer)
```

AST · строки 116–178

```
118 Вызывает Writer.WriteObjectStart()
119 Вызывает Writer.WriteValue("Name", Name)
120 Вызывает Writer.WriteValue("Enabled", bEnabled)
121 Если bEnabled && bOptional
123   Вызывает Writer.WriteValue("Optional", bOptional)
125 Если bEnabled && bActivate
127   Вызывает Writer.WriteValue("Activate", bActivate)
129 Если !String.IsNullOrEmpty(Description)
131   Вызывает Writer.WriteValue("Description", Description)
133 Если !String.IsNullOrEmpty(MarketplaceURL)
135   Вызывает Writer.WriteValue("MarketplaceURL", MarketplaceURL)
137 Если PlatformAllowList != null && PlatformAllowList.Length > 0
139   Вызывает Writer.WriteStringArrayField("PlatformAllowList", PlatformAllowList.Select(x => x.ToString()).ToArray())
141 Если PlatformDenyList != null && PlatformDenyList.Length > 0
143   Вызывает Writer.WriteStringArrayField("PlatformDenyList", PlatformDenyList.Select(x => x.ToString()).ToArray())
145 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0
147   Вызывает Writer.WriteEnumArrayField("TargetConfigurationAllowList", TargetConfigurationAllowList)
149 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Length > 0
151   Вызывает Writer.WriteEnumArrayField("TargetConfigurationDenyList", TargetConfigurationDenyList)
153 Если TargetAllowList != null && TargetAllowList.Length > 0
155   Вызывает Writer.WriteEnumArrayField("TargetAllowList", TargetAllowList)
157 Если TargetDenyList != null && TargetDenyList.Length > 0
159   Вызывает Writer.WriteEnumArrayField("TargetDenyList", TargetDenyList)
161 Если TargetsToExplicitlyLoad != null && TargetsToExplicitlyLoad.Length > 0
163   Вызывает Writer.WriteEnumArrayField("TargetsToExplicitlyLoad", TargetsToExplicitlyLoad)
165 Если SupportedTargetPlatforms != null && SupportedTargetPlatforms.Length > 0
167   Вызывает Writer.WriteStringArrayField("SupportedTargetPlatforms", SupportedTargetPlatforms.Select(x => x.ToString()).ToArray())
169 Если bHasExplicitPlatforms
171   Вызывает Writer.WriteValue("HasExplicitPlatforms", bHasExplicitPlatforms)
173 Если bEnabled && RequestedVersion != null
175   Вызывает Writer.WriteValue("Version", RequestedVersion.Value)
177 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19652"></a>

## ToJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 180 · method

```
ToJsonObject()
```

AST · строки 180–242

```
182 Объявляет — JsonObject PluginReferenceObject = new JsonObject();
183 Вызывает PluginReferenceObject.AddOrSetFieldValue("Name", Name)
184 Вызывает PluginReferenceObject.AddOrSetFieldValue("Enabled", bEnabled)
185 Если bEnabled && bOptional
187   Вызывает PluginReferenceObject.AddOrSetFieldValue("Optional", bOptional)
189 Если bEnabled && bActivate
191   Вызывает PluginReferenceObject.AddOrSetFieldValue("Activate", bActivate)
193 Если !String.IsNullOrEmpty(Description)
195   Вызывает PluginReferenceObject.AddOrSetFieldValue("Description", Description)
197 Если !String.IsNullOrEmpty(MarketplaceURL)
199   Вызывает PluginReferenceObject.AddOrSetFieldValue("MarketplaceURL", MarketplaceURL)
201 Если PlatformAllowList != null && PlatformAllowList.Length > 0
203   Вызывает PluginReferenceObject.AddOrSetFieldValue("PlatformAllowList", PlatformAllowList.Select(x => x.ToString()).ToArray())
205 Если PlatformDenyList != null && PlatformDenyList.Length > 0
207   Вызывает PluginReferenceObject.AddOrSetFieldValue("PlatformDenyList", PlatformDenyList.Select(x => x.ToString()).ToArray())
209 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0
211   Вызывает PluginReferenceObject.AddOrSetFieldValue("TargetConfigurationAllowList", TargetConfigurationAllowList)
213 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Length > 0
215   Вызывает PluginReferenceObject.AddOrSetFieldValue("TargetConfigurationDenyList", TargetConfigurationDenyList)
217 Если TargetAllowList != null && TargetAllowList.Length > 0
219   Вызывает PluginReferenceObject.AddOrSetFieldValue("TargetAllowList", TargetAllowList)
221 Если TargetDenyList != null && TargetDenyList.Length > 0
223   Вызывает PluginReferenceObject.AddOrSetFieldValue("TargetDenyList", TargetDenyList)
225 Если TargetsToExplicitlyLoad != null && TargetsToExplicitlyLoad.Length > 0
227   Вызывает PluginReferenceObject.AddOrSetFieldValue("TargetsToExplicitlyLoad", TargetsToExplicitlyLoad)
229 Если SupportedTargetPlatforms != null && SupportedTargetPlatforms.Length > 0
231   Вызывает PluginReferenceObject.AddOrSetFieldValue("SupportedTargetPlatforms", SupportedTargetPlatforms.Select(x => x.ToString()).ToArray())
233 Если bHasExplicitPlatforms
235   Вызывает PluginReferenceObject.AddOrSetFieldValue("HasExplicitPlatforms", bHasExplicitPlatforms)
237 Если bEnabled && RequestedVersion != null
239   Вызывает PluginReferenceObject.AddOrSetFieldValue("Version", RequestedVersion.Value)
241 Возвращает PluginReferenceObject
```

<a id="sym-19653"></a>

## WriteArray

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 250 · method

```
WriteArray(JsonWriter Writer, string Name, PluginReferenceDescriptor[]? Plugins)
```

AST · строки 250–261

```
252 Если Plugins != null && Plugins.Length > 0
254   Вызывает Writer.WriteArrayStart(Name)
255   Перебор — foreach (PluginReferenceDescriptor Plugin in Plugins)
257     Вызывает Plugin.Write(Writer)
259   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-19654"></a>

## UpdateJson

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 269 · method

```
UpdateJson(JsonObject InObject, string Name, PluginReferenceDescriptor[]? Plugins)
```

AST · строки 269–276

```
271 Если Plugins != null && Plugins.Length > 0
273   Объявляет — JsonObject[] JsonObjects = Plugins.Select(X => X.ToJsonObject()).ToArray();
274   Вызывает InObject.AddOrSetFieldValue(Name, JsonObjects)
```

<a id="sym-19655"></a>

## VerifyPlatformNames

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 282 · method

```
VerifyPlatformNames(string[]? PlatformNames)
```

AST · строки 282–294

```
284 Если PlatformNames != null
286   Перебор — foreach (string PlatformName in PlatformNames)
288     Если !UnrealTargetPlatform.TryParse(PlatformName, out _)
290       Вызывает Log.TraceLogOnce("Ignoring unknown platform '{0}' (referenced via a project's plugin descriptor for '{1}')", PlatformName, Name)
```

<a id="sym-19656"></a>

## FromJsonObject

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 301 · method

```
FromJsonObject(JsonObject RawObject)
```

AST · строки 301–347

```
303 Объявляет — string? PluginReferenceName = null;
304 Защищённый блок — try
306   Записывает в PluginReferenceName значение RawObject.GetStringField("Name")
308   Объявляет — PluginReferenceDescriptor Descriptor = new PluginReferenceDescriptor(PluginReferenceName, null, RawObject.GetBoolField("Enabled"));
309   Вызывает RawObject.TryGetBoolField("Optional", out Descriptor.bOptional)
310   Вызывает RawObject.TryGetBoolField("Activate", out Descriptor.bActivate)
311   Вызывает RawObject.TryGetStringField("Description", out Descriptor.Description)
312   Вызывает RawObject.TryGetStringField("MarketplaceURL", out Descriptor.MarketplaceURL)
315   Если Descriptor.bEnabled
317     Вызывает RawObject.TryGetStringArrayFieldWithDeprecatedFallback("PlatformAllowList", "WhitelistPlatforms", out Descriptor.PlatformAllowList)
318     Вызывает RawObject.TryGetStringArrayFieldWithDeprecatedFallback("PlatformDenyList", "BlacklistPlatforms", out Descriptor.PlatformDenyList)
320     Записывает в Descriptor.TargetAllowList значение RawObject.GetEnumArrayFieldWithDeprecatedFallback<TargetType>("TargetAllowList", "WhitelistTargets")
321     Записывает в Descriptor.TargetDenyList значение RawObject.GetEnumArrayFieldWithDeprecatedFallback<TargetType>("TargetDenyList", "BlacklistTargets")
322     Записывает в Descriptor.TargetConfigurationAllowList значение RawObject.GetEnumArrayFieldWithDeprecatedFallback<UnrealTargetConfiguration>("TargetConfigurationAllowList", "WhitelistTargetConfigurations")
323     Записывает в Descriptor.TargetConfigurationDenyList значение RawObject.GetEnumArrayFieldWithDeprecatedFallback<UnrealTargetConfiguration>("TargetConfigurationDenyList", "BlacklistTargetConfigurations")
325     Вызывает RawObject.TryGetEnumArrayField<TargetType>("TargetsToExplicitlyLoad", out Descriptor.TargetsToExplicitlyLoad)
326     Вызывает RawObject.TryGetStringArrayField("SupportedTargetPlatforms", out Descriptor.SupportedTargetPlatforms)
327     Вызывает RawObject.TryGetBoolField("HasExplicitPlatforms", out Descriptor.bHasExplicitPlatforms)
329     Объявляет — int RequestedVersion = -1;
330     Если RawObject.TryGetIntegerField("Version", out RequestedVersion)
332       Записывает в Descriptor.RequestedVersion значение RequestedVersion
335     Вызывает Descriptor.VerifyPlatformNames(Descriptor.PlatformAllowList)
336     Вызывает Descriptor.VerifyPlatformNames(Descriptor.PlatformDenyList)
337     Вызывает Descriptor.VerifyPlatformNames(Descriptor.SupportedTargetPlatforms)
340   Возвращает Descriptor
342   Обработчик исключения — catch (Exception Ex)
344     Вызывает ExceptionUtils.AddContext(Ex, "while parsing plugin reference descriptor '{0}'", PluginReferenceName ?? "<unknown>")
345     Выбрасывает исключение — throw;
```

<a id="sym-19657"></a>

## IsEnabledForPlatform

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 354 · method

```
IsEnabledForPlatform(UnrealTargetPlatform Platform)
```

AST · строки 354–376

```
356 Если !bEnabled
358   Возвращает false
360 Если bHasExplicitPlatforms
362   Если PlatformAllowList == null || !PlatformAllowList.Contains(Platform.ToString())
364     Возвращает false
367 Иначе
367   Если PlatformAllowList != null && PlatformAllowList.Length > 0 && !PlatformAllowList.Contains(Platform.ToString())
369     Возвращает false
371 Если PlatformDenyList != null && PlatformDenyList.Contains(Platform.ToString())
373   Возвращает false
375 Возвращает true
```

<a id="sym-19658"></a>

## IsEnabledForTargetConfiguration

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 383 · method

```
IsEnabledForTargetConfiguration(UnrealTargetConfiguration TargetConfiguration)
```

AST · строки 383–398

```
385 Если !bEnabled
387   Возвращает false
389 Если TargetConfigurationAllowList != null && TargetConfigurationAllowList.Length > 0 && !TargetConfigurationAllowList.Contains(TargetConfiguration)
391   Возвращает false
393 Если TargetConfigurationDenyList != null && TargetConfigurationDenyList.Contains(TargetConfiguration)
395   Возвращает false
397 Возвращает true
```

<a id="sym-19659"></a>

## IsEnabledForTarget

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 405 · method

```
IsEnabledForTarget(TargetType Target)
```

AST · строки 405–420

```
407 Если !bEnabled
409   Возвращает false
411 Если TargetAllowList != null && TargetAllowList.Length > 0 && !TargetAllowList.Contains(Target)
413   Возвращает false
415 Если TargetDenyList != null && TargetDenyList.Contains(Target)
417   Возвращает false
419 Возвращает true
```

<a id="sym-19660"></a>

## IsSupportedTargetPlatform

Source/Programs/UnrealBuildTool/Configuration/Descriptors/PluginReferenceDescriptor.cs, строка 427 · method

```
IsSupportedTargetPlatform(UnrealTargetPlatform Platform)
```

AST · строки 427–437

```
429 Если bHasExplicitPlatforms
431   Возвращает SupportedTargetPlatforms != null && SupportedTargetPlatforms.Contains(Platform.ToString())
434 Иначе
435   Возвращает SupportedTargetPlatforms == null || SupportedTargetPlatforms.Length == 0 || SupportedTargetPlatforms.Contains(Platform.ToString())
```

<a id="sym-19661"></a>

## ProjectDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 133 · method

```
ProjectDescriptor()
```

Границы Ctags · строки 133–138

```
135 Записывает в FileVersion значение (int)ProjectDescriptorVersion.Latest
136 Записывает в IsEnterpriseProject значение false
137 Записывает в DisableEnginePluginsByDefault значение false
```

<a id="sym-19662"></a>

## ProjectDescriptor

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 146 · method

```
ProjectDescriptor(JsonObject RawObject, DirectoryReference BaseDir, FileReference JsonFilePath)
```

Границы Ctags · строки 146–208

```
149 Если !RawObject.TryGetIntegerField("FileVersion", out FileVersion)
151   Если !RawObject.TryGetIntegerField("ProjectFileVersion", out FileVersion)
153     Выбрасывает исключение — throw new BuildException("Project does not contain a valid FileVersion entry");
158 Если FileVersion > (int)PluginDescriptorVersion.Latest
160   Выбрасывает исключение — throw new BuildException("Project descriptor appears to be in a newer version ({0}) of the file format that we can load (max version: {1}).", FileVersion, (int)ProjectDescriptorVersion.Latest);
164 Вызывает RawObject.TryGetStringField("EngineAssociation", out EngineAssociation)
165 Вызывает RawObject.TryGetStringField("Category", out Category)
166 Вызывает RawObject.TryGetStringField("Description", out Description)
167 Вызывает RawObject.TryGetBoolField("Enterprise", out IsEnterpriseProject)
168 Вызывает RawObject.TryGetBoolField("DisableEnginePluginsByDefault", out DisableEnginePluginsByDefault)
171 Объявляет — JsonObject[]? ModulesArray;
172 Если RawObject.TryGetObjectArrayField("Modules", out ModulesArray)
174   Записывает в Modules значение Array.ConvertAll(ModulesArray, x => ModuleDescriptor.FromJsonObject(x, JsonFilePath))
178 Объявляет — JsonObject[]? PluginsArray;
179 Если RawObject.TryGetObjectArrayField("Plugins", out PluginsArray)
181   Записывает в Plugins значение Array.ConvertAll(PluginsArray, x => PluginReferenceDescriptor.FromJsonObject(x))
185 Объявляет — string[]? RootDirectoryStrings;
186 Если RawObject.TryGetStringArrayField("AdditionalRootDirectories", out RootDirectoryStrings)
188   Вызывает AdditionalRootDirectories.AddRange(RootDirectoryStrings.Select(x => DirectoryReference.Combine(BaseDir, x)))
192 Объявляет — string[]? PluginDirectoryStrings;
193 Если RawObject.TryGetStringArrayField("AdditionalPluginDirectories", out PluginDirectoryStrings)
195   Вызывает AdditionalPluginDirectories.AddRange(PluginDirectoryStrings.Select(x => DirectoryReference.Combine(BaseDir, x)))
199 Вызывает RawObject.TryGetStringArrayField("TargetPlatforms", out TargetPlatforms)
202 Вызывает RawObject.TryGetUnsignedIntegerField("EpicSampleNameHash", out EpicSampleNameHash)
205 Вызывает CustomBuildSteps.TryRead(RawObject, "InitSteps", out InitSteps)
206 Вызывает CustomBuildSteps.TryRead(RawObject, "PreBuildSteps", out PreBuildSteps)
207 Вызывает CustomBuildSteps.TryRead(RawObject, "PostBuildSteps", out PostBuildSteps)
```

<a id="sym-19663"></a>

## FromFile

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 215 · method

```
FromFile(FileReference FileName)
```

AST · строки 215–239

```
217 Защищённый блок — try
219   Объявляет — JsonObject RawObject = JsonObject.Read(FileName);
221   Объявляет — ProjectDescriptor Descriptor = new ProjectDescriptor(RawObject, FileName.Directory, FileName);
222   Если Descriptor.Modules != null
224     Перебор — foreach (ModuleDescriptor Module in Descriptor.Modules)
226       Вызывает Module.Validate(FileName)
229   Возвращает Descriptor
231   Обработчик исключения — catch (JsonException ex)
233     Выбрасывает исключение — throw new JsonException($"{ex.Message} (in {FileName})", FileName.FullName, ex.LineNumber, ex.BytePositionInLine, ex);
235   Обработчик исключения — catch (Exception ex)
237     Выбрасывает исключение — throw new Exception($"{ex.Message} (while reading project file {FileName})", ex);
```

<a id="sym-19664"></a>

## FromDirectory

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 246 · method

```
FromDirectory(DirectoryReference DirectoryName)
```

AST · строки 246–265

```
248 Объявляет — FileReference ProjectFile = FileReference.Combine(DirectoryName, DirectoryName.GetDirectoryName() + ".uproject");
249 Если FileReference.Exists(ProjectFile)
251   Возвращает ProjectDescriptor.FromFile(ProjectFile)
255 Объявляет — List<FileReference> FoundProjects = [.. DirectoryReference.EnumerateFiles(DirectoryName, "*.uproject", SearchOption.TopDirectoryOnly)];
256 Если FoundProjects.Count == 0
258   Выбрасывает исключение — throw new FileNotFoundException($"Unable to find a .uproject file in {DirectoryName}");
260 Если FoundProjects.Count > 1
262   Вызывает Log.TraceWarningOnce("Found multiple uproject files in {0}, choosing {1}", DirectoryName, FoundProjects[0].GetFileName())
264 Возвращает ProjectDescriptor.FromFile(FoundProjects[0])
```

<a id="sym-19665"></a>

## AddAdditionalPaths

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 274 · method

```
AddAdditionalPaths(List<DirectoryReference> RootDirectories, DirectoryReference ProjectDir)
```

AST · строки 274–278

```
276 Вызывает RootDirectories.AddRange(AdditionalRootDirectories)
277 Вызывает RootDirectories.AddRange(AdditionalPluginDirectories)
```

<a id="sym-19666"></a>

## Save

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 284 · method

```
Save(FileReference FileName)
```

AST · строки 284–292

```
286 Область использования — using (JsonWriter Writer = new JsonWriter(FileName))
288   Вызывает Writer.WriteObjectStart()
289   Вызывает Write(Writer, FileName.Directory)
290   Вызывает Writer.WriteObjectEnd()
```

<a id="sym-19667"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/ProjectDescriptor.cs, строка 299 · method

```
Write(JsonWriter Writer, DirectoryReference BaseDir)
```

AST · строки 299–351

```
301 Вызывает Writer.WriteValue("FileVersion", (int)ProjectDescriptorVersion.Latest)
302 Вызывает Writer.WriteValue("EngineAssociation", EngineAssociation)
303 Вызывает Writer.WriteValue("Category", Category)
304 Вызывает Writer.WriteValue("Description", Description)
306 Если DisableEnginePluginsByDefault
308   Вызывает Writer.WriteValue("DisableEnginePluginsByDefault", DisableEnginePluginsByDefault)
312 Если IsEnterpriseProject
314   Вызывает Writer.WriteValue("Enterprise", IsEnterpriseProject)
318 Вызывает ModuleDescriptor.WriteArray(Writer, "Modules", Modules)
321 Вызывает PluginReferenceDescriptor.WriteArray(Writer, "Plugins", Plugins)
324 Если AdditionalRootDirectories.Count > 0
326   Вызывает Writer.WriteStringArrayField("AdditionalRootDirectories", AdditionalRootDirectories.Select(x => x.MakeRelativeTo(BaseDir).Replace(Path.DirectorySeparatorChar, '/')))
330 Если AdditionalPluginDirectories.Count > 0
332   Вызывает Writer.WriteStringArrayField("AdditionalPluginDirectories", AdditionalPluginDirectories.Select(x => x.MakeRelativeTo(BaseDir).Replace(Path.DirectorySeparatorChar, '/')))
336 Если TargetPlatforms != null && TargetPlatforms.Length > 0
338   Вызывает Writer.WriteStringArrayField("TargetPlatforms", TargetPlatforms)
342 Если EpicSampleNameHash != 0
344   Вызывает Writer.WriteValue("EpicSampleNameHash", (uint)EpicSampleNameHash)
348 Вызывает InitSteps?.Write(Writer, "InitSteps")
349 Вызывает PreBuildSteps?.Write(Writer, "PreBuildSteps")
350 Вызывает PostBuildSteps?.Write(Writer, "PostBuildSteps")
```

<a id="sym-19668"></a>

## GetTestedName

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 28 · method

```
GetTestedName(string Name)
```

AST · строки 28–35

```
30 Если Name.EndsWith(TEST_TARGETS_SUFFIX, StringComparison.Ordinal)
32   Возвращает Name.Substring(0, Name.Length - TEST_TARGETS_SUFFIX.Length)
34 Возвращает Name
```

<a id="sym-19669"></a>

## FromTargetInfo

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 278 · method

```
FromTargetInfo(TargetInfo Info)
```

AST · строки 278–281

```
280 Возвращает new TargetDescriptor(Info.ProjectFile, Info.Name, Info.Platform, Info.Configuration, Info.Architectures, Info.Arguments)
```

<a id="sym-19670"></a>

## ParseCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 290 · method

```
ParseCommandLine(CommandLineArguments Arguments, BuildConfiguration BuildConfiguration, ILogger Logger)
```

AST · строки 290–308

```
292 Объявляет — List<TargetDescriptor> TargetDescriptors = new List<TargetDescriptor>();
293 Вызывает ParseCommandLine(Arguments, BuildConfiguration.bUsePrecompiled, BuildConfiguration.bSkipRulesCompile, BuildConfiguration.bForceRulesCompile, TargetDescriptors, Logger)
296 Если BuildConfiguration.IntermediateEnvironment.HasValue
298   Перебор — foreach (TargetDescriptor TargetDescriptor in TargetDescriptors)
300     Записывает в TargetDescriptor.IntermediateEnvironment значение BuildConfiguration.IntermediateEnvironment.Value
303     Записывает в TargetDescriptor.Original значение OriginalTargetDescriptor.From(TargetDescriptor)
307 Возвращает TargetDescriptors
```

<a id="sym-19671"></a>

## ParseCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 319 · method

```
ParseCommandLine(CommandLineArguments Arguments, bool bUsePrecompiled, bool bSkipRulesCompile, bool bForceRulesCompile, ILogger Logger)
```

AST · строки 319–324

```
321 Объявляет — List<TargetDescriptor> TargetDescriptors = new List<TargetDescriptor>();
322 Вызывает ParseCommandLine(Arguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, TargetDescriptors, Logger)
323 Возвращает TargetDescriptors
```

<a id="sym-19672"></a>

## ParseCommandLineForProjects

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 326 · method

```
ParseCommandLineForProjects(CommandLineArguments Arguments, ILogger Logger)
```

AST · строки 326–331

```
328 Объявляет — List<TargetDescriptor> SimplifiedTargetDescriptors = new List<TargetDescriptor>();
329 Вызывает ParseCommandLine(Arguments, false, true, false, bCreateSimplifiedDescriptors: true, SimplifiedTargetDescriptors, Logger)
330 Возвращает SimplifiedTargetDescriptors.Select(x => x.ProjectFile)
```

<a id="sym-19673"></a>

## ParseCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 342 · method

```
ParseCommandLine(CommandLineArguments Arguments, bool bUsePrecompiled, bool bSkipRulesCompile, bool bForceRulesCompile, List<TargetDescriptor> TargetDescriptors, ILogger Logger)
```

AST · строки 342–346

```
345 Вызывает ParseCommandLine(Arguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, bCreateSimplifiedDescriptors: false, TargetDescriptors, Logger)
```

<a id="sym-19674"></a>

## ParseCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 348 · method

```
ParseCommandLine(CommandLineArguments Arguments, bool bUsePrecompiled, bool bSkipRulesCompile, bool bForceRulesCompile, bool bCreateSimplifiedDescriptors, List<TargetDescriptor> TargetDescriptors, ILogger Logger)
```

AST · строки 348–389

```
350 Объявляет — List<string> TargetLists;
351 Записывает в Arguments значение Arguments.Remove("-TargetList=", out TargetLists)
353 Объявляет — List<string> Targets;
354 Записывает в Arguments значение Arguments.Remove("-Target=", out Targets)
358 Записывает в TargetLists значение [.. TargetLists.Distinct(StringComparer.OrdinalIgnoreCase)]
359 Записывает в Targets значение [.. Targets.Distinct(StringComparer.OrdinalIgnoreCase)]
361 Если TargetLists.Count > 0 || Targets.Count > 0
364   Перебор — foreach (string TargetList in TargetLists)
366     Объявляет — string[] Lines = File.ReadAllLines(TargetList);
367     Перебор — foreach (string Line in Lines)
369       Объявляет — string TrimLine = Line.Trim();
370       Если TrimLine.Length > 0 && TrimLine[0] != ';'
372         Объявляет — CommandLineArguments NewArguments = Arguments.Append(CommandLineArguments.Split(TrimLine));
373         Вызывает ParseCommandLine(NewArguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, bCreateSimplifiedDescriptors, TargetDescriptors, Logger)
378   Перебор — foreach (string Target in Targets)
380     Объявляет — CommandLineArguments NewArguments = Arguments.Append(CommandLineArguments.Split(Target));
381     Вызывает ParseCommandLine(NewArguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, bCreateSimplifiedDescriptors, TargetDescriptors, Logger)
385 Иначе
387   Вызывает ParseSingleCommandLine(Arguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, bCreateSimplifiedDescriptors, TargetDescriptors, Logger)
```

<a id="sym-19675"></a>

## ParseSingleCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 400 · method

```
ParseSingleCommandLine(CommandLineArguments Arguments, bool bUsePrecompiled, bool bSkipRulesCompile, bool bForceRulesCompile, List<TargetDescriptor> TargetDescriptors, ILogger Logger)
```

AST · строки 400–404

```
403 Вызывает ParseSingleCommandLine(Arguments, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, bCreateSimplifiedDescriptors: false, TargetDescriptors, Logger)
```

<a id="sym-19676"></a>

## ParseSingleCommandLine

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetDescriptor.cs, строка 406 · method

```
ParseSingleCommandLine(CommandLineArguments Arguments, bool bUsePrecompiled, bool bSkipRulesCompile, bool bForceRulesCompile, bool bCreateSimplifiedDescriptors, List<TargetDescriptor> TargetDescriptors, ILogger Logger)
```

AST · строки 406–621

```
408 Объявляет — List<UnrealTargetPlatform> Platforms = new List<UnrealTargetPlatform>();
409 Объявляет — List<UnrealTargetConfiguration> Configurations = new List<UnrealTargetConfiguration>();
410 Объявляет — List<string> TargetNames = new List<string>();
411 Объявляет — FileReference? ProjectFile = Arguments.GetFileReferenceOrDefault("-Project=", null);
414 Цикл — for (int ArgumentIndex = 0; ArgumentIndex < Arguments.Count; ArgumentIndex++)
416   Объявляет — string Argument = Arguments[ArgumentIndex];
417   Если Argument.Length > 0 && Argument[0] != '-'
420     Вызывает Arguments.MarkAsUsed(ArgumentIndex)
423     Если Argument.EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
425       Объявляет — FileReference NewProjectFile = new FileReference(Argument);
426       Если ProjectFile != null && ProjectFile != NewProjectFile
428         Выбрасывает исключение — throw new BuildException("Multiple project files specified on command line (first {0}, then {1})", ProjectFile, NewProjectFile);
430       Записывает в ProjectFile значение new FileReference(Argument)
431       Переходит к следующей итерации — continue;
435     Объявляет — string[] InlineArguments = Argument.Split('+');
438     Объявляет — UnrealTargetPlatform ParsedPlatform;
439     Если UnrealTargetPlatform.TryParse(InlineArguments[0], out ParsedPlatform)
441       Вызывает Platforms.Add(ParsedPlatform)
442       Цикл — for (int InlineArgumentIdx = 1; InlineArgumentIdx < InlineArguments.Length; InlineArgumentIdx++)
444         Вызывает Platforms.Add(UnrealTargetPlatform.Parse(InlineArguments[InlineArgumentIdx]))
446       Переходит к следующей итерации — continue;
450     Объявляет — UnrealTargetConfiguration ParsedConfiguration;
451     Если Enum.TryParse(InlineArguments[0], true, out ParsedConfiguration)
453       Вызывает Configurations.Add(ParsedConfiguration)
454       Цикл — for (int InlineArgumentIdx = 1; InlineArgumentIdx < InlineArguments.Length; InlineArgumentIdx++)
456         Объявляет — string InlineArgument = InlineArguments[InlineArgumentIdx];
457         Если !Enum.TryParse(InlineArgument, true, out ParsedConfiguration)
459           Выбрасывает исключение — throw new BuildException("Invalid configuration '{0}'", InlineArgument);
461         Вызывает Configurations.Add(ParsedConfiguration)
463       Переходит к следующей итерации — continue;
467     Вызывает TargetNames.AddRange(InlineArguments)
471 Если Platforms.Count == 0
473   Выбрасывает исключение — throw new BuildException("No platforms specified for target");
475 Если Configurations.Count == 0
477   Выбрасывает исключение — throw new BuildException("No configurations specified for target");
481 Если bCreateSimplifiedDescriptors
484   Объявляет — string? TargetName = TargetNames.FirstOrDefault();
485   Если TargetName == null
487     Если ProjectFile == null
489       Вызывает Logger.LogInformation("When looking for per-project SDK overrides, we got a commandline that could not be used to find a target project ({CmdLine})", Arguments.ToString())
490       Завершает вызов без значения
493     Записывает в TargetName значение ProjectFile.GetFileNameWithoutAnyExtensions() + "Game"
495   Если ProjectFile == null
497     Вызывает NativeProjects.TryGetProjectForTarget(TargetName, Logger, out ProjectFile)
500   Вызывает TargetDescriptors.Add(new TargetDescriptor(ProjectFile, TargetName, Platforms.First(), Configurations.First(), new UnrealArchitectures(UnrealArch.X64), Arguments))
503   Завершает вызов без значения
507 Если ProjectFile != null
509   Объявляет — FileInfo ProjectFileInfo = FileUtils.FindCorrectCase(ProjectFile.ToFileInfo());
510   Если !ProjectFileInfo.Exists
512     Выбрасывает исключение — throw new BuildException("Unable to find project '{0}'.", ProjectFile);
514   Записывает в ProjectFile значение new FileReference(ProjectFileInfo)
518 Перебор — foreach (UnrealTargetPlatform Platform in Platforms.Distinct())
521   Если !InstalledPlatformInfo.IsValid(null, Platform, null, EProjectType.Code, InstalledPlatformState.Downloaded)
523     Если !InstalledPlatformInfo.IsValid(null, Platform, null, EProjectType.Code, InstalledPlatformState.Supported)
525       Выбрасывает исключение — throw new BuildException("The {0} platform is not supported from this engine distribution.", Platform);
528     Иначе
529       Выбрасывает исключение — throw new BuildException("Missing files required to build {0} targets. Enable {0} as an optional download component in the Epic Games Launcher.", Platform);
533   Объявляет — UEBuildPlatform BuildPlatform = UEBuildPlatform.GetBuildPlatform(Platform);
536   Объявляет — string ParamArchitectureList = Arguments.GetStringOrDefault("-Architecture=", "") + Arguments.GetStringOrDefault("-Architectures=", "");
537   Объявляет — UnrealArchitectures? ParamArchitectures = UnrealArchitectures.FromString(ParamArchitectureList, Platform);
539   Перебор — foreach (UnrealTargetConfiguration Configuration in Configurations.Distinct())
542     Перебор — foreach (string TargetTypeString in Arguments.GetValues("-TargetType="))
544       Объявляет — TargetType TargetType;
545       Если !Enum.TryParse(TargetTypeString, out TargetType)
547         Выбрасывает исключение — throw new BuildException("Invalid target type '{0}'", TargetTypeString);
550       Если ProjectFile == null
552         Вызывает TargetNames.Add(RulesCompiler.CreateEngineRulesAssembly(bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, Logger).GetTargetNameByType(TargetType, Platform, Configuration, null, Logger))
555       Иначе
556         Вызывает TargetNames.Add(RulesCompiler.CreateProjectRulesAssembly(ProjectFile, bUsePrecompiled, bSkipRulesCompile, bForceRulesCompile, Logger).GetTargetNameByType(TargetType, Platform, Configuration, ProjectFile, Logger))
561     Если TargetNames.Count == 0
563       Выбрасывает исключение — throw new BuildException("No target name was specified on the command-line.");
567     Перебор — foreach (string TargetName in TargetNames)
569       Объявляет — FileReference? TargetProjectFile = ProjectFile;
570       Объявляет — UnrealArchitectures Architectures;
573       Если TargetProjectFile == null && NativeProjects.TryGetProjectForTarget(TargetName, Logger, out TargetProjectFile)
575         Вызывает Logger.LogDebug("Found project file for {TargetName} - {ProjectFile}", TargetName, TargetProjectFile)
578       Если TargetProjectFile == null
581         Записывает в TargetProjectFile значение NativeProjects.EnumerateProjectFiles(Logger) .Where(x => x.GetFileNameWithoutAnyExtensions().Equals(TargetName, StringComparison.OrdinalIgnoreCase)) .FirstOrDefault()
587       Если TargetProjectFile != null
589         Вызывает NativeProjects.ConditionalMakeTempTargetForHybridProject(TargetProjectFile, Logger)
592       Если ParamArchitectures != null
594         Записывает в Architectures значение ParamArchitectures
597       Иначе
599         Записывает в Architectures значение BuildPlatform.ArchitectureConfig.ActiveArchitectures(TargetProjectFile, TargetName)
603       Если BuildPlatform.ArchitectureConfig.Mode == UnrealArchitectureMode.OneTargetPerArchitecture
605         Перебор — foreach (UnrealArch Architecture in Architectures.Architectures)
607           Вызывает TargetDescriptors.Add(new TargetDescriptor(TargetProjectFile, TargetName, Platform, Configuration, new UnrealArchitectures(Architecture), Arguments))
611       Иначе
612         Вызывает TargetDescriptors.Add(new TargetDescriptor(TargetProjectFile, TargetName, Platform, Configuration, Architectures, Arguments))
619 Вызывает TelemetryService.Get().SetPrimaryTargetDetails(TargetDescriptors.FirstOrDefault())
620 Вызывает TargetDescriptors.ForEach(x => TelemetryService.Get().AddEndpointsFromConfig(x.ProjectFile?.Directory, Logger))
```

<a id="sym-19677"></a>

## TargetInfo

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetInfo.cs, строка 66 · method

```
TargetInfo(string Name, UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, UnrealArchitectures? Architectures, FileReference? ProjectFile, CommandLineArguments? Arguments, UnrealIntermediateEnvironment IntermediateEnvironment = UnrealIntermediateEnvironment.Default)
```

Границы Ctags · строки 66–83

```
68 Записывает в this.Name значение Name
69 Записывает в this.Platform значение Platform
70 Записывает в this.Configuration значение Configuration
71 Записывает в this.IntermediateEnvironment значение IntermediateEnvironment
72 Записывает в this.ProjectFile значение ProjectFile
73 Записывает в this.Arguments значение Arguments
75 Если Architectures == null
77   Записывает в this.Architectures значение UnrealArchitectureConfig.ForPlatform(Platform).ActiveArchitectures(ProjectFile, Name)
80 Иначе
81   Записывает в this.Architectures значение Architectures
```

<a id="sym-19678"></a>

## TargetInfo

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetInfo.cs, строка 89 · method

```
TargetInfo(BinaryArchiveReader Reader)
```

Границы Ctags · строки 89–112

```
91 Записывает в Name значение Reader.ReadString()!
92 Записывает в Platform значение UnrealTargetPlatform.Parse(Reader.ReadString()!)
93 Объявляет — string ConfigurationStr = Reader.ReadString()!;
94 Записывает в Architectures значение new UnrealArchitectures(Reader.ReadArray(() => Reader.ReadString()!)!)
95 Записывает в ProjectFile значение Reader.ReadFileReferenceOrNull()
96 Объявляет — string[]? ArgumentStrs = Reader.ReadArray(() => Reader.ReadString()!);
98 Если !UnrealTargetConfiguration.TryParse(ConfigurationStr, out Configuration)
100   Выбрасывает исключение — throw new BuildException(String.Format("The configration name {0} is not a valid configration name. Valid names are ({1})", Name, String.Join(",", Enum.GetValues(typeof(UnrealTargetConfiguration)).Cast<UnrealTargetConfiguration>().Select(x => x.ToString()))));
104 Объявляет — string? IntermediateEnvironmentStr = Reader.ReadString();
105 Если IntermediateEnvironmentStr != null
108   Записывает в _ значение UnrealIntermediateEnvironment.TryParse(IntermediateEnvironmentStr, out IntermediateEnvironment)
111 Записывает в Arguments значение ArgumentStrs == null ? null : new CommandLineArguments(ArgumentStrs)
```

<a id="sym-19679"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Descriptors/TargetInfo.cs, строка 118 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 118–127

```
120 Вызывает Writer.WriteString(Name)
121 Вызывает Writer.WriteString(Platform.ToString())
122 Вызывает Writer.WriteString(Configuration.ToString())
123 Вызывает Writer.WriteArray(Architectures.Architectures.ToArray(), Item => Writer.WriteString(Item.ToString()))
124 Вызывает Writer.WriteFileReference(ProjectFile)
125 Вызывает Writer.WriteArray(Arguments?.GetRawArray(), Item => Writer.WriteString(Item))
126 Вызывает Writer.WriteString(IntermediateEnvironment.ToString())
```

<a id="sym-19680"></a>

## AddElementDelegate

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 26 · method

```
AddElementDelegate(object TargetObject, object? ValueObject)
```

Явное объявление · строки 26–26

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-19681"></a>

## ConfigMember

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 52 · method

```
ConfigMember(ConfigFileAttribute Attribute)
```

Границы Ctags · строки 52–55

```
54 Записывает в this.Attribute значение Attribute
```

<a id="sym-19682"></a>

## ConfigField

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 93 · method

```
ConfigField(FieldInfo FieldInfo, ConfigFileAttribute Attribute)
```

Границы Ctags · строки 93–97

```
96 Записывает в this.FieldInfo значение FieldInfo
```

<a id="sym-19683"></a>

## ConfigProperty

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 120 · method

```
ConfigProperty(PropertyInfo PropertyInfo, ConfigFileAttribute Attribute)
```

Границы Ctags · строки 120–124

```
123 Записывает в this.PropertyInfo значение PropertyInfo
```

<a id="sym-19684"></a>

## ConfigHierarchyKey

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 197 · method

```
ConfigHierarchyKey(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string CustomConfig, List<string> OverrideStrings, DirectoryReference? HotfixDir, TargetType? IncludePluginsForTargetType)
```

Границы Ctags · строки 197–206

```
199 Записывает в this.Type значение Type
200 Записывает в this.ProjectDir значение ProjectDir
201 Записывает в this.Platform значение Platform
202 Записывает в this.CustomConfig значение CustomConfig
203 Записывает в this.OverrideStrings значение OverrideStrings
204 Записывает в this.HotfixDir значение HotfixDir
205 Записывает в this.IncludePluginsForTargetType значение IncludePluginsForTargetType
```

<a id="sym-19685"></a>

## GetHashCode

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 230 · method

```
GetHashCode()
```

AST · строки 230–245

```
232 Объявляет — int Hash = 17;
233 Записывает в Hash значение (Hash * 31) + Type.GetHashCode()
234 Записывает в Hash значение (Hash * 31) + ((ProjectDir == null) ? 0 : ProjectDir.GetHashCode())
235 Записывает в Hash значение (Hash * 31) + Platform.GetHashCode()
236 Записывает в Hash значение (Hash * 31) + CustomConfig.GetHashCode(StringComparison.Ordinal)
237 Перебор — foreach (string OverrideString in OverrideStrings)
239   Записывает в Hash значение (Hash * 31) + OverrideString.GetHashCode(StringComparison.Ordinal)
241 Записывает в Hash значение (Hash * 31) + ((HotfixDir == null) ? 0 : HotfixDir.GetHashCode())
242 Записывает в Hash значение (Hash * 31) + ((IncludePluginsForTargetType == null) ? 0 : IncludePluginsForTargetType.GetHashCode())
244 Возвращает Hash
```

<a id="sym-19686"></a>

## TryReadFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 269 · method

```
TryReadFile(FileReference Location, [NotNullWhen(true)] out ConfigFile? ConfigFile)
```

AST · строки 269–282

```
271 Записывает в ConfigFile значение LocationToConfigFile.GetOrAdd(Location, static Location => new Lazy<ConfigFile?>(() => { if (FileReference.Exists(Location)) { return new ConfigFile(Location); } // Note: it's important to keep the null value here so we don't keep checking for files that don't exist return null; })).Value
281 Возвращает ConfigFile != null
```

<a id="sym-19687"></a>

## ReadHierarchy

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 295 · method

```
ReadHierarchy(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string CustomConfig = "", string[]? CustomArgs = null, DirectoryReference? HotfixDir = null, TargetType? IncludePluginsForTargetType = null)
```

AST · строки 295–320

```
297 Объявляет — CommandLineArguments CombinedArgs;
298 Если CustomArgs != null
300   Объявляет — List<string> CommandLineArgs = new List<string>(Environment.GetCommandLineArgs());
301   Перебор — foreach (string CustomArg in CustomArgs)
303     Если CustomArg.StartsWith("-", StringComparison.InvariantCultureIgnoreCase)
305       Вызывает CommandLineArgs.Add(CustomArg)
308     Иначе
309       Вызывает CommandLineArgs.Add("-" + CustomArg)
312   Записывает в CombinedArgs значение new CommandLineArguments(CommandLineArgs.ToArray())
315 Иначе
316   Записывает в CombinedArgs значение new CommandLineArguments(Environment.GetCommandLineArgs())
319 Возвращает ReadHierarchy(Type, ProjectDir, Platform, CustomConfig, CombinedArgs, HotfixDir, IncludePluginsForTargetType)
```

<a id="sym-19688"></a>

## ReadHierarchy

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 333 · method

```
ReadHierarchy(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string CustomConfig, CommandLineArguments CmdLineArgs, DirectoryReference? HotfixDir = null, TargetType? IncludePluginsForTargetType = null)
```

AST · строки 333–373

```
337 Объявляет — List<string> OverrideStrings = new List<string>();
339 Объявляет — string IniConfigArgPrefix = "-ini:" + Enum.GetName(typeof(ConfigHierarchyType), Type) + ":";
340 Объявляет — string CustomConfigPrefix = "-CustomConfig=";
341 Объявляет — bool bDumpIniLoads = false;
342 Перебор — foreach (string CmdLineArg in CmdLineArgs)
344   Если CmdLineArg.StartsWith(IniConfigArgPrefix, StringComparison.OrdinalIgnoreCase)
346     Вызывает OverrideStrings.Add(CmdLineArg.Substring(IniConfigArgPrefix.Length))
348   Если CmdLineArg.StartsWith(CustomConfigPrefix, StringComparison.OrdinalIgnoreCase)
350     Записывает в CustomConfig значение CmdLineArg.Substring(CustomConfigPrefix.Length)
352   Если CmdLineArg.Equals("-dumpiniloads", StringComparison.OrdinalIgnoreCase)
354     Записывает в bDumpIniLoads значение true
358 Обновляет CustomConfig операцией ??= с String.Empty
361 Объявляет — ConfigHierarchyKey Key = new ConfigHierarchyKey(Type, ProjectDir, Platform, CustomConfig, OverrideStrings, HotfixDir, IncludePluginsForTargetType);
363 Объявляет — ILogger Logger = NullLogger.Instance;
365 Если bDumpIniLoads
367   Записывает в Logger значение Log.Logger
371 Вызывает Logger.LogInformation("Requested Hierarchy: {Type},{ProjectDir},{Platform},{CustomConfig}", Type, ProjectDir, Platform, CustomConfig)
372 Возвращает HierarchyKeyToHierarchy.GetOrAdd(Key, new Lazy<ConfigHierarchy>(() => InternalReadHierarchy(Logger, Type, ProjectDir, Platform, CustomConfig, HotfixDir, IncludePluginsForTargetType, OverrideStrings))).Value
```

<a id="sym-19689"></a>

## InternalReadHierarchy

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 375 · method

```
InternalReadHierarchy(ILogger Logger, ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string CustomConfig , DirectoryReference? HotfixDir, TargetType? IncludePluginsForTargetType, List<string> OverrideStrings)
```

AST · строки 375–415

```
379 Объявляет — List<ConfigFile> Files = new List<ConfigFile>();
380 Объявляет — IEnumerable<FileReference> IniFileNames = ConfigHierarchy.EnumerateConfigFileLocations(Type, ProjectDir, Platform, CustomConfig, IncludePluginsForTargetType);
381 Объявляет — List<FileReference> ReadFiles = [];
382 Перебор — foreach (FileReference IniFileName in IniFileNames)
384   Объявляет — ConfigFile? File;
385   Вызывает Logger.LogInformation("Trying to load: {IniPath}", IniFileName)
386   Если TryReadFile(IniFileName, out File)
388     Вызывает Logger.LogInformation($"    Found!")
389     Вызывает Files.Add(File)
390     Вызывает ReadFiles.Add(IniFileName)
393   Если HotfixDir != null
395     Объявляет — FileReference HotfixFile = FileReference.Combine(HotfixDir, IniFileName.GetFileName());
397     Если TryReadFile(HotfixFile, out File)
399       Вызывает Logger.LogInformation("    Hotfixed with '{HotfixPath}'", HotfixFile)
400       Вызывает Files.Add(File)
401       Вызывает ReadFiles.Add(HotfixFile)
406 Перебор — foreach (string OverrideString in OverrideStrings)
408   Объявляет — ConfigFile OverrideFile = new ConfigFile(OverrideString);
409   Вызывает Files.Add(OverrideFile)
410   Вызывает Logger.LogInformation("Trying to load override: {OverridePath}", OverrideFile)
414 Возвращает new ConfigHierarchy(Files, ReadFiles)
```

<a id="sym-19690"></a>

## FindConfigMembersForType

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 422 · method

```
FindConfigMembersForType(Type TargetObjectType)
```

AST · строки 422–441

```
424 Возвращает TypeToConfigMembers.GetOrAdd(TargetObjectType, static TargetObjectType => new Lazy<List<ConfigMember>>(() => { List<ConfigMember> Members = new List<ConfigMember>(); if (TargetObjectType.BaseType != null) { Members.AddRange(FindConfigMembersForType(TargetObjectType.BaseType)); } foreach (FieldInfo FieldInfo in TargetObjectType.GetFields(BindingFlags.Instance | BindingFlags.GetField | BindingFlags.GetProperty | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly)) { ProcessConfigTypeMember<FieldInfo>(FieldInfo, Members, (FieldInfo, Attribute) => new ConfigField(FieldInfo, Attribute)); } foreach (PropertyInfo PropertyInfo in TargetObjectType.GetProperties(BindingFlags.Instance | BindingFlags.GetField | BindingFlags.GetProperty | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly)) { ProcessConfigTypeMember<PropertyInfo>(PropertyInfo, Members, (PropertyInfo, Attribute) => new ConfigProperty(PropertyInfo, Attribute)); } return Members; })).Value
```

<a id="sym-19691"></a>

## TryParseValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 558 · method

```
TryParseValue(string Text, Type FieldType, out object? Value)
```

AST · строки 558–656

```
560 Если FieldType == typeof(string)
562   Записывает в Value значение Text
563   Возвращает true
565 Иначе
565   Если FieldType == typeof(bool)
567     Объявляет — bool BoolValue;
568     Если ConfigHierarchy.TryParse(Text, out BoolValue)
570       Записывает в Value значение BoolValue
571       Возвращает true
574     Иначе
575       Записывает в Value значение null
576       Возвращает false
579   Иначе
579     Если FieldType == typeof(int)
581       Объявляет — int IntValue;
582       Если ConfigHierarchy.TryParse(Text, out IntValue)
584         Записывает в Value значение IntValue
585         Возвращает true
588       Иначе
589         Записывает в Value значение null
590         Возвращает false
593     Иначе
593       Если FieldType == typeof(float)
595         Объявляет — float FloatValue;
596         Если ConfigHierarchy.TryParse(Text, out FloatValue)
598           Записывает в Value значение FloatValue
599           Возвращает true
602         Иначе
603           Записывает в Value значение null
604           Возвращает false
607       Иначе
607         Если FieldType == typeof(double)
609           Объявляет — double DoubleValue;
610           Если ConfigHierarchy.TryParse(Text, out DoubleValue)
612             Записывает в Value значение DoubleValue
613             Возвращает true
616           Иначе
617             Записывает в Value значение null
618             Возвращает false
621         Иначе
621           Если FieldType == typeof(Guid)
623             Объявляет — Guid GuidValue;
624             Если ConfigHierarchy.TryParse(Text, out GuidValue)
626               Записывает в Value значение GuidValue
627               Возвращает true
630             Иначе
631               Записывает в Value значение null
632               Возвращает false
635           Иначе
635             Если FieldType.IsEnum
637               Защищённый блок — try
639                 Записывает в Value значение Enum.Parse(FieldType, Text)
640                 Возвращает true
642                 Обработчик исключения — catch
644                   Записывает в Value значение null
645                   Возвращает false
648             Иначе
648               Если FieldType.GetGenericTypeDefinition() == typeof(Nullable<>)
650                 Возвращает TryParseValue(Text, FieldType.GetGenericArguments()[0], out Value)
653               Иначе
654                 Выбрасывает исключение — throw new Exception("Unsupported type for [ConfigFile] attribute");
```

<a id="sym-19692"></a>

## GetDefaultConfigFileReference

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 665 · method

```
GetDefaultConfigFileReference(ConfigHierarchyType ConfigType, DirectoryReference ProjectDir)
```

AST · строки 665–668

```
667 Возвращает FileReference.Combine(ProjectDir, "Config", $"Default{ConfigType}.ini")
```

<a id="sym-19693"></a>

## GetPlatformConfigFileReference

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 676 · method

```
GetPlatformConfigFileReference(ConfigHierarchyType ConfigType, DirectoryReference ProjectDir, string Platform)
```

AST · строки 676–679

```
678 Возвращает FileReference.Combine(ProjectDir, "Platforms", Platform, "Config", $"{Platform}{ConfigType}.ini")
```

<a id="sym-19694"></a>

## WriteSettingToDefaultConfig

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 692 · method

```
WriteSettingToDefaultConfig(ConfigHierarchyType ConfigType, DirectoryReference ProjectDir, ConfigDefaultUpdateType UpdateType, string Section, string Key, string Value, ILogger Logger)
```

AST · строки 692–696

```
694 Объявляет — FileReference DefaultConfigFile = GetDefaultConfigFileReference(ConfigType, ProjectDir);
695 Возвращает WriteSettingToConfigFile(DefaultConfigFile, UpdateType, Section, Key, Value, Logger)
```

<a id="sym-19695"></a>

## WriteSettingToPlatformConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 710 · method

```
WriteSettingToPlatformConfigFile(ConfigHierarchyType ConfigType, DirectoryReference ProjectDir, string Platform, ConfigDefaultUpdateType UpdateType, string Section, string Key, string Value, ILogger Logger)
```

AST · строки 710–714

```
712 Объявляет — FileReference PlatformConfigFile = GetPlatformConfigFileReference(ConfigType, ProjectDir, Platform);
713 Возвращает WriteSettingToConfigFile(PlatformConfigFile, UpdateType, Section, Key, Value, Logger)
```

<a id="sym-19696"></a>

## WriteSettingToConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 726 · method

```
WriteSettingToConfigFile(FileReference ConfigFile, ConfigDefaultUpdateType UpdateType, string Section, string Key, string Value, ILogger Logger)
```

AST · строки 726–832

```
729 Если !FileReference.Exists(ConfigFile)
731   Вызывает Logger.LogWarning("Failed to find config file '{DefaultConfigFile}' to update", ConfigFile)
732   Возвращает false
735 Если File.GetAttributes(ConfigFile.FullName).HasFlag(FileAttributes.ReadOnly)
737   Вызывает Logger.LogWarning("Config file '{ConfigFile}' is read-only, unable to write setting {Key}", ConfigFile.FullName, Key)
738   Возвращает false
742 Объявляет — string SectionString = $"[{Section}]";
745 Объявляет — string KeyWithEquals = $"{Key}=";
746 Объявляет — string LineToWrite = (UpdateType == ConfigDefaultUpdateType.AddArrayEntry ? "+" : "");
747 Обновляет LineToWrite операцией += с KeyWithEquals + Value
750 Объявляет — List<string> Lines = File.ReadAllLines(ConfigFile.FullName).ToList();
753 Объявляет — int SectionIndex = -1;
754 Цикл — for (int Index = 0; Index < Lines.Count; Index++)
756   Если Lines[Index].Trim().Equals(SectionString, StringComparison.OrdinalIgnoreCase)
758     Записывает в SectionIndex значение Index
759     Выходит из ближайшего цикла или switch — break;
764 Если SectionIndex == -1
766   Вызывает Lines.Add(SectionString)
767   Вызывает Lines.Add(LineToWrite)
769   Вызывает File.WriteAllLines(ConfigFile.FullName, Lines)
770   Возвращает true
774 Объявляет — int LastIndexOfPrefix = -1;
775 Объявляет — int NextSectionIndex = -1;
776 Цикл — for (int Index = SectionIndex + 1; Index < Lines.Count; Index++)
778   Объявляет — string Line = Lines[Index];
779   Если Line.StartsWith('+') || Line.StartsWith('-') || Line.StartsWith('.') || Line.StartsWith('!')
781     Записывает в Line значение Line.Substring(1)
785   Если Line.StartsWith(KeyWithEquals, StringComparison.InvariantCultureIgnoreCase)
787     Записывает в LastIndexOfPrefix значение Index
789   Иначе
789     Если Lines[Index].StartsWith("[", StringComparison.Ordinal)
791       Записывает в NextSectionIndex значение Index
793       Выходит из ближайшего цикла или switch — break;
800 Если LastIndexOfPrefix == -1
803   Если NextSectionIndex == -1
805     Записывает в NextSectionIndex значение Lines.Count
809   Цикл с условием — while (String.IsNullOrWhiteSpace(Lines[NextSectionIndex - 1]))
811     Операция — NextSectionIndex--
814   Вызывает Lines.Insert(NextSectionIndex, LineToWrite)
818 Иначе
819   Если UpdateType == ConfigDefaultUpdateType.AddArrayEntry
821     Вызывает Lines.Insert(LastIndexOfPrefix + 1, LineToWrite)
824   Иначе
825     Записывает в Lines[LastIndexOfPrefix] значение LineToWrite
830 Вызывает File.WriteAllLines(ConfigFile.FullName, Lines)
831 Возвращает true
```

<a id="sym-19697"></a>

## InvalidateCaches

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigCache.cs, строка 838 · method

```
InvalidateCaches()
```

AST · строки 838–849

```
840 Под блокировкой — lock (LocationToConfigFile)
842   Вызывает LocationToConfigFile.Clear()
845 Под блокировкой — lock (HierarchyKeyToHierarchy)
847   Вызывает HierarchyKeyToHierarchy.Clear()
```

<a id="sym-19698"></a>

## ConfigLine

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 70 · method

```
ConfigLine(ConfigLineAction Action, string Key, string Value)
```

Границы Ctags · строки 70–75

```
72 Записывает в this.Action значение Action
73 Записывает в this.Key значение Key
74 Записывает в this.Value значение Value
```

<a id="sym-19699"></a>

## ConfigLine

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 84 · method

```
ConfigLine(ConfigLineAction Action, string Key, string Value, bool ShouldPreserveValueQuotations)
```

Границы Ctags · строки 84–87

```
86 Записывает в this.ShouldPreserveValueQuotations значение ShouldPreserveValueQuotations
```

<a id="sym-19700"></a>

## ToString

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 93 · method

```
ToString()
```

AST · строки 93–97

```
95 Объявляет — string Prefix = (Action == ConfigLineAction.Add) ? "+" : (Action == ConfigLineAction.RemoveKey) ? "!" : (Action == ConfigLineAction.RemoveKeyValue) ? "-" : "";
96 Возвращает String.Format("{0}{1}={2}", Prefix, Key, Value)
```

<a id="sym-19701"></a>

## ConfigFileSection

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 119 · method

```
ConfigFileSection(string Name)
```

Границы Ctags · строки 119–122

```
121 Записывает в this.Name значение Name
```

<a id="sym-19702"></a>

## TryGetLine

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 130 · method

```
TryGetLine(string Name, [NotNullWhen(true)] out ConfigLine? OutLine)
```

AST · строки 130–142

```
132 Перебор — foreach (ConfigLine Line in Lines)
134   Если Line.Key.Equals(Name, StringComparison.Ordinal)
136     Записывает в OutLine значение Line
137     Возвращает true
140 Записывает в OutLine значение null
141 Возвращает false
```

<a id="sym-19703"></a>

## ConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 187 · method

```
ConfigFile()
```

Границы Ctags · строки 187–227

```
189 Объявляет — Dictionary<string, ConfigFileSection> Sections = new(StringComparer.InvariantCultureIgnoreCase);
190 Защищённый блок — try
193   Объявляет — FileReference ConfigRemapFile = FileReference.Combine(UnrealBuildBase.Unreal.EngineDirectory, "Config", "ConfigRedirects.ini");
194   Если FileReference.Exists(ConfigRemapFile)
196     Вызывает ReadIntoSections(ConfigRemapFile, Sections, ConfigLineAction.Set)
199   Обработчик исключения — catch (Exception)
202     Вызывает Log.Logger.LogWarning("Failed to read ConfigRemapFile into Sections")
206 Перебор — foreach (KeyValuePair<string, ConfigFileSection> Pair in Sections)
209   Если Pair.Key.Equals("SectionNameRemap", StringComparison.OrdinalIgnoreCase)
211     Перебор — foreach (ConfigLine Line in Pair.Value.Lines)
213       Вызывает SectionNameRemap.Add(Line.Key, Line.Value)
217   Иначе
219     Объявляет — Dictionary<string, string> KeyRemap = new(StringComparer.OrdinalIgnoreCase);
220     Вызывает SectionKeyRemap.Add(Pair.Key, KeyRemap)
221     Перебор — foreach (ConfigLine Line in Pair.Value.Lines)
223       Вызывает KeyRemap.Add(Line.Key, Line.Value)
```

<a id="sym-19704"></a>

## ConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 233 · method

```
ConfigFile(ConfigLineAction DefaultAction = ConfigLineAction.Set)
```

Границы Ctags · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-19705"></a>

## ConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 242 · method

```
ConfigFile(FileReference Location, ConfigLineAction DefaultAction = ConfigLineAction.Set)
```

Границы Ctags · строки 242–245

```
244 Вызывает ReadIntoSections(Location, Sections, DefaultAction)
```

<a id="sym-19706"></a>

## ReadIntoSections

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 247 · method

```
ReadIntoSections(FileReference Location, Dictionary<string, ConfigFileSection> Sections, ConfigLineAction DefaultAction)
```

AST · строки 247–334

```
249 Область использования — using (StreamReader Reader = new StreamReader(Location.FullName))
251   Объявляет — ConfigFileSection? CurrentSection = null;
252   Объявляет — Dictionary<string, string>? CurrentRemap = null;
254   Цикл — for (; ; )
256     Объявляет — string? Line = Reader.ReadLine();
257     Если Line == null
259       Выходит из ближайшего цикла или switch — break;
263     Цикл — for (int StartIdx = 0; StartIdx < Line.Length; StartIdx++)
265       Если Line[StartIdx] != ' ' && Line[StartIdx] != '\t'
268         Объявляет — int EndIdx = Line.Length;
269         Цикл с условием — while (EndIdx > StartIdx)
271           Если Line[EndIdx - 1] == '\\'
273             Объявляет — string? NextLine = Reader.ReadLine();
274             Если NextLine == null
276               Выходит из ближайшего цикла или switch — break;
278             Обновляет Line операцией += с NextLine
279             Записывает в EndIdx значение Line.Length
280             Переходит к следующей итерации — continue;
282           Если Line[EndIdx - 1] != ' ' && Line[EndIdx - 1] != '\t'
284             Выходит из ближайшего цикла или switch — break;
287           Операция — EndIdx--
291         Если Line[StartIdx] == ';'
293           Выходит из ближайшего цикла или switch — break;
295         Если Line[StartIdx] == '/' && StartIdx + 1 < Line.Length && Line[StartIdx + 1] == '/'
297           Выходит из ближайшего цикла или switch — break;
301         Если Line[StartIdx] == '['
303           Записывает в CurrentSection значение null
304           Если Line[EndIdx - 1] == ']'
306             Объявляет — string SectionName = Line.Substring(StartIdx + 1, EndIdx - StartIdx - 2);
309             Записывает в SectionName значение RemapSectionOrKey(SectionNameRemap, SectionName, $"which is a config section in '{Location.FullName}'")
310             Вызывает SectionKeyRemap.TryGetValue(SectionName, out CurrentRemap)
312             Если !Sections.TryGetValue(SectionName, out CurrentSection)
314               Записывает в CurrentSection значение new ConfigFileSection(SectionName)
315               Вызывает Sections.Add(SectionName, CurrentSection)
318           Выходит из ближайшего цикла или switch — break;
322         Если CurrentSection != null
324           Вызывает TryAddConfigLine(CurrentSection, CurrentRemap, Location.FullName, Line, StartIdx, EndIdx, DefaultAction, Sections)
325           Выходит из ближайшего цикла или switch — break;
329         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-19707"></a>

## ConfigFile

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 341 · method

```
ConfigFile(string IniText, ConfigLineAction DefaultAction = ConfigLineAction.Set)
```

Границы Ctags · строки 341–370

```
345 Объявляет — string[] SettingLines = IniText.Split(new char[] { ',' });
346 Объявляет — Dictionary<string, string>? CurrentRemap;
347 Перебор — foreach (string Setting in SettingLines)
350   Объявляет — string SectionName = Setting.Remove(Setting.IndexOf(':', StringComparison.Ordinal)).Trim(new char[] { '[', ']' });
352   Вызывает RemapSectionOrKey(SectionNameRemap, SectionName, $"which is a config section (found in a string in code - search your .ini files for it, the source file is unknown)")
353   Вызывает SectionKeyRemap.TryGetValue(SectionName, out CurrentRemap)
355   Если SectionName.Length > 0
357     Если !Sections.TryGetValue(SectionName, out ConfigFileSection? CurrentSection)
359       Записывает в CurrentSection значение new ConfigFileSection(SectionName)
360       Вызывает Sections.Add(SectionName, CurrentSection)
363     Если CurrentSection != null
365       Объявляет — string IniKeyValue = Setting.Substring(Setting.IndexOf(':', StringComparison.Ordinal) + 1);
366       Вызывает TryAddConfigLine(CurrentSection, CurrentRemap, "unknown source file", IniKeyValue, 0, IniKeyValue.Length, DefaultAction, Sections)
```

<a id="sym-19708"></a>

## TryAddConfigLine

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 384 · method

```
TryAddConfigLine(ConfigFileSection Section, Dictionary<string, string>? KeyRemap, string Filename, string Line, int StartIdx, int EndIdx, ConfigLineAction DefaultAction, Dictionary<string, ConfigFileSection> Sections)
```

AST · строки 384–479

```
387 Объявляет — int EqualsIdx = Line.IndexOf('=', StartIdx, EndIdx - StartIdx);
388 Если EqualsIdx == -1 && Line[StartIdx] != '!'
390   Возвращает false
394 Объявляет — int KeyStartIdx = StartIdx;
397 Объявляет — ConfigLineAction Action = DefaultAction;
398 Если Line[KeyStartIdx] == '+' || Line[KeyStartIdx] == '-' || Line[KeyStartIdx] == '!'
400   Записывает в Action значение (Line[KeyStartIdx] == '+') ? ConfigLineAction.Add : (Line[KeyStartIdx] == '!') ? ConfigLineAction.RemoveKey : ConfigLineAction.RemoveKeyValue
401   Операция — KeyStartIdx++
402   Цикл с условием — while (Line[KeyStartIdx] == ' ' || Line[KeyStartIdx] == '\t')
404     Операция — KeyStartIdx++
409 Если Action == ConfigLineAction.RemoveKey && EqualsIdx == -1
411   Вызывает Section.Lines.Add(new ConfigLine(Action, Line.Substring(KeyStartIdx).Trim(), ""))
412   Возвращает true
416 Объявляет — int KeyEndIdx = EqualsIdx;
417 Цикл — for (; KeyEndIdx > KeyStartIdx; KeyEndIdx--)
419   Если Line[KeyEndIdx - 1] != ' ' && Line[KeyEndIdx - 1] != '\t'
421     Выходит из ближайшего цикла или switch — break;
426 Если KeyStartIdx == EqualsIdx
428   Возвращает false
432 Объявляет — int ValueStartIdx = EqualsIdx + 1;
433 Цикл — for (; ValueStartIdx < EndIdx; ValueStartIdx++)
435   Если Line[ValueStartIdx] != ' ' && Line[ValueStartIdx] != '\t'
437     Выходит из ближайшего цикла или switch — break;
441 Объявляет — bool HasStrippedValueQuotes = false;
444 Объявляет — int ValueEndIdx = EndIdx;
445 Если ValueEndIdx >= ValueStartIdx + 2 && Line[ValueStartIdx] == '"' && Line[ValueEndIdx - 1] == '"'
447   Записывает в HasStrippedValueQuotes значение true
448   Операция — ValueStartIdx++
449   Операция — ValueEndIdx--
453 Объявляет — string Key = Line.Substring(KeyStartIdx, KeyEndIdx - KeyStartIdx);
454 Объявляет — string Value = Line.Substring(ValueStartIdx, ValueEndIdx - ValueStartIdx);
457 Объявляет — string NewKey = RemapSectionOrKey(KeyRemap, Key, $"which is a config key in section [{Section.Name}], in '{Filename}'");
460 Если !NewKey.Equals(Key, StringComparison.Ordinal) && NewKey.Contains(':', StringComparison.Ordinal)
462   Объявляет — string SectionName = NewKey.Substring(0, NewKey.IndexOf(':', StringComparison.Ordinal));
463   Объявляет — ConfigFileSection? CurrentSection;
464   Если !Sections.TryGetValue(SectionName, out CurrentSection)
466     Записывает в CurrentSection значение new ConfigFileSection(SectionName)
467     Вызывает Sections.Add(SectionName, CurrentSection)
470   Объявляет — string KeyName = NewKey.Substring(NewKey.IndexOf(':', StringComparison.Ordinal) + 1);
472   Вызывает CurrentSection.Lines.Add(new ConfigLine(Action, KeyName, Value, HasStrippedValueQuotes))
474   Возвращает true
477 Вызывает Section.Lines.Add(new ConfigLine(Action, NewKey, Value, HasStrippedValueQuotes))
478 Возвращает true
```

<a id="sym-19709"></a>

## FindOrAddSection

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 491 · method

```
FindOrAddSection(string SectionName)
```

AST · строки 491–500

```
493 Объявляет — ConfigFileSection? Section;
494 Если !Sections.TryGetValue(SectionName, out Section)
496   Записывает в Section значение new ConfigFileSection(SectionName)
497   Вызывает Sections.Add(SectionName, Section)
499 Возвращает Section
```

<a id="sym-19710"></a>

## TryGetSection

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 508 · method

```
TryGetSection(string SectionName, [NotNullWhen(true)] out ConfigFileSection? RawSection)
```

AST · строки 508–511

```
510 Возвращает Sections.TryGetValue(SectionName, out RawSection)
```

<a id="sym-19711"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFile.cs, строка 517 · method

```
Write(FileReference Location)
```

AST · строки 517–535

```
519 Область использования — using (StreamWriter Writer = new StreamWriter(Location.FullName))
521   Перебор — foreach (ConfigFileSection Section in Sections.Values)
523     Вызывает Writer.WriteLine("[{0}]", Section.Name)
524     Перебор — foreach (ConfigLine Line in Section.Lines)
526       Если Line.ShouldPreserveValueQuotations
528         Записывает в Line.Value значение $"\"{Line.Value}\""
530       Вызывает Writer.WriteLine("{0}", Line.ToString())
532     Вызывает Writer.WriteLine()
```

<a id="sym-19712"></a>

## ConfigFileAttribute

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigFileAttribute.cs, строка 34 · method

```
ConfigFileAttribute(ConfigHierarchyType configType, string sectionName, string? keyName = null)
```

Границы Ctags · строки 34–39

```
36 Записывает в ConfigType значение configType
37 Записывает в SectionName значение sectionName
38 Записывает в KeyName значение keyName
```

<a id="sym-19713"></a>

## ConfigHierarchySection

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 91 · method

```
ConfigHierarchySection(IEnumerable<ConfigFileSection> FileSections)
```

Границы Ctags · строки 91–145

```
93 Перебор — foreach (ConfigFileSection FileSection in FileSections)
95   Перебор — foreach (ConfigLine Line in FileSection.Lines)
97     Если Line.Action == ConfigLineAction.RemoveKey
99       Вызывает KeyToValue.Remove(Line.Key)
100       Вызывает KeyOrder.RemoveAll(k => k.Equals(Line.Key, StringComparison.OrdinalIgnoreCase))
101       Вызывает ArrayElementOrder.RemoveAll(pair => pair.Key.Equals(Line.Key, StringComparison.OrdinalIgnoreCase))
102       Переходит к следующей итерации — continue;
106     Объявляет — List<string>? Values;
108     Если KeyToValue.TryGetValue(Line.Key, out Values)
111       Если Line.Action == ConfigLineAction.Set
113         Вызывает Values.Clear()
114         Вызывает Values.Add(Line.Value)
116         Вызывает ArrayElementOrder.RemoveAll(pair => pair.Key.Equals(Line.Key, StringComparison.OrdinalIgnoreCase))
117         Вызывает ArrayElementOrder.Add((Line.Key, Line.Value))
119       Иначе
119         Если Line.Action == ConfigLineAction.Add
121           Вызывает Values.Add(Line.Value)
122           Вызывает ArrayElementOrder.Add((Line.Key, Line.Value))
124         Иначе
124           Если Line.Action == ConfigLineAction.RemoveKeyValue
126             Вызывает Values.RemoveAll(x => x.Equals(Line.Value, StringComparison.OrdinalIgnoreCase))
128             Вызывает ArrayElementOrder.RemoveAll(pair => pair.Key.Equals(Line.Key, StringComparison.OrdinalIgnoreCase) && pair.Value.Equals(Line.Value, StringComparison.OrdinalIgnoreCase))
132     Иначе
134       Если Line.Action == ConfigLineAction.Set || Line.Action == ConfigLineAction.Add
136         Записывает в Values значение new List<string>()
137         Вызывает Values.Add(Line.Value)
138         Вызывает KeyToValue.Add(Line.Key, Values)
139         Вызывает KeyOrder.Add(Line.Key)
140         Вызывает ArrayElementOrder.Add((Line.Key, Line.Value))
```

<a id="sym-19714"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 158 · method

```
TryGetValue(string KeyName, [NotNullWhen(true)] out string? Value)
```

AST · строки 158–171

```
160 Объявляет — List<string>? ValuesList;
161 Если KeyToValue.TryGetValue(KeyName, out ValuesList) && ValuesList.Count > 0
163   Записывает в Value значение ValuesList[0]
164   Возвращает true
167 Иначе
168   Записывает в Value значение null
169   Возвращает false
```

<a id="sym-19715"></a>

## TryGetValues

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 179 · method

```
TryGetValues(string KeyName, [NotNullWhen(true)] out IReadOnlyList<string>? Values)
```

AST · строки 179–192

```
181 Объявляет — List<string>? ValuesList;
182 Если KeyToValue.TryGetValue(KeyName, out ValuesList)
184   Записывает в Values значение ValuesList
185   Возвращает true
188 Иначе
189   Записывает в Values значение null
190   Возвращает false
```

<a id="sym-19716"></a>

## GetArrayElementsInOrder

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 198 · method

```
GetArrayElementsInOrder()
```

AST · строки 198–201

```
200 Возвращает ArrayElementOrder
```

<a id="sym-19717"></a>

## ConfigHierarchy

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 229 · method

```
ConfigHierarchy(IEnumerable<ConfigFile> Files, IEnumerable<FileReference>? FileReferences = null)
```

Границы Ctags · строки 229–233

```
231 Записывает в this.Files значение [.. Files]
232 Записывает в this.FileReferences значение FileReferences ?? []
```

<a id="sym-19718"></a>

## Dispose

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 237 · method

```
Dispose()
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-19719"></a>

## FindSection

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 253 · method

```
FindSection(string SectionName)
```

AST · строки 253–271

```
255 Возвращает NameToSection.GetOrAdd(SectionName, new Lazy<ConfigHierarchySection>(() => { // Find all the raw sections from the file hierarchy List<ConfigFileSection> RawSections = new List<ConfigFileSection>(); foreach (ConfigFile File in Files) { ConfigFileSection? RawSection; if (File.TryGetSection(SectionName, out RawSection)) { RawSections.Add(RawSection); } } // Merge them together and add it to the cache return new ConfigHierarchySection(RawSections); })).Value
```

<a id="sym-19720"></a>

## GetBool

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 280 · method

```
GetBool(string SectionName, string KeyName, out bool Value)
```

AST · строки 280–283

```
282 Возвращает TryGetValue(SectionName, KeyName, out Value)
```

<a id="sym-19721"></a>

## GetArray

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 292 · method

```
GetArray(string SectionName, string KeyName, [NotNullWhen(true)] out List<string>? Values)
```

AST · строки 292–305

```
294 Объявляет — IReadOnlyList<string>? ValuesEnumerable;
295 Если TryGetValues(SectionName, KeyName, out ValuesEnumerable)
297   Записывает в Values значение ValuesEnumerable.ToList()
298   Возвращает true
301 Иначе
302   Записывает в Values значение null
303   Возвращает false
```

<a id="sym-19722"></a>

## GetString

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 314 · method

```
GetString(string SectionName, string KeyName, out string Value)
```

AST · строки 314–327

```
316 Объявляет — string? RetrievedValue;
317 Если TryGetValue(SectionName, KeyName, out RetrievedValue)
319   Записывает в Value значение RetrievedValue
320   Возвращает true
323 Иначе
324   Записывает в Value значение ""
325   Возвращает false
```

<a id="sym-19723"></a>

## GetInt32

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 336 · method

```
GetInt32(string SectionName, string KeyName, out int Value)
```

AST · строки 336–339

```
338 Возвращает TryGetValue(SectionName, KeyName, out Value)
```

<a id="sym-19724"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 348 · method

```
TryGetValue(string SectionName, string KeyName, [NotNullWhen(true)] out string? Value)
```

AST · строки 348–351

```
350 Возвращает FindSection(SectionName).TryGetValue(KeyName, out Value)
```

<a id="sym-19725"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 360 · method

```
TryGetValue(string SectionName, string KeyName, out bool Value)
```

AST · строки 360–369

```
362 Объявляет — string? Text;
363 Если !TryGetValue(SectionName, KeyName, out Text)
365   Записывает в Value значение false
366   Возвращает false
368 Возвращает TryParse(Text, out Value)
```

<a id="sym-19726"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 378 · method

```
TryGetValue(string SectionName, string KeyName, out int Value)
```

AST · строки 378–387

```
380 Объявляет — string? Text;
381 Если !TryGetValue(SectionName, KeyName, out Text)
383   Записывает в Value значение 0
384   Возвращает false
386 Возвращает TryParse(Text, out Value)
```

<a id="sym-19727"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 396 · method

```
TryGetValue(string SectionName, string KeyName, out Guid Value)
```

AST · строки 396–405

```
398 Объявляет — string? Text;
399 Если !TryGetValue(SectionName, KeyName, out Text)
401   Записывает в Value значение Guid.Empty
402   Возвращает false
404 Возвращает TryParse(Text, out Value)
```

<a id="sym-19728"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 414 · method

```
TryGetValue(string SectionName, string KeyName, out float Value)
```

AST · строки 414–423

```
416 Объявляет — string? Text;
417 Если !TryGetValue(SectionName, KeyName, out Text)
419   Записывает в Value значение 0
420   Возвращает false
422 Возвращает TryParse(Text, out Value)
```

<a id="sym-19729"></a>

## TryGetValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 432 · method

```
TryGetValue(string SectionName, string KeyName, out double Value)
```

AST · строки 432–441

```
434 Объявляет — string? Text;
435 Если !TryGetValue(SectionName, KeyName, out Text)
437   Записывает в Value значение 0
438   Возвращает false
440 Возвращает TryParse(Text, out Value)
```

<a id="sym-19730"></a>

## TryGetValues

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 469 · method

```
TryGetValues(string SectionName, string KeyName, [NotNullWhen(true)] out IReadOnlyList<string>? Values)
```

AST · строки 469–472

```
471 Возвращает FindSection(SectionName).TryGetValues(KeyName, out Values)
```

<a id="sym-19731"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 516 · method

```
TryParse(string Text, out bool Value)
```

AST · строки 516–534

```
519 Если Text == "1" || Text.Equals("true", StringComparison.OrdinalIgnoreCase)
521   Записывает в Value значение true
522   Возвращает true
524 Иначе
524   Если Text == "0" || Text.Equals("false", StringComparison.OrdinalIgnoreCase)
526     Записывает в Value значение false
527     Возвращает true
530   Иначе
531     Записывает в Value значение false
532     Возвращает false
```

<a id="sym-19732"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 542 · method

```
TryParse(string Text, out int Value)
```

AST · строки 542–545

```
544 Возвращает Int32.TryParse(Text, out Value)
```

<a id="sym-19733"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 553 · method

```
TryParse(string Text, out Guid Value)
```

AST · строки 553–581

```
555 Объявляет — bool textContainsAbcd = Text.Contains("A=", StringComparison.Ordinal) && Text.Contains("B=", StringComparison.Ordinal) && Text.Contains("C=", StringComparison.Ordinal) && Text.Contains("D=", StringComparison.Ordinal);
560 Если textContainsAbcd
562   Объявляет — char[] Separators = new char[] { '(', ')', '=', ',', ' ', 'A', 'B', 'C', 'D' };
563   Объявляет — string[] ComponentValues = Text.Split(Separators, StringSplitOptions.RemoveEmptyEntries);
564   Если ComponentValues.Length == 4
566     Объявляет — StringBuilder HexString = new StringBuilder();
567     Цикл — for (int ComponentIndex = 0; ComponentIndex < 4; ComponentIndex++)
569       Объявляет — int IntegerValue;
570       Если !Int32.TryParse(ComponentValues[ComponentIndex], out IntegerValue)
572         Записывает в Value значение Guid.Empty
573         Возвращает false
575       Вызывает HexString.Append(IntegerValue.ToString("X8"))
577     Записывает в Text значение HexString.ToString()
580 Возвращает Guid.TryParseExact(Text, "N", out Value)
```

<a id="sym-19734"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 589 · method

```
TryParse(string Text, out float Value)
```

AST · строки 589–599

```
591 Если Text.EndsWith("f", StringComparison.Ordinal)
593   Возвращает Single.TryParse(Text.Substring(0, Text.Length - 1), out Value)
596 Иначе
597   Возвращает Single.TryParse(Text, out Value)
```

<a id="sym-19735"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 607 · method

```
TryParse(string Text, out double Value)
```

AST · строки 607–617

```
609 Если Text.EndsWith("f", StringComparison.Ordinal)
611   Возвращает Double.TryParse(Text.Substring(0, Text.Length - 1), out Value)
614 Иначе
615   Возвращает Double.TryParse(Text, out Value)
```

<a id="sym-19736"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 625 · method

```
TryParse(string Line, [NotNullWhen(true)] out Dictionary<string, string>? Properties)
```

AST · строки 625–798

```
628 Объявляет — char[] Chars = new char[Line.Length + 1];
629 Вызывает Line.CopyTo(0, Chars, 0, Line.Length)
632 Объявляет — int Idx = 0;
633 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
635   Операция — Idx++
637 Если Chars[Idx] != '('
639   Записывает в Properties значение null
640   Возвращает false
644 Операция — Idx++
645 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
647   Операция — Idx++
651 Объявляет — Dictionary<string, string> NewProperties = new Dictionary<string, string>();
654 Объявляет — StringBuilder Value = new StringBuilder();
655 Если Chars[Idx] != ')'
657   Цикл — for (; ; )
660     Объявляет — int NameIdx = Idx;
661     Цикл с условием — while (Char.IsLetterOrDigit(Chars[Idx]) || Chars[Idx] == '_')
663       Операция — Idx++
665     Если Idx == NameIdx
667       Записывает в Properties значение null
668       Возвращает false
672     Объявляет — string Key = new string(Chars, NameIdx, Idx - NameIdx);
673     Если NewProperties.ContainsKey(Key)
675       Записывает в Properties значение null
676       Возвращает false
680     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
682       Операция — Idx++
684     Если Chars[Idx] != '='
686       Записывает в Properties значение null
687       Возвращает false
691     Операция — Idx++
692     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
694       Операция — Idx++
698     Вызывает Value.Clear()
699     Если Char.IsLetterOrDigit(Chars[Idx]) || Chars[Idx] == '_' || Chars[Idx] == '-'
701       Цикл с условием — while (Char.IsLetterOrDigit(Chars[Idx]) || Chars[Idx] == '_' || Chars[Idx] == '-' || Chars[Idx] == '.')
703         Вызывает Value.Append(Chars[Idx])
704         Операция — Idx++
707     Иначе
707       Если Chars[Idx] == '\"'
709         Операция — Idx++
710         Цикл — for (; Chars[Idx] != '\"'; Idx++)
712           Если Chars[Idx] == '\0'
714             Записывает в Properties значение null
715             Возвращает false
718           Иначе
719             Вызывает Value.Append(Chars[Idx])
722         Операция — Idx++
724       Иначе
724         Если Chars[Idx] == '('
726           Вызывает Value.Append(Chars[Idx++])
728           Объявляет — bool bInQuotes = false;
729           Цикл — for (int Nesting = 1; Nesting > 0; Idx++)
731             Если Chars[Idx] == '\0'
733               Записывает в Properties значение null
734               Возвращает false
736             Иначе
736               Если Chars[Idx] == '(' && !bInQuotes
738                 Операция — Nesting++
740               Иначе
740                 Если Chars[Idx] == ')' && !bInQuotes
742                   Операция — Nesting--
744                 Иначе
744                   Если Chars[Idx] == '\"' || Chars[Idx] == '\''
746                     Обновляет bInQuotes операцией ^= с true
748             Вызывает Value.Append(Chars[Idx])
751         Иначе
751           Если Chars[Idx] != ')' && Chars[Idx] != ','
753             Записывает в Properties значение null
754             Возвращает false
758     Записывает в NewProperties[Key] значение Value.ToString()
761     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
763       Операция — Idx++
765     Если Chars[Idx] == ')'
767       Выходит из ближайшего цикла или switch — break;
769     Если Chars[Idx] != ','
771       Записывает в Properties значение null
772       Возвращает false
776     Операция — Idx++
777     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
779       Операция — Idx++
785 Операция — Idx++
786 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
788   Операция — Idx++
790 Если Chars[Idx] != '\0'
792   Записывает в Properties значение null
793   Возвращает false
796 Записывает в Properties значение NewProperties
797 Возвращает true
```

<a id="sym-19737"></a>

## TryParse

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 806 · method

```
TryParse(string Line, [NotNullWhen(true)] out string[]? Array)
```

AST · строки 806–947

```
809 Объявляет — char[] Chars = new char[Line.Length + 1];
810 Вызывает Line.CopyTo(0, Chars, 0, Line.Length)
813 Объявляет — int Idx = 0;
814 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
816   Операция — Idx++
818 Если Chars[Idx] != '('
820   Записывает в Array значение null
821   Возвращает false
825 Операция — Idx++
826 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
828   Операция — Idx++
832 Объявляет — List<string> NewArray = new List<string>();
835 Объявляет — StringBuilder Value = new StringBuilder();
836 Если Chars[Idx] != ')'
838   Цикл — for (; ; )
841     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
843       Операция — Idx++
847     Вызывает Value.Clear()
848     Если Char.IsLetterOrDigit(Chars[Idx]) || Chars[Idx] == '_' || Chars[Idx] == '-'
850       Цикл с условием — while (Char.IsLetterOrDigit(Chars[Idx]) || Chars[Idx] == '_' || Chars[Idx] == '-' || Chars[Idx] == '.')
852         Вызывает Value.Append(Chars[Idx])
853         Операция — Idx++
856     Иначе
856       Если Chars[Idx] == '\"'
858         Операция — Idx++
859         Цикл — for (; Chars[Idx] != '\"'; Idx++)
861           Если Chars[Idx] == '\0'
863             Записывает в Array значение null
864             Возвращает false
867           Иначе
868             Вызывает Value.Append(Chars[Idx])
871         Операция — Idx++
873       Иначе
873         Если Chars[Idx] == '('
875           Вызывает Value.Append(Chars[Idx++])
877           Объявляет — bool bInQuotes = false;
878           Цикл — for (int Nesting = 1; Nesting > 0; Idx++)
880             Если Chars[Idx] == '\0'
882               Записывает в Array значение null
883               Возвращает false
885             Иначе
885               Если Chars[Idx] == '(' && !bInQuotes
887                 Операция — Nesting++
889               Иначе
889                 Если Chars[Idx] == ')' && !bInQuotes
891                   Операция — Nesting--
893                 Иначе
893                   Если Chars[Idx] == '\"' || Chars[Idx] == '\''
895                     Обновляет bInQuotes операцией ^= с true
897             Вызывает Value.Append(Chars[Idx])
901         Иначе
902           Записывает в Array значение null
903           Возвращает false
907     Вызывает NewArray.Add(Value.ToString())
910     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
912       Операция — Idx++
914     Если Chars[Idx] == ')'
916       Выходит из ближайшего цикла или switch — break;
918     Если Chars[Idx] != ','
920       Записывает в Array значение null
921       Возвращает false
925     Операция — Idx++
926     Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
928       Операция — Idx++
934 Операция — Idx++
935 Цикл с условием — while (Char.IsWhiteSpace(Chars[Idx]))
937   Операция — Idx++
939 Если Chars[Idx] != '\0'
941   Записывает в Array значение null
942   Возвращает false
945 Записывает в Array значение NewArray.ToArray()
946 Возвращает true
```

<a id="sym-19738"></a>

## TryParseAsMap

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 955 · method

```
TryParseAsMap(string Line, [NotNullWhen(true)] out Dictionary<string, string>? Map)
```

AST · строки 955–979

```
958 Если !TryParse(Line, out string[]? Array)
960   Записывает в Map значение null
961   Возвращает false
965 Объявляет — Dictionary<string, string> NewMap = new Dictionary<string, string>();
966 Перебор — foreach (string ArrayItem in Array)
968   Если !TryParse(ArrayItem, out string[]? Pairs) || Pairs.Length != 2
970     Записывает в Map значение null
971     Возвращает false
974   Записывает в NewMap[Pairs[0]] значение Pairs[1]
977 Записывает в Map значение NewMap
978 Возвращает true
```

<a id="sym-19739"></a>

## PerformBasicReplacements

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1041 · method

```
PerformBasicReplacements(string InString, string BaseIniName, string CustomConfig)
```

AST · строки 1041–1057

```
1043 Объявляет — string OutString = InString.Replace("{TYPE}", BaseIniName, StringComparison.Ordinal);
1045 Записывает в OutString значение OutString.Replace("{APPSETTINGS}", Unreal.ApplicationSettingDirectory.FullName, StringComparison.Ordinal)
1046 Записывает в OutString значение OutString.Replace("{USERSETTINGS}", Unreal.UserSettingDirectory.FullName, StringComparison.Ordinal)
1048 Объявляет — DirectoryReference? UserDir = Unreal.UserDirectory;
1049 Если UserDir != null
1051   Записывает в OutString значение OutString.Replace("{USER}", UserDir.FullName, StringComparison.Ordinal)
1054 Записывает в OutString значение OutString.Replace("{CUSTOMCONFIG}", CustomConfig, StringComparison.Ordinal)
1056 Возвращает OutString
```

<a id="sym-19740"></a>

## PerformExpansionReplacements

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1059 · method

```
PerformExpansionReplacements(ConfigLayerExpansion Expansion, string InString)
```

AST · строки 1059–1080

```
1062 Если Expansion.Before1 == null
1064   Возвращает InString
1068 Если !InString.Contains(Expansion.Before1, StringComparison.Ordinal) && (Expansion.Before2 == null || !InString.Contains(Expansion.Before2, StringComparison.Ordinal))
1070   Возвращает null
1074 Объявляет — string OutString = InString.Replace(Expansion.Before1, Expansion.After1, StringComparison.Ordinal);
1075 Если Expansion.Before2 != null
1077   Записывает в OutString значение OutString.Replace(Expansion.Before2, Expansion.After2, StringComparison.Ordinal)
1079 Возвращает OutString
```

<a id="sym-19741"></a>

## PerformFinalExpansions

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1082 · method

```
PerformFinalExpansions(string InString, string PlatformName, DirectoryReference? ProjectDir)
```

AST · строки 1082–1136

```
1084 Объявляет — string PlatformExtensionEngineConfigDir = DirectoryReference.Combine(Unreal.EngineDirectory, "Platforms", PlatformName).FullName;
1086 Объявляет — string OutString = InString.Replace("{ENGINE}", Unreal.EngineDirectory.FullName, StringComparison.Ordinal);
1087 Записывает в OutString значение OutString.Replace("{EXTENGINE}", PlatformExtensionEngineConfigDir, StringComparison.Ordinal)
1088 Записывает в OutString значение OutString.Replace("{PLATFORM}", PlatformName, StringComparison.Ordinal)
1090 Если ProjectDir != null
1092   Объявляет — DirectoryReference NFLDir;
1093   Объявляет — DirectoryReference NRDir;
1094   Объявляет — DirectoryReference LADir;
1095   Объявляет — string OptionalSubDir = "";
1097   Если ProjectDir.IsUnderDirectory(Unreal.EngineDirectory)
1099     Записывает в OptionalSubDir значение ProjectDir.MakeRelativeTo(Unreal.EngineDirectory) + "/"
1100     Записывает в NFLDir значение DirectoryReference.Combine(Unreal.EngineDirectory, "Restricted/NotForLicensees")
1101     Записывает в NRDir значение DirectoryReference.Combine(Unreal.EngineDirectory, "Restricted/NoRedist")
1102     Записывает в LADir значение DirectoryReference.Combine(Unreal.EngineDirectory, "Restricted/LimitedAccess")
1105   Иначе
1106     Записывает в NFLDir значение DirectoryReference.Combine(ProjectDir, "Restricted/NotForLicensees")
1107     Записывает в NRDir значение DirectoryReference.Combine(ProjectDir, "Restricted/NoRedist")
1108     Записывает в LADir значение DirectoryReference.Combine(ProjectDir, "Restricted/LimitedAccess")
1111   Если ProjectDir.IsUnderDirectory(NFLDir)
1113     Записывает в OptionalSubDir значение ProjectDir.MakeRelativeTo(NFLDir) + "/"
1115   Иначе
1115     Если ProjectDir.IsUnderDirectory(NRDir)
1117       Записывает в OptionalSubDir значение ProjectDir.MakeRelativeTo(NRDir) + "/"
1119     Иначе
1119       Если ProjectDir.IsUnderDirectory(LADir)
1121         Записывает в OptionalSubDir значение ProjectDir.MakeRelativeTo(LADir) + "/"
1124   Объявляет — string PlatformExtensionProjectConfigDir = DirectoryReference.Combine(ProjectDir, "Platforms", PlatformName).FullName;
1126   Записывает в OutString значение OutString.Replace("{PROJECT}", ProjectDir.FullName, StringComparison.Ordinal)
1127   Записывает в OutString значение OutString.Replace("{EXTPROJECT}", PlatformExtensionProjectConfigDir, StringComparison.Ordinal)
1128   Записывает в OutString значение OutString.Replace("{RESTRICTEDPROJECT_NFL}", NFLDir.FullName, StringComparison.Ordinal)
1129   Записывает в OutString значение OutString.Replace("{RESTRICTEDPROJECT_NR}", NRDir.FullName, StringComparison.Ordinal)
1130   Записывает в OutString значение OutString.Replace("{RESTRICTEDPROJECT_LA}", LADir.FullName, StringComparison.Ordinal)
1131   Записывает в OutString значение OutString.Replace("{OPT_SUBDIR}", OptionalSubDir, StringComparison.Ordinal)
1135 Возвращает OutString
```

<a id="sym-19742"></a>

## EnumerateConfigFileLocations

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1141 · method

```
EnumerateConfigFileLocations(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string CustomConfig, TargetType? IncludePluginsForTargetType)
```

AST · строки 1141–1258

```
1143 Объявляет — string BaseIniName = Enum.GetName(typeof(ConfigHierarchyType), Type) ?? String.Empty;
1144 Объявляет — string PlatformName = GetIniPlatformName(Platform);
1145 Объявляет — List<DirectoryReference> PluginDirs = new();
1146 Объявляет — List<DirectoryReference> PluginPlatformExtDirs = new();
1148 Если IncludePluginsForTargetType.HasValue
1150   Объявляет — ProjectDescriptor? Project = null;
1151   Если ProjectDir != null
1153     Записывает в Project значение ProjectDescriptor.FromDirectory(ProjectDir)
1155   Объявляет — List<PluginInfo> AllPLugins = Plugins.ReadAvailablePlugins(Unreal.EngineDirectory, ProjectDir, null);
1156   Перебор — foreach (PluginInfo Plugin in AllPLugins)
1158     Если Plugins.IsPluginEnabledForTarget(Plugin, Project, Platform, UnrealTargetConfiguration.Development, IncludePluginsForTargetType.Value)
1160       Вызывает PluginDirs.Add(Plugin.Directory)
1161       Перебор — foreach (FileReference ChildPlugin in Plugin.ChildFiles)
1164         Если ChildPlugin.ContainsName("Platforms", 0)
1166           Если ChildPlugin.ContainsName(PlatformName, 0)
1168             Вызывает PluginPlatformExtDirs.Add(ChildPlugin.Directory)
1172         Иначе
1173           Вызывает PluginDirs.Add(ChildPlugin.Directory)
1180 Перебор — foreach (string Layer in ConfigLayers)
1182   Объявляет — bool bHasPlatformTag = Layer.Contains("{PLATFORM}", StringComparison.Ordinal);
1183   Объявляет — bool bHasProjectTag = Layer.Contains("{PROJECT}", StringComparison.Ordinal);
1184   Объявляет — bool bHasUserTag = Layer.Contains("{USER}", StringComparison.Ordinal);
1185   Объявляет — bool bHasCustomConfigTag = Layer.Contains("{CUSTOMCONFIG}", StringComparison.Ordinal);
1188   Если (bHasPlatformTag && PlatformName == "None") || (bHasProjectTag && ProjectDir == null) || (bHasUserTag && Unreal.UserSettingDirectory == null) || (bHasCustomConfigTag && String.IsNullOrEmpty(CustomConfig))
1193     Переходит к следующей итерации — continue;
1196   Объявляет — string LayerPath = PerformBasicReplacements(Layer, BaseIniName, CustomConfig);
1199   Если Layer.Contains("{ENGINE}", StringComparison.Ordinal) || Layer.Contains("{PROJECT}", StringComparison.Ordinal)
1201     Перебор — foreach (ConfigLayerExpansion Expansion in ConfigLayerExpansions)
1204       Объявляет — string? ExpandedPath = PerformExpansionReplacements(Expansion, LayerPath);
1207       Если ExpandedPath == null
1209         Переходит к следующей итерации — continue;
1213       Если bHasPlatformTag
1215         Объявляет — DataDrivenPlatformInfo.ConfigDataDrivenPlatformInfo? Info = DataDrivenPlatformInfo.GetDataDrivenInfoForPlatform(PlatformName);
1216         Если Info != null && Info.IniParentChain != null
1219           Перебор — foreach (string ParentPlatform in Info.IniParentChain)
1225             Передаёт управление итератору — yield return new FileReference(PerformFinalExpansions(ExpandedPath, ParentPlatform, ProjectDir));
1229         Передаёт управление итератору — yield return new FileReference(PerformFinalExpansions(ExpandedPath, PlatformName, ProjectDir));
1232       Иначе
1233         Передаёт управление итератору — yield return new FileReference(PerformFinalExpansions(ExpandedPath, "", ProjectDir));
1238   Иначе
1239     Передаёт управление итератору — yield return new FileReference(LayerPath);
1243 Перебор — foreach (DirectoryReference PluginDir in PluginDirs)
1245   Передаёт управление итератору — yield return FileReference.Combine(PluginDir, "Config", $"{Type}.ini");
1246   Передаёт управление итератору — yield return FileReference.Combine(PluginDir, "Config", PlatformName, $"{PlatformName}{Type}.ini");
1248 Перебор — foreach (DirectoryReference PluginDir in PluginPlatformExtDirs)
1250   Передаёт управление итератору — yield return FileReference.Combine(PluginDir, "Config", $"{PlatformName}{Type}.ini");
1254 Перебор — foreach (FileReference GeneratedConfigFile in EnumerateGeneratedConfigFileLocations(Type, ProjectDir, Platform))
1256   Передаёт управление итератору — yield return GeneratedConfigFile;
```

<a id="sym-19743"></a>

## EnumerateGeneratedConfigFileLocations

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1263 · method

```
EnumerateGeneratedConfigFileLocations(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform)
```

AST · строки 1263–1281

```
1265 Объявляет — string BaseIniName = Enum.GetName(typeof(ConfigHierarchyType), Type)!;
1266 Объявляет — string PlatformName = GetIniPlatformName(Platform);
1269 Если Type == ConfigHierarchyType.EditorSettings
1271   Передаёт управление итератору — yield return FileReference.Combine(GetGameAgnosticSavedDir(), "Config", PlatformName + "Editor", BaseIniName + ".ini");
1273 Иначе
1273   Если Type == ConfigHierarchyType.EditorPerProjectUserSettings
1275     Передаёт управление итератору — yield return FileReference.Combine(GetGeneratedConfigDir(ProjectDir), PlatformName + "Editor", BaseIniName + ".ini");
1278   Иначе
1279     Передаёт управление итератору — yield return FileReference.Combine(GetGeneratedConfigDir(ProjectDir), PlatformName, BaseIniName + ".ini");
```

<a id="sym-19744"></a>

## GetGameAgnosticSavedDir

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1303 · method

```
GetGameAgnosticSavedDir()
```

AST · строки 1303–1314

```
1305 Если Unreal.IsEngineInstalled()
1307   Объявляет — DirectoryReference? UserSettingDir = Unreal.UserSettingDirectory;
1308   Если UserSettingDir != null
1310     Возвращает DirectoryReference.Combine(UserSettingDir, "UnrealEngine", String.Format("{0}.{1}", ReadOnlyBuildVersion.Current.MajorVersion, ReadOnlyBuildVersion.Current.MinorVersion), "Saved")
1313 Возвращает DirectoryReference.Combine(Unreal.EngineDirectory, "Saved")
```

<a id="sym-19745"></a>

## GetIniPlatformName

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1319 · method

```
GetIniPlatformName(UnrealTargetPlatform TargetPlatform)
```

AST · строки 1319–1329

```
1321 Если TargetPlatform == UnrealTargetPlatform.Win64
1323   Возвращает "Windows"
1326 Иначе
1327   Возвращает TargetPlatform.ToString()
```

<a id="sym-19746"></a>

## GetStructEntryForSetting

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1342 · method

```
GetStructEntryForSetting(string Section, string Setting, string Property)
```

AST · строки 1342–1350

```
1344 Объявляет — string ConfigEntry;
1345 Если GetString(Section, Setting, out ConfigEntry)
1347   Возвращает GetStructEntry(ConfigEntry, Property, false)
1349 Возвращает null
```

<a id="sym-19747"></a>

## GetStructEntry

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1360 · method

```
GetStructEntry(string Input, string Property, bool bIsArrayProperty)
```

AST · строки 1360–1390

```
1362 Объявляет — string PrimaryRegex;
1363 Объявляет — string? AltRegex = null;
1364 Если bIsArrayProperty
1366   Записывает в PrimaryRegex значение String.Format("{0}\\s*=\\s*\\((.*?)\\)", Property)
1369 Иначе
1371   Записывает в PrimaryRegex значение String.Format("{0}\\s*=\\s*\"((.*?)[^\\\\])\"", Property)
1373   Записывает в AltRegex значение String.Format("{0}\\s*=\\s*(.*?)[\\s,\\)]", Property)
1377 Объявляет — Match Result = Regex.Match(Input, PrimaryRegex);
1378 Если !Result.Success && AltRegex != null
1380   Записывает в Result значение Regex.Match(Input, AltRegex)
1384 Если Result.Success
1386   Возвращает Result.Groups[1].Value.ToString()
1389 Возвращает null
```

<a id="sym-19748"></a>

## GetMapValueForSetting

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1401 · method

```
GetMapValueForSetting(string Section, string Setting, string Key)
```

AST · строки 1401–1409

```
1403 Объявляет — string ConfigEntry;
1404 Если GetString(Section, Setting, out ConfigEntry)
1406   Возвращает GetMapValue(ConfigEntry, Key)
1408 Возвращает null
```

<a id="sym-19749"></a>

## GetMapValue

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1418 · method

```
GetMapValue(string Input, string Key)
```

AST · строки 1418–1438

```
1421 Объявляет — string PrimaryRegex = String.Format("{0}\"?\\s*,\\s*\"((.*?)[^\\\\])\"", Key);
1422 Объявляет — string AltRegex = String.Format("{0}\"?\\s*,\\s*(.*?)[\\s,\\)]", Key);
1425 Объявляет — Match Result = Regex.Match(Input, PrimaryRegex);
1426 Если !Result.Success && AltRegex != null
1428   Записывает в Result значение Regex.Match(Input, AltRegex)
1432 Если Result.Success
1434   Возвращает Result.Groups[1].Value.ToString()
1437 Возвращает null
```

<a id="sym-19750"></a>

## GetStructKeyValuePairsForSetting

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1446 · method

```
GetStructKeyValuePairsForSetting(string Section, string Setting)
```

AST · строки 1446–1454

```
1448 Объявляет — string ConfigEntry;
1449 Если GetString(Section, Setting, out ConfigEntry)
1451   Возвращает GetStructKeyValuePairs(ConfigEntry)
1453 Возвращает null
```

<a id="sym-19751"></a>

## GetStructKeyValuePairs

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigHierarchy.cs, строка 1462 · method

```
GetStructKeyValuePairs(string Input)
```

AST · строки 1462–1545

```
1465 Если !Input.StartsWith("(", StringComparison.Ordinal) || !Input.EndsWith(")", StringComparison.Ordinal)
1467   Возвращает new Dictionary<string, string>()
1470 Записывает в Input значение Input.Substring(1, Input.Length - 2)
1472 Объявляет — List<string> Props = new List<string>();
1474 Объявляет — int TokenStart = 0;
1475 Объявляет — int StrLen = Input.Length;
1476 Цикл с условием — while (TokenStart < StrLen)
1479   Объявляет — int NextComma = Input.IndexOf(',', TokenStart);
1480   Объявляет — int NextQuote = Input.IndexOf('\"', TokenStart);
1482   Если NextComma != -1 && NextComma < NextQuote
1484     Вызывает Props.Add(Input.Substring(TokenStart, NextComma - TokenStart))
1485     Записывает в TokenStart значение NextComma + 1
1488   Иначе
1488     Если NextComma != -1 && NextQuote == -1
1490       Вызывает Props.Add(Input.Substring(TokenStart, NextComma - TokenStart))
1491       Записывает в TokenStart значение NextComma + 1
1494     Иначе
1494       Если NextComma == -1 && NextQuote == -1
1496         Вызывает Props.Add(Input.Substring(TokenStart))
1497         Выходит из ближайшего цикла или switch — break;
1501       Иначе
1502         Записывает в NextQuote значение Input.IndexOf('\"', NextQuote + 1)
1504         Если NextQuote + 1 == StrLen
1507           Вызывает Props.Add(Input.Substring(TokenStart))
1508           Выходит из ближайшего цикла или switch — break;
1511         Если Input[NextQuote + 1] != ','
1513           Выходит из ближайшего цикла или switch — break;
1516         Вызывает Props.Add(Input.Substring(TokenStart, (NextQuote - TokenStart) + 1))
1518         Записывает в TokenStart значение NextQuote + 2
1523 Объявляет — Dictionary<string, string> KeyValues = new Dictionary<string, string>();
1524 Перебор — foreach (string AProp in Props)
1526   Объявляет — string Prop = AProp.Trim(" \t".ToCharArray());
1528   Объявляет — int Equals = Prop.IndexOf('=', StringComparison.Ordinal);
1530   Если Equals == -1
1532     Переходит к следующей итерации — continue;
1535   Объявляет — string Key = Prop.Substring(0, Equals);
1536   Объявляет — string Value = Prop.Substring(Equals + 1);
1538   Записывает в Value значение Value.Trim(" \"".ToCharArray())
1539   Записывает в Key значение Key.Trim(" ".ToCharArray())
1540   Вызывает KeyValues.Add(Key, Value)
1544 Возвращает KeyValues
```

<a id="sym-19752"></a>

## TryParseTyped

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueParser.cs, строка 26 · method

```
TryParseTyped(Type T, string Line, [NotNullWhen(true)] out object? Result)
```

AST · строки 26–254

```
28 Защищённый блок — try
30   Если T == typeof(string)
32     Записывает в Result значение Line
33     Возвращает true
35   Иначе
35     Если T.IsPrimitive
37       Если T == typeof(bool) && TryParse(Line, out bool BoolValue)
39         Записывает в Result значение BoolValue
40         Возвращает true
42       Иначе
42         Если T == typeof(int) && TryParse(Line, out int IntValue)
44           Записывает в Result значение IntValue
45           Возвращает true
47         Иначе
47           Если T == typeof(float) && TryParse(Line, out float FloatValue)
49             Записывает в Result значение FloatValue
50             Возвращает true
52           Иначе
52             Если T == typeof(double) && TryParse(Line, out double DoubleValue)
54               Записывает в Result значение DoubleValue
55               Возвращает true
58       Выбрасывает исключение — throw new Exception($"Cannot parse \"{Line}\" for primitive type {T}");
60     Иначе
60       Если T.IsEnum
62         Если Enum.TryParse(T, Line, out Result) && Result != null
64           Возвращает true
67         Выбрасывает исключение — throw new Exception($"Cannot parse \"{Line}\" for enum {T}");
69       Иначе
69         Если T.IsArray
71           Если TryParse(Line, out string[]? ArrayValues)
74             Объявляет — Type ItemType = T.GetElementType()!;
75             Если ItemType == typeof(string)
77               Записывает в Result значение ArrayValues
78               Возвращает true
82             Объявляет — Array ResultArray = Array.CreateInstance(ItemType, ArrayValues.Length);
83             Цикл — for (int i = 0; i < ArrayValues.Length; i++)
85               Если TryParseTyped(ItemType, ArrayValues[i], out object? ItemValue)
87                 Вызывает ResultArray.SetValue(ItemValue, i)
90               Иначе
91                 Записывает в Result значение null
92                 Возвращает false
95             Записывает в Result значение ResultArray
96             Возвращает true
99         Иначе
99           Если T == typeof(Guid)
101             Если TryParse(Line, out Guid GuidValue)
103               Записывает в Result значение GuidValue
104               Возвращает true
107             Выбрасывает исключение — throw new Exception($"Cannot parse Guid from {Line}");
109           Иначе
109             Если T.IsGenericType
111               Если T.GetGenericTypeDefinition() == typeof(Dictionary<,>) && TryParseAsMap(Line, out Dictionary<string, string>? DictValues)
114                 Объявляет — Type KeyType = T.GetGenericArguments()[0];
115                 Объявляет — Type ValType = T.GetGenericArguments()[1];
116                 Если KeyType == typeof(string) && ValType == typeof(string)
118                   Записывает в Result значение DictValues
119                   Возвращает true
123                 Объявляет — IDictionary ResultDict = (IDictionary)Activator.CreateInstance(T)!;
124                 Перебор — foreach (KeyValuePair<string, string> DictValue in DictValues)
126                   Если TryParseTyped(KeyType, DictValue.Key, out object? Key) && Key != null && TryParseTyped(ValType, DictValue.Value, out object? Value) && Value != null
129                     Вызывает ResultDict.Add(Key, Value)
132                   Иначе
133                     Записывает в Result значение null
134                     Возвращает false
138                 Записывает в Result значение ResultDict
139                 Возвращает true
141               Иначе
141                 Если T.GetGenericTypeDefinition() == typeof(List<>) && TryParse(Line, out string[]? ListValues)
144                   Объявляет — Type ItemType = T.GetGenericArguments()[0];
145                   Если ItemType == typeof(string)
147                     Записывает в Result значение ListValues.ToList()
148                     Возвращает true
152                   Объявляет — IList ResultList = (IList)Activator.CreateInstance(T)!;
153                   Перебор — foreach (string Value in ListValues)
155                     Если TryParseTyped(ItemType, Value, out object? ItemValue)
157                       Вызывает ResultList.Add(ItemValue)
160                     Иначе
161                       Записывает в Result значение null
162                       Возвращает false
165                   Записывает в Result значение ResultList
166                   Возвращает true
169               Выбрасывает исключение — throw new Exception($"Cannot parse \"{Line}\" for generic type {T}");
173   Если !TryParse(Line, out Dictionary<string, string>? Properties)
175     Записывает в Properties значение null
179   Если T == typeof(FileReference)
181     Если Properties != null && Properties.ContainsKey("FilePath")
183       Записывает в Result значение FileReference.Combine(Unreal.EngineDirectory, "Binaries", BuildHostPlatform.Current.Platform.ToString(), Properties["FilePath"])
184       Возвращает true
186     Иначе
186       Если Properties == null
188         Записывает в Result значение new FileReference(Line)
189         Возвращает true
192       Иначе
193         Выбрасывает исключение — throw new Exception($"Cannot parse FileReference from {Line}");
196   Иначе
196     Если T == typeof(DirectoryReference)
198       Если Properties != null && Properties.ContainsKey("Path")
200         Записывает в Result значение DirectoryReference.Combine(Unreal.EngineDirectory, "Binaries", BuildHostPlatform.Current.Platform.ToString(), Properties["Path"])
201         Возвращает true
203       Иначе
203         Если Properties == null
205           Записывает в Result значение new DirectoryReference(Line)
206           Возвращает true
209         Иначе
210           Выбрасывает исключение — throw new Exception($"Cannot parse DirectoryReference from {Line}");
215   Если Properties == null
217     Записывает в Result значение null
218     Возвращает false
222   Записывает в Result значение Activator.CreateInstance(T)
223   Если Result == null
225     Возвращает false
227   Объявляет — const System.Reflection.FieldAttributes IgnoreFlags = System.Reflection.FieldAttributes.Static | System.Reflection.FieldAttributes.InitOnly;
228   Перебор — foreach (System.Reflection.FieldInfo Field in T.GetFields().Where(X => !X.Attributes.HasFlag(IgnoreFlags)))
230     Если Properties.ContainsKey(Field.Name)
232       Если TryParseTyped(Field.FieldType, Properties[Field.Name], out object? FieldValue)
234         Вызывает Field.SetValue(Result, FieldValue)
235         Переходит к следующей итерации — continue;
238       Иначе
239         Записывает в Result значение null
240         Возвращает false
246   Возвращает true
248   Обработчик исключения — catch (Exception)
251     Записывает в Result значение null
252     Возвращает false
```

<a id="sym-19753"></a>

## ConfigDependencyKey

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 50 · method

```
ConfigDependencyKey(ConfigHierarchyType Type, DirectoryReference? ProjectDir, UnrealTargetPlatform Platform, string SectionName, string KeyName)
```

Границы Ctags · строки 50–57

```
52 Записывает в this.Type значение Type
53 Записывает в this.ProjectDir значение ProjectDir
54 Записывает в this.Platform значение Platform
55 Записывает в this.SectionName значение SectionName
56 Записывает в this.KeyName значение KeyName
```

<a id="sym-19754"></a>

## ConfigDependencyKey

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 63 · method

```
ConfigDependencyKey(BinaryArchiveReader Reader)
```

Границы Ctags · строки 63–70

```
65 Записывает в Type значение (ConfigHierarchyType)Reader.ReadInt()
66 Записывает в ProjectDir значение Reader.ReadDirectoryReference()
67 Записывает в Platform значение Reader.ReadUnrealTargetPlatform()
68 Записывает в SectionName значение Reader.ReadString()!
69 Записывает в KeyName значение Reader.ReadString()!
```

<a id="sym-19755"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 76 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 76–83

```
78 Вызывает Writer.WriteInt((int)Type)
79 Вызывает Writer.WriteDirectoryReference(ProjectDir)
80 Вызывает Writer.WriteUnrealTargetPlatform(Platform)
81 Вызывает Writer.WriteString(SectionName)
82 Вызывает Writer.WriteString(KeyName)
```

<a id="sym-19756"></a>

## GetHashCode

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 109 · method

```
GetHashCode()
```

AST · строки 109–118

```
111 Объявляет — int Hash = 17;
112 Записывает в Hash значение (Hash * 31) + Type.GetHashCode()
113 Записывает в Hash значение (Hash * 31) + ((ProjectDir == null) ? 0 : ProjectDir.GetHashCode())
114 Записывает в Hash значение (Hash * 31) + Platform.GetHashCode()
115 Записывает в Hash значение (Hash * 31) + SectionName.GetHashCode(StringComparison.Ordinal)
116 Записывает в Hash значение (Hash * 31) + KeyName.GetHashCode(StringComparison.Ordinal)
117 Возвращает Hash
```

<a id="sym-19757"></a>

## ConfigValueTracker

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 134 · method

```
ConfigValueTracker(IReadOnlyDictionary<ConfigDependencyKey, IReadOnlyList<string>?> ConfigValues)
```

Границы Ctags · строки 134–137

```
136 Записывает в Dependencies значение new Dictionary<ConfigDependencyKey, IReadOnlyList<string>?>(ConfigValues)
```

<a id="sym-19758"></a>

## ConfigValueTracker

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 143 · method

```
ConfigValueTracker(BinaryArchiveReader Reader)
```

Границы Ctags · строки 143–146

```
145 Записывает в Dependencies значение Reader.ReadDictionary(() => new ConfigDependencyKey(Reader), () => (IReadOnlyList<string>?)Reader.ReadList(() => Reader.ReadString()))!
```

<a id="sym-19759"></a>

## Write

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 152 · method

```
Write(BinaryArchiveWriter Writer)
```

AST · строки 152–155

```
154 Вызывает Writer.WriteDictionary(Dependencies, Key => Key.Write(Writer), Value => Writer.WriteList(Value, x => Writer.WriteString(x)))
```

<a id="sym-19760"></a>

## IsValid

Source/Programs/UnrealBuildTool/Configuration/Ini/ConfigValueTracker.cs, строка 161 · method

```
IsValid()
```

AST · строки 161–189

```
163 Перебор — foreach (KeyValuePair<ConfigDependencyKey, IReadOnlyList<string>?> Pair in Dependencies)
166   Объявляет — ConfigHierarchy Hierarchy = ConfigCache.ReadHierarchy(Pair.Key.Type, Pair.Key.ProjectDir, Pair.Key.Platform);
169   Объявляет — IReadOnlyList<string>? NewValues;
170   Вызывает Hierarchy.TryGetValues(Pair.Key.SectionName, Pair.Key.KeyName, out NewValues)
173   Если Pair.Value == null
175     Если NewValues != null
177       Возвращает false
181   Иначе
182     Если NewValues == null || !Enumerable.SequenceEqual(Pair.Value, NewValues, StringComparer.Ordinal)
184       Возвращает false
188 Возвращает true
```

<a id="sym-19761"></a>

## GetBuildSettings

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 14 · method

```
GetBuildSettings()
```

Комментарий исходника

```
<summary>
Obtains the <see cref="BuildSettingsVersion"/> associated with the provided context provider.
</summary>
<returns>The <see cref="BuildSettingsVersion"/>.</returns>
```

<a id="sym-19762"></a>

## GetBuildSettings

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 23 · method

```
GetBuildSettings()
```

AST · строки 23–26

```
25 Возвращает BuildSettingsVersion.V5
```

<a id="sym-19763"></a>

## operator ModuleRulesBuildSettingsProvider

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 35 · method

```
operator ModuleRulesBuildSettingsProvider(ModuleRules moduleRules)
```

Границы Ctags · строки 35–38

```
37 Возвращает new ModuleRulesBuildSettingsProvider(moduleRules)
```

<a id="sym-19764"></a>

## ModuleRulesBuildSettingsProvider

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 40 · method

```
ModuleRulesBuildSettingsProvider(ModuleRules moduleRules)
```

Границы Ctags · строки 40–43

```
42 Записывает в _moduleRules значение moduleRules
```

<a id="sym-19765"></a>

## GetBuildSettings

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 45 · method

```
GetBuildSettings()
```

AST · строки 45–48

```
47 Возвращает _moduleRules != null ? _moduleRules.DefaultBuildSettings : (default)
```

<a id="sym-19766"></a>

## operator TargetRulesBuildSettingsProvider

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 55 · method

```
operator TargetRulesBuildSettingsProvider(TargetRules targetRules)
```

Границы Ctags · строки 55–58

```
57 Возвращает new TargetRulesBuildSettingsProvider(targetRules)
```

<a id="sym-19767"></a>

## TargetRulesBuildSettingsProvider

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 60 · method

```
TargetRulesBuildSettingsProvider(TargetRules targetRules)
```

Границы Ctags · строки 60–63

```
62 Записывает в _targetRules значение targetRules
```

<a id="sym-19768"></a>

## GetBuildSettings

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 65 · method

```
GetBuildSettings()
```

AST · строки 65–68

```
67 Возвращает _targetRules.DefaultBuildSettings
```

<a id="sym-19769"></a>

## BuildSystemContext

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 75 · method

```
BuildSystemContext(IBuildContextProvider context, TargetRules? targetRules = null, ModuleRules? moduleRules = null)
```

Границы Ctags · строки 75–80

```
77 Записывает в _targetRulesPrivate значение targetRules
78 Записывает в _moduleRulesPrivate значение moduleRules
79 Записывает в _buildContext значение context
```

<a id="sym-19770"></a>

## GetReadOnlyTargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/BuildSystemContext.cs, строка 86 · method

```
GetReadOnlyTargetRules()
```

AST · строки 86–89

```
88 Возвращает _targetRulesPrivate != null ? new ReadOnlyTargetRules(_targetRulesPrivate) : _moduleRulesPrivate?.Target
```

<a id="sym-19771"></a>

## ApplyWarning

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 23 · method

```
ApplyWarning(this ref WarningLevel inSourceWarningLevel, WarningLevel? appliedWarningLevel, bool overwriteSourceValue = true)
```

AST · строки 23–26

```
25 Записывает в inSourceWarningLevel значение GetAppliedWarningLevel(inSourceWarningLevel, appliedWarningLevel, overwriteSourceValue)
```

<a id="sym-19772"></a>

## GetAppliedWarningLevel

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 36 · method

```
GetAppliedWarningLevel(WarningLevel sourceWarningLevel, WarningLevel? appliedWarningLevel, bool overwriteSourceValue)
```

AST · строки 36–44

```
38 Если (appliedWarningLevel.HasValue && appliedWarningLevel.Value != WarningLevel.Default) && (overwriteSourceValue || (!overwriteSourceValue && sourceWarningLevel == WarningLevel.Default))
40   Записывает в sourceWarningLevel значение appliedWarningLevel.Value
43 Возвращает sourceWarningLevel
```

<a id="sym-19773"></a>

## CppCompileWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1422 · method

```
CppCompileWarnings(TargetRules targetRulesContextObject, ILogger? logger)
```

Границы Ctags · строки 1422–1427

```
1424 Записывает в BuildContextProvider значение new BuildSystemContext(new TargetRulesBuildSettingsProvider(targetRulesContextObject), targetRulesContextObject, null)
1425 Записывает в ParentCppCompileWarnings значение null
1426 Записывает в _logger значение logger
```

<a id="sym-19774"></a>

## CppCompileWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1435 · method

```
CppCompileWarnings(ModuleRules moduleRulesContextObject, ILogger? logger)
```

Границы Ctags · строки 1435–1440

```
1437 Записывает в BuildContextProvider значение new BuildSystemContext(new ModuleRulesBuildSettingsProvider(moduleRulesContextObject), null, moduleRulesContextObject)
1438 Записывает в ParentCppCompileWarnings значение moduleRulesContextObject.Target.CppCompileWarningSettings
1439 Записывает в _logger значение logger
```

<a id="sym-19775"></a>

## CppCompileWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1448 · method

```
CppCompileWarnings(IBuildContextProvider contextObject, ILogger? logger, ReadOnlyCppCompileWarnings? parentCompilerWarnings = null)
```

Границы Ctags · строки 1448–1453

```
1450 Записывает в BuildContextProvider значение new BuildSystemContext(contextObject)
1451 Записывает в ParentCppCompileWarnings значение parentCompilerWarnings
1452 Записывает в _logger значение logger
```

<a id="sym-19776"></a>

## CppCompileWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1458 · method

```
CppCompileWarnings()
```

Границы Ctags · строки 1458–1462

```
1460 Записывает в BuildContextProvider значение new BuildSystemContext(new DefaultBuildContextProvider())
1461 Вызывает ApplyDefaults()
```

<a id="sym-19777"></a>

## CreateShallowCopy

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1469 · method

```
CreateShallowCopy(CppCompileWarnings other)
```

AST · строки 1469–1472

```
1471 Возвращает (CppCompileWarnings)other.MemberwiseClone()
```

<a id="sym-19778"></a>

## AddParent

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1482 · method

```
AddParent(CppCompileWarnings newParentCppCompilerWarnings)
```

AST · строки 1482–1494

```
1484 Если ParentCppCompileWarnings == null
1486   Записывает в ParentCppCompileWarnings значение new ReadOnlyCppCompileWarnings(newParentCppCompilerWarnings)
1487   Завершает вызов без значения
1490 Вызывает _logger?.LogTrace("Promoting existing parent CppCompileWarnings, and inserting new immediate parent.")
1491 Записывает в newParentCppCompilerWarnings.ParentCppCompileWarnings значение ParentCppCompileWarnings
1493 Записывает в ParentCppCompileWarnings значение new ReadOnlyCppCompileWarnings(newParentCppCompilerWarnings)
```

<a id="sym-19779"></a>

## RemoveParent

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1499 · method

```
RemoveParent()
```

AST · строки 1499–1509

```
1501 Если ParentCppCompileWarnings == null
1503   Завершает вызов без значения
1506 Вызывает _logger?.LogTrace("Removing parent CppCompileWarnings.")
1507 Объявляет — ReadOnlyCppCompileWarnings? ancestor = ParentCppCompileWarnings.ParentCppCompileWarnings;
1508 Записывает в ParentCppCompileWarnings значение ancestor
```

<a id="sym-19780"></a>

## GenerateWarningCommandLineArgs

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1526 · method

```
GenerateWarningCommandLineArgs(CppCompileEnvironment compileEnvironment, System.Type toolChainType, VersionNumber? toolChainVersion = null, StaticAnalyzer analyzer = StaticAnalyzer.None)
```

AST · строки 1526–1581

```
1528 Если !typeof(UEToolChain).IsAssignableFrom(toolChainType)
1530   Вызывает _logger?.LogWarning("Requested command line arguments of a toolchain type ({TypeName}) that is not a part of the UEToolChain hierarchy.", toolChainType.Name)
1532   Возвращает []
1535 Объявляет — CompilerWarningsToolChainContext toolChainContext = new CompilerWarningsToolChainContext(compileEnvironment, BuildContextProvider, toolChainType, toolChainVersion, analyzer);
1536 Объявляет — List<string> warningArguments = [];
1537 Объявляет — List<ValueTuple<ApplyWarningsAttribute, WarningLevel>> warningAttributesBuffer = [];
1539 Перебор — foreach ((MemberInfo mi, List<ApplyWarningsAttribute> miAttr) in s_membersWithApplyWarningsAttribute.Value)
1541   Объявляет — ApplyWarningsAttribute? applyWarningsAttribute = null;
1543   Объявляет — bool isFirst = true;
1546   Перебор — foreach (ApplyWarningsAttribute? attr in miAttr)
1548     Если !attr.CanApplyToContext(toolChainContext)
1550       Переходит к следующей итерации — continue;
1553     Если isFirst
1555       Записывает в applyWarningsAttribute значение attr
1556       Записывает в isFirst значение false
1559     Иначе
1560       Записывает в applyWarningsAttribute значение null
1561       Вызывает _logger?.LogWarning("Ambiguous ApplyWarningsAttributes on the property ({PropertyName}), for the provided tool-chain ({ToolChainName}). Skipping this property.", mi.Name, toolChainContext._toolChainType.Name)
1562       Выходит из ближайшего цикла или switch — break;
1566   Если applyWarningsAttribute != null
1568     Объявляет — WarningLevel instanceWarningLevel = GetCurrentWarningLevel(mi, this);
1569     Вызывает warningAttributesBuffer.Add(new ValueTuple<ApplyWarningsAttribute, WarningLevel>(applyWarningsAttribute, instanceWarningLevel))
1573 Вызывает warningAttributesBuffer.SortBy(x => x.Item1.Position)
1575 Перебор — foreach (ValueTuple<ApplyWarningsAttribute, WarningLevel> activeAttribute in warningAttributesBuffer)
1577   Вызывает activeAttribute.Item1.ApplyWarningsToArguments(activeAttribute.Item2, toolChainContext, warningArguments)
1580 Возвращает warningArguments
```

<a id="sym-19781"></a>

## ApplyTargetDefaults

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1593 · method

```
ApplyTargetDefaults(CppCompileWarnings cppCompileWarnings, bool overwriteSourceValue = false)
```

AST · строки 1593–1609

```
1595 Вызывает cppCompileWarnings._logger?.LogTrace("Applying default C++ Compiler warnings for the Target({TargetName}) context.", cppCompileWarnings.BuildContextProvider?._targetRulesPrivate?.Name)
1597 Перебор — foreach ((MemberInfo mi, List<WarningLevelDefaultAttribute> miAttr) in s_membersWithWarningLevelDefaultAttribute.Value)
1599   Объявляет — WarningLevel defaultWarningLevel = WarningLevel.Default;
1600   Записывает в defaultWarningLevel значение CoalesceDefaultWarningFromMemberInfo(mi, miAttr, InitializationContext.Target, defaultWarningLevel, cppCompileWarnings.BuildContextProvider, cppCompileWarnings._logger)
1603   Объявляет — WarningLevel currentWarningLevel = GetCurrentWarningLevel(mi, cppCompileWarnings);
1605   Записывает в currentWarningLevel значение WarningLevelExtensions.GetAppliedWarningLevel(currentWarningLevel, defaultWarningLevel, overwriteSourceValue)
1607   Вызывает SetWarningLevel(mi, cppCompileWarnings, currentWarningLevel)
```

<a id="sym-19782"></a>

## CoalesceDefaultWarningFromMemberInfo

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1611 · method

```
CoalesceDefaultWarningFromMemberInfo(MemberInfo mi, List<WarningLevelDefaultAttribute> miAttr, InitializationContext defaultWarningContext, WarningLevel defaultWarningLevel, BuildSystemContext? buildSystemContext, ILogger? logger)
```

AST · строки 1611–1656

```
1614 Объявляет — Dictionary<Type, List<WarningLevelDefaultAttribute>> groupedAttributes = s_groupedAttributes[(int)defaultWarningContext].GetOrAdd(mi, new Lazy<Dictionary<Type, List<WarningLevelDefaultAttribute>>>(() => { IList<WarningLevelDefaultAttribute> attributes = [.. miAttr.Where(prop => prop.Context == InitializationContext.Any || prop.Context == defaultWarningContext)]; Type fallbackType = typeof(BasicWarningLevelDefaultAttribute); return attributes .GroupBy(attr => attr.GetType()) .OrderBy(g => g.Key == fallbackType ? 1 : 0) .ToDictionary(g => g.Key, g => g.ToList()); })).Value;
1624 Объявляет — IReadOnlyDictionary<string, IWarningLevelResolver> resolvers = WarningLevelResolverRegistry.Resolvers;
1626 Перебор — foreach (KeyValuePair<Type, List<WarningLevelDefaultAttribute>> item in groupedAttributes)
1628   Если resolvers.ContainsKey(item.Key.Name)
1630     Объявляет — WarningLevel resolvedWarning = resolvers[item.Key.Name].ResolveWarningLevelDefault(item.Value, buildSystemContext);
1632     Записывает в defaultWarningLevel значение resolvedWarning
1634   Иначе
1634     Если item.Value.Count == 1
1636       Вызывает logger?.LogInformation("Was unable to find a {Resolver} for the attribute type: {AttributeTypeName}. Falling back to basic retrieval as there's only one attribute.", nameof(IWarningLevelResolver), item.Key.Name)
1638       Объявляет — WarningLevel resolvedWarning = item.Value[0].GetDefaultLevel(buildSystemContext);
1640       Записывает в defaultWarningLevel значение resolvedWarning
1643     Иначе
1644       Вызывает logger?.LogError("Was unable to find a {Resolver} for the attribute type: {AttributeTypeName}, and there was multiple attributes of the same type.", nameof(IWarningLevelResolver), item.Key.Name)
1647   Если defaultWarningLevel != WarningLevel.Default
1651     Выходит из ближайшего цикла или switch — break;
1655 Возвращает defaultWarningLevel
```

<a id="sym-19783"></a>

## ApplyDefaults

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1684 · method

```
ApplyDefaults()
```

AST · строки 1684–1695

```
1686 Вызывает _logger?.LogTrace("Applying default C++ Compiler warnings for the default construction context.")
1688 Перебор — foreach ((MemberInfo mi, List<WarningLevelDefaultAttribute> miAttr) in s_membersWithWarningLevelDefaultAttribute.Value)
1690   Объявляет — WarningLevel defaultWarningLevel = WarningLevel.Default;
1691   Записывает в defaultWarningLevel значение CoalesceDefaultWarningFromMemberInfo(mi, miAttr, InitializationContext.Constructor, defaultWarningLevel, BuildContextProvider, _logger)
1693   Вызывает SetWarningLevel(mi, this, defaultWarningLevel)
```

<a id="sym-19784"></a>

## SetWarningLevel

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1729 · method

```
SetWarningLevel(MemberInfo member, object instance, WarningLevel value)
```

AST · строки 1729–1740

```
1731 Выбор ветви — switch (member)
1732   Операция — { case PropertyInfo pi: pi.SetValue(instance, value); break; case FieldInfo fi: fi.SetValue(instance, value); break; }
```

<a id="sym-19785"></a>

## GetCurrentWarningLevel

Source/Programs/UnrealBuildTool/Configuration/Rules/CppCompileWarnings.cs, строка 1742 · method

```
GetCurrentWarningLevel(MemberInfo member, object instance)
```

AST · строки 1742–1752

```
1744 Объявляет — object? rawValue = member switch { PropertyInfo pi => pi.GetValue(instance), FieldInfo fi => fi.GetValue(instance), _ => null };
1751 Возвращает rawValue != null ? (WarningLevel)rawValue : WarningLevel.Default
```

<a id="sym-19786"></a>

## ExternalModuleMetadata

Source/Programs/UnrealBuildTool/Configuration/Rules/ExternalModuleMetadata.cs, строка 20 · method

```
ExternalModuleMetadata( Uri Uri, string Version, string TpsFilePath )
```

Границы Ctags · строки 20–35

```
29 Объявляет — public const string TpsMissing = "<missing>";
34 Объявляет — public const string TpsNotRequired = "<notrequired>";
```

<a id="sym-19787"></a>

## ProcessedExternalModuleMetadata

Source/Programs/UnrealBuildTool/Configuration/Rules/ExternalModuleMetadata.cs, строка 37 · method

```
ProcessedExternalModuleMetadata( Uri Uri, string Version, FileReference TpsFilePath )
```

Явное объявление · строки 37–37

```
37 Первичный конструктор типа ProcessedExternalModuleMetadata. При создании экземпляра передаются параметры ( Uri Uri, string Version, FileReference TpsFilePath ). Вид объявления — record_declaration.
```

<a id="sym-19788"></a>

## RuntimeDependency

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 339 · method

```
RuntimeDependency(string path, StagedFileType type = StagedFileType.NonUFS)
```

Границы Ctags · строки 339–343

```
341 Записывает в Path значение path
342 Записывает в Type значение type
```

<a id="sym-19789"></a>

## RuntimeDependency

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 352 · method

```
RuntimeDependency(string path, string? sourcePath, StagedFileType type)
```

Границы Ctags · строки 352–357

```
354 Записывает в Path значение path
355 Записывает в SourcePath значение sourcePath
356 Записывает в Type значение type
```

<a id="sym-19790"></a>

## RuntimeDependencyList

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 379 · method

```
RuntimeDependencyList()
```

Границы Ctags · строки 379–381

```
380 Пустое тело функции.
```

<a id="sym-19791"></a>

## Add

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 387 · method

```
Add(string inPath)
```

AST · строки 387–390

```
389 Вызывает _inner.Add(new RuntimeDependency(inPath))
```

<a id="sym-19792"></a>

## Add

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 397 · method

```
Add(string inPath, StagedFileType inType)
```

AST · строки 397–400

```
399 Вызывает _inner.Add(new RuntimeDependency(inPath, inType))
```

<a id="sym-19793"></a>

## Add

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 408 · method

```
Add(string inPath, string inSourcePath, StagedFileType inType = StagedFileType.NonUFS)
```

AST · строки 408–411

```
410 Вызывает _inner.Add(new RuntimeDependency(inPath, inSourcePath, inType))
```

<a id="sym-19794"></a>

## ReceiptPropertyList

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 433 · method

```
ReceiptPropertyList()
```

Границы Ctags · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-19795"></a>

## Add

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 442 · method

```
Add(string name, string value)
```

AST · строки 442–445

```
444 Вызывает _inner.Add(new ReceiptProperty(name, value))
```

<a id="sym-19796"></a>

## RemoveAll

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 452 · method

```
RemoveAll(Predicate<ReceiptProperty> match)
```

AST · строки 452–455

```
454 Возвращает _inner.RemoveAll(match)
```

<a id="sym-19797"></a>

## Framework

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 513 · method

```
Framework(string name, string path, string? copyBundledAssets = null, bool bCopyFramework = false)
```

Границы Ctags · строки 513–516

```
515 Пустое тело функции.
```

<a id="sym-19798"></a>

## Framework

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 525 · method

```
Framework(string name, string path, FrameworkMode mode, string? copyBundledAssets = null)
```

Границы Ctags · строки 525–531

```
527 Записывает в Name значение name
528 Записывает в Path значение path
529 Записывает в Mode значение mode
530 Записывает в CopyBundledAssets значение copyBundledAssets
```

<a id="sym-19799"></a>

## IsZipFile

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 536 · method

```
IsZipFile()
```

AST · строки 536–536

```
536 Результат выражения — Path.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-19800"></a>

## BundleResource

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 565 · method

```
BundleResource(string resourcePath, string bundleContentsSubdir = "Resources", bool bShouldLog = true)
```

Границы Ctags · строки 565–570

```
567 Записывает в ResourcePath значение resourcePath
568 Записывает в BundleContentsSubdir значение bundleContentsSubdir
569 Записывает в this.bShouldLog значение bShouldLog
```

<a id="sym-19801"></a>

## TypeLibrary

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 605 · method

```
TypeLibrary(string fileName, string attributes, string header, string? include = null)
```

Границы Ctags · строки 605–611

```
607 Записывает в FileName значение fileName
608 Записывает в Attributes значение attributes
609 Записывает в Header значение header
610 Записывает в Include значение include
```

<a id="sym-19802"></a>

## GetNumIncludedBytesPerUnityCPP

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1104 · method

```
GetNumIncludedBytesPerUnityCPP()
```

AST · строки 1104–1104

```
1104 Результат выражения — (NumIncludedBytesPerUnityCPPOverride != 0 && !Target.bDisableModuleNumIncludedBytesPerUnityCPPOverride) ? NumIncludedBytesPerUnityCPPOverride : Target.NumIncludedBytesPerUnityCPP
```

<a id="sym-19803"></a>

## GetModuleDirectory

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1333 · method

```
GetModuleDirectory(string moduleName)
```

AST · строки 1333–1338

```
1335 Объявляет — FileReference? moduleFileReference = RulesAssembly.GetModuleFileName(moduleName) ?? throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Could not find a module named '{ModuleName}'.", moduleName);
1337 Возвращает moduleFileReference.Directory.FullName
```

<a id="sym-19804"></a>

## AppendStringToPublicDefinition

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1400 · method

```
AppendStringToPublicDefinition(string definition, string text)
```

AST · строки 1400–1414

```
1402 Объявляет — string withEquals = definition + "=";
1403 Цикл — for (int index = 0; index < PublicDefinitions.Count; index++)
1405   Если PublicDefinitions[index].StartsWith(withEquals, StringComparison.Ordinal)
1407     Записывает в PublicDefinitions[index] значение PublicDefinitions[index] + text
1408     Завершает вызов без значения
1413 Вызывает PublicDefinitions.Add(definition + "=" + text)
```

<a id="sym-19805"></a>

## ModuleRules

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1581 · method

```
ModuleRules(ReadOnlyTargetRules target)
```

Границы Ctags · строки 1581–1590

```
1583 Если target.StaticAnalyzer != StaticAnalyzer.None
1585   Записывает в StaticAnalyzerDisabledCheckers значение new(DefaultStaticAnalyzerDisabledCheckers)
1588 Записывает в Target значение target
1589 Записывает в CppCompileWarningSettings значение new CppCompileWarnings(this, Logger)
```

<a id="sym-19806"></a>

## AddEngineThirdPartyPrivateStaticDependencies

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1601 · method

```
AddEngineThirdPartyPrivateStaticDependencies(ReadOnlyTargetRules target, params string[] moduleNames)
```

AST · строки 1601–1607

```
1603 Если !bUsePrecompiled || target.LinkType == TargetLinkType.Monolithic
1605   Вызывает PrivateDependencyModuleNames.AddRange(moduleNames)
```

<a id="sym-19807"></a>

## AddEngineThirdPartyPrivateDynamicDependencies

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1617 · method

```
AddEngineThirdPartyPrivateDynamicDependencies(ReadOnlyTargetRules target, params string[] moduleNames)
```

AST · строки 1617–1624

```
1619 Если !bUsePrecompiled || target.LinkType == TargetLinkType.Monolithic
1621   Вызывает PrivateIncludePathModuleNames.AddRange(moduleNames)
1622   Вызывает DynamicallyLoadedModuleNames.AddRange(moduleNames)
```

<a id="sym-19808"></a>

## SetupVerse

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1629 · method

```
SetupVerse()
```

AST · строки 1629–1641

```
1631 Записывает в bAllowUETypesInNamespaces значение true
1632 Если Target.bUseVerseVM
1634   Вызывает PublicDependencyModuleNames.AddRange( [ "libpas", "CorePreciseFP", ] )
```

<a id="sym-19809"></a>

## SetupVerse

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1646 · method

```
SetupVerse(string versePath, VerseScope verseScope)
```

AST · строки 1646–1652

```
1648 Записывает в VersePath значение versePath
1649 Записывает в VerseScope значение verseScope
1651 Вызывает SetupVerse()
```

<a id="sym-19810"></a>

## SetupGameplayDebuggerSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1662 · method

```
SetupGameplayDebuggerSupport(ReadOnlyTargetRules target, bool bAddAsPublicDependency = false)
```

AST · строки 1662–1700

```
1664 Если target.bUseGameplayDebugger || target.bUseGameplayDebuggerCore
1666   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_CORE=1")
1667   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER=" + (target.bUseGameplayDebugger ? 1 : 0))
1668   Если target.bUseGameplayDebugger || (target.bUseGameplayDebuggerCore && target.Configuration != UnrealTargetConfiguration.Shipping)
1670     Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=1")
1673   Иначе
1674     Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=0")
1677   Если bAddAsPublicDependency
1679     Вызывает PublicDependencyModuleNames.Add("GameplayDebugger")
1680     Если target.Type == TargetType.Editor
1682       Вызывает PublicDependencyModuleNames.Add("GameplayDebuggerEditor")
1686   Иначе
1687     Вызывает PrivateDependencyModuleNames.Add("GameplayDebugger")
1688     Если target.Type == TargetType.Editor
1690       Вызывает PrivateDependencyModuleNames.Add("GameplayDebuggerEditor")
1695 Иначе
1696   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_CORE=0")
1697   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER=0")
1698   Вызывает PublicDefinitions.Add("WITH_GAMEPLAY_DEBUGGER_MENU=0")
```

<a id="sym-19811"></a>

## AreTraceBasedDebuggersSupported

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1705 · method

```
AreTraceBasedDebuggersSupported(ReadOnlyTargetRules target)
```

AST · строки 1705–1708

```
1707 Возвращает IsRewindDebuggerSupported(target) || IsChaosVisualDebuggerSupported(target)
```

<a id="sym-19812"></a>

## SetupModuleTraceBasedDebuggersSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1713 · method

```
SetupModuleTraceBasedDebuggersSupport(ReadOnlyTargetRules target)
```

AST · строки 1713–1726

```
1715 Вызывает SetupModuleRewindDebuggerSupport(target)
1716 Вызывает SetupModuleChaosVisualDebuggerSupport(target)
1718 Если AreTraceBasedDebuggersSupported(target)
1720   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=1")
1723 Иначе
1724   Вызывает PublicDefinitions.Add("WITH_TRACE_BASED_DEBUGGERS=0")
```

<a id="sym-19813"></a>

## IsRewindDebuggerSupported

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1731 · method

```
IsRewindDebuggerSupported(ReadOnlyTargetRules target)
```

AST · строки 1731–1734

```
1733 Возвращает target.bCompileRewindDebuggerSupport
```

<a id="sym-19814"></a>

## SetupModuleRewindDebuggerSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1739 · method

```
SetupModuleRewindDebuggerSupport(ReadOnlyTargetRules target)
```

AST · строки 1739–1742

```
1740 Пустое тело функции.
```

<a id="sym-19815"></a>

## SetupIrisSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1747 · method

```
SetupIrisSupport(ReadOnlyTargetRules target, bool bAddAsPublicDependency = false)
```

AST · строки 1747–1762

```
1749 Вызывает PrivateDefinitions.Add("UE_NET_HAS_IRIS_FASTARRAY_BINDING=1")
1752 Вызывает PublicDefinitions.Add("UE_WITH_IRIS=1")
1754 Если bAddAsPublicDependency
1756   Вызывает PublicDependencyModuleNames.Add("IrisCore")
1759 Иначе
1760   Вызывает PrivateDependencyModuleNames.Add("IrisCore")
```

<a id="sym-19816"></a>

## IsChaosVisualDebuggerSupported

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1767 · method

```
IsChaosVisualDebuggerSupported(ReadOnlyTargetRules target)
```

AST · строки 1767–1770

```
1769 Возвращает target.bCompileChaosVisualDebuggerSupport
```

<a id="sym-19817"></a>

## SetupModuleChaosVisualDebuggerSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1775 · method

```
SetupModuleChaosVisualDebuggerSupport(ReadOnlyTargetRules target)
```

AST · строки 1775–1788

```
1778 Если IsChaosVisualDebuggerSupported(target)
1780   Вызывает PublicDependencyModuleNames.Add("ChaosVDRuntime")
1782   Вызывает PublicDefinitions.Add("WITH_CHAOS_VISUAL_DEBUGGER=1")
1785 Иначе
1786   Вызывает PublicDefinitions.Add("WITH_CHAOS_VISUAL_DEBUGGER=0")
```

<a id="sym-19818"></a>

## SetupModulePhysicsSupport

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1793 · method

```
SetupModulePhysicsSupport(ReadOnlyTargetRules target)
```

AST · строки 1793–1813

```
1795 Вызывает PublicIncludePathModuleNames.AddRange( [ "Chaos", ] )
1801 Вызывает PublicDependencyModuleNames.AddRange( [ "PhysicsCore", "ChaosCore", "Chaos", "NNE", ] )
1810 Вызывает PublicDefinitions.Add("WITH_CLOTH_COLLISION_DETECTION=1")
1812 Вызывает SetupModuleChaosVisualDebuggerSupport(target)
```

<a id="sym-19819"></a>

## IsValidForTarget

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1822 · method

```
IsValidForTarget(Type moduleType, ReadOnlyTargetRules targetRules, [NotNullWhen(false)] out string? invalidReason)
```

AST · строки 1822–1866

```
1824 Объявляет — HashSet<TargetType>? targetTypes = GetSupportedTargetTypesByAttribute(moduleType);
1825 Если targetTypes != null && !targetTypes.Contains(targetRules.Type)
1827   Записывает в invalidReason значение $"TargetType '{targetRules.Type}'"
1828   Возвращает false
1831 Объявляет — UnrealTargetConfiguration[]? supportedConfigurations = TargetRules.GetSupportedConfigurationFromAttribute(moduleType);
1832 Если supportedConfigurations != null && !supportedConfigurations.Contains(targetRules.Configuration)
1834   Записывает в invalidReason значение $"Configuration '{targetRules.Configuration}'"
1835   Возвращает false
1840 Объявляет — bool isPlatformExtension = false;
1841 Объявляет — int lastUnderscore = moduleType.Name.LastIndexOf('_');
1842 Если lastUnderscore != -1
1844   Объявляет — string potentialPlatform = moduleType.Name.Substring(lastUnderscore);
1845   Записывает в isPlatformExtension значение UEBuildPlatform.GetPlatformFolderNames().Any(s => s.Equals(potentialPlatform, StringComparison.OrdinalIgnoreCase))
1847 Если !isPlatformExtension
1849   Объявляет — HashSet<UnrealTargetPlatform>? supportedPlatforms = GetSupportedPlatformsByAttribute(moduleType);
1850   Если supportedPlatforms != null && !supportedPlatforms.Contains(targetRules.Platform)
1852     Записывает в invalidReason значение $"Platform '{targetRules.Platform}'"
1853     Возвращает false
1857 Объявляет — IEnumerable<ObsoleteAttribute> obsoleteAttributes = moduleType.GetCustomAttributes<ObsoleteAttribute>();
1858 Если obsoleteAttributes.Any()
1860   Записывает в invalidReason значение $"Obsolete '{(obsoleteAttributes.First().Message ?? "unspecified")}'"
1861   Возвращает false
1864 Записывает в invalidReason значение null
1865 Возвращает true
```

<a id="sym-19820"></a>

## IsValidForTarget

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1868 · method

```
IsValidForTarget(ModuleRules module, ReadOnlyTargetRules targetRules, [NotNullWhen(false)] out string? invalidReason)
```

AST · строки 1868–1904

```
1871 Если targetRules.Type != TargetType.Editor && targetRules.Type != TargetType.Program
1874   Если targetRules.Configuration == UnrealTargetConfiguration.Shipping && targetRules.bCheckLicenseViolations && module.IsRedistributableOverride == false
1876     Записывает в invalidReason значение $"Target type '{targetRules.Type}' Configuration '{targetRules.Configuration}' and IsRedistributableOverride=false"
1877     Возвращает false
1880   Перебор — foreach (DirectoryReference ExtensionDir in Unreal.GetExtensionDirs(Unreal.EngineDirectory))
1883     Если targetRules.Configuration == UnrealTargetConfiguration.Shipping && targetRules.bCheckLicenseViolations && module.IsRedistributableOverride == null
1885       Объявляет — DirectoryReference SourceDeveloperDir = DirectoryReference.Combine(ExtensionDir, "Source/Developer");
1886       Если module.File.IsUnderDirectory(SourceDeveloperDir)
1888         Записывает в invalidReason значение $"Non-Redistributable (rules file located under '{SourceDeveloperDir.MakeRelativeTo(Unreal.RootDirectory)}')"
1889         Возвращает false
1894     Объявляет — DirectoryReference SourceEditorDir = DirectoryReference.Combine(ExtensionDir, "Source/Editor");
1895     Если module.File.IsUnderDirectory(SourceEditorDir)
1897       Записывает в invalidReason значение $"Editor module for target type '{targetRules.Type}' (rules file located under '{SourceEditorDir.MakeRelativeTo(Unreal.RootDirectory)}')"
1898       Возвращает false
1903 Возвращает IsValidForTarget(module.GetType(), targetRules, out invalidReason)
```

<a id="sym-19821"></a>

## IsValidForTarget

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1911 · method

```
IsValidForTarget(FileReference rulesFile)
```

AST · строки 1911–1930

```
1913 Если Type == ModuleType.CPlusPlus
1915   Выбор ветви — switch (PrecompileForTargets)
1916     Операция — { case PrecompileTargetsType.None: return false; case PrecompileTargetsType.Default: return (Target.Type == TargetType.Editor || !Unreal.GetExtensionDirs(Unreal.EngineDirectory, "Source/Developer").Any(dir => rulesFile.IsUnderDirectory(dir)) || Plugin != null); case PrecompileTargetsType.Game: return (Target.Type == TargetType.Client || Target.Type == TargetType.Server || Target.Type == TargetType.Game); case PrecompileTargetsType.Editor: return (Target.Type == TargetType.Editor); case PrecompileTargetsType.Any: return true; }
1929 Возвращает false
```

<a id="sym-19822"></a>

## IsPlatformAvailable

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1938 · method

```
IsPlatformAvailable(UnrealTargetPlatform inPlatform, bool bIgnoreSDKCheck = false)
```

AST · строки 1938–1941

```
1940 Возвращает UEBuildPlatform.IsPlatformAvailableForTarget(inPlatform, Target, bIgnoreSDKCheck)
```

<a id="sym-19823"></a>

## GetModulesInGroup

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1949 · method

```
GetModulesInGroup(string moduleGroup, bool bOnlyValid = true)
```

AST · строки 1949–1978

```
1952 Объявляет — List<string>? disallowedPlatformsAndGroups = (bOnlyValid && Target.OptedInModulePlatforms != null) ? Utils.MakeListOfUnsupportedPlatforms([.. Target.OptedInModulePlatforms], false, Logger) : null;
1954 Перебор — foreach (Type moduleType in RulesAssembly.GetTypes() .Where(t => t.IsSubclassOf(typeof(ModuleRules)) && t.IsDefined(typeof(ModuleGroupsAttribute), true)) .Where(t => !bOnlyValid || IsValidForTarget(t, Target, out string? _)) )
1960   Если disallowedPlatformsAndGroups != null
1962     Объявляет — FileReference? moduleFileName = RulesAssembly.GetModuleFileName(moduleType.Name);
1963     Если moduleFileName != null
1965       Если moduleFileName.ContainsAnyNames(disallowedPlatformsAndGroups, Unreal.EngineDirectory) || (Target.ProjectFile != null && moduleFileName.ContainsAnyNames(disallowedPlatformsAndGroups, Target.ProjectFile.Directory))
1968         Переходит к следующей итерации — continue;
1973   Если moduleType.GetCustomAttributes<ModuleGroupsAttribute>().Any(x => x.ModuleGroups.Contains(moduleGroup))
1975     Передаёт управление итератору — yield return moduleType.Name;
```

<a id="sym-19824"></a>

## PrepareModuleForTests

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 1984 · method

```
PrepareModuleForTests()
```

AST · строки 1984–2002

```
1986 Объявляет — TestTargetRules? testTargetRules = Target.InnerTestTargetRules;
1987 Если testTargetRules == null
1989   Завершает вызов без значения
1992 Под блокировкой — lock (testTargetRules)
1994   Если Name != "LowLevelTestsRunner"
1996     Если !PrivateIncludePathModuleNames.Contains("LowLevelTestsRunner")
1998       Вызывает PrivateIncludePathModuleNames.Add("LowLevelTestsRunner")
```

<a id="sym-19825"></a>

## GetAllModuleDirectories

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2022 · method

```
GetAllModuleDirectories()
```

AST · строки 2022–2022

```
2022 Результат выражения — [.. DirectoriesForModuleSubClasses.Values, .. AdditionalModuleDirectories]
```

<a id="sym-19826"></a>

## ConditionalAddModuleDirectory

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2029 · method

```
ConditionalAddModuleDirectory(DirectoryReference directory)
```

AST · строки 2029–2038

```
2031 Если DirectoryReference.Exists(directory)
2033   Вызывает AdditionalModuleDirectories.Add(directory)
2034   Возвращает true
2037 Возвращает false
```

<a id="sym-19827"></a>

## GetVcPackageRoot

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2055 · method

```
GetVcPackageRoot(string packageName)
```

AST · строки 2055–2101

```
2058 Объявляет — string targetPlatform = Target.Platform.ToString();
2059 Объявляет — string? platform = null;
2060 Объявляет — string? architecture = null;
2061 Объявляет — string linkage = String.Empty;
2062 Объявляет — string toolset = String.Empty;
2063 Если Target.Platform == UnrealTargetPlatform.Win64
2065   Записывает в platform значение "windows"
2066   Записывает в architecture значение Target.WindowsPlatform.Architecture.ToString().ToLowerInvariant()
2067   Если Target.bUseStaticCRT
2069     Записывает в linkage значение "-static"
2072   Иначе
2073     Записывает в linkage значение "-static-md"
2075   Записывает в toolset значение "-v142"
2077 Иначе
2077   Если Target.Platform == UnrealTargetPlatform.Linux
2079     Записывает в architecture значение "x86_64"
2080     Записывает в platform значение "unknown-linux-gnu"
2082   Иначе
2082     Если Target.Platform == UnrealTargetPlatform.LinuxArm64
2084       Записывает в architecture значение "aarch64"
2085       Записывает в platform значение "unknown-linux-gnueabi"
2087     Иначе
2087       Если Target.Platform == UnrealTargetPlatform.Mac
2089         Записывает в architecture значение "x86_64"
2090         Записывает в platform значение "osx"
2093 Если String.IsNullOrEmpty(targetPlatform) || String.IsNullOrEmpty(platform) || String.IsNullOrEmpty(architecture)
2095   Выбрасывает исключение — throw new System.NotSupportedException($"Platform {Target.Platform} not currently supported by vcpkg");
2098 Объявляет — string triplet = $"{architecture}-{platform}{linkage}{toolset}";
2100 Возвращает Path.Combine("ThirdParty", "vcpkg", targetPlatform, triplet, $"{packageName}_{triplet}")
```

<a id="sym-19828"></a>

## AddVcPackage

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2109 · method

```
AddVcPackage(string packageName, bool addInclude, params string[] libraries)
```

AST · строки 2109–2152

```
2111 Объявляет — string vcPackageRoot = GetVcPackageRoot(packageName);
2113 Если !System.IO.Directory.Exists(vcPackageRoot)
2115   Выбрасывает исключение — throw new DirectoryNotFoundException(vcPackageRoot);
2118 Объявляет — string libraryExtension = String.Empty;
2119 Если Target.Platform == UnrealTargetPlatform.Win64
2121   Записывает в libraryExtension значение ".lib"
2123 Иначе
2123   Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64 || Target.Platform == UnrealTargetPlatform.Mac
2125     Записывает в libraryExtension значение ".a"
2128 Перебор — foreach (string library in libraries)
2130   Объявляет — string libraryPath = Path.Combine(vcPackageRoot, "lib", $"{library}{libraryExtension}");
2131   Если (Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64 || Target.Platform == UnrealTargetPlatform.Mac) && !library.StartsWith("lib", StringComparison.OrdinalIgnoreCase)
2133     Записывает в libraryPath значение Path.Combine(vcPackageRoot, "lib", $"lib{library}{libraryExtension}")
2135   Если !System.IO.File.Exists(libraryPath)
2137     Выбрасывает исключение — throw new FileNotFoundException(libraryPath);
2139   Вызывает PublicAdditionalLibraries.Add(libraryPath)
2142 Если addInclude
2144   Объявляет — string includePath = Path.Combine(vcPackageRoot, "include");
2145   Если !System.IO.Directory.Exists(includePath)
2147     Выбрасывает исключение — throw new DirectoryNotFoundException(includePath);
2150   Вызывает PublicSystemIncludePaths.Add(Path.Combine(vcPackageRoot, "include"))
```

<a id="sym-19829"></a>

## ChangeDefinition

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2162 · method

```
ChangeDefinition(List<string> definitions, string name, string previousValue, string newValue)
```

AST · строки 2162–2169

```
2164 Если !definitions.Remove($"{name}={previousValue}")
2166   Выбрасывает исключение — throw new Exception("Failed to removed expected definition");
2168 Вызывает definitions.Add($"{name}={newValue}")
```

<a id="sym-19830"></a>

## ReplaceModule

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2178 · method

```
ReplaceModule(List<string> definitions, string previousModule, string newModule)
```

AST · строки 2178–2185

```
2180 Если !definitions.Remove(previousModule)
2182   Выбрасывает исключение — throw new Exception("Failed to removed expected module name");
2184 Вызывает definitions.Add(newModule)
```

<a id="sym-19831"></a>

## AddRange

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2268 · method

```
AddRange(this HashSet<T> set, IEnumerable<T> items)
```

AST · строки 2268–2271

```
2270 Вызывает set.UnionWith(items)
```

<a id="sym-19832"></a>

## AddRange

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRules.cs, строка 2279 · method

```
AddRange(this HashSet<T> set, params T[] items)
```

AST · строки 2279–2282

```
2281 Вызывает set.UnionWith(items)
```

<a id="sym-19833"></a>

## ModuleRulesContext

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRulesContext.cs, строка 55 · method

```
ModuleRulesContext(RulesScope scope, DirectoryReference defaultOutputBaseDir)
```

Границы Ctags · строки 55–60

```
57 Записывает в Scope значение scope
58 Записывает в DefaultOutputBaseDir значение defaultOutputBaseDir
59 Записывает в bCanUseForSharedPCH значение true
```

<a id="sym-19834"></a>

## ModuleRulesContext

Source/Programs/UnrealBuildTool/Configuration/Rules/ModuleRulesContext.cs, строка 66 · method

```
ModuleRulesContext(ModuleRulesContext other)
```

Границы Ctags · строки 66–76

```
68 Записывает в Scope значение other.Scope
69 Записывает в DefaultOutputBaseDir значение other.DefaultOutputBaseDir
70 Записывает в Plugin значение other.Plugin
71 Записывает в bCanHotReload значение other.bCanHotReload
72 Записывает в bCanBuildDebugGame значение other.bCanBuildDebugGame
73 Записывает в bCanUseForSharedPCH значение other.bCanUseForSharedPCH
74 Записывает в bClassifyAsGameModuleForUHT значение other.bClassifyAsGameModuleForUHT
75 Записывает в DefaultUHTModuleType значение other.DefaultUHTModuleType
```

<a id="sym-19835"></a>

## ReadOnlyCppCompileWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/ReadOnlyCppCompileWarnings.cs, строка 20 · method

```
ReadOnlyCppCompileWarnings(CppCompileWarnings inner)
```

Границы Ctags · строки 20–24

```
22 Записывает в _inner значение inner
23 Записывает в ParentCppCompileWarnings значение inner.ParentCppCompileWarnings
```

<a id="sym-19836"></a>

## CloneAsWriteable

Source/Programs/UnrealBuildTool/Configuration/Rules/ReadOnlyCppCompileWarnings.cs, строка 30 · method

```
CloneAsWriteable()
```

AST · строки 30–33

```
32 Возвращает CppCompileWarnings.CreateShallowCopy(_inner)
```

<a id="sym-19837"></a>

## ReadOnlyTargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/ReadOnlyTargetRules.cs, строка 27 · method

```
ReadOnlyTargetRules(TargetRules inner)
```

Границы Ctags · строки 27–36

```
29 Записывает в Inner значение inner
30 Записывает в AndroidPlatform значение new ReadOnlyAndroidTargetRules(inner.AndroidPlatform)
31 Записывает в IOSPlatform значение new ReadOnlyIOSTargetRules(inner.IOSPlatform)
32 Записывает в LinuxPlatform значение new ReadOnlyLinuxTargetRules(inner.LinuxPlatform)
33 Записывает в MacPlatform значение new ReadOnlyMacTargetRules(inner.MacPlatform)
34 Записывает в WindowsPlatform значение new ReadOnlyWindowsTargetRules(inner.WindowsPlatform)
35 Записывает в CppCompileWarningSettings значение new ReadOnlyCppCompileWarnings(inner.CppCompileWarningSettings)
```

<a id="sym-19838"></a>

## ShouldIgnorePluginDependency

Source/Programs/UnrealBuildTool/Configuration/Rules/ReadOnlyTargetRules.cs, строка 707 · method

```
ShouldIgnorePluginDependency(PluginInfo parentInfo, PluginReferenceDescriptor childDescriptor)
```

AST · строки 707–707

```
707 Результат выражения — Inner.ShouldIgnorePluginDependency(parentInfo, childDescriptor)
```

<a id="sym-19839"></a>

## ReportMergedModules

Source/Programs/UnrealBuildTool/Configuration/Rules/ReadOnlyTargetRules.cs, строка 712 · method

```
ReportMergedModules(Dictionary<string, IEnumerable<ModuleRules>> ModuleGroups, Dictionary<string, Dictionary<string, List<string>>> RootPluginUsage)
```

AST · строки 712–713

```
713 Результат выражения — Inner.ReportMergedModules(ModuleGroups, RootPluginUsage)
```

<a id="sym-19840"></a>

## GetSimpleAssemblyName

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 66 · method

```
GetSimpleAssemblyName()
```

AST · строки 66–76

```
68 Если CompiledAssembly != null
70   Возвращает CompiledAssembly.GetName().Name
73 Иначе
74   Возвращает null
```

<a id="sym-19841"></a>

## GetTypes

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 82 · method

```
GetTypes()
```

AST · строки 82–89

```
84 Если CompiledAssembly != null
86   Возвращает CompiledAssembly.GetTypes()
88 Возвращает Enumerable.Empty<Type>()
```

<a id="sym-19842"></a>

## RulesAssembly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 163 · method

```
RulesAssembly(RulesScope Scope, IReadOnlyList<DirectoryReference> BaseDirs, IReadOnlyList<PluginInfo> Plugins, IReadOnlyDictionary<FileReference, ModuleRulesContext> ModuleFileToContext, IReadOnlyList<FileReference> TargetFiles, FileReference AssemblyFileName, bool bContainsEngineModules, BuildSettingsVersion? DefaultBuildSettings, bool bReadOnly, bool bSkipCompile, bool bForceCompile, RulesAssembly? Parent, ILogger Logger)
```

Границы Ctags · строки 163–282

```
165 Записывает в this.Scope значение Scope
166 Записывает в this.BaseDirs значение BaseDirs
167 Записывает в this.Plugins значение Plugins
168 Записывает в this.ModuleFileToContext значение ModuleFileToContext
169 Записывает в this.bContainsEngineModules значение bContainsEngineModules
170 Записывает в this.DefaultBuildSettings значение DefaultBuildSettings
171 Записывает в this.bReadOnly значение bReadOnly
172 Записывает в this.Parent значение Parent
175 Объявляет — HashSet<FileReference> AssemblySourceFilesHashSet = new HashSet<FileReference>();
176 Вызывает AssemblySourceFilesHashSet.UnionWith(ModuleFileToContext.Keys)
177 Вызывает AssemblySourceFilesHashSet.UnionWith(TargetFiles)
178 Записывает в AssemblySourceFiles значение AssemblySourceFilesHashSet
181 Если AssemblySourceFiles.Any()
184   Объявляет — List<string>? ReferencedAssembies = null;
185   Объявляет — RulesAssembly? CurrentParent = Parent;
186   Цикл с условием — while (CurrentParent != null && CurrentParent.CompiledAssembly != null)
188     Обновляет ReferencedAssembies операцией ??= с new List<string>()
190     Вызывает ReferencedAssembies.Add(CurrentParent.CompiledAssembly.Location)
191     Записывает в CurrentParent значение CurrentParent.Parent
194   Записывает в PreprocessorDefines значение GetPreprocessorDefinitions()
195   Записывает в CompiledAssembly значение DynamicCompilation.CompileAndLoadAssembly(AssemblyFileName, AssemblySourceFiles, Logger, ReferencedAssembies: ReferencedAssembies, PreprocessorDefines: PreprocessorDefines, DoNotCompile: bSkipCompile, ForceCompile: bForceCompile)
199 Объявляет — Dictionary<string, FileReference> ModuleNameToModuleFileDict = new Dictionary<string, FileReference>(StringComparer.InvariantCultureIgnoreCase);
200 Записывает в ModuleNameToModuleFile значение ModuleNameToModuleFileDict
201 Перебор — foreach (FileReference ModuleFile in ModuleFileToContext.Keys)
203   Объявляет — string ModuleName = ModuleFile.GetFileNameWithoutAnyExtensions();
204   Если !ModuleNameToModuleFile.ContainsKey(ModuleName)
206     Вызывает ModuleNameToModuleFileDict.Add(ModuleName, ModuleFile)
211 Объявляет — Dictionary<string, FileReference> TargetNameToTargetFileDict = new Dictionary<string, FileReference>(StringComparer.InvariantCultureIgnoreCase);
212 Записывает в TargetNameToTargetFile значение TargetNameToTargetFileDict
213 Перебор — foreach (FileReference TargetFile in TargetFiles)
215   Объявляет — string TargetName = TargetFile.GetFileNameWithoutAnyExtensions();
216   Если !TargetNameToTargetFile.ContainsKey(TargetName)
218     Вызывает TargetNameToTargetFileDict.Add(TargetName, TargetFile)
224 Если CompiledAssembly != null
226   Вызывает Task.Run(() => { //using ITimelineEvent timelineScope = Timeline.ScopeEvent("PrejitRules"); ParallelQueue queue = new(); foreach (Type CompiledType in CompiledAssembly.GetTypes()) { if (CompiledType.BaseType == typeof(ModuleRules)) { foreach (ConstructorInfo Constructor in CompiledType.GetConstructors()) { ParameterInfo[] parameters = Constructor.GetParameters(); if (parameters.Length > 0) { if (parameters[0].ParameterType == typeof(ReadOnlyTargetRules)) { queue.Enqueue(() => RuntimeHelpers.PrepareMethod(Constructor.MethodHandle)); } } } } } queue.Drain(); //timelineScope.Finish(); // Write out warnings as well foreach (Type CompiledType in CompiledAssembly.GetTypes()) { foreach (MethodInfo Method in CompiledType.GetMethods(BindingFlags.Instance | BindingFlags.Public | BindingFlags.DeclaredOnly)) { ObsoleteOverrideAttribute? Attribute = Method.GetCustomAttribute<ObsoleteOverrideAttribute>(true); if (Attribute != null) { FileReference? Location; if (!TryGetFileNameFromType(CompiledType, out Location)) { Location = new FileReference(CompiledAssembly.Location); } Logger.LogWarning("{Location}: warning: {AttributeMessage}", Location, Attribute.Message); } } if (CompiledType.BaseType == typeof(ModuleRules)) { ConstructorInfo? Constructor = CompiledType.GetConstructor([typeof(TargetInfo)]); if (Constructor != null) { FileReference? Location; if (!TryGetFileNameFromType(CompiledType, out Location)) { Location = new FileReference(CompiledAssembly.Location); } Logger.LogWarning("{Location}: warning: Module constructors should take a ReadOnlyTargetRules argument (rather than a TargetInfo argument) and pass it to the base class constructor from 4.15 onwards. Please update the method signature.", Location); } } } })
```

<a id="sym-19843"></a>

## IsReadOnly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 289 · method

```
IsReadOnly(FileSystemReference Location)
```

AST · строки 289–303

```
291 Если BaseDirs.Any(x => Location.IsUnderDirectory(x))
293   Возвращает bReadOnly
295 Иначе
295   Если Parent != null
297     Возвращает Parent.IsReadOnly(Location)
300   Иначе
301     Возвращает false
```

<a id="sym-19844"></a>

## GetPreprocessorDefinitions

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 309 · method

```
GetPreprocessorDefinitions()
```

AST · строки 309–330

```
311 Объявляет — List<string> PreprocessorDefines = new List<string>();
312 Вызывает PreprocessorDefines.Add("WITH_FORWARDED_MODULE_RULES_CTOR")
313 Вызывает PreprocessorDefines.Add("WITH_FORWARDED_TARGET_RULES_CTOR")
317 Объявляет — BuildVersion? Version;
318 Если BuildVersion.TryRead(BuildVersion.GetDefaultFileName(), out Version)
320   Цикл — for (int MinorVersion = 17; MinorVersion <= 30; MinorVersion++)
322     Вызывает PreprocessorDefines.Add(String.Format("UE_4_{0}_OR_LATER", MinorVersion))
324   Цикл — for (int MinorVersion = 0; MinorVersion <= Version.MinorVersion; MinorVersion++)
326     Вызывает PreprocessorDefines.Add(String.Format("UE_5_{0}_OR_LATER", MinorVersion))
329 Возвращает PreprocessorDefines
```

<a id="sym-19845"></a>

## GetAllModuleNames

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 336 · method

```
GetAllModuleNames(List<string> ModuleNames)
```

AST · строки 336–343

```
338 Вызывает Parent?.GetAllModuleNames(ModuleNames)
339 Если CompiledAssembly != null
341   Вызывает ModuleNames.AddRange(CompiledAssembly.GetTypes().Where(x => x.IsClass && x.IsSubclassOf(typeof(ModuleRules)) && ModuleNameToModuleFile.ContainsKey(x.Name)).Select(x => x.Name))
```

<a id="sym-19846"></a>

## GetAllTargetNames

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 350 · method

```
GetAllTargetNames(List<string> TargetNames, bool bIncludeParentAssembly)
```

AST · строки 350–357

```
352 Если Parent != null && bIncludeParentAssembly
354   Вызывает Parent.GetAllTargetNames(TargetNames, true)
356 Вызывает TargetNames.AddRange(TargetNameToTargetFile.Keys)
```

<a id="sym-19847"></a>

## TryGetFileNameFromType

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 365 · method

```
TryGetFileNameFromType(Type ExistingType, [NotNullWhen(true)] out FileReference? File)
```

AST · строки 365–395

```
367 Если ExistingType.Assembly == CompiledAssembly
369   Объявляет — string Name = ExistingType.Name;
370   Если ModuleNameToModuleFile.TryGetValue(Name, out File)
372     Возвращает true
375   Объявляет — string NameWithoutTarget = Name;
376   Если NameWithoutTarget.EndsWith("Target", StringComparison.Ordinal)
378     Записывает в NameWithoutTarget значение NameWithoutTarget.Substring(0, NameWithoutTarget.Length - 6)
380   Если TargetNameToTargetFile.TryGetValue(NameWithoutTarget, out File)
382     Возвращает true
386 Иначе
387   Если Parent != null && Parent.TryGetFileNameFromType(ExistingType, out File)
389     Возвращает true
393 Записывает в File значение null
394 Возвращает false
```

<a id="sym-19848"></a>

## GetModuleFileName

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 402 · method

```
GetModuleFileName(string ModuleName)
```

AST · строки 402–413

```
404 Объявляет — FileReference? ModuleFile;
405 Если ModuleNameToModuleFile.TryGetValue(ModuleName, out ModuleFile)
407   Возвращает ModuleFile
410 Иначе
411   Возвращает Parent?.GetModuleFileName(ModuleName)
```

<a id="sym-19849"></a>

## GetModuleRulesType

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 420 · method

```
GetModuleRulesType(string ModuleName)
```

AST · строки 420–430

```
422 Если ModuleNameToModuleFile.ContainsKey(ModuleName)
424   Возвращает GetModuleRulesTypeInternal(ModuleName)
427 Иначе
428   Возвращает Parent?.GetModuleRulesType(ModuleName)
```

<a id="sym-19850"></a>

## GetModuleRulesTypeInternal

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 439 · method

```
GetModuleRulesTypeInternal(string ModuleName)
```

AST · строки 439–453

```
441 Возвращает _moduleNameToType.GetOrAdd(ModuleName, ModuleName => { // The build module must define a type named 'Rules' that derives from our 'ModuleRules' type. Type? RulesObjectType = CompiledAssembly?.GetType(ModuleName); if (RulesObjectType == null) { // Temporary hack to avoid System namespace collisions // @todo projectfiles: Make rules assemblies require namespaces. RulesObjectType = CompiledAssembly?.GetType("UnrealBuildTool.Rules." + ModuleName); } return RulesObjectType; })
```

<a id="sym-19851"></a>

## GetTargetFileName

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 460 · method

```
GetTargetFileName(string TargetName)
```

AST · строки 460–471

```
462 Объявляет — FileReference? TargetFile;
463 Если TargetNameToTargetFile.TryGetValue(TargetName, out TargetFile)
465   Возвращает TargetFile
468 Иначе
469   Возвращает Parent?.GetTargetFileName(TargetName)
```

<a id="sym-19852"></a>

## CreateModuleRules

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 481 · method

```
CreateModuleRules(string ModuleName, ReadOnlyTargetRules Target, string ReferenceChain, ILogger Logger)
```

AST · строки 481–636

```
483 Если Target.IsTestTarget && !Target.ExplicitTestsTarget
485   Записывает в ModuleName значение TargetDescriptor.GetTestedName(ModuleName)
489 Объявляет — string ModuleTypeName = ModuleName;
492 Объявляет — FileReference? ModuleFileName;
493 Если !ModuleNameToModuleFile.TryGetValue(ModuleTypeName, out ModuleFileName)
495   Если Parent == null
497     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Could not find definition for module '{ModuleTypeName}', (referenced via {ReferenceChain})", ModuleTypeName, ReferenceChain);
500   Иначе
501     Возвращает Parent.CreateModuleRules(ModuleName, Target, ReferenceChain, Logger)
506 Объявляет — Type BaseRulesObjectType = GetModuleRulesTypeInternal(ModuleTypeName)!;
509 Объявляет — Type? PlatformRulesObjectType = GetModuleRulesTypeInternal(ModuleTypeName + "_" + Target.Platform.ToString());
510 Если PlatformRulesObjectType == null
512   Перебор — foreach (UnrealPlatformGroup Group in UEBuildPlatform.GetPlatformGroups(Target.Platform))
515     Объявляет — Type? GroupRulesObjectType = GetModuleRulesTypeInternal(ModuleName + "_" + Group.ToString());
518     Если GroupRulesObjectType != null && PlatformRulesObjectType != null
520       Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Found multiple platform group overrides ({GroupRulesName} and {PlatformRulesName}) for module {ModuleName} without a platform specific override. Create a platform override with the class hierarchy as needed.", GroupRulesObjectType.Name, PlatformRulesObjectType.Name, ModuleName);
524     Если GroupRulesObjectType != null
526       Записывает в PlatformRulesObjectType значение GroupRulesObjectType
532 Если Target.OptedInModulePlatforms != null
535   Объявляет — List<string> DisallowedPlatformsAndGroups = Utils.MakeListOfUnsupportedPlatforms(Target.OptedInModulePlatforms.ToList(), false, Logger);
538   Если ModuleFileName.ContainsAnyNames(DisallowedPlatformsAndGroups, Unreal.EngineDirectory) || (Target.ProjectFile != null && ModuleFileName.ContainsAnyNames(DisallowedPlatformsAndGroups, Target.ProjectFile.Directory))
541     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Platform module file {ModuleFileName} is not allowed (only platforms '{Platforms}', and their groups, are allowed. This indicates a module reference not being checked with something like IsPlatformAvailableForTarget()).", ModuleFileName, String.Join(",", Target.OptedInModulePlatforms));
547 Объявляет — Type? RulesObjectType = PlatformRulesObjectType ?? BaseRulesObjectType;
548 Если RulesObjectType == null
550   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Expecting to find a type to be declared in a module rules named '{ModuleTypeName}' in '{AssemblyName}'.  This type must derive from the 'ModuleRules' type defined by UnrealBuildTool.", ModuleTypeName, CompiledAssembly?.FullName ?? "Unknown Assembly");
555 Защищённый блок — try
558   Объявляет — ModuleRules RulesObject = (ModuleRules)RuntimeHelpers.GetUninitializedObject(RulesObjectType);
562   Записывает в RulesObject.Name значение ModuleName
563   Записывает в RulesObject.File значение ModuleFileName
564   Записывает в RulesObject.Directory значение ModuleFileName.Directory
565   Записывает в RulesObject.Context значение ModuleFileToContext[RulesObject.File]
566   Записывает в RulesObject.Plugin значение RulesObject.Context.Plugin
567   Записывает в RulesObject.bTreatAsEngineModule значение bContainsEngineModules
568   Если DefaultBuildSettings.HasValue
570     Записывает в RulesObject.DefaultBuildSettings значение DefaultBuildSettings.Value
572   Записывает в RulesObject.bPrecompile значение (RulesObject.bTreatAsEngineModule || ModuleName.Equals("UnrealGame", StringComparison.OrdinalIgnoreCase)) && Target.bPrecompile
573   Записывает в RulesObject.bUsePrecompiled значение bReadOnly
574   Записывает в RulesObject.RulesAssembly значение this
575   Записывает в RulesObject.DirectoriesForModuleSubClasses значение new()
576   Вызывает RulesObject.DirectoriesForModuleSubClasses.Add(BaseRulesObjectType, RulesObject.Directory)
579   Если RulesObjectType != BaseRulesObjectType && RulesObjectType != typeof(ModuleRules)
581     Объявляет — Type SubType = RulesObjectType;
583     Записывает в RulesObject.SubclassRules значение new List<string>()
584     Цикл с условием — while (SubType != BaseRulesObjectType)
586       Объявляет — FileReference? SubTypeFileName;
587       Если TryGetFileNameFromType(SubType, out SubTypeFileName)
589         Вызывает RulesObject.DirectoriesForModuleSubClasses.Add(SubType, SubTypeFileName.Directory)
590         Вызывает RulesObject.SubclassRules.Add(SubTypeFileName.FullName)
592       Если SubType.BaseType == null
594         Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "{TypeName} is not derived from {BaseTypeName}", RulesObjectType.Name, BaseRulesObjectType.Name);
596       Записывает в SubType значение SubType.BaseType
601   Объявляет — ConstructorInfo? Constructor = RulesObjectType.GetConstructor(new Type[] { typeof(ReadOnlyTargetRules) });
602   Если Constructor == null
604     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "No valid constructor found for {ModuleName}.", ModuleName);
608   Объявляет — RulesAssembly? CurrentParent = Parent;
609   Цикл с условием — while (CurrentParent != null && CurrentParent.CompiledAssembly != null)
611     Вызывает EpicGames.Core.AssemblyUtils.AddFileToAssemblyCache(CurrentParent.CompiledAssembly.Location)
612     Записывает в CurrentParent значение CurrentParent.Parent
615   Вызывает Constructor.Invoke(RulesObject, new object[] { Target })
617   Если Target.IsTestTarget && !RulesObject.IsTestModule
619     Если !Target.ExplicitTestsTarget
621       Если Target.LaunchModuleName != null && ModuleName == TargetDescriptor.GetTestedName(Target.LaunchModuleName)
623         Записывает в RulesObject значение new TestModuleRules(RulesObject)
626     Вызывает RulesObject.PrepareModuleForTests()
629   Возвращает RulesObject
631   Обработчик исключения — catch (Exception Ex)
633     Объявляет — Exception MessageEx = (Ex is TargetInvocationException && Ex.InnerException != null) ? Ex.InnerException : Ex;
634     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, Ex, KnownLogEvents.RulesAssembly, "Unable to instantiate module '{ModuleName}': {ExceptionMessage}\n(referenced via {ReferenceChain})", ModuleName, MessageEx.ToString(), ReferenceChain);
```

<a id="sym-19853"></a>

## CreateTargetRulesInstance

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 648 · method

```
CreateTargetRulesInstance(string TypeName, TargetInfo TargetInfo, ILogger Logger, bool IsTestTarget = false, TargetRulesValidationOptions ValidationOptions = TargetRulesValidationOptions.ValidateTargetAndSDK)
```

AST · строки 648–867

```
651 Объявляет — Type? BaseRulesType = CompiledAssembly?.GetType(TypeName);
652 Если BaseRulesType == null
654   Возвращает null
658 Объявляет — string PlatformRulesName = TargetInfo.Name + "_" + TargetInfo.Platform.ToString();
659 Объявляет — Type? PlatformRulesType = CompiledAssembly?.GetType(TypeName + "_" + TargetInfo.Platform.ToString());
660 Если PlatformRulesType == null
662   Перебор — foreach (UnrealPlatformGroup Group in UEBuildPlatform.GetPlatformGroups(TargetInfo.Platform))
665     Объявляет — string GroupRulesName = TargetInfo.Name + "_" + Group.ToString();
666     Объявляет — Type? GroupRulesObjectType = CompiledAssembly?.GetType(TypeName + "_" + Group.ToString());
669     Если GroupRulesObjectType != null && PlatformRulesType != null
671       Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Found multiple platform group overrides ({GroupRulesName} and {PlatformRulesName}) for rules {TypeName} without a platform specific override. Create a platform override with the class hierarchy as needed.", GroupRulesObjectType.Name, PlatformRulesType.Name, TypeName);
675     Если GroupRulesObjectType != null
677       Записывает в PlatformRulesName значение GroupRulesName
678       Записывает в PlatformRulesType значение GroupRulesObjectType
682 Если PlatformRulesType != null && !PlatformRulesType.IsSubclassOf(BaseRulesType)
684   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Expecting {PlatformRulesType} to be a specialization of {BaseRulesType}", PlatformRulesType, BaseRulesType);
688 Объявляет — Type RulesType = PlatformRulesType ?? BaseRulesType;
689 Объявляет — FileReference BaseFile = TargetNameToTargetFile[TargetInfo.Name];
690 Объявляет — FileReference PlatformFile = TargetNameToTargetFile.TryGetValue(PlatformRulesName, out FileReference? PlatformTargetFile) ? PlatformTargetFile : BaseFile;
691 Объявляет — TargetRules Rules = TargetRules.Create(RulesType, TargetInfo, BaseFile, PlatformFile, TargetNameToTargetFile.Values, DefaultBuildSettings, Logger);
692 Объявляет — bool bValidateTarget = ValidationOptions == TargetRulesValidationOptions.ValidateTargetAndSDK || ValidationOptions == TargetRulesValidationOptions.ValidateTargetOnly;
693 Объявляет — bool bValidateSDK = ValidationOptions == TargetRulesValidationOptions.ValidateTargetAndSDK || ValidationOptions == TargetRulesValidationOptions.ValidateSDKOnly;
696 Вызывает Rules.SetOverridesForTargetType()
699 Если Rules.LinkType == TargetLinkType.Default
701   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "TargetRules.LinkType should be inferred from TargetType");
704 Если bValidateTarget
707   Вызывает Rules.UpdateBuildEnvironmentIfNeeded(this, arguments: null, Logger)
710   Если Rules.BuildEnvironment == TargetBuildEnvironment.Unique && Unreal.IsEngineInstalled()
712     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Targets with a unique build environment cannot be built with an installed engine.");
717 Если Rules.bCompileAgainstEngine
719   Записывает в Rules.bCompileAgainstCoreUObject значение true
722 Если Rules.Type == TargetType.Editor
724   Записывает в Rules.bBuildWithEditorOnlyData значение true
725   Записывает в Rules.bCompileAgainstEditor значение true
729 Если Rules.bForceDebugInfo
731   Записывает в Rules.DebugInfo значение DebugInfoMode.Full
732   Записывает в Rules.bOmitPCDebugInfoInDevelopment значение false
736 Если Rules.bMergeModules
738   Записывает в Rules.BuildEnvironment значение TargetBuildEnvironment.Unique
739   Записывает в Rules.LinkType значение TargetLinkType.Modular
740   Записывает в Rules.bStripExports значение true
744 Если Rules.bShaderCompilerWorkerTrace
746   Вызывает Rules.GlobalDefinitions.Add("USE_SHADER_COMPILER_WORKER_TRACE=1")
749 Иначе
750   Вызывает Rules.GlobalDefinitions.Add("USE_SHADER_COMPILER_WORKER_TRACE=0")
754 Если !Rules.bAllowGeneratedIniWhenCooked
756   Вызывает Rules.GlobalDefinitions.Add("DISABLE_GENERATED_INI_WHEN_COOKED=1")
759 Если !Rules.bAllowNonUFSIniWhenCooked
761   Вызывает Rules.GlobalDefinitions.Add("DISABLE_NONUFS_INI_WHEN_COOKED=1")
764 Если Rules.bDisableUnverifiedCertificates
766   Вызывает Rules.GlobalDefinitions.Add("DISABLE_UNVERIFIED_CERTIFICATE_LOADING=1")
769 Если Rules.bRequireObjectPtrForAddReferencedObjects
771   Вызывает Rules.GlobalDefinitions.Add("UE_REFERENCE_COLLECTOR_REQUIRE_OBJECTPTR=1")
777 Если !Rules.GlobalDefinitions.Any(x => x.StartsWith("WITH_VERSE_VM=", StringComparison.Ordinal))
779   Вызывает Rules.GlobalDefinitions.Add($"WITH_VERSE_VM={(Rules.bUseVerseBPVM ? 0 : 1)}")
784 Если Rules.OptedInModulePlatforms != null
787   Объявляет — List<string> DisallowedPlatformsAndGroups = Utils.MakeListOfUnsupportedPlatforms(Rules.OptedInModulePlatforms.ToList(), false, Logger);
791   Объявляет — BloomFilter bloomFilter = new();
792   Вызывает bloomFilter.AddRange(DisallowedPlatformsAndGroups)
794   Объявляет — DirectoryReference? ProjectDir = Rules.ProjectFile?.Directory;
797   Объявляет — List<PluginInfo> DisallowedPluginsList = [];
799   Перебор — foreach (PluginSet set in EnumeratePlugins())
801     Если set.ChoiceVersion == null
803       Переходит к следующей итерации — continue;
806     Объявляет — PluginInfo info = set.ChoiceVersion;
808     Объявляет — bool mightContain = false;
809     Если info.File.IsUnderDirectory(Unreal.EngineDirectory)
811       Объявляет — ReadOnlySpan<char> span = info.File.FullName.AsSpan(Unreal.EngineDirectory.FullName.Length + 1);
812       Если bloomFilter.MightContainSubString(span, Path.DirectorySeparatorChar)
814         Записывает в mightContain значение true
818     Если !mightContain && ProjectDir != null && info.File.IsUnderDirectory(ProjectDir)
820       Объявляет — ReadOnlySpan<char> span = info.File.FullName.AsSpan(ProjectDir.FullName.Length + 1);
821       Если bloomFilter.MightContainSubString(span, Path.DirectorySeparatorChar)
823         Записывает в mightContain значение true
827     Если mightContain
829       Если info.File.ContainsAnyNames(DisallowedPlatformsAndGroups, Unreal.EngineDirectory) || (ProjectDir != null && info.File.ContainsAnyNames(DisallowedPlatformsAndGroups, ProjectDir))
832         Вызывает DisallowedPluginsList.Add(info)
837   Вызывает DisallowedPluginsList.ForEach(x => Logger.LogDebug("Disallowing non-opted-in platform plugin {PluginFile}", x.File))
839   Вызывает Rules.DisablePlugins.AddRange(DisallowedPluginsList.Select(x => x.Name))
843 Если bValidateTarget
845   Объявляет — UEBuildPlatform Platform = UEBuildPlatform.GetBuildPlatform(Rules.Platform);
846   Вызывает Platform.ValidateTarget(Rules)
850 Если bValidateSDK
852   Вызывает ValidateSDKs(Rules)
856 Если Rules.LinkType != TargetLinkType.Monolithic && UEBuildPlatform.PlatformRequiresMonolithicBuilds(Rules.Platform)
858   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "{RulesName}: {RulesPlatform} does not support modular builds", Rules.Name, Rules.Platform);
861 Если IsTestTarget
863   Записывает в Rules значение TestTargetRules.Create(Rules, TargetInfo)
866 Возвращает Rules
```

<a id="sym-19854"></a>

## ValidateSDKs

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 869 · method

```
ValidateSDKs(TargetRules Rules)
```

AST · строки 869–904

```
873 Перебор — foreach (UnrealTargetPlatform Platform in UnrealTargetPlatform.GetValidPlatforms())
875   Если !Rules.IsSDKVersionRelevant(Platform)
877     Переходит к следующей итерации — continue;
880   Объявляет — UEBuildPlatformSDK? SDK = UEBuildPlatformSDK.GetSDKForPlatform(Platform.ToString());
881   Если SDK == null
883     Переходит к следующей итерации — continue;
886   Если SDK.bHasSDKOverride
889     Если !Rules.AllowsPerProjectSDKVersion()
891       Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Target {RulesName} is being built with a overridden {Platform} SDK version to '{SdkVersion}', but this target is not allowed - likely due to a modular build using a Shared BuildEnvironment. If this target doesn't care about SDK versions, set 'bAreTargetSDKVersionsRelevantOverride = false' in your Target.cs file. Be aware this could cause confusion with multiple targets fighting over shared modules.", Rules.Name, Platform, SDK.GetMainVersion());
896     Если Rules.ProjectFile == null || !SDK.ProjectsThatOverrodeSDK.Contains(Rules.ProjectFile)
898       Объявляет — string OverrideProject = SDK.ProjectsThatOverrodeSDK[0].GetFileNameWithoutAnyExtensions();
899       Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Target {RulesName} is using default {Platform} SDK version, but another target (probably {OverrideProject}) has overridden the SDK version to '{SdkVersion}'. If this target doesn't care about SDK versions, set 'bAreTargetSDKVersionsRelevantOverride = false' in your Target.cs file", Rules.Name, Platform, OverrideProject, SDK.GetMainVersion());
```

<a id="sym-19855"></a>

## CreateTargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 920 · method

```
CreateTargetRules(string TargetName, UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, UnrealArchitectures? Architectures, FileReference? ProjectFile, CommandLineArguments? Arguments, ILogger InLogger, bool IsTestTarget = false, TargetRulesValidationOptions ValidationOptions = TargetRulesValidationOptions.ValidateTargetAndSDK, UnrealIntermediateEnvironment IntermediateEnvironment = UnrealIntermediateEnvironment.Default)
```

AST · строки 920–969

```
922 Если IsTestTarget
924   Записывает в TargetName значение TargetDescriptor.GetTestedName(TargetName)
928 Объявляет — ILogger Logger = ProjectFileGenerator.bGenerateProjectFiles ? NullLogger.Instance : InLogger;
930 Обновляет Architectures операцией ??= с UnrealArchitectureConfig.ForPlatform(Platform).ActiveArchitectures(ProjectFile, TargetName)
932 Объявляет — bool bFoundTargetName = TargetNameToTargetFile.ContainsKey(TargetName);
933 Если bFoundTargetName == false
935   Если Parent == null
937     Объявляет — string ExceptionMessage = "Couldn't find target rules file for target '{TargetName}' in rules assembly '{RulesAssembly}'" + Environment.NewLine;
938     Обновляет ExceptionMessage операцией += с "Location: {AssemblyLocation}" + Environment.NewLine
939     Если TargetNameToTargetFile.Any()
941       Обновляет ExceptionMessage операцией += с "Target rules found:" + Environment.NewLine
942       Перебор — foreach (KeyValuePair<string, FileReference> entry in TargetNameToTargetFile)
944         Обновляет ExceptionMessage операцией += с "\t" + entry.Key + " - " + entry.Value + Environment.NewLine
948     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, ExceptionMessage, TargetName, CompiledAssembly?.FullName ?? "Unknown Assembly", CompiledAssembly?.Location ?? "Unknown Location");
952   Иначе
953     Возвращает Parent.CreateTargetRules(TargetName, Platform, Configuration, Architectures, ProjectFile, Arguments, Logger, IsTestTarget, ValidationOptions, IntermediateEnvironment)
958 Объявляет — string TargetTypeName = TargetName + "Target";
961 Объявляет — TargetRules? TargetRules = CreateTargetRulesInstance(TargetTypeName, new TargetInfo(TargetName, Platform, Configuration, Architectures, ProjectFile, Arguments, IntermediateEnvironment), Logger, IsTestTarget, ValidationOptions);
963 Если TargetRules == null
965   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Expecting to find a type to be declared in a target rules named '{TargetTypeName}'.  This type must derive from the 'TargetRules' type defined by UnrealBuildTool.", TargetTypeName);
968 Возвращает TargetRules
```

<a id="sym-19856"></a>

## GetTargetNameByType

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 980 · method

```
GetTargetNameByType(TargetType Type, UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, FileReference? ProjectFile, ILogger Logger)
```

AST · строки 980–1028

```
983 Объявляет — List<string> Matches = new List<string>();
984 Перебор — foreach (KeyValuePair<string, FileReference> TargetPair in TargetNameToTargetFile)
986   Объявляет — TargetRules? Rules = CreateTargetRulesInstance(TargetPair.Key + "Target", new TargetInfo(TargetPair.Key, Platform, Configuration, null, ProjectFile, null), Logger);
987   Если Rules != null && Rules.Type == Type && !Rules.bExplicitTargetForType
989     Вызывает Matches.Add(TargetPair.Key)
994 Если Matches.Count == 0
996   Если Parent == null
998     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Unable to find target of type '{Type}' for project '{1}'", Type, ProjectFile?.FullName ?? "NoProject");
1001   Иначе
1002     Возвращает Parent.GetTargetNameByType(Type, Platform, Configuration, ProjectFile, Logger)
1006 Иначе
1007   Если Matches.Count == 1
1009     Возвращает Matches[0]
1013   Объявляет — string KeyName = $"Default{Type}Target";
1014   Объявляет — string? DefaultTargetName;
1016   Объявляет — ConfigHierarchy EngineConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, ProjectFile?.Directory, Platform);
1017   Если EngineConfig.GetString("/Script/BuildSettings.BuildSettings", KeyName, out DefaultTargetName)
1020     Если Matches.Contains(DefaultTargetName)
1022       Возвращает DefaultTargetName
1026   Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "Found multiple targets with TargetType={Type}: {Matches}.\nSpecify a default with a {KeyName} entry in [/Script/BuildSettings.BuildSettings] section of your DefaultEngine.ini", Type, String.Join(", ", Matches), KeyName);
```

<a id="sym-19857"></a>

## EnumeratePlugins

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 1034 · method

```
EnumeratePlugins()
```

AST · строки 1034–1037

```
1036 Возвращает global::UnrealBuildTool.Plugins.FilterPlugins(EnumeratePluginsInternal())
```

<a id="sym-19858"></a>

## EnumeratePluginsInternal

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 1043 · method

```
EnumeratePluginsInternal()
```

AST · строки 1043–1053

```
1045 Если Parent == null
1047   Возвращает Plugins
1050 Иначе
1051   Возвращает Plugins.Concat(Parent.EnumeratePluginsInternal())
```

<a id="sym-19859"></a>

## TryGetContextForModule

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesAssembly.cs, строка 1058 · method

```
TryGetContextForModule(FileReference ModuleFile)
```

AST · строки 1058–1069

```
1060 Цикл — for (RulesAssembly? Assembly = this; Assembly != null; Assembly = Assembly.Parent)
1062   Если Assembly.ModuleFileToContext.TryGetValue(ModuleFile, out ModuleRulesContext? Context)
1064     Возвращает Context
1068 Возвращает null
```

<a id="sym-19860"></a>

## AddModuleRulesWithContext

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 37 · method

```
AddModuleRulesWithContext(DirectoryReference BaseDirectory, ModuleRulesContext ModuleContext, Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext)
```

AST · строки 37–44

```
39 Объявляет — IReadOnlyList<FileReference> RulesFiles = Rules.Get([BaseDirectory], Rules.RulesFileType.Module);
40 Перебор — foreach (FileReference RulesFile in RulesFiles)
42   Записывает в ModuleFileToContext[RulesFile] значение ModuleContext
```

<a id="sym-19861"></a>

## CreateEngineRulesAssembly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 70 · method

```
CreateEngineRulesAssembly(bool bUsePrecompiled, bool bSkipCompile, bool bForceCompile, ILogger Logger)
```

AST · строки 70–106

```
72 Под блокировкой — lock (EngineRulesAssemblyLock)
74   Если EngineRulesAssembly == null
77     Объявляет — using IDisposable _ = SingleInstanceMutex.Acquire(GlobalSingleInstanceMutex.GetUniqueMutexForPath("UnrealBuildTool_CreateTargetRulesAssembly", Unreal.EngineDirectory));
79     Объявляет — List<PluginInfo> EnginePlugins = [];
80     Объявляет — List<PluginInfo> MarketplacePlugins = [];
82     Объявляет — using ITimelineEvent ite = Timeline.ScopeEvent("EngineRulesPlugins");
83     Объявляет — DirectoryReference MarketplaceDirectory = DirectoryReference.Combine(Unreal.EngineDirectory, "Plugins", "Marketplace");
84     Перебор — foreach (PluginInfo PluginInfo in Plugins.ReadEnginePlugins(Unreal.EngineDirectory))
86       Если PluginInfo.File.IsUnderDirectory(MarketplaceDirectory)
88         Вызывает MarketplacePlugins.Add(PluginInfo)
91       Иначе
92         Вызывает EnginePlugins.Add(PluginInfo)
96     Записывает в EngineRulesAssembly значение CreateEngineRulesAssemblyInternal(Unreal.GetExtensionDirs(Unreal.EngineDirectory), ProjectFileGenerator.EngineRulesAssemblyName, EnginePlugins, Unreal.IsEngineInstalled() || bUsePrecompiled, bSkipCompile, bForceCompile, null, Logger)
98     Если MarketplacePlugins.Count > 0
100       Записывает в EngineRulesAssembly значение CreateMarketplaceRulesAssembly(MarketplacePlugins, Unreal.IsEngineInstalled() || bUsePrecompiled, bSkipCompile, bForceCompile, EngineRulesAssembly, Logger)
104   Возвращает EngineRulesAssembly
```

<a id="sym-19862"></a>

## CreateEngineRulesAssemblyInternal

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 120 · method

```
CreateEngineRulesAssemblyInternal(List<DirectoryReference> RootDirectories, string AssemblyPrefix, IReadOnlyList<PluginInfo> Plugins, bool bReadOnly, bool bSkipCompile, bool bForceCompile, RulesAssembly? Parent, ILogger Logger)
```

AST · строки 120–230

```
123 Объявляет — RulesScope Scope = new RulesScope("Engine", null);
124 Объявляет — RulesScope PluginsScope = new RulesScope("Engine Plugins", Scope);
125 Объявляет — RulesScope ProgramsScope = new RulesScope("Engine Programs", PluginsScope);
128 Объявляет — Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext = new Dictionary<FileReference, ModuleRulesContext>();
129 Объявляет — ModuleRulesContext DefaultModuleContext = new ModuleRulesContext(Scope, RootDirectories[0]);
130 Объявляет — List<FileReference> ProgramTargetFiles = new List<FileReference>();
134 Объявляет — using ITimelineEvent fdt = Timeline.ScopeEvent("EngineRulesFetchDirs");
136 Объявляет — List<DirectoryReference> populateDirs = [];
137 Перебор — foreach (PluginInfo info in Plugins)
139   Вызывает populateDirs.Add(DirectoryReference.Combine(info.Directory, "Source"))
140   Вызывает populateDirs.Add(DirectoryReference.Combine(info.Directory, "Tests"))
141   Перебор — foreach (FileReference ChildFile in info.ChildFiles)
143     Вызывает populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Source"))
144     Вызывает populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Tests"))
147 Перебор — foreach (DirectoryReference RootDirectory in RootDirectories)
149   Вызывает populateDirs.Add(DirectoryReference.Combine(RootDirectory, "Source"))
150   Вызывает populateDirs.Add(DirectoryReference.Combine(RootDirectory, "Shaders"))
152 Вызывает Rules.Populate(populateDirs)
155 Перебор — foreach (DirectoryReference RootDirectory in RootDirectories)
157   Область использования — using (GlobalTracer.Instance.BuildSpan("Finding engine modules").StartActive())
159     Вложенное определение — void AddEngineModuleRulesWithContext(DirectoryReference BaseDirectory, string SubDirectoryName, ModuleRulesContext BaseModuleContext, UHTModuleType? DefaultUHTModuleType, Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext)
174     Объявляет — DirectoryReference SourceDirectory = DirectoryReference.Combine(RootDirectory, "Source");
176     Вызывает AddEngineModuleRulesWithContext(SourceDirectory, "Runtime", DefaultModuleContext, UHTModuleType.EngineRuntime, ModuleFileToContext)
177     Вызывает AddEngineModuleRulesWithContext(SourceDirectory, "Developer", DefaultModuleContext, UHTModuleType.EngineDeveloper, ModuleFileToContext)
178     Вызывает AddEngineModuleRulesWithContext(SourceDirectory, "Editor", DefaultModuleContext, UHTModuleType.EngineEditor, ModuleFileToContext)
179     Вызывает AddEngineModuleRulesWithContext(SourceDirectory, "ThirdParty", DefaultModuleContext, UHTModuleType.EngineThirdParty, ModuleFileToContext)
180     Вызывает AddEngineModuleRulesWithContext(RootDirectory, "Shaders", DefaultModuleContext, UHTModuleType.EngineThirdParty, ModuleFileToContext)
185 Область использования — using (GlobalTracer.Instance.BuildSpan("Finding plugin modules").StartActive())
187   Объявляет — ModuleRulesContext PluginsModuleContext = new ModuleRulesContext(PluginsScope, RootDirectories[0]);
188   Записывает в PluginsModuleContext.bCanHotReload значение true
189   Вызывает FindModuleRulesForPlugins(Plugins, PluginsModuleContext, ModuleFileToContext)
191   Вызывает FindTestRulesForPlugins(Plugins, PluginsModuleContext, ModuleFileToContext, ProgramTargetFiles)
195 Объявляет — using ITimelineEvent erat = Timeline.ScopeEvent("EngineRulesAssembly");
196 Объявляет — DirectoryReference AssemblyDir = RootDirectories[0];
197 Объявляет — FileReference EngineAssemblyFileName = FileReference.Combine(AssemblyDir, "Intermediate", "Build", "BuildRules", AssemblyPrefix + "Rules" + FrameworkAssemblyExtension);
198 Объявляет — RulesAssembly EngineAssembly = new RulesAssembly(Scope, RootDirectories, Plugins, ModuleFileToContext, new List<FileReference>(), EngineAssemblyFileName, bContainsEngineModules: true, DefaultBuildSettings: DefaultEngineBuildSettingsVersion, bReadOnly: bReadOnly, bSkipCompile: bSkipCompile, bForceCompile: bForceCompile, Parent: Parent, Logger: Logger);
199 Вызывает erat.Finish()
201 Объявляет — using ITimelineEvent prat = Timeline.ScopeEvent("ProgramRulesAssembly");
202 Объявляет — Dictionary<FileReference, ModuleRulesContext> ProgramModuleFiles = new Dictionary<FileReference, ModuleRulesContext>();
203 Перебор — foreach (DirectoryReference RootDirectory in RootDirectories)
205   Объявляет — DirectoryReference SourceDirectory = DirectoryReference.Combine(RootDirectory, "Source");
206   Объявляет — DirectoryReference ProgramsDirectory = DirectoryReference.Combine(SourceDirectory, "Programs");
209   Объявляет — ModuleRulesContext ProgramsModuleContext = new ModuleRulesContext(ProgramsScope, RootDirectory);
210   Записывает в ProgramsModuleContext.DefaultUHTModuleType значение UHTModuleType.Program
212   Область использования — using (GlobalTracer.Instance.BuildSpan("Finding program modules").StartActive())
215     Вызывает AddModuleRulesWithContext(ProgramsDirectory, ProgramsModuleContext, ProgramModuleFiles)
218   Область использования — using (GlobalTracer.Instance.BuildSpan("Finding program targets").StartActive())
220     Вызывает ProgramTargetFiles.AddRange(Rules.Get([SourceDirectory], Rules.RulesFileType.Target))
225 Объявляет — FileReference ProgramAssemblyFileName = FileReference.Combine(AssemblyDir, "Intermediate", "Build", "BuildRules", AssemblyPrefix + "ProgramRules" + FrameworkAssemblyExtension);
226 Объявляет — RulesAssembly ProgramAssembly = new RulesAssembly(ProgramsScope, RootDirectories, new List<PluginInfo>().AsReadOnly(), ProgramModuleFiles, ProgramTargetFiles, ProgramAssemblyFileName, bContainsEngineModules: false, DefaultBuildSettings: DefaultEngineBuildSettingsVersion, bReadOnly: bReadOnly, bSkipCompile: bSkipCompile, bForceCompile: bForceCompile, Parent: EngineAssembly, Logger: Logger);
229 Возвращает ProgramAssembly
```

<a id="sym-19863"></a>

## CreateMarketplaceRulesAssembly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 242 · method

```
CreateMarketplaceRulesAssembly(IReadOnlyList<PluginInfo> Plugins, bool bReadOnly, bool bSkipCompile, bool bForceCompile, RulesAssembly Parent, ILogger Logger)
```

AST · строки 242–278

```
244 Объявляет — RulesScope MarketplaceScope = new RulesScope("Marketplace", Parent.Scope);
248 Объявляет — List<DirectoryReference> populateDirs = [];
249 Перебор — foreach (PluginInfo info in Plugins)
251   Вызывает populateDirs.Add(DirectoryReference.Combine(info.Directory, "Source"))
252   Вызывает populateDirs.Add(DirectoryReference.Combine(info.Directory, "Tests"))
253   Перебор — foreach (FileReference ChildFile in info.ChildFiles)
255     Вызывает populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Source"))
256     Вызывает populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Tests"))
259 Вызывает Rules.Populate(populateDirs)
263 Объявляет — Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext = new Dictionary<FileReference, ModuleRulesContext>();
264 Область использования — using (GlobalTracer.Instance.BuildSpan("Finding marketplace plugin modules").StartActive())
266   Объявляет — ModuleRulesContext PluginsModuleContext = new ModuleRulesContext(MarketplaceScope, Unreal.EngineDirectory);
267   Вызывает FindModuleRulesForPlugins(Plugins, PluginsModuleContext, ModuleFileToContext)
271 Объявляет — RulesAssembly Result = Parent;
272 Если ModuleFileToContext.Count > 0
274   Объявляет — FileReference AssemblyFileName = FileReference.Combine(Unreal.WritableEngineDirectory, "Intermediate", "Build", "BuildRules", "MarketplaceRules.dll");
275   Записывает в Result значение new RulesAssembly(MarketplaceScope, new List<DirectoryReference> { DirectoryReference.Combine(Unreal.EngineDirectory, "Plugins", "Marketplace") }, Plugins, ModuleFileToContext, new List<FileReference>(), AssemblyFileName, bContainsEngineModules: true, DefaultBuildSettings: null, bReadOnly: bReadOnly, bSkipCompile: bSkipCompile, bForceCompile: bForceCompile, Parent: Parent, Logger: Logger)
277 Возвращает Result
```

<a id="sym-19864"></a>

## CreateProjectRulesAssembly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 289 · method

```
CreateProjectRulesAssembly(FileReference ProjectFileName, bool bUsePrecompiled, bool bSkipCompile, bool bForceCompile, ILogger Logger)
```

AST · строки 289–406

```
292 Возвращает LoadedAssemblyMap.GetOrAdd(ProjectFileName, new Lazy<RulesAssembly>(() => { // Prevent multiple conflicting processes building rules assembly at the same time using IDisposable _ = SingleInstanceMutex.Acquire(GlobalSingleInstanceMutex.GetUniqueMutexForPath("UnrealBuildTool_CreateTargetRulesAssembly", ProjectFileName)); Logger.LogTrace("Creating project rules assembly for {Project}...", ProjectFileName); ProjectDescriptor Project = ProjectDescriptor.FromFile(ProjectFileName); // Create the parent assembly RulesAssembly Parent = CreateEngineRulesAssembly(bUsePrecompiled, bSkipCompile, bForceCompile, Logger); using ITimelineEvent ite = Timeline.ScopeEvent("ProjectRulesAssembly"); DirectoryReference MainProjectDirectory = ProjectFileName.Directory; //DirectoryReference MainProjectSourceDirectory = DirectoryReference.Combine(MainProjectDirectory, "Source"); // Create a scope for things in this assembly RulesScope Scope = new RulesScope("Project", Parent.Scope); // Create a new context for modules created by this assembly ModuleRulesContext DefaultModuleContext = new ModuleRulesContext(Scope, MainProjectDirectory); DefaultModuleContext.bCanBuildDebugGame = true; DefaultModuleContext.bCanHotReload = true; DefaultModuleContext.bClassifyAsGameModuleForUHT = true; DefaultModuleContext.bCanUseForSharedPCH = false; // gather modules from project and platforms Dictionary<FileReference, ModuleRulesContext> ModuleFiles = new Dictionary<FileReference, ModuleRulesContext>(); List<FileReference> TargetFiles = new List<FileReference>(); // Find all the project directories List<DirectoryReference> ProjectDirectories = Unreal.GetExtensionDirs(ProjectFileName.Directory); if (Project.AdditionalRootDirectories != null) { ProjectDirectories.AddRange(Project.AdditionalRootDirectories); } // Find all the project plugins List<PluginInfo> ProjectPlugins = new List<PluginInfo>(); ProjectPlugins.AddRange(Plugins.ReadProjectPlugins(MainProjectDirectory)); // Add the project's additional plugin directories plugins too
				if (Project.AdditionalPluginDirectories != null)
				{
					foreach (DirectoryReference AdditionalPluginDirectory in Project.AdditionalPluginDirectories)
					{
						ProjectPlugins.AddRange(Plugins.ReadAdditionalPlugins(AdditionalPluginDirectory, Logger));
					}
				}

				// We want to prefetch the directories in one call to make it go as wide as possible against filesystem
				{
					List<DirectoryReference> populateDirs = [];
					foreach (PluginInfo info in ProjectPlugins)
					{
						populateDirs.Add(DirectoryReference.Combine(info.Directory, "Source"));
						populateDirs.Add(DirectoryReference.Combine(info.Directory, "Tests"));
						foreach (FileReference ChildFile in info.ChildFiles)
						{
							populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Source"));
							populateDirs.Add(DirectoryReference.Combine(ChildFile.Directory, "Tests"));
						}
					}
					foreach (DirectoryReference RootDirectory in ProjectDirectories)
					{
						populateDirs.Add(DirectoryReference.Combine(RootDirectory, "Source"));
						populateDirs.Add(DirectoryReference.Combine(RootDirectory, "Intermediate", "Source"));
					}
					Rules.Populate(populateDirs);
				}

				// Find all the rules/plugins under the project source directories
				foreach (DirectoryReference ProjectDirectory in ProjectDirectories)
				{
					DirectoryReference ProjectSourceDirectory = DirectoryReference.Combine(ProjectDirectory, "Source");
					AddModuleRulesWithContext(ProjectSourceDirectory, DefaultModuleContext, ModuleFiles);
					TargetFiles.AddRange(Rules.Get([ProjectSourceDirectory], Rules.RulesFileType.Target));
				}

				Logger.LogTrace(" Found {Count} Plugins:", ProjectPlugins.Count);
				ProjectPlugins.ForEach(x => { Logger.LogTrace("  {Plugin}", x.File); });

				// Find all the plugin module rules as well as plugin test target and module rules
				FindModuleRulesForPlugins(ProjectPlugins, DefaultModuleContext, ModuleFiles);
				FindTestRulesForPlugins(ProjectPlugins, DefaultModuleContext, ModuleFiles, TargetFiles);

				Logger.LogTrace(" Found {Count} Modules:", ModuleFiles.Count);
				foreach (KeyValuePair<FileReference, ModuleRulesContext> Item in ModuleFiles)
				{
					Logger.LogTrace("  {Module}", Item.Key);
				}

				// Add the games project's intermediate source folder DirectoryReference ProjectIntermediateSourceDirectory = DirectoryReference.Combine(MainProjectDirectory, "Intermediate", "Source"); if (DirectoryReference.Exists(ProjectIntermediateSourceDirectory)) { AddModuleRulesWithContext(ProjectIntermediateSourceDirectory, DefaultModuleContext, ModuleFiles); TargetFiles.AddRange(Rules.Get([ProjectIntermediateSourceDirectory], Rules.RulesFileType.Target)); } RulesAssembly ProjectRulesAssembly; // Compile the assembly. If there are no module or target files, just use the parent assembly. FileReference AssemblyFileName = FileReference.Combine(MainProjectDirectory, "Intermediate", "Build", "BuildRules", ProjectFileName.GetFileNameWithoutExtension() + "ModuleRules" + FrameworkAssemblyExtension); if (ModuleFiles.Count == 0 && TargetFiles.Count == 0 && ProjectPlugins.Count == 0) { ProjectRulesAssembly = Parent; } else { ProjectRulesAssembly = new RulesAssembly(Scope, new List<DirectoryReference> { MainProjectDirectory }, ProjectPlugins, ModuleFiles, TargetFiles, AssemblyFileName, bContainsEngineModules: false, DefaultBuildSettings: null, bReadOnly: Unreal.IsProjectInstalled(), bSkipCompile: bSkipCompile, bForceCompile: bForceCompile, Parent: Parent, Logger: Logger); } return ProjectRulesAssembly; })).Value
```

<a id="sym-19865"></a>

## CreatePluginRulesAssembly

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 419 · method

```
CreatePluginRulesAssembly(FileReference PluginFileName, bool bSkipCompile, bool bForceCompile, RulesAssembly Parent, bool bBuildPluginAsLocal, bool bContainsEngineModules, ILogger Logger)
```

AST · строки 419–473

```
422 Возвращает LoadedAssemblyMap.GetOrAdd(PluginFileName, new Lazy<RulesAssembly>(() => { // Prevent multiple conflicting processes building rules assembly at the same time using IDisposable _ = SingleInstanceMutex.Acquire(GlobalSingleInstanceMutex.GetUniqueMutexForPath("UnrealBuildTool_CreateTargetRulesAssembly", PluginFileName)); Logger.LogTrace("Creating plugin rules assembly for {Plugin}...", PluginFileName); // Find all the rules source files Dictionary<FileReference, ModuleRulesContext> ModuleFiles = new Dictionary<FileReference, ModuleRulesContext>(); List<FileReference> TargetFiles = new List<FileReference>(); // Create a list of plugins for this assembly. We need to override the parent plugin, if it exists, due to overriding the // setting for bClassifyAsGameModuleForUHT below. List<PluginInfo> ForeignPlugins = new List<PluginInfo>(); if (!Parent.EnumeratePlugins().Any(x => x.ChoiceVersion != null && x.ChoiceVersion.File == PluginFileName && x.ChoiceVersion.Type == PluginType.Engine)) { PluginInfo ForeignPluginInfo = new PluginInfo(PluginFileName, PluginType.External) { bExplicitPluginTarget = true }; ForeignPlugins.Add(ForeignPluginInfo); } Logger.LogTrace(" Found {Count} ForeignPlugins:", ForeignPlugins.Count); ForeignPlugins.ForEach(x => { Logger.LogTrace("  {ForeignPlugin}", x.File); }); // Create a new scope for the plugin. It should not reference anything else. RulesScope Scope = new RulesScope("Plugin", Parent.Scope); // Find all the modules ModuleRulesContext PluginModuleContext = new ModuleRulesContext(Scope, PluginFileName.Directory); PluginModuleContext.bClassifyAsGameModuleForUHT = !bContainsEngineModules; if (bBuildPluginAsLocal) { PluginModuleContext.bCanBuildDebugGame = true; PluginModuleContext.bCanHotReload = true; PluginModuleContext.bClassifyAsGameModuleForUHT = true; PluginModuleContext.bCanUseForSharedPCH = false; } FindModuleRulesForPlugins(ForeignPlugins, PluginModuleContext, ModuleFiles); Logger.LogTrace(" Found {Count} Modules:", ModuleFiles.Count); foreach (KeyValuePair<FileReference, ModuleRulesContext> Item in ModuleFiles) { Logger.LogTrace("  {Module}", Item.Key); } // Compile the assembly FileReference AssemblyFileName = FileReference.Combine(PluginFileName.Directory, "Intermediate", "Build", "BuildRules", Path.GetFileNameWithoutExtension(PluginFileName.FullName) + "ModuleRules" + FrameworkAssemblyExtension); return new RulesAssembly(Scope, new List<DirectoryReference> { PluginFileName.Directory }, ForeignPlugins, ModuleFiles, TargetFiles, AssemblyFileName, bContainsEngineModules, DefaultBuildSettings: null, bReadOnly: false, bSkipCompile: bSkipCompile, bForceCompile: bForceCompile, Parent: Parent, Logger: Logger); })).Value
```

<a id="sym-19866"></a>

## FindModuleRulesForPlugins

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 511 · method

```
FindModuleRulesForPlugins(IReadOnlyList<PluginInfo> Plugins, ModuleRulesContext DefaultContext, Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext)
```

AST · строки 511–517

```
513 Перебор — foreach (PluginInfo Plugin in Plugins)
515   Вызывает FindModuleRulesForPluginInFolder(Plugin, "Source", DefaultContext, ModuleFileToContext)
```

<a id="sym-19867"></a>

## FindTestRulesForPlugins

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 526 · method

```
FindTestRulesForPlugins(IReadOnlyList<PluginInfo> Plugins, ModuleRulesContext DefaultContext, Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext, List<FileReference> TargetFiles)
```

AST · строки 526–533

```
528 Перебор — foreach (PluginInfo Plugin in Plugins)
530   Вызывает FindModuleRulesForPluginInFolder(Plugin, "Tests", DefaultContext, ModuleFileToContext)
531   Вызывает TargetFiles.AddRange(Rules.Get([DirectoryReference.Combine(Plugin.Directory, "Tests")], Rules.RulesFileType.Target))
```

<a id="sym-19868"></a>

## FindModuleRulesForPluginInFolder

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 542 · method

```
FindModuleRulesForPluginInFolder(PluginInfo Plugin, string Folder, ModuleRulesContext DefaultContext, Dictionary<FileReference, ModuleRulesContext> ModuleFileToContext)
```

AST · строки 542–557

```
544 Объявляет — List<FileReference> PluginModuleFiles = [];
545 Вызывает PluginModuleFiles.AddRange(Rules.Get([DirectoryReference.Combine(Plugin.Directory, Folder)], Rules.RulesFileType.Module))
546 Перебор — foreach (FileReference ChildFile in Plugin.ChildFiles)
548   Вызывает PluginModuleFiles.AddRange(Rules.Get([DirectoryReference.Combine(ChildFile.Directory, Folder)], Rules.RulesFileType.Module))
550 Перебор — foreach (FileReference ModuleFile in PluginModuleFiles)
552   Объявляет — ModuleRulesContext PluginContext = new ModuleRulesContext(DefaultContext);
553   Записывает в PluginContext.DefaultOutputBaseDir значение Plugin.Directory
554   Записывает в PluginContext.Plugin значение Plugin
555   Записывает в ModuleFileToContext[ModuleFile] значение PluginContext
```

<a id="sym-19869"></a>

## GetFileNameFromType

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesCompiler.cs, строка 564 · method

```
GetFileNameFromType(Type ExistingType)
```

AST · строки 564–580

```
566 Объявляет — FileReference? FileName;
567 Если EngineRulesAssembly != null && EngineRulesAssembly.TryGetFileNameFromType(ExistingType, out FileName)
569   Возвращает FileName.FullName
572 Перебор — foreach (Lazy<RulesAssembly> RulesAssembly in LoadedAssemblyMap.Values)
574   Если RulesAssembly.Value.TryGetFileNameFromType(ExistingType, out FileName)
576     Возвращает FileName.FullName
579 Возвращает null
```

<a id="sym-19870"></a>

## SettingInfo

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 24 · method

```
SettingInfo(string Name, Type Type, List<string> Description)
```

Границы Ctags · строки 24–29

```
26 Записывает в this.Name значение Name
27 Записывает в this.Type значение Type
28 Записывает в this.Description значение Description
```

<a id="sym-19871"></a>

## WriteDocumentation

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 32 · method

```
WriteDocumentation(Type RulesType, FileReference OutputFile, ILogger Logger)
```

AST · строки 32–117

```
35 Объявляет — FileReference InputDocumentationFile = new FileReference(Assembly.GetExecutingAssembly().Location).ChangeExtension(".xml");
36 Если !FileReference.Exists(InputDocumentationFile)
38   Выбрасывает исключение — throw new BuildException("Generated assembly documentation not found at {0}.", InputDocumentationFile);
42 Объявляет — XmlDocument InputDocumentation = new XmlDocument();
43 Вызывает InputDocumentation.Load(InputDocumentationFile.FullName)
46 Объявляет — List<SettingInfo> ReadOnlySettings = new List<SettingInfo>();
47 Объявляет — List<SettingInfo> ReadWriteSettings = new List<SettingInfo>();
50 Перебор — foreach (FieldInfo Field in RulesType.GetFields(BindingFlags.Instance | BindingFlags.SetProperty | BindingFlags.Public))
52   Если !Field.FieldType.IsClass || !Field.FieldType.Name.EndsWith("TargetRules", StringComparison.Ordinal)
54     Объявляет — List<string>? Lines;
55     Если TryGetXmlComment(InputDocumentation, Field, Logger, out Lines)
57       Объявляет — SettingInfo Setting = new SettingInfo(Field.Name, Field.FieldType, Lines);
58       Если Field.IsInitOnly
60         Вызывает ReadOnlySettings.Add(Setting)
63       Иначе
64         Вызывает ReadWriteSettings.Add(Setting)
71 Перебор — foreach (PropertyInfo Property in RulesType.GetProperties(BindingFlags.Instance | BindingFlags.SetProperty | BindingFlags.Public))
73   Если !Property.PropertyType.IsClass || !Property.PropertyType.Name.EndsWith("TargetRules", StringComparison.Ordinal)
75     Объявляет — List<string>? Lines;
76     Если TryGetXmlComment(InputDocumentation, Property, Logger, out Lines)
78       Объявляет — SettingInfo Setting = new SettingInfo(Property.Name, Property.PropertyType, Lines);
79       Если Property.SetMethod == null
81         Вызывает ReadOnlySettings.Add(Setting)
84       Иначе
85         Вызывает ReadWriteSettings.Add(Setting)
92 Если FileReference.Exists(OutputFile)
94   Вызывает FileReference.MakeWriteable(OutputFile)
97 Иначе
98   Вызывает DirectoryReference.CreateDirectory(OutputFile.Directory)
102 Если OutputFile.HasExtension(".udn")
104   Вызывает WriteDocumentationUDN(OutputFile, ReadOnlySettings, ReadWriteSettings)
106 Иначе
106   Если OutputFile.HasExtension(".html")
108     Вызывает WriteDocumentationHTML(OutputFile, ReadOnlySettings, ReadWriteSettings)
111   Иначе
112     Выбрасывает исключение — throw new BuildException("Unable to detect format from extension of output file ({0})", OutputFile);
116 Вызывает Logger.LogInformation("Written documentation to {OutputFile}.", OutputFile)
```

<a id="sym-19872"></a>

## WriteDocumentationUDN

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 119 · method

```
WriteDocumentationUDN(FileReference OutputFile, List<SettingInfo> ReadOnlySettings, List<SettingInfo> ReadWriteSettings)
```

AST · строки 119–150

```
122 Область использования — using (StreamWriter Writer = new StreamWriter(OutputFile.FullName))
124   Вызывает Writer.WriteLine("Availability: NoPublish")
125   Вызывает Writer.WriteLine("Title: Build Configuration Properties Page")
126   Вызывает Writer.WriteLine("Crumbs:")
127   Вызывает Writer.WriteLine("Description: This is a procedurally generated markdown page.")
128   Вызывает Writer.WriteLine("Version: {0}.{1}", ReadOnlyBuildVersion.Current.MajorVersion, ReadOnlyBuildVersion.Current.MinorVersion)
129   Вызывает Writer.WriteLine("")
130   Если ReadOnlySettings.Count > 0
132     Вызывает Writer.WriteLine("### Read-Only Properties")
133     Вызывает Writer.WriteLine()
134     Перебор — foreach (SettingInfo Field in ReadOnlySettings)
136       Вызывает WriteFieldUDN(Field, Writer)
138     Вызывает Writer.WriteLine()
140   Если ReadWriteSettings.Count > 0
142     Вызывает Writer.WriteLine("### Read/Write Properties")
143     Перебор — foreach (SettingInfo Field in ReadWriteSettings)
145       Вызывает WriteFieldUDN(Field, Writer)
147     Вызывает Writer.WriteLine("")
```

<a id="sym-19873"></a>

## TryGetXmlComment

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 160 · method

```
TryGetXmlComment(XmlDocument Documentation, FieldInfo Field, ILogger Logger, [NotNullWhen(true)] out List<string>? Lines)
```

AST · строки 160–163

```
162 Возвращает TryGetXmlComment(Documentation, $"F:{Field.DeclaringType}.{Field.Name}", Logger, out Lines)
```

<a id="sym-19874"></a>

## TryGetXmlComment

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 173 · method

```
TryGetXmlComment(XmlDocument Documentation, PropertyInfo Property, ILogger Logger, [NotNullWhen(true)] out List<string>? Lines)
```

AST · строки 173–176

```
175 Возвращает TryGetXmlComment(Documentation, $"P:{Property.DeclaringType}.{Property.Name}", Logger, out Lines)
```

<a id="sym-19875"></a>

## TryGetXmlComment

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 186 · method

```
TryGetXmlComment(XmlDocument Documentation, MemberInfo Member, ILogger Logger, [NotNullWhen(true)] out List<string>? Lines)
```

AST · строки 186–200

```
188 Если Member is FieldInfo
190   Возвращает TryGetXmlComment(Documentation, (Member as FieldInfo)!, Logger, out Lines)
192 Иначе
192   Если Member is PropertyInfo
194     Возвращает TryGetXmlComment(Documentation, (Member as PropertyInfo)!, Logger, out Lines)
197 Записывает в Lines значение null
199 Возвращает false
```

<a id="sym-19876"></a>

## TryGetXmlComment

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 210 · method

```
TryGetXmlComment(XmlDocument Documentation, string MemberName, ILogger Logger, [NotNullWhen(true)] out List<string>? Lines)
```

AST · строки 210–270

```
212 Объявляет — HashSet<string> VisitedProperties = new HashSet<string>(StringComparer.Ordinal);
214 Объявляет — bool bExclude = false;
216 Объявляет — XmlNode? Node = null;
217 Цикл — for (; ; )
220   Объявляет — string XmlMemberName = MemberName.Replace('+', '.');
222   Записывает в Node значение Documentation.SelectSingleNode($"//member[@name='{XmlMemberName}']/exclude")
223   Если Node != null
225     Записывает в bExclude значение true
226     Выходит из ближайшего цикла или switch — break;
229   Записывает в Node значение Documentation.SelectSingleNode($"//member[@name='{XmlMemberName}']/summary")
230   Если Node != null
232     Выходит из ближайшего цикла или switch — break;
235   Объявляет — XmlNode? InheritNode = Documentation.SelectSingleNode($"//member[@name='{XmlMemberName}']/inheritdoc/@cref");
236   Если InheritNode == null || !VisitedProperties.Add(InheritNode.InnerText)
238     Выходит из ближайшего цикла или switch — break;
241   Записывает в MemberName значение InheritNode.InnerText
244 Если Node != null && !bExclude
247   Объявляет — List<string> NewLines = new List<string>(Node.InnerText.Trim().Split('\n').Select(x => x.Trim()));
248   Цикл — for (int Idx = NewLines.Count - 1; Idx > 0; Idx--)
250     Если NewLines[Idx - 1].Length > 0 && !NewLines[Idx].StartsWith("*", StringComparison.Ordinal) && !NewLines[Idx].StartsWith("-", StringComparison.Ordinal)
252       Обновляет NewLines[Idx - 1] операцией += с " " + NewLines[Idx]
253       Вызывает NewLines.RemoveAt(Idx)
257   Если NewLines.Count > 0
259     Записывает в Lines значение NewLines
260     Возвращает true
264 Если !bExclude
266   Вызывает Logger.LogWarning("Missing XML comment for {Member}", Regex.Replace(MemberName, @"^[A-Z]:", ""))
268 Записывает в Lines значение null
269 Возвращает false
```

<a id="sym-19877"></a>

## WriteFieldUDN

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 272 · method

```
WriteFieldUDN(SettingInfo Field, TextWriter Writer)
```

AST · строки 272–301

```
285 Объявляет — List<string> Lines = Field.Description;
288 Вызывает Writer.WriteLine("$ {0} ({1}): {2}", Field.Name, GetPrettyTypeName(Field.Type), Lines[0])
289 Цикл — for (int Idx = 1; Idx < Lines.Count; Idx++)
291   Если Lines[Idx].StartsWith("*", StringComparison.Ordinal) || Lines[Idx].StartsWith("-", StringComparison.Ordinal)
293     Вызывает Writer.WriteLine("        * {0}", Lines[Idx].Substring(1).TrimStart())
296   Иначе
297     Вызывает Writer.WriteLine("    * {0}", Lines[Idx])
300 Вызывает Writer.WriteLine()
```

<a id="sym-19878"></a>

## WriteDocumentationHTML

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 303 · method

```
WriteDocumentationHTML(FileReference OutputFile, List<SettingInfo> ReadOnlySettings, List<SettingInfo> ReadWriteSettings)
```

AST · строки 303–332

```
305 Область использования — using (StreamWriter Writer = new StreamWriter(OutputFile.FullName))
307   Вызывает Writer.WriteLine("<html>")
308   Вызывает Writer.WriteLine("  <body>")
309   Если ReadOnlySettings.Count > 0
311     Вызывает Writer.WriteLine("    <h2>Read-Only Properties</h2>")
312     Вызывает Writer.WriteLine("    <dl>")
313     Перебор — foreach (SettingInfo Setting in ReadOnlySettings)
315       Вызывает WriteFieldHTML(Setting, Writer)
317     Вызывает Writer.WriteLine("    </dl>")
319   Если ReadWriteSettings.Count > 0
321     Вызывает Writer.WriteLine("    <h2>Read/Write Properties</h2>")
322     Вызывает Writer.WriteLine("    <dl>")
323     Перебор — foreach (SettingInfo Setting in ReadWriteSettings)
325       Вызывает WriteFieldHTML(Setting, Writer)
327     Вызывает Writer.WriteLine("    </dl>")
329   Вызывает Writer.WriteLine("  </body>")
330   Вызывает Writer.WriteLine("</html>")
```

<a id="sym-19879"></a>

## WriteFieldHTML

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 334 · method

```
WriteFieldHTML(SettingInfo Setting, TextWriter Writer)
```

AST · строки 334–379

```
348 Объявляет — List<string> Lines = Setting.Description;
349 Если Lines.Count > 0
351   Вызывает Writer.WriteLine("      <dt>{0} ({1})</dt>", Setting.Name, GetPrettyTypeName(Setting.Type))
353   Если Lines.Count == 1
355     Вызывает Writer.WriteLine("      <dd>{0}</dd>", Lines[0])
358   Иначе
359     Вызывает Writer.WriteLine("      <dd>")
360     Цикл — for (int Idx = 0; Idx < Lines.Count; Idx++)
362       Если Lines[Idx].StartsWith("*", StringComparison.Ordinal) || Lines[Idx].StartsWith("-", StringComparison.Ordinal)
364         Вызывает Writer.WriteLine("        <ul>")
365         Цикл — for (; Idx < Lines.Count && (Lines[Idx].StartsWith("*", StringComparison.Ordinal) || Lines[Idx].StartsWith("-", StringComparison.Ordinal)); Idx++)
367           Вызывает Writer.WriteLine("          <li>{0}</li>", Lines[Idx].Substring(1).TrimStart())
369         Вызывает Writer.WriteLine("        </ul>")
372       Иначе
373         Вызывает Writer.WriteLine("        {0}", Lines[Idx])
376     Вызывает Writer.WriteLine("      </dd>")
```

<a id="sym-19880"></a>

## GetPrettyTypeName

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesDocumentation.cs, строка 381 · method

```
GetPrettyTypeName(Type FieldType)
```

AST · строки 381–391

```
383 Если FieldType.IsGenericType
385   Возвращает String.Format("{0}&lt;{1}&gt;", FieldType.Name.Substring(0, FieldType.Name.IndexOf('`', StringComparison.Ordinal)), String.Join(", ", FieldType.GenericTypeArguments.Select(x => GetPrettyTypeName(x))))
388 Иначе
389   Возвращает FieldType.Name
```

<a id="sym-19881"></a>

## RulesScope

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesScope.cs, строка 27 · method

```
RulesScope(string Name, RulesScope? Parent)
```

Границы Ctags · строки 27–31

```
29 Записывает в this.Name значение Name
30 Записывает в this.Parent значение Parent
```

<a id="sym-19882"></a>

## Contains

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesScope.cs, строка 38 · method

```
Contains(RulesScope Other)
```

AST · строки 38–48

```
40 Цикл — for (RulesScope? Scope = this; Scope != null; Scope = Scope.Parent)
42   Если Scope == Other
44     Возвращает true
47 Возвращает false
```

<a id="sym-19883"></a>

## FormatHierarchy

Source/Programs/UnrealBuildTool/Configuration/Rules/RulesScope.cs, строка 54 · method

```
FormatHierarchy()
```

AST · строки 54–64

```
56 Если Parent == null
58   Возвращает Name
61 Иначе
62   Возвращает String.Format("{0} -> {1}", Name, Parent.FormatHierarchy())
```

<a id="sym-19884"></a>

## GetDeprecationDefine

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 483 · method

```
GetDeprecationDefine(EngineIncludeOrderVersion inTestVersion, EngineIncludeOrderVersion inVersion)
```

AST · строки 483–483

```
483 Результат выражения — $"{GetDeprecationDefine(inTestVersion)}={(inVersion < inTestVersion ? "1" : "0")}"
```

<a id="sym-19885"></a>

## GetAllDeprecationDefines

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 489 · method

```
GetAllDeprecationDefines()
```

AST · строки 489–493

```
489 Результат выражения — Enum.GetValues<EngineIncludeOrderVersion>() .Where(x => x >= EngineIncludeOrderVersion.Oldest) .Select(GetDeprecationDefine) .Distinct() .Order()
```

<a id="sym-19886"></a>

## GetLatestDeprecationDefine

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 510 · method

```
GetLatestDeprecationDefine()
```

AST · строки 510–510

```
510 Результат выражения — GetDeprecationDefine(EngineIncludeOrderVersion.Latest)
```

<a id="sym-19887"></a>

## GetProperty

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 537 · method

```
GetProperty(string name)
```

AST · строки 537–544

```
539 Если _properties.TryGetValue(name, out string? value)
541   Возвращает value
543 Возвращает Environment.GetEnvironmentVariable(name)
```

<a id="sym-19888"></a>

## SetProperty

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 560 · method

```
SetProperty(string name, string value)
```

AST · строки 560–560

```
560 Записывает в _properties[name] значение value
```

<a id="sym-19889"></a>

## RemoveProperty

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 565 · method

```
RemoveProperty(string name)
```

AST · строки 565–565

```
565 Записывает в _properties[name] значение null
```

<a id="sym-19890"></a>

## IsNameOverriden

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 618 · method

```
IsNameOverriden()
```

AST · строки 618–618

```
618 Результат выражения — !String.IsNullOrEmpty(NameOverride)
```

<a id="sym-19891"></a>

## IsSDKVersionRelevant

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3012 · method

```
IsSDKVersionRelevant(UnrealTargetPlatform sdkPlatform)
```

AST · строки 3012–3034

```
3015 Если Platform == sdkPlatform
3017   Возвращает true
3021 Если bAreTargetSDKVersionsRelevantOverride != null
3023   Возвращает bAreTargetSDKVersionsRelevantOverride.Value
3027 Если Type == global::UnrealBuildTool.TargetType.Program || Type == global::UnrealBuildTool.TargetType.Editor
3029   Возвращает bUsesTargetSDKs
3033 Возвращает false
```

<a id="sym-19892"></a>

## AllowsPerProjectSDKVersion

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3046 · method

```
AllowsPerProjectSDKVersion()
```

AST · строки 3046–3050

```
3049 Возвращает LinkType == TargetLinkType.Monolithic || BuildEnvironment == TargetBuildEnvironment.Unique || bAllowSDKOverrideModulesWithSharedEnvironment
```

<a id="sym-19893"></a>

## ShouldIgnorePluginDependency

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3056 · method

```
ShouldIgnorePluginDependency(PluginInfo parentInfo, PluginReferenceDescriptor descriptor)
```

AST · строки 3056–3056

```
3056 Результат выражения — false
```

<a id="sym-19894"></a>

## ReportMergedModules

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3061 · method

```
ReportMergedModules(Dictionary<string, IEnumerable<ModuleRules>> ModuleGroups, Dictionary<string, Dictionary<string, List<string>>> RootPluginUsage)
```

AST · строки 3061–3061

```
3061 Пустое тело функции.
```

<a id="sym-19895"></a>

## RequiresUniqueEnvironment

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3072 · method

```
RequiresUniqueEnvironment(RulesAssembly rulesAssembly, CommandLineArguments? arguments, Dictionary<string, (string?, string?)> propNamesThatRequireUnique, [NotNullWhen(true)] out string? baseTargetName)
```

AST · строки 3072–3166

```
3074 Записывает в baseTargetName значение null
3076 Объявляет — TargetRules thisRules = this;
3078 Если thisRules.bOverrideBuildEnvironment
3080   Возвращает false
3084 Выбор ветви — switch (thisRules.Type)
3085   Операция — { case TargetType.Game: baseTargetName = "UnrealGame"; break; case TargetType.Editor: baseTargetName = "UnrealEditor"; break; case TargetType.Client: baseTargetName = "UnrealClient"; break; case TargetType.Server: baseTargetName = "UnrealServer"; break; default: return false; }
3104 Объявляет — TargetRules baseRules = rulesAssembly.CreateTargetRules(baseTargetName, thisRules.Platform, thisRules.Configuration, thisRules.Architectures, null, arguments, Logger, IntermediateEnvironment: thisRules.IntermediateEnvironment, ValidationOptions: TargetRulesValidationOptions.ValidateTargetOnly);
3107 Объявляет — object[] baseObjects = baseRules.GetConfigurableObjects().ToArray();
3108 Объявляет — object[] thisObjects = GetConfigurableObjects().ToArray();
3109 Если baseObjects.Length != thisObjects.Length
3111   Выбрасывает исключение — throw new BuildException("Expected same number of configurable objects from base rules object.");
3115 Цикл — for (int idx = 0; idx < baseObjects.Length; idx++)
3117   Объявляет — Type objectType = baseObjects[idx].GetType();
3118   Перебор — foreach (FieldInfo field in objectType.GetFields().Where(field => field.GetCustomAttribute<RequiresUniqueBuildEnvironmentAttribute>() != null))
3120     Объявляет — object? thisValue = field.GetValue(thisObjects[idx]);
3121     Объявляет — object? baseValue = field.GetValue(baseObjects[idx]);
3122     Если !CheckValuesMatch(field.FieldType, thisValue, baseValue)
3124       Вызывает propNamesThatRequireUnique.Add(field.Name, (ValueAsString(field.FieldType, thisValue), ValueAsString(field.FieldType, baseValue)))
3128   Перебор — foreach (PropertyInfo property in objectType.GetProperties().Where(property => property.GetCustomAttribute<RequiresUniqueBuildEnvironmentAttribute>() != null))
3130     Объявляет — object? thisValue = property.GetValue(thisObjects[idx]);
3131     Объявляет — object? baseValue = property.GetValue(baseObjects[idx]);
3132     Если !CheckValuesMatch(property.PropertyType, thisValue, baseValue)
3134       Вызывает propNamesThatRequireUnique.Add(property.Name, (ValueAsString(property.PropertyType, thisValue), ValueAsString(property.PropertyType, baseValue)))
3140 Цикл — for (int idx = 0; idx < baseObjects.Length; idx++)
3142   Объявляет — Type objectType = baseObjects[idx].GetType();
3143   Перебор — foreach (FieldInfo field in objectType.GetFields().Where(field => field.GetCustomAttributes<ApplyWarningsAttribute>().FirstOrDefault() != null))
3145     Объявляет — object? thisValue = field.GetValue(thisObjects[idx]);
3146     Объявляет — object? baseValue = field.GetValue(baseObjects[idx]);
3147     Если !CheckValuesMatch(field.FieldType, thisValue, baseValue)
3149       Вызывает propNamesThatRequireUnique.Add(field.Name, (ValueAsString(field.FieldType, thisValue), ValueAsString(field.FieldType, baseValue)))
3153   Перебор — foreach (PropertyInfo property in objectType.GetProperties().Where(property => property.GetCustomAttributes<ApplyWarningsAttribute>().FirstOrDefault() != null))
3155     Объявляет — object? thisValue = property.GetValue(thisObjects[idx]);
3156     Объявляет — object? baseValue = property.GetValue(baseObjects[idx]);
3157     Если !CheckValuesMatch(property.PropertyType, thisValue, baseValue)
3159       Вызывает propNamesThatRequireUnique.Add(property.Name, (ValueAsString(property.PropertyType, thisValue), ValueAsString(property.PropertyType, baseValue)))
3165 Возвращает propNamesThatRequireUnique.Count > 0
```

<a id="sym-19896"></a>

## UpdateBuildEnvironmentIfNeeded

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3174 · method

```
UpdateBuildEnvironmentIfNeeded(RulesAssembly rulesAssembly, CommandLineArguments? arguments, ILogger logger)
```

AST · строки 3174–3223

```
3177 Если !BuildEnvironmentOverride.HasValue || BuildEnvironmentOverride.Value != TargetBuildEnvironment.UniqueIfNeeded
3179   Завершает вызов без значения
3183 Если IntermediateEnvironment == UnrealIntermediateEnvironment.GenerateProjectFiles
3185   Записывает в BuildEnvironment значение TargetBuildEnvironment.Unique
3186   Завершает вызов без значения
3189 Если UEBuildPlatformSDK.bHasAnySDKOverride
3192   Перебор — foreach (UnrealTargetPlatform platform in UnrealTargetPlatform.GetValidPlatforms())
3194     Если IsSDKVersionRelevant(platform)
3196       Объявляет — UEBuildPlatformSDK? sdk = UEBuildPlatformSDK.GetSDKForPlatform(platform.ToString());
3197       Если sdk != null && sdk.bHasSDKOverride
3199         Вызывает logger.LogInformation("Setting {Target}'s BuildEnvironment to Unique, because a project overrode the {Platform} sdk version", Name, platform)
3200         Записывает в BuildEnvironment значение TargetBuildEnvironment.Unique
3201         Выходит из ближайшего цикла или switch — break;
3208 Если BuildEnvironmentOverride.Value == TargetBuildEnvironment.UniqueIfNeeded
3210   Объявляет — Dictionary<string, (string?, string?)> propNames = [];
3211   Объявляет — string? baseTargetName;
3212   Если RequiresUniqueEnvironment(rulesAssembly, arguments, propNames, out baseTargetName)
3214     Вызывает logger.LogInformation("Setting {Target}'s BuildEnvironment to Unique, because it had changed the values of the propertues [ {Props} ] away from the values specified in {BaseTarget}", Name, String.Join(", ", propNames.Select(x => $"{x.Key}: {x.Value.Item1} != {x.Value.Item2}")), baseTargetName)
3216     Записывает в BuildEnvironment значение TargetBuildEnvironment.Unique
3219   Иначе
3220     Записывает в BuildEnvironment значение TargetBuildEnvironment.Shared
```

<a id="sym-19897"></a>

## CheckValuesMatch

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3225 · method

```
CheckValuesMatch(Type valueType, object? thisValue, object? baseValue)
```

AST · строки 3225–3247

```
3228 Объявляет — bool bFieldsMatch;
3229 Если thisValue == null || baseValue == null
3231   Записывает в bFieldsMatch значение (thisValue == baseValue)
3233 Иначе
3233   Если typeof(IEnumerable<string>).IsAssignableFrom(valueType)
3235     Записывает в bFieldsMatch значение Enumerable.SequenceEqual((IEnumerable<string>)thisValue, (IEnumerable<string>)baseValue)
3237   Иначе
3237     Если typeof(IDictionary<string, string>).IsAssignableFrom(valueType)
3239       Записывает в bFieldsMatch значение Enumerable.SequenceEqual((IDictionary<string, string>)thisValue, (IDictionary<string, string>)baseValue)
3242     Иначе
3243       Записывает в bFieldsMatch значение thisValue.Equals(baseValue)
3246 Возвращает bFieldsMatch
```

<a id="sym-19898"></a>

## ValueAsString

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3249 · method

```
ValueAsString(Type valueType, object? value)
```

AST · строки 3249–3266

```
3251 Если value == null
3253   Возвращает "null"
3255 Иначе
3255   Если typeof(IEnumerable<string>).IsAssignableFrom(valueType)
3257     Объявляет — IEnumerable<string> enumerable = (IEnumerable<string>)value;
3258     Возвращает String.Join(',', (IEnumerable<string>)value)
3260   Иначе
3260     Если typeof(IDictionary<string, string>).IsAssignableFrom(valueType)
3262       Объявляет — IDictionary<string, string> dictionary = (IDictionary<string, string>)value;
3263       Возвращает String.Join(',', dictionary.Select(x => $"{x.Key}:{x.Value}"))
3265 Возвращает value.ToString() ?? String.Empty
```

<a id="sym-19899"></a>

## Create

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3279 · method

```
Create(Type rulesType, TargetInfo targetInfo, FileReference? baseFile, FileReference? platformFile, IEnumerable<FileReference>? targetFiles, BuildSettingsVersion? defaultBuildSettings, ILogger logger)
```

AST · строки 3279–3317

```
3282 Объявляет — TargetRules rules = (TargetRules)RuntimeHelpers.GetUninitializedObject(rulesType);
3283 Если defaultBuildSettings.HasValue
3285   Записывает в rules.DefaultBuildSettings значение defaultBuildSettings.Value
3289 Записывает в rules.File значение baseFile
3292 Записывает в rules.TargetSourceFile значение platformFile
3295 Записывает в rules.TargetFiles значение targetFiles?.ToHashSet() ?? []
3298 Записывает в rules.Logger значение logger
3301 Объявляет — ConstructorInfo? constructor = rulesType.GetConstructor(new Type[] { typeof(TargetInfo) }) ?? throw new CompilationResultException(CompilationResult.RulesError, KnownLogEvents.RulesAssembly, "No constructor found on {TargetName} which takes an argument of type TargetInfo.", rulesType.Name);
3305 Защищённый блок — try
3307   Вызывает constructor.Invoke(rules, new object[] { targetInfo })
3308   Вызывает CppCompileWarnings.ApplyTargetDefaults(rules.CppCompileWarningSettings)
3310   Обработчик исключения — catch (Exception ex)
3312     Выбрасывает исключение — throw new CompilationResultException(CompilationResult.RulesError, ex, KnownLogEvents.RulesAssembly, "Unable to instantiate instance of '{TargetName}' object type from compiled assembly '{AssemblyPath}'.  Unreal Build Tool creates an instance of your module's 'Rules' object in order to find out about your module's requirements.  The CLR exception details may provide more information: {ExceptionMessage}", rulesType.Name, Path.GetFileNameWithoutExtension(rulesType.Assembly?.Location) ?? "Unknown Assembly", ex.ToString());
3316 Возвращает rules
```

<a id="sym-19900"></a>

## ValidateMergedTarget

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3324 · method

```
ValidateMergedTarget(TargetRules target, UnrealTargetPlatform platform)
```

AST · строки 3324–3328

```
3326 Объявляет — UEBuildPlatform BuildPlatform = UEBuildPlatform.GetBuildPlatform(platform);
3327 Вызывает BuildPlatform.ValidateMergedTarget(target)
```

<a id="sym-19901"></a>

## TargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3334 · method

```
TargetRules(TargetInfo target)
```

Границы Ctags · строки 3334–3460

```
3336 Записывает в DefaultName значение target.Name
3337 Записывает в Platform значение target.Platform
3338 Записывает в Configuration значение target.Configuration
3339 Записывает в Architectures значение target.Architectures
3340 Записывает в IntermediateEnvironment значение target.IntermediateEnvironment
3341 Записывает в ProjectFile значение target.ProjectFile
3342 Записывает в Version значение target.Version
3343 Записывает в WindowsPlatform значение new WindowsTargetRules(this)
3344 Записывает в CppCompileWarningSettings значение new CppCompileWarnings(this, Logger)
3347 Если Logger == null
3349   Выбрасывает исключение — throw new NotSupportedException("Logger property must be initialized by the caller.");
3355 Объявляет — UnrealBuildAcceleratorConfig ubaConfig = new();
3356 Вызывает XmlConfig.ApplyTo(ubaConfig)
3357 Записывает в bAllowUbaCompression значение ubaConfig.bStoreObjFilesCompressed
3361 Объявляет — Dictionary<ConfigDependencyKey, IReadOnlyList<string>?> configValues = [];
3362 Перебор — foreach (object configurableObject in GetConfigurableObjects())
3364   Вызывает ConfigCache.ReadSettings(DirectoryReference.FromFile(ProjectFile), Platform, configurableObject, configValues, target.Arguments)
3365   Вызывает XmlConfig.ApplyTo(configurableObject)
3366   Вызывает target.Arguments?.ApplyTo(configurableObject)
3368 Записывает в ConfigValueTracker значение new ConfigValueTracker(configValues)
3371 Записывает в bFormalBuild значение bFormalBuild || (Version.Changelist != 0 && Version.IsPromotedBuild)
3374 Вызывает UEBuildPlatform.GetBuildPlatform(Platform).ResetTarget(this)
3375 Записывает в bDeployAfterCompile значение !bForceSkipDeploy && bDeployAfterCompile
3378 Если StaticAnalyzer != StaticAnalyzer.None
3380   Если !bUseUnityBuild
3382     Записывает в bUseUnityBuildOverride значение false
3385   Записывает в IntermediateEnvironment значение UnrealIntermediateEnvironment.Analyze
3387 Иначе
3387   Если IntermediateEnvironment == UnrealIntermediateEnvironment.Default
3389     Если bIWYU
3391       Записывает в IntermediateEnvironment значение UnrealIntermediateEnvironment.IWYU
3393     Иначе
3393       Если !bUseUnityBuild
3395         Записывает в IntermediateEnvironment значение UnrealIntermediateEnvironment.NonUnity
3399 Если bIWYU
3401   Записывает в WindowsPlatform.Compiler значение WindowsCompiler.Clang
3402   Записывает в bDisableLinking значение true
3403   Записывает в CppCompileWarningSettings.UnusedWarningLevel значение WarningLevel.Off
3404   Записывает в bUsePCHFiles значение false
3405   Записывает в bUseVFS значение false
3406   Записывает в bUseUnityBuild значение false
3407   Записывает в CppStandard значение CppStandardVersion.Cpp23
3408   Записывает в CppStandardEngine значение CppStandardVersion.Cpp23
3414 Если WindowsPlatform.Compiler != WindowsCompiler.VisualStudio2026
3416   Записывает в bUseHeaderUnitsForPch значение false
3420 Если String.IsNullOrEmpty(BuildVersion)
3422   Если String.IsNullOrEmpty(target.Version.BuildVersionString)
3424     Записывает в BuildVersion значение $"{target.Version.BranchName}-CL-{target.Version.Changelist}"
3427   Иначе
3428     Записывает в BuildVersion значение target.Version.BuildVersionString
3435 Объявляет — DirectoryReference? cryptoSettingsDir = DirectoryReference.FromFile(ProjectFile);
3436 Если cryptoSettingsDir != null && File != null && !File.IsUnderDirectory(cryptoSettingsDir)
3438   Записывает в cryptoSettingsDir значение null
3442 Объявляет — EncryptionAndSigning.CryptoSettings cryptoSettings = EncryptionAndSigning.ParseCryptoSettings(cryptoSettingsDir, Platform, Logger);
3443 Если cryptoSettings.IsAnyEncryptionEnabled()
3445   Вызывает ProjectDefinitions.Add($"IMPLEMENT_ENCRYPTION_KEY_REGISTRATION()=UE_REGISTER_ENCRYPTION_KEY({FormatHexBytes(cryptoSettings.EncryptionKey!.Key!)})")
3448 Иначе
3449   Вызывает ProjectDefinitions.Add("IMPLEMENT_ENCRYPTION_KEY_REGISTRATION()=")
3452 Если cryptoSettings.IsPakSigningEnabled()
3454   Вызывает ProjectDefinitions.Add($"IMPLEMENT_SIGNING_KEY_REGISTRATION()=UE_REGISTER_SIGNING_KEY(UE_LIST_ARGUMENT({FormatHexBytes(cryptoSettings.SigningKey!.PublicKey.Exponent!)}), UE_LIST_ARGUMENT({FormatHexBytes(cryptoSettings.SigningKey.PublicKey.Modulus!)}))")
3457 Иначе
3458   Вызывает ProjectDefinitions.Add("IMPLEMENT_SIGNING_KEY_REGISTRATION()=")
```

<a id="sym-19902"></a>

## FormatHexBytes

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3467 · method

```
FormatHexBytes(byte[] data)
```

AST · строки 3467–3470

```
3469 Возвращает String.Join(",", data.Select(x => $"0x{x:X2}"))
```

<a id="sym-19903"></a>

## SetOverridesForTargetType

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3475 · method

```
SetOverridesForTargetType()
```

AST · строки 3475–3495

```
3477 Если Type == global::UnrealBuildTool.TargetType.Game
3479   Вызывает GlobalDefinitions.Add("UE_GAME=1")
3481 Иначе
3481   Если Type == global::UnrealBuildTool.TargetType.Client
3483     Вызывает GlobalDefinitions.Add("UE_GAME=1")
3484     Вызывает GlobalDefinitions.Add("UE_CLIENT=1")
3486   Иначе
3486     Если Type == global::UnrealBuildTool.TargetType.Editor
3488       Вызывает GlobalDefinitions.Add("UE_EDITOR=1")
3490     Иначе
3490       Если Type == global::UnrealBuildTool.TargetType.Server
3492         Вызывает GlobalDefinitions.Add("UE_SERVER=1")
3493         Вызывает GlobalDefinitions.Add("USE_NULL_RHI=1")
```

<a id="sym-19904"></a>

## SetDefaultsForCookedEditor

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3500 · method

```
SetDefaultsForCookedEditor(bool bIsCookedCooker, bool bIsForExternalUse)
```

AST · строки 3500–3560

```
3502 Записывает в LinkType значение TargetLinkType.Monolithic
3503 Записывает в BuildEnvironment значение TargetBuildEnvironment.Unique
3505 Если !bIsCookedCooker
3507   Записывает в bBuildAdditionalConsoleApp значение false
3510 Вызывает GlobalDefinitions.Add("ASSETREGISTRY_FORCE_PREMADE_REGISTRY_IN_EDITOR=1")
3511 Записывает в bUseLoggingInShipping значение true
3513 Вызывает GlobalDefinitions.Add("UE_IS_COOKED_EDITOR=1")
3516 Если bIsForExternalUse
3518   Записывает в bWithServerCode значение false
3519   Записывает в bBuildTargetDeveloperTools значение false
3520   Вызывает GlobalDefinitions.Add("AUTOSDKS_ENABLED=0")
3525 Вызывает GlobalDefinitions.Add("UE_ALLOW_SHADER_COMPILING_BASED_ON_SHADER_DIRECTORY_EXISTENCE=1")
3529 Объявляет — ConfigHierarchy projectGameIni = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, ProjectFile?.Directory, Platform, CustomConfig);
3530 Объявляет — List<string>? disabledPlugins;
3531 Объявляет — List<string> allDisabledPlugins = [];
3533 Если projectGameIni.GetArray("CookedEditorSettings", "DisabledPlugins", out disabledPlugins)
3535   Вызывает allDisabledPlugins.AddRange(disabledPlugins)
3537 Если projectGameIni.GetArray("CookedEditorSettings" + (bIsCookedCooker ? "_CookedCooker" : "_CookedEditor"), "DisabledPlugins", out disabledPlugins)
3539   Вызывает allDisabledPlugins.AddRange(disabledPlugins)
3541 Если Configuration == UnrealTargetConfiguration.Shipping
3543   Если projectGameIni.GetArray("CookedEditorSettings", "DisabledPluginsInShipping", out disabledPlugins)
3545     Вызывает allDisabledPlugins.AddRange(disabledPlugins)
3547   Если projectGameIni.GetArray("CookedEditorSettings" + (bIsCookedCooker ? "_CookedCooker" : "_CookedEditor"), "DisabledPluginsInShipping", out disabledPlugins)
3549     Вызывает allDisabledPlugins.AddRange(disabledPlugins)
3554 Перебор — foreach (string pluginName in allDisabledPlugins)
3556   Вызывает DisablePlugins.Add(pluginName)
3557   Вызывает EnablePlugins.Remove(pluginName)
3558   Вызывает OptionalPlugins.Remove(pluginName)
```

<a id="sym-19905"></a>

## GetSupportedPlatforms

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3566 · method

```
GetSupportedPlatforms()
```

AST · строки 3566–3595

```
3569 Цикл — for (Type? currentType = GetType(); currentType != null; currentType = currentType.BaseType)
3571   Объявляет — object[] attributes = currentType.GetCustomAttributes(typeof(SupportedPlatformsAttribute), false);
3572   Если attributes.Length > 0
3574     Возвращает attributes.OfType<SupportedPlatformsAttribute>().SelectMany(x => x.Platforms).Distinct().ToArray()
3579 Если Type == TargetType.Program
3581   Возвращает Utils.GetPlatformsInClass(UnrealPlatformClass.Desktop)
3583 Иначе
3583   Если Type == TargetType.Editor
3585     Возвращает Utils.GetPlatformsInClass(UnrealPlatformClass.Editor)
3587   Иначе
3587     Если Type == TargetType.Server
3589       Возвращает Utils.GetPlatformsInClass(UnrealPlatformClass.Server)
3592     Иначе
3593       Возвращает Utils.GetPlatformsInClass(UnrealPlatformClass.All)
```

<a id="sym-19906"></a>

## GetSupportedConfigurations

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3601 · method

```
GetSupportedConfigurations()
```

AST · строки 3601–3619

```
3604 Объявляет — UnrealTargetConfiguration[]? configs = GetSupportedConfigurationFromAttribute(GetType());
3605 Если configs != null
3607   Возвращает configs
3611 Если Type == TargetType.Editor
3613   Возвращает new[] { UnrealTargetConfiguration.Debug, UnrealTargetConfiguration.DebugGame, UnrealTargetConfiguration.Development }
3616 Иначе
3617   Возвращает [.. Enum.GetValues<UnrealTargetConfiguration>().Where(x => x != UnrealTargetConfiguration.Unknown)]
```

<a id="sym-19907"></a>

## GetConfigurableObjects

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3625 · method

```
GetConfigurableObjects()
```

AST · строки 3625–3653

```
3627 Передаёт управление итератору — yield return this;
3629 Перебор — foreach (FieldInfo field in GetType().GetFields(BindingFlags.Public | BindingFlags.Instance).Where(field => field.GetCustomAttribute<ConfigSubObjectAttribute>() != null))
3631   Объявляет — object? value = field.GetValue(this);
3632   Если value != null
3634     Передаёт управление итератору — yield return value;
3637 Перебор — foreach (PropertyInfo property in GetSubObjectProperties(GetType()))
3639   Объявляет — object? value = property.GetValue(this);
3640   Если value != null
3642     Передаёт управление итератору — yield return value;
3645 Перебор — foreach (UnrealTargetPlatform platform in UnrealTargetPlatform.GetValidPlatforms())
3647   Объявляет — UEBuildPlatform? buildPlatform;
3648   Если UEBuildPlatform.TryGetBuildPlatform(platform, out buildPlatform)
3650     Передаёт управление итератору — yield return buildPlatform.ArchitectureConfig;
```

<a id="sym-19908"></a>

## GetBuildSettingsInfo

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3689 · method

```
GetBuildSettingsInfo(List<string> diagnostics)
```

AST · строки 3689–3803

```
3692 Объявляет — BuildSettingsVersion latestVersion = BuildSettingsVersion.Latest;
3693 Перебор — foreach (BuildSettingsVersion value in Enum.GetValues<BuildSettingsVersion>())
3695   Если (int)value == (int)BuildSettingsVersion.Latest
3697     Записывает в latestVersion значение value
3698     Выходит из ближайшего цикла или switch — break;
3702 Если DefaultBuildSettings < latestVersion
3704   Вызывает diagnostics.Add("[Upgrade]")
3705   Вызывает diagnostics.Add("[Upgrade] Using backward-compatible build settings. The latest version of UE sets the following values by default, which may require code changes:")
3707   Объявляет — List<Tuple<string, string>> modifiedSettings = [];
3708   Если BuildSettingsVersion.V2 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V2
3710     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(bLegacyPublicIncludePaths)} = false", "Omits subfolders from public include paths to reduce compiler command line length. (Previously: true)."))
3711     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppCompileWarningSettings.ShadowVariableWarningLevel)} = WarningLevel.Error", "Treats shadowed variable warnings as errors. (Previously: WarningLevel.Warning)."))
3712     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(ModuleRules.PCHUsage)} = PCHUsageMode.UseExplicitOrSharedPCHs", "Set in build.cs files to enables IWYU-style PCH model. See https://docs.unrealengine.com/en-US/Programming/BuildTools/UnrealBuildTool/IWYU/index.html. (Previously: PCHUsageMode.UseSharedPCHs)."))
3715   Если BuildSettingsVersion.V3 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V3
3717     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(bLegacyParentIncludePaths)} = false", "Omits module parent folders from include paths to reduce compiler command line length. (Previously: true)."))
3720   Если BuildSettingsVersion.V4 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V4
3722     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppStandard)} = CppStandardVersion.Default", "Updates C++ Standard to C++20 (Previously: CppStandardVersion.Cpp17)."))
3723     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(WindowsPlatform)}.{nameof(WindowsPlatform.bStrictConformanceMode)} = true", "Updates MSVC strict conformance mode to true (Previously: false)."))
3726   Если BuildSettingsVersion.V5 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V5
3728     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(bValidateFormatStrings)} = true", "Enables compile-time validation of strings+args passed to UE_LOG. (Previously: false)."))
3731   Если BuildSettingsVersion.V6 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V6
3733     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(WindowsPlatform)}.{nameof(WindowsPlatform.bStrictInlineConformance)} = true", "Updates MSVC inline conformance (Remove unreferenced COMDAT) to true (Previously: false)."))
3734     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppCompileWarningSettings.UndefinedIdentifierWarningLevel)} = WarningLevel.Error", "Enables compile-time validation of undefined identifiers in conditional expressions. (Previously: Off)."))
3737   Если BuildSettingsVersion.V7 <= latestVersion && DefaultBuildSettings < BuildSettingsVersion.V7
3739     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(FPSemantics)} = {nameof(FPSemanticsMode.Precise)}", "Updates default floating point semantics for Editor and Program targets to Precise for Microsoft platforms. Game, Client, & Server default remains Imprecise. (Previously: Imprecise for MSVC, Precise for Clang)"))
3740     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppCompileWarningSettings.ReturnTypeWarningLevel)} = WarningLevel.Error", "Validates that non-void functions return a value. (Previously: Off for VCClang, Error for MSVC and non-VC Clang)."))
3741     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppCompileWarningSettings.DanglingWarningLevel)} = WarningLevel.Error", "Enables clang warnings related possible dangling references or pointers. (Previously: Off for VCClang, Error for non-VC Clang)."))
3742     Вызывает modifiedSettings.Add(Tuple.Create($"{nameof(CppCompileWarningSettings.UnreachableCodeWarningLevel)} = WarningLevel.Error", "Enables compile-time validation of unreachable code. (Previously: Error for MSVC, Off for Clang)."))
3745   Если modifiedSettings.Count > 0
3747     Объявляет — string formatString = $"[Upgrade]     {{0,-{modifiedSettings.Max(x => x.Item1.Length)}}}   => {{1}}";
3748     Вызывает diagnostics.AddRange(modifiedSettings.Select(modifiedSetting => String.Format(formatString, modifiedSetting.Item1, modifiedSetting.Item2)))
3750   Вызывает diagnostics.Add($"[Upgrade] Suppress this message by setting 'DefaultBuildSettings = BuildSettingsVersion.{latestVersion};' in {File!.GetFileName()}, and explicitly overriding settings that differ from the new defaults.")
3751   Вызывает diagnostics.Add("[Upgrade]")
3754 Если IncludeOrderVersion <= (EngineIncludeOrderVersion)(EngineIncludeOrderVersion.Latest - 1) && ForcedIncludeOrder == null
3757   Объявляет — EngineIncludeOrderVersion latestEngineIncludeOrder = EngineIncludeOrderVersion.Latest;
3758   Перебор — foreach (EngineIncludeOrderVersion value in Enum.GetValues<EngineIncludeOrderVersion>())
3760     Если (int)value == (int)EngineIncludeOrderVersion.Latest
3762       Записывает в latestEngineIncludeOrder значение value
3763       Выходит из ближайшего цикла или switch — break;
3767   Вызывает diagnostics.Add("[Upgrade]")
3768   Вызывает diagnostics.Add("[Upgrade] Using backward-compatible include order. The latest version of UE has changed the order of includes, which may require code changes. The current setting is:")
3769   Вызывает diagnostics.Add($"[Upgrade]     IncludeOrderVersion = EngineIncludeOrderVersion.{IncludeOrderVersion}")
3770   Вызывает diagnostics.Add($"[Upgrade] Suppress this message by setting 'IncludeOrderVersion = EngineIncludeOrderVersion.{latestEngineIncludeOrder};' in {File!.GetFileName()}.")
3771   Вызывает diagnostics.Add("[Upgrade] Alternatively you can set this to 'EngineIncludeOrderVersion.Latest' to always use the latest include order. This will potentially cause compile errors when integrating new versions of the engine.")
3772   Вызывает diagnostics.Add("[Upgrade]")
3775 Вызывает Logger.LogDebug("Using EngineIncludeOrderVersion.{Version} for target {Target}", IncludeOrderVersion, File!.GetFileName())
3777 Если CppStandardEngine < CppStandardVersion.EngineDefault
3779   Вызывает diagnostics.Add("[Upgrade]")
3780   Вызывает diagnostics.Add($"[Upgrade] The latest version of UE no longer supports CppStandardVersion.{CppStandardEngine} for engine code which may require code changes.")
3781   Вызывает diagnostics.Add($"[Upgrade] Suppress this message by removing 'CppStandardEngine = CppStandardVersion.{CppStandardEngine};' in {File!.GetFileName()}.")
3782   Вызывает diagnostics.Add("[Upgrade]")
3785 Если CppStandard < CppStandardVersion.Default
3788   Объявляет — CppStandardVersion defaultCppStandard = CppStandardVersion.Latest;
3789   Перебор — foreach (CppStandardVersion value in Enum.GetValues<CppStandardVersion>())
3791     Если (int)value == (int)CppStandardVersion.Default
3793       Записывает в defaultCppStandard значение value
3794       Выходит из ближайшего цикла или switch — break;
3798   Вызывает diagnostics.Add("[Upgrade]")
3799   Вызывает diagnostics.Add($"[Upgrade] The latest version of UE no longer {(CppStandard < CppStandardVersion.Minimum ? "supports" : "recommends")} CppStandardVersion.{CppStandard} which may require code changes.")
3800   Вызывает diagnostics.Add($"[Upgrade] Suppress this message by setting 'CppStandard = CppStandardVersion.{defaultCppStandard};' in {File!.GetFileName()}.")
3801   Вызывает diagnostics.Add("[Upgrade]")
```

<a id="sym-19909"></a>

## PrintBuildSettingsInfoWarnings

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3808 · method

```
PrintBuildSettingsInfoWarnings()
```

AST · строки 3808–3813

```
3810 Объявляет — List<string> diagnostics = [];
3811 Вызывает GetBuildSettingsInfo(diagnostics)
3812 Вызывает diagnostics.ForEach(x => Logger.LogWarning("Warning: {Message}", x))
```

<a id="sym-19910"></a>

## IsPlatformAvailable

Source/Programs/UnrealBuildTool/Configuration/Rules/TargetRules.cs, строка 3819 · method

```
IsPlatformAvailable(UnrealTargetPlatform TargetPlatform)
```

AST · строки 3819–3822

```
3821 Возвращает UEBuildPlatform.IsPlatformAvailable(TargetPlatform)
```

<a id="sym-19911"></a>

## TestModuleRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 49 · method

```
TestModuleRules(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 49–52

```
51 Вызывает SetupCommonProperties(Target)
```

<a id="sym-19912"></a>

## TestModuleRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 58 · method

```
TestModuleRules(ReadOnlyTargetRules Target, bool InUsesCatch2)
```

Границы Ctags · строки 58–64

```
60 Если InUsesCatch2
62   Вызывает SetupCommonProperties(Target)
```

<a id="sym-19913"></a>

## TestModuleRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 69 · method

```
TestModuleRules(ModuleRules TestedModule)
```

Границы Ctags · строки 69–106

```
71 Записывает в this.TestedModule значение TestedModule
73 Записывает в Name значение TestedModule.Name + "Tests"
74 Если !String.IsNullOrEmpty(TestedModule.ShortName)
76   Записывает в ShortName значение TestedModule.ShortName + "Tests"
79 Записывает в File значение TestedModule.File
80 Записывает в Directory значение DirectoryReference.Combine(TestedModule.Directory, "Tests")
82 Записывает в Context значение TestedModule.Context
84 Вызывает PrivateDependencyModuleNames.AddRange(TestedModule.PrivateDependencyModuleNames)
85 Вызывает PublicDependencyModuleNames.AddRange(TestedModule.PublicDependencyModuleNames)
87 Записывает в DirectoriesForModuleSubClasses значение new Dictionary<Type, DirectoryReference> { { typeof(TestModuleRules), Directory } }
93 Объявляет — string ModulePublicDir = Path.Combine(TestedModule.ModuleDirectory, "Public");
94 Если System.IO.Directory.Exists(ModulePublicDir)
96   Вызывает PublicIncludePaths.Add(ModulePublicDir)
99 Объявляет — string ModulePrivateDir = Path.Combine(TestedModule.ModuleDirectory, "Private");
100 Если System.IO.Directory.Exists(ModulePrivateDir)
102   Вызывает PrivateIncludePaths.Add(ModulePrivateDir)
105 Вызывает SetupCommonProperties(Target)
```

<a id="sym-19914"></a>

## SetupCommonProperties

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 108 · method

```
SetupCommonProperties(ReadOnlyTargetRules Target)
```

AST · строки 108–152

```
110 Записывает в bIsTestModuleOverride значение true
112 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
113 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
115 Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.Platform == UnrealTargetPlatform.Linux
117   Записывает в OptimizeCode значение CodeOptimization.Never
120 Записывает в bAllowConfidentialPlatformDefines значение true
121 Записывает в bLegalToDistributeObjectCode значение true
124 Записывает в bUseUnity значение false
127 Записывает в bEnableObjCExceptions значение false
128 Записывает в bEnableExceptions значение false
130 Вызывает SetResourcesFolder("Resources")
132 Если !PublicDependencyModuleNames.Contains("Catch2")
134   Вызывает PublicDependencyModuleNames.Add("Catch2")
137 Если !PrivateDependencyModuleNames.Contains("LowLevelTestsRunner")
139   Вызывает PrivateDependencyModuleNames.Add("LowLevelTestsRunner")
142 Если Target.Platform == UnrealTargetPlatform.IOS || Target.Platform == UnrealTargetPlatform.TVOS
147   Вызывает PublicFrameworks.Add("QuartzCore")
150   Вызывает PublicWeakFrameworks.Add("Metal")
```

<a id="sym-19915"></a>

## SetResourcesFolder

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 158 · method

```
SetResourcesFolder(string ResourcesRelativeFolder)
```

AST · строки 158–170

```
160 Вызывает AdditionalPropertiesForReceipt.RemoveAll(Prop => Prop.Name == "ResourcesFolder")
162 Перебор — foreach (DirectoryReference Directory in GetAllModuleDirectories())
164   Объявляет — string TestResourcesDir = Path.Combine(Directory.FullName, ResourcesRelativeFolder);
165   Если System.IO.Directory.Exists(TestResourcesDir)
167     Вызывает AdditionalPropertiesForReceipt.Add("ResourcesFolder", TestResourcesDir)
```

<a id="sym-19916"></a>

## UpdateBuildGraphPropertiesFile

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 180 · method

```
UpdateBuildGraphPropertiesFile(Metadata TestMetadata)
```

AST · строки 180–182

```
181 Пустое тело функции.
```

<a id="sym-19917"></a>

## UpdateBuildGraphMetadata

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 189 · method

```
UpdateBuildGraphMetadata(Metadata TestMetadata, string ModuleDirectory, string ModuleName, ILogger Log)
```

AST · строки 189–367

```
192 Объявляет — string BaseFolder = GetBaseFolder(ModuleDirectory);
194 Объявляет — bool ModuleInRestrictedPath = IsRestrictedPath(ModuleDirectory);
197 Объявляет — string TestTargetName = ModuleName ?? "Launch";
198 Объявляет — string TestBinariesPath = TryGetBinariesPath(ModuleDirectory);
201 Если Path.IsPathRooted(TestBinariesPath)
203   Записывает в TestBinariesPath значение Path.GetRelativePath(Unreal.RootDirectory.FullName, TestBinariesPath)
207 Объявляет — string GeneratedPropertiesPlatformFile;
209 Объявляет — string NonPublicPathPlatform;
211 Объявляет — Dictionary<string, XDocument> SaveAtEnd = new Dictionary<string, XDocument>();
214 Перебор — foreach (UnrealTargetPlatform ValidPlatform in TestMetadata.SupportedPlatforms)
216   Объявляет — bool IsRestrictedPlatformName = IsPlatformRestricted(ValidPlatform);
217   Если IsRestrictedPlatformName
219     Записывает в NonPublicPathPlatform значение Path.Combine(BaseFolder, "Restricted", "NotForLicensees", "Platforms", ValidPlatform.ToString(), "Build", "LowLevelTests", $"{TestMetadata.TestName}.xml")
222   Иначе
223     Записывает в NonPublicPathPlatform значение Path.Combine(BaseFolder, "Restricted", "NotForLicensees", "Build", "LowLevelTests", $"{TestMetadata.TestName}.xml")
226   Если ModuleInRestrictedPath
228     Записывает в GeneratedPropertiesPlatformFile значение NonPublicPathPlatform
231   Иначе
232     Если IsRestrictedPlatformName
234       Записывает в GeneratedPropertiesPlatformFile значение Path.Combine(BaseFolder, "Platforms", ValidPlatform.ToString(), "Build", "LowLevelTests", $"{TestMetadata.TestName}.xml")
237     Иначе
238       Записывает в GeneratedPropertiesPlatformFile значение Path.Combine(BaseFolder, "Build", "LowLevelTests", $"{TestMetadata.TestName}.xml")
242   Если !System.IO.File.Exists(GeneratedPropertiesPlatformFile)
244     Объявляет — string? DirGenPropsPlatforms = Path.GetDirectoryName(GeneratedPropertiesPlatformFile);
245     Если DirGenPropsPlatforms != null && !System.IO.Directory.Exists(DirGenPropsPlatforms)
247       Вызывает System.IO.Directory.CreateDirectory(DirGenPropsPlatforms)
249     Область использования — using (FileStream FileStream = System.IO.File.Create(GeneratedPropertiesPlatformFile))
251       Вызывает new XDocument(new XElement(BuildGraphNamespace + "BuildGraph", new XAttribute(XNamespace.Xmlns + "xsi", SchemaInstance), new XAttribute(SchemaInstance + "schemaLocation", SchemaLocation))).Save(FileStream)
255   Вызывает MakeFileWriteable(GeneratedPropertiesPlatformFile)
256   Объявляет — XElement Root;
257   Если !SaveAtEnd.ContainsKey(GeneratedPropertiesPlatformFile)
259     Объявляет — XDocument XInitPlatformFile = XDocument.Load(GeneratedPropertiesPlatformFile);
261     Объявляет — List<XElement> KeepElements = XInitPlatformFile.Root!.Elements().Where(e => e.Attribute("Name").Value == $"{TestMetadata.TestName}AfterSteps").ToList();
262     Вызывает XInitPlatformFile.Root!.Elements().Remove()
263     Перебор — foreach (XElement Element in KeepElements)
265       Вызывает XInitPlatformFile.Root!.Add(Element)
267     Вызывает SaveAtEnd.Add(GeneratedPropertiesPlatformFile, XInitPlatformFile)
270   Записывает в Root значение SaveAtEnd[GeneratedPropertiesPlatformFile].Root!
273   Объявляет — Dictionary<string, string> ExpandArguments = new Dictionary<string, string>();
275   Если !IsRestrictedPlatformName
277     Вызывает InsertOrUpdateTestOption(Root, $"Run{TestMetadata.TestName}Tests", $"Run {TestMetadata.TestShortName} Tests", "")
278     Вызывает InsertOrUpdateTestProperty(Root, $"TestNames", TestMetadata.TestName, true)
281   Если TestMetadata.Deactivated
283     Вызывает ExpandArguments.Add("Deactivated", Convert.ToString(TestMetadata.Deactivated))
285   Вызывает ExpandArguments.Add("TestName", Convert.ToString(TestMetadata.TestName))
286   Вызывает ExpandArguments.Add("ShortName", Convert.ToString(TestMetadata.TestShortName))
287   Если TestMetadata.StagesWithProjectFile
289     Вызывает ExpandArguments.Add("StagesWithProjectFile", Convert.ToString(TestMetadata.StagesWithProjectFile))
291   Вызывает ExpandArguments.Add("TargetName", Convert.ToString(TestTargetName))
292   Вызывает ExpandArguments.Add("BinaryRelativePath", Convert.ToString(TestBinariesPath))
293   Объявляет — string ReportTypeValue = (ValidPlatform == UnrealTargetPlatform.IOS || ValidPlatform == UnrealTargetPlatform.TVOS || ValidPlatform == UnrealTargetPlatform.Android) ? "console" : TestMetadata.ReportType;
295   Вызывает ExpandArguments.Add("ReportType", Convert.ToString(ReportTypeValue))
296   Если !String.IsNullOrEmpty(TestMetadata.GauntletArgs)
298     Вызывает ExpandArguments.Add("GauntletArgs", Convert.ToString(TestMetadata.InitialExtraArgs) + Convert.ToString(TestMetadata.GauntletArgs))
300   Если TestMetadata.PlatformGauntletArgs.ContainsKey(ValidPlatform)
302     Вызывает ExpandArguments.Add("PlatformGauntletArgs", TestMetadata.PlatformGauntletArgs[ValidPlatform])
304   Если !String.IsNullOrEmpty(TestMetadata.ExtraArgs)
306     Вызывает ExpandArguments.Add("ExtraArgs", Convert.ToString(TestMetadata.ExtraArgs))
308   Если TestMetadata.HasAfterSteps
310     Вызывает ExpandArguments.Add("HasAfterSteps", Convert.ToString(TestMetadata.HasAfterSteps))
312   Если !TestMetadata.UsesCatch2
314     Вызывает ExpandArguments.Add("UsesCatch2", Convert.ToString(TestMetadata.UsesCatch2))
316   Объявляет — string TagsValue = TestMetadata.PlatformTags.ContainsKey(ValidPlatform) ? TestMetadata.PlatformTags[ValidPlatform] : String.Empty;
317   Если !String.IsNullOrEmpty(TagsValue)
319     Вызывает ExpandArguments.Add("Tags", TagsValue)
323   Объявляет — string ExtraCompilationArgsValue = TestMetadata.PlatformCompilationExtraArgs.ContainsKey(ValidPlatform) ? TestMetadata.PlatformCompilationExtraArgs[ValidPlatform] : String.Empty;
324   Если !String.IsNullOrEmpty (ExtraCompilationArgsValue)
326     Вызывает ExpandArguments.Add("ExtraCompilationArgs", ExtraCompilationArgsValue)
330   Объявляет — bool RunUnsupportedPlatform = TestMetadata.PlatformsRunUnsupported.Contains(ValidPlatform);
331   Если RunUnsupportedPlatform
333     Вызывает ExpandArguments.Add("RunUnsupported", "True")
336   Объявляет — string RunContainerizedValue = TestMetadata.PlatformRunContainerized.ContainsKey(ValidPlatform) ? "True" : "False";
337   Если RunContainerizedValue == "True"
339     Вызывает ExpandArguments.Add("RunContainerized", RunContainerizedValue)
342   Вызывает AppendOrUpdateRunAllTestsNode(Root, "DeployAndTest", ValidPlatform.ToString(), ExpandArguments)
344   Если IsRestrictedPlatformName
347     Объявляет — string RestrictedPlatformFolderPath = Path.GetDirectoryName(GeneratedPropertiesPlatformFile)!;
348     Объявляет — string RestrictedPlatformGeneral = Path.Combine(RestrictedPlatformFolderPath, "General.xml");
349     Если !System.IO.File.Exists(RestrictedPlatformGeneral)
351       Область использования — using (FileStream FileStream = System.IO.File.Create(RestrictedPlatformGeneral))
353         Вызывает Log.LogInformation("Saving general metadata to {File}", RestrictedPlatformGeneral)
354         Объявляет — XDocument GeneralProps = new XDocument(new XElement(BuildGraphNamespace + "BuildGraph", new XAttribute(XNamespace.Xmlns + "xsi", SchemaInstance), new XAttribute(SchemaInstance + "schemaLocation", SchemaLocation)));
355         Вызывает InsertOrUpdateTestOption(GeneralProps.Root, $"TestPlatform{ValidPlatform}", $"Run tests on {ValidPlatform}", false.ToString())
356         Вызывает GeneralProps.Save(FileStream)
362 Перебор — foreach (KeyValuePair<string, XDocument> KVP in SaveAtEnd)
364   Вызывает Log.LogInformation("Saving metadata to {File}", KVP.Key)
365   Вызывает KVP.Value.Save(KVP.Key)
```

<a id="sym-19918"></a>

## GetBaseFolder

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 369 · method

```
GetBaseFolder(string ModuleDirectory)
```

AST · строки 369–378

```
371 Объявляет — string RelativeModulePath = Path.GetRelativePath(Unreal.RootDirectory.FullName, ModuleDirectory);
372 Объявляет — string[] BreadCrumbs = RelativeModulePath.Split(new char[] { '\\', '/' }, StringSplitOptions.RemoveEmptyEntries);
373 Если BreadCrumbs.Length > 0
375   Возвращает Path.Combine(Unreal.RootDirectory.FullName, BreadCrumbs[0])
377 Возвращает Unreal.EngineDirectory.FullName
```

<a id="sym-19919"></a>

## IsPlatformRestricted

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 380 · method

```
IsPlatformRestricted(UnrealTargetPlatform Platform)
```

AST · строки 380–383

```
382 Возвращает RestrictedFolder.GetNames().Contains(Platform.ToString())
```

<a id="sym-19920"></a>

## IsRestrictedPath

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 385 · method

```
IsRestrictedPath(string ModuleDirectory)
```

AST · строки 385–388

```
387 Возвращает ModuleDirectory.Split(new char[] { '/', '\\' }).Intersect(RestrictedFoldersNonPlatform).Any()
```

<a id="sym-19921"></a>

## TryGetBinariesPath

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 390 · method

```
TryGetBinariesPath(string ModuleDirectory)
```

AST · строки 390–403

```
392 Объявляет — int SourceFolderIndex = ModuleDirectory.IndexOf("Source", StringComparison.Ordinal);
393 Если SourceFolderIndex < 0
395   Объявляет — int PluginFolderIndex = ModuleDirectory.IndexOf("Plugins", StringComparison.Ordinal);
396   Если PluginFolderIndex >= 0
398     Возвращает ModuleDirectory.Substring(0, PluginFolderIndex) + "Binaries"
400   Выбрасывает исключение — throw new Exception("Could not detect source folder path for module from directory " + ModuleDirectory);
402 Возвращает ModuleDirectory.Substring(0, SourceFolderIndex) + "Binaries"
```

<a id="sym-19922"></a>

## AppendOrUpdateRunAllTestsNode

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 405 · method

```
AppendOrUpdateRunAllTestsNode(XElement Root, string MacroName, string Platform, Dictionary<string, string> ExpandArguments)
```

AST · строки 405–427

```
407 Объявляет — XElement? ExtendNode = Root.Elements().Where(element => element.Name.LocalName == "Extend").FirstOrDefault();
408 Если ExtendNode == null
410   Записывает в ExtendNode значение new XElement(BuildGraphNamespace + "Extend")
411   Вызывает ExtendNode.SetAttributeValue("Name", "RunAllTests")
412   Вызывает Root.Add(ExtendNode)
415 Объявляет — XElement? ExpandNode = ExtendNode.Elements().Where(element => element.Attribute("Name").Value == MacroName && element.Attribute("Platform").Value == Platform).FirstOrDefault();
416 Если ExpandNode == null
418   Записывает в ExpandNode значение new XElement(BuildGraphNamespace + "Expand")
419   Вызывает ExpandNode.SetAttributeValue("Name", MacroName)
420   Вызывает ExpandNode.SetAttributeValue("Platform", Platform)
421   Вызывает ExtendNode.Add(ExpandNode)
423 Перебор — foreach (KeyValuePair<string, string> ArgumentAndValue in ExpandArguments)
425   Вызывает ExpandNode!.SetAttributeValue(ArgumentAndValue.Key, ArgumentAndValue.Value)
```

<a id="sym-19923"></a>

## InsertOrUpdateTestOption

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 429 · method

```
InsertOrUpdateTestOption(XElement Root, string OptionName, string Description, string DefaultValue)
```

AST · строки 429–446

```
431 Объявляет — XElement? OptionElementWithName = Root.Elements(BuildGraphNamespace + "Option") .Where(prop => prop.Attribute("Name").Value == OptionName).FirstOrDefault();
433 Если OptionElementWithName == null
435   Объявляет — XElement ElementInsert = new XElement(BuildGraphNamespace + "Option");
436   Вызывает ElementInsert.SetAttributeValue("Name", OptionName)
437   Вызывает ElementInsert.SetAttributeValue("DefaultValue", DefaultValue)
438   Вызывает ElementInsert.SetAttributeValue("Description", Description)
439   Вызывает Root.Add(ElementInsert)
442 Иначе
443   Вызывает OptionElementWithName.SetAttributeValue("Description", Description)
444   Вызывает OptionElementWithName.SetAttributeValue("DefaultValue", DefaultValue)
```

<a id="sym-19924"></a>

## InsertOrUpdateTestProperty

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 448 · method

```
InsertOrUpdateTestProperty(XElement Root, string PropertyName, string PropertyValue, bool Append)
```

AST · строки 448–463

```
450 Объявляет — XElement? PropertyElementWithName = Root.Elements(BuildGraphNamespace + "Property") .Where(prop => prop.Attribute("Name").Value == PropertyName).FirstOrDefault();
452 Если PropertyElementWithName == null
454   Объявляет — XElement ElementInsert = new XElement(BuildGraphNamespace + "Property");
455   Вызывает ElementInsert.SetAttributeValue("Name", PropertyName)
456   Вызывает ElementInsert.SetAttributeValue("Value", !Append ? PropertyValue : $"$({PropertyName});{PropertyValue}")
457   Вызывает Root.Add(ElementInsert)
460 Иначе
461   Вызывает PropertyElementWithName.SetAttributeValue("Value", !Append ? PropertyValue : $"$({PropertyName});{PropertyValue}")
```

<a id="sym-19925"></a>

## MakeFileWriteable

Source/Programs/UnrealBuildTool/Configuration/Rules/TestModuleRules.cs, строка 468 · method

```
MakeFileWriteable(string InFilePath)
```

AST · строки 468–471

```
470 Вызывает System.IO.File.SetAttributes(InFilePath, System.IO.File.GetAttributes(InFilePath) & ~FileAttributes.ReadOnly)
```

<a id="sym-19926"></a>

## TestTargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 144 · method

```
TestTargetRules(TargetInfo target)
```

Границы Ctags · строки 144–195

```
146 Вызывает SetupCommonProperties(target)
148 Записывает в ExeBinariesSubFolder значение LaunchModuleName = Name + (ExplicitTestsTarget ? String.Empty : "Tests")
150 Если ExplicitTestsTarget
152   Записывает в bBuildInSolutionByDefault значение true
153   Если ProjectFile != null
155     Объявляет — DirectoryReference samplesDirectory = DirectoryReference.Combine(Unreal.RootDirectory, "Samples");
156     Если !ProjectFile.IsUnderDirectory(Unreal.EngineDirectory)
158       Если ProjectFile.IsUnderDirectory(samplesDirectory)
160         Записывает в SolutionDirectory значение Path.Combine("Samples", ProjectFile.Directory.GetDirectoryName(), "LowLevelTests")
163       Иначе
164         Записывает в SolutionDirectory значение Path.Combine("Games", ProjectFile.Directory.GetDirectoryName(), "LowLevelTests")
168     Иначе
169       Записывает в SolutionDirectory значение "Programs/LowLevelTests"
173   Иначе
174     Записывает в SolutionDirectory значение "Programs/LowLevelTests"
179   Записывает в bNeverCompileAgainstEngine значение true
182 Если target.Platform == UnrealTargetPlatform.Win64
184   Объявляет — string outputName = target.Name;
185   Если target.Configuration != UndecoratedConfiguration
187     Записывает в outputName значение outputName + "-" + target.Platform + "-" + target.Configuration
189   Если File != null
191     Объявляет — FileReference outputTestFile = FileReference.Combine(GetOutputDirectory(), "Binaries", target.Platform.ToString(), ExeBinariesSubFolder, $"{outputName}.exe.is_unreal_test");
192     Вызывает PostBuildSteps.Add("echo > " + outputTestFile.FullName)
```

<a id="sym-19927"></a>

## GetOutputDirectory

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 197 · method

```
GetOutputDirectory()
```

AST · строки 197–209

```
199 Объявляет — DirectoryReference outputDirectory;
200 Если ProjectFile != null && File!.IsUnderDirectory(ProjectFile.Directory)
202   Записывает в outputDirectory значение UEBuildTarget.GetOutputDirectoryForExecutable(ProjectFile.Directory, File)
205 Иначе
206   Записывает в outputDirectory значение UEBuildTarget.GetOutputDirectoryForExecutable(Unreal.EngineDirectory, File!)
208 Возвращает outputDirectory
```

<a id="sym-19928"></a>

## Create

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 214 · method

```
Create(TargetRules rules, TargetInfo targetInfo)
```

AST · строки 214–235

```
216 Объявляет — Type testTargetRulesType = typeof(TestTargetRules);
217 Объявляет — TestTargetRules testRules = (TestTargetRules)RuntimeHelpers.GetUninitializedObject(testTargetRulesType);
220 Записывает в testRules.Logger значение rules.Logger
222 Объявляет — ConstructorInfo? constructor = testTargetRulesType.GetConstructor(new Type[] { typeof(TargetRules), typeof(TargetInfo) }) ?? throw new BuildException("No constructor found on {0} which takes first argument of type TargetRules and second of type TargetInfo.", testTargetRulesType.Name);
224 Защищённый блок — try
226   Вызывает constructor.Invoke(testRules, new object[] { rules, targetInfo })
227   Вызывает CppCompileWarnings.ApplyTargetDefaults(testRules.CppCompileWarningSettings)
229   Обработчик исключения — catch (Exception ex)
231     Выбрасывает исключение — throw new BuildException(ex, "Unable to instantiate instance of '{0}' object type from compiled assembly '{1}'.  Unreal Build Tool creates an instance of your module's 'Rules' object in order to find out about your module's requirements.  The CLR exception details may provide more information:  {2}", testTargetRulesType.Name, Path.GetFileNameWithoutExtension(testTargetRulesType.Assembly?.Location), ex.ToString());
234 Возвращает testRules
```

<a id="sym-19929"></a>

## TestTargetRules

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 242 · method

```
TestTargetRules(TargetRules testedTarget, TargetInfo target)
```

Границы Ctags · строки 242–267

```
244 Если testedTarget is TestTargetRules
246   Выбрасывает исключение — throw new BuildException("TestedTarget can't be of type TestTargetRules.");
249 Записывает в TestedTarget значение testedTarget
251 Записывает в TargetFiles значение testedTarget.TargetFiles
253 Записывает в ExeBinariesSubFolder значение Name = testedTarget.Name + "Tests"
254 Записывает в TargetSourceFile значение File = testedTarget.File
255 Если testedTarget.LaunchModuleName != null
257   Записывает в LaunchModuleName значение testedTarget.LaunchModuleName + "Tests"
260 Вызывает ManifestFileNames.Clear()
261 Вызывает ManifestFileNames.AddRange(testedTarget.ManifestFileNames)
263 Записывает в WindowsPlatform значение testedTarget.WindowsPlatform
265 Вызывает SetupCommonProperties(target)
266 Вызывает SetupImplicitTestProperties(testedTarget)
```

<a id="sym-19930"></a>

## SetupCommonProperties

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 269 · method

```
SetupCommonProperties(TargetInfo target)
```

AST · строки 269–385

```
271 Записывает в IncludeOrderVersion значение EngineIncludeOrderVersion.Latest
273 Записывает в bIsTestTargetOverride значение true
275 Записывает в VSTestRunSettingsFile значение FileReference.Combine(Unreal.EngineDirectory, "Source", "Programs", "LowLevelTests", "vstest.runsettings")
277 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
279 Записывает в Type значение TargetType.Program
280 Записывает в LinkType значение TargetLinkType.Monolithic
282 Записывает в bBuildInSolutionByDefault значение false
284 Записывает в bDeployAfterCompile значение true
285 Записывает в bIsBuildingConsoleApplication значение true
290 Записывает в bBuildDeveloperTools значение false
293 Записывает в bCompileICU значение false
296 Записывает в bForceBuildShaderFormats значение false
299 Записывает в bCompileAgainstEnginePrivate значение false
300 Записывает в bCompileAgainstEditor значение bTestsRequireEditor
301 Записывает в bCompileAgainstCoreUObject значение bTestsRequireCoreUObject
302 Записывает в bCompileAgainstApplicationCore значение bTestsRequireApplicationCore
303 Записывает в bCompileCEF3 значение false
306 Записывает в bForceDisableAutomationTests значение true
308 Записывает в bDebugBuildsActuallyUseDebugCRT значение true
311 Записывает в bUseLoggingInShipping значение true
314 Записывает в bForceEnableExceptions значение true
316 Записывает в bBuildWithEditorOnlyData значение false
317 Записывает в bBuildRequiresCookedData значение true
318 Записывает в bBuildDeveloperTools значение false
320 Записывает в bUsePlatformFileStub значение (Platform == UnrealTargetPlatform.Android)
323 Если target.Configuration == UnrealTargetConfiguration.Debug
325   Записывает в bDebugBuildsActuallyUseDebugCRT значение true
328 Если !ExplicitTestsTarget && TestedTarget != null
330   Вызывает GlobalDefinitions.AddRange(TestedTarget.GlobalDefinitions)
333 Вызывает GlobalDefinitions.Add("AUTOSDKS_ENABLED=0")
334 Вызывает GlobalDefinitions.Add("STATS=0")
335 Вызывает GlobalDefinitions.Add("TEST_FOR_VALID_FILE_SYSTEM_MEMORY=0")
338 Вызывает GlobalDefinitions.Add("UE_LLT_WITH_MOCK_ENGINE_DEFAULTS=0")
341 Если target.Platform == UnrealTargetPlatform.Android
343   Записывает в UndecoratedConfiguration значение target.Configuration
345   Вызывает GlobalDefinitions.Add("USE_ANDROID_INPUT=0")
346   Вызывает GlobalDefinitions.Add("USE_ANDROID_OPENGL=0")
347   Вызывает GlobalDefinitions.Add("USE_ANDROID_LAUNCH=0")
349   Записывает в bUseAndroidJni значение false
353   Объявляет — string IntermediatePath = Path.Combine(Unreal.EngineDirectory.FullName, "Intermediate", "Android");
354   Объявляет — FileReference versionScriptFile = new FileReference(Path.Combine(IntermediatePath, $"LLTWorkaroundScript-{Name}.ldscript"));
355   Объявляет — string SymbolsLinkScriptContent = @"{
					global: _Znwm*; _Znam*; _ZdlPv*; _ZdaPv*;
					global: LowLevelTestsMain;
					global: JNI_OnLoad;
					global: Java_com_epicgames_unreal_tests_TestActivity_runTests;
					*VM*;
					*AndroidPath*;
					*Catch*;
					local: *;
				};";
365   Если !Directory.Exists(IntermediatePath)
367     Вызывает Directory.CreateDirectory(IntermediatePath)
369   Вызывает FileReference.WriteAllTextIfDifferent(versionScriptFile, SymbolsLinkScriptContent)
370   Записывает в AdditionalLinkerArguments значение " -Wl,--version-script=\"" + versionScriptFile + "\""
372 Иначе
372   Если target.Platform == UnrealTargetPlatform.IOS
374     Записывает в bIsBuildingConsoleApplication значение false
377 Если target.Arguments != null
379   Объявляет — string? selectedModules;
380   Если target.Arguments.TryGetValue("-SelectModules=", out selectedModules)
382     Записывает в SelectedTestModuleNames значение [.. selectedModules.Split(',')]
```

<a id="sym-19931"></a>

## SetupImplicitTestProperties

Source/Programs/UnrealBuildTool/Configuration/Rules/TestTargetRules.cs, строка 387 · method

```
SetupImplicitTestProperties(TargetRules testedTarget)
```

AST · строки 387–396

```
389 Объявляет — bool isEditorTestedTarget = (testedTarget.Type == TargetType.Editor);
390 Записывает в bBuildWithEditorOnlyData значение bCompileAgainstEditor = isEditorTestedTarget
391 Записывает в bBuildDeveloperTools значение bCompileAgainstEngine && isEditorTestedTarget
393 Записывает в bUsePlatformFileStub значение bCompileAgainstEngine
394 Записывает в bMockEngineDefaults значение bCompileAgainstEngine
395 Записывает в bCompileWithPluginSupport значение bCompileAgainstEngine
```

<a id="sym-19932"></a>

## UEBuildBinary

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 151 · method

```
UEBuildBinary( UEBuildBinaryType Type, IEnumerable<FileReference> OutputFilePaths, DirectoryReference IntermediateDirectory, bool bAllowExports, bool bBuildAdditionalConsoleApp, bool bBuildConsoleAppOnly, UEBuildModuleCPP PrimaryModule, bool bUsePrecompiled )
```

Границы Ctags · строки 151–195

```
162 Записывает в this.Type значение Type
163 Записывает в OutputDir значение OutputFilePaths.First().Directory
164 Записывает в this.OutputFilePaths значение new List<FileReference>(OutputFilePaths)
165 Записывает в this.IntermediateDirectory значение IntermediateDirectory
166 Записывает в this.bAllowExports значение bAllowExports
167 Записывает в this.bBuildAdditionalConsoleApp значение bBuildAdditionalConsoleApp
168 Записывает в this.bBuildConsoleAppOnly значение bBuildConsoleAppOnly
169 Записывает в this.PrimaryModule значение PrimaryModule
170 Записывает в this.bUsePrecompiled значение bUsePrecompiled
172 Записывает в PrimaryModule.bCreatePerModuleFile значение true
174 Вызывает Modules.Add(PrimaryModule)
177 Записывает в DependentLinkLibraries значение new(() => { List<FileReference> libs = new (); foreach (FileReference OutputFilePath in OutputFilePaths) { FileReference LibraryFileName; if (Type == UEBuildBinaryType.StaticLibrary || !PrimaryModule.Rules.Target.Platform.IsInGroup(UnrealPlatformGroup.Microsoft)) { LibraryFileName = OutputFilePath; } else { LibraryFileName = FileReference.Combine(IntermediateDirectory, OutputFilePath.GetFileNameWithoutExtension() + ".lib"); } libs.Add(LibraryFileName); } return libs; })
```

<a id="sym-19933"></a>

## PrepareRuntimeDependencies

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 201 · method

```
PrepareRuntimeDependencies(DirectoryReference ExeDir)
```

AST · строки 201–251

```
203 Вызывает RuntimeDependencies.Clear()
204 Перебор — foreach (UEBuildModule Module in Modules)
206   Перебор — foreach (ModuleRules.RuntimeDependency Dependency in Module.Rules.RuntimeDependencies.Inner)
208     Если Dependency.SourcePath == null
211       Объявляет — string ExpandedPath = Module.ExpandPathVariables(Dependency.Path, OutputDir, ExeDir);
212       Если FileFilter.FindWildcardIndex(ExpandedPath) == -1
214         Вызывает RuntimeDependencies.Add(new ModuleRules.RuntimeDependency(ExpandedPath, Dependency.Type))
217       Иначе
218         Вызывает RuntimeDependencies.AddRange(FileFilter.ResolveWildcard(ExpandedPath).Select(x => new ModuleRules.RuntimeDependency(x.FullName, Dependency.Type)))
222     Иначе
224       Объявляет — FilePattern SourcePattern = new FilePattern(Unreal.EngineSourceDirectory, Module.ExpandPathVariables(Dependency.SourcePath, OutputDir, ExeDir));
225       Объявляет — FilePattern TargetPattern = new FilePattern(Unreal.EngineSourceDirectory, Module.ExpandPathVariables(Dependency.Path, OutputDir, ExeDir));
228       Если Dependency.Type == StagedFileType.DebugNonUFS && !SourcePattern.ContainsWildcards() && !FileReference.Exists(SourcePattern.GetSingleFile())
230         Переходит к следующей итерации — continue;
234       Объявляет — Dictionary<FileReference, FileReference> Mapping;
235       Защищённый блок — try
237         Записывает в Mapping значение FilePattern.CreateMapping(null, ref SourcePattern, ref TargetPattern)
239         Обработчик исключения — catch (FilePatternException Ex)
241           Вызывает ExceptionUtils.AddContext(Ex, "while creating runtime dependencies for module '{0}'", Module.Name)
242           Выбрасывает исключение — throw;
244       Перебор — foreach (KeyValuePair<FileReference, FileReference> Pair in Mapping)
246         Вызывает RuntimeDependencies.Add(new ModuleRules.RuntimeDependency(Pair.Key.FullName, Pair.Value.FullName, Dependency.Type))
```

<a id="sym-19934"></a>

## Build

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 265 · method

```
Build(ReadOnlyTargetRules Target, UEToolChain ToolChain, CppCompileEnvironment CompileEnvironment, LinkEnvironment LinkEnvironment, ISourceFileWorkingSet WorkingSet, DirectoryReference ExeDir, IActionGraphBuilder Graph, ILogger Logger)
```

AST · строки 265–355

```
268 Если bUsePrecompiled && !(Target.LinkType == TargetLinkType.Monolithic && Target.bDisableLinking)
270   Возвращает new List<FileItem>()
274 Объявляет — LinkEnvironment BinaryLinkEnvironment = SetupBinaryLinkEnvironment(Target, ToolChain, LinkEnvironment, CompileEnvironment, WorkingSet, ExeDir, Graph, Logger);
277 Если ProjectFileGenerator.bGenerateProjectFiles
279   Возвращает BinaryLinkEnvironment.InputFiles
283 Если Target.bDisableLinking
285   Если Target.LinkType == TargetLinkType.Modular
288     Вызывает Graph.SetOutputItemsForModule(PrimaryModule.Name, BinaryLinkEnvironment.InputFiles.ToArray())
291   Возвращает BinaryLinkEnvironment.InputFiles
295 Объявляет — List<FileItem> OutputFiles = new List<FileItem>();
296 Если bCreateImportLibrarySeparately
299   Записывает в BinaryLinkEnvironment.bIsCrossReferenced значение true
303 Вызывает OutputFiles.AddRange(ToolChain.LinkImportLibrary(BinaryLinkEnvironment, Graph))
306 Если bBuildConsoleAppOnly
308   Записывает в BinaryLinkEnvironment.bIsBuildingConsoleApplication значение true
309   Записывает в BinaryLinkEnvironment.bCodeCoverage значение CompileEnvironment.bCodeCoverage
310   Записывает в BinaryLinkEnvironment.WindowsEntryPointOverride значение "WinMainCRTStartup"
311   Записывает в BinaryLinkEnvironment.OutputFilePaths значение BinaryLinkEnvironment.OutputFilePaths.Select(Path => GetAdditionalConsoleAppPath(Path)).ToList()
313 Иначе
313   Если bBuildAdditionalConsoleApp
316     Объявляет — LinkEnvironment ConsoleAppLinkEnvironment = new LinkEnvironment(BinaryLinkEnvironment);
317     Записывает в ConsoleAppLinkEnvironment.bIsBuildingConsoleApplication значение true
318     Записывает в ConsoleAppLinkEnvironment.bCodeCoverage значение CompileEnvironment.bCodeCoverage
319     Записывает в ConsoleAppLinkEnvironment.WindowsEntryPointOverride значение "WinMainCRTStartup"
320     Записывает в ConsoleAppLinkEnvironment.OutputFilePaths значение ConsoleAppLinkEnvironment.OutputFilePaths.Select(Path => GetAdditionalConsoleAppPath(Path)).ToList()
323     Объявляет — FileItem[] ConsoleAppOutputFiles = ToolChain.LinkAllFiles(ConsoleAppLinkEnvironment, false, Graph);
324     Вызывает OutputFiles.AddRange(ConsoleAppOutputFiles)
326     Перебор — foreach (FileItem Executable in ConsoleAppOutputFiles)
328       Вызывает OutputFiles.AddRange(ToolChain.PostBuild(Target, Executable, ConsoleAppLinkEnvironment, Graph))
334 Если Target.LinkType == TargetLinkType.Monolithic && BinaryLinkEnvironment.bIsBuildingDLL
336   Записывает в BinaryLinkEnvironment.LocalShadowDirectory значение BinaryLinkEnvironment.OutputFilePath.Directory
340 Объявляет — FileItem[] Executables = ToolChain.LinkAllFiles(BinaryLinkEnvironment, false, Graph);
341 Вызывает OutputFiles.AddRange(Executables)
344 Если Target.LinkType == TargetLinkType.Modular
346   Вызывает Graph.SetOutputItemsForModule(PrimaryModule.Name, OutputFiles.ToArray())
349 Перебор — foreach (FileItem Executable in Executables)
351   Вызывает OutputFiles.AddRange(ToolChain.PostBuild(Target, Executable, BinaryLinkEnvironment, Graph))
354 Возвращает OutputFiles
```

<a id="sym-19935"></a>

## CollectRuntimeDependencies

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 362 · method

```
CollectRuntimeDependencies(List<RuntimeDependency> OutRuntimeDependencies, Dictionary<FileReference, FileReference> TargetFileToSourceFile)
```

AST · строки 362–385

```
364 Перебор — foreach (ModuleRules.RuntimeDependency Dependency in RuntimeDependencies)
366   Объявляет — FileReference DepFile = new FileReference(Dependency.Path);
367   Если Dependency.SourcePath == null
369     Вызывает OutRuntimeDependencies.Add(new RuntimeDependency(DepFile, Dependency.Type))
372   Иначе
373     Объявляет — FileReference? ExistingSourceFile;
374     Если !TargetFileToSourceFile.TryGetValue(DepFile, out ExistingSourceFile)
376       Записывает в TargetFileToSourceFile[DepFile] значение new FileReference(Dependency.SourcePath)
377       Вызывает OutRuntimeDependencies.Add(new RuntimeDependency(DepFile, Dependency.Type))
379     Иначе
379       Если ExistingSourceFile.FullName != Dependency.SourcePath
381         Выбрасывает исключение — throw new BuildException("Runtime dependency '{0}' is configured to be staged from '{1}' and '{2}'", Dependency.Path, Dependency.SourcePath, ExistingSourceFile);
```

<a id="sym-19936"></a>

## SetupDependentLinkEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 392 · method

```
SetupDependentLinkEnvironment(LinkEnvironment DependentLinkEnvironment)
```

AST · строки 392–395

```
394 Вызывает DependentLinkEnvironment.Libraries.AddRange(DependentLinkLibraries.Value)
```

<a id="sym-19937"></a>

## FindHotReloadModules

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 401 · method

```
FindHotReloadModules()
```

AST · строки 401–404

```
403 Возвращает Modules.Where(x => x.Rules.Context.bCanHotReload)
```

<a id="sym-19938"></a>

## GetAllDependencyModules

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 412 · method

```
GetAllDependencyModules(bool bIncludeDynamicallyLoaded, bool bForceCircular)
```

AST · строки 412–439

```
414 Если Modules.Count == 1 && bIncludeDynamicallyLoaded && bForceCircular
416   Объявляет — UEBuildModule First = Modules[0];
417   Если First.DependenciesForStableTopologicalSort != null
419     Возвращает First.DependenciesForStableTopologicalSort
423 Объявляет — List<UEBuildModule> ReferencedModules = new List<UEBuildModule>();
425 Объявляет — using Pooled<HashSet<UEBuildModule>> rented = HashSetPool<UEBuildModule>.Rent();
426 Объявляет — HashSet<UEBuildModule> IgnoreReferencedModules = rented.Value;
428 Перебор — foreach (UEBuildModule Module in Modules)
430   Если IgnoreReferencedModules.Add(Module)
432     Вызывает Module.GetAllDependencyModules(ReferencedModules, IgnoreReferencedModules, bIncludeDynamicallyLoaded, bForceCircular, bOnlyDirectDependencies: false)
434     Вызывает ReferencedModules.Add(Module)
438 Возвращает ReferencedModules
```

<a id="sym-19939"></a>

## FindModuleReferences

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 446 · method

```
FindModuleReferences(Dictionary<UEBuildModule, UEBuildModule?> ReferencedBy)
```

AST · строки 446–478

```
448 Объявляет — List<UEBuildModule> ReferencedModules = new List<UEBuildModule>();
449 Перебор — foreach (UEBuildModule Module in Modules)
451   Вызывает ReferencedModules.Add(Module)
452   Вызывает ReferencedBy.Add(Module, null)
455 Объявляет — List<UEBuildModule> DirectlyReferencedModules = new List<UEBuildModule>();
457 Объявляет — using Pooled<HashSet<UEBuildModule>> rented = HashSetPool<UEBuildModule>.Rent();
458 Объявляет — HashSet<UEBuildModule> VisitedModules = rented.Value;
460 Цикл — for (int Idx = 0; Idx < ReferencedModules.Count; Idx++)
462   Объявляет — UEBuildModule SourceModule = ReferencedModules[Idx];
465   Вызывает DirectlyReferencedModules.Clear()
466   Вызывает SourceModule.GetAllDependencyModules(DirectlyReferencedModules, VisitedModules, false, false, true)
469   Перебор — foreach (UEBuildModule DirectlyReferencedModule in DirectlyReferencedModules)
471     Если !ReferencedBy.ContainsKey(DirectlyReferencedModule)
473       Вызывает ReferencedBy.Add(DirectlyReferencedModule, SourceModule)
474       Вызывает ReferencedModules.Add(DirectlyReferencedModule)
```

<a id="sym-19940"></a>

## SetCreateImportLibrarySeparately

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 484 · method

```
SetCreateImportLibrarySeparately(bool bInCreateImportLibrarySeparately)
```

AST · строки 484–487

```
486 Записывает в bCreateImportLibrarySeparately значение bInCreateImportLibrarySeparately
```

<a id="sym-19941"></a>

## AddModule

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 493 · method

```
AddModule(UEBuildModule Module)
```

AST · строки 493–499

```
495 Если !Modules.Contains(Module)
497   Вызывает Modules.Add(Module)
```

<a id="sym-19942"></a>

## GetBuildProducts

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 508 · method

```
GetBuildProducts(ReadOnlyTargetRules Target, UEToolChain ToolChain, Dictionary<FileReference, BuildProductType> BuildProducts, bool bCreateDebugInfo)
```

AST · строки 508–569

```
511 Перебор — foreach (UEBuildModule Module in Modules)
513   Вызывает Module.GetBuildProducts(ToolChain, BuildProducts)
517 Если !Target.bDisableLinking
520   Объявляет — BuildProductType OutputType = BuildProductType.RequiredResource;
521   Выбор ветви — switch (Type)
522     Операция — { case UEBuildBinaryType.Executable: OutputType = BuildProductType.Executable; break; case UEBuildBinaryType.DynamicLinkLibrary: OutputType = BuildProductType.DynamicLibrary; break; case UEBuildBinaryType.StaticLibrary: OutputType = BuildProductType.BuildResource; break; }
535   Объявляет — string[] DebugExtensions = UEBuildPlatform.GetBuildPlatform(Target.Platform).GetDebugInfoExtensions(Target, Type);
537   Если Type == UEBuildBinaryType.Executable && bBuildConsoleAppOnly
539     Перебор — foreach (FileReference OutputFilePath in OutputFilePaths)
541       Вызывает AddBuildProductAndDebugFiles(GetAdditionalConsoleAppPath(OutputFilePath), OutputType, DebugExtensions, BuildProducts, ToolChain, bCreateDebugInfo)
545   Иначе
546     Перебор — foreach (FileReference OutputFilePath in OutputFilePaths)
548       Вызывает AddBuildProductAndDebugFiles(OutputFilePath, OutputType, DebugExtensions, BuildProducts, ToolChain, bCreateDebugInfo)
553   Если Type == UEBuildBinaryType.Executable && !bBuildConsoleAppOnly && bBuildAdditionalConsoleApp
555     Перебор — foreach (FileReference OutputFilePath in OutputFilePaths)
557       Вызывает AddBuildProductAndDebugFiles(GetAdditionalConsoleAppPath(OutputFilePath), OutputType, DebugExtensions, BuildProducts, ToolChain, bCreateDebugInfo)
562   Объявляет — List<string> Libraries = new List<string>();
563   Объявляет — List<UEBuildBundleResource> BundleResources = new List<UEBuildBundleResource>();
564   Вызывает GatherAdditionalResources(Libraries, BundleResources)
567   Вызывает ToolChain.ModifyBuildProducts(Target, this, Libraries, BundleResources, BuildProducts)
```

<a id="sym-19943"></a>

## AddBuildProductAndDebugFiles

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 580 · method

```
AddBuildProductAndDebugFiles(FileReference OutputFile, BuildProductType OutputType, string[] DebugExtensions, Dictionary<FileReference, BuildProductType> BuildProducts, UEToolChain ToolChain, bool bCreateDebugInfo)
```

AST · строки 580–593

```
582 Вызывает BuildProducts.Add(OutputFile, OutputType)
584 Перебор — foreach (string DebugExtension in DebugExtensions)
586   Если !String.IsNullOrEmpty(DebugExtension) && ToolChain.ShouldAddDebugFileToReceipt(OutputFile, OutputType) && bCreateDebugInfo
590     Вызывает BuildProducts.Add(ToolChain.GetDebugFile(OutputFile, DebugExtension), BuildProductType.SymbolFile)
```

<a id="sym-19944"></a>

## GatherAdditionalResources

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 601 · method

```
GatherAdditionalResources(List<string> Libraries, List<UEBuildBundleResource> BundleResources)
```

AST · строки 601–607

```
603 Перебор — foreach (UEBuildModule Module in Modules)
605   Вызывает Module.GatherAdditionalResources(Libraries, BundleResources)
```

<a id="sym-19945"></a>

## GetAdditionalConsoleAppPath

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 614 · method

```
GetAdditionalConsoleAppPath(FileReference BinaryPath)
```

AST · строки 614–623

```
616 Объявляет — DirectoryReference Directory = BinaryPath.Directory;
617 Если Directory.FullName.EndsWith(".app/Contents/MacOS", StringComparison.Ordinal)
619   Записывает в Directory значение Directory.ParentDirectory!.ParentDirectory!.ParentDirectory!
622 Возвращает FileReference.Combine(Directory, BinaryPath.GetFileNameWithoutExtension() + "-Cmd" + BinaryPath.GetExtension())
```

<a id="sym-19946"></a>

## CheckRestrictedFolders

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 629 · method

```
CheckRestrictedFolders(List<DirectoryReference> RootDirectories, Dictionary<UEBuildModule, Dictionary<RestrictedFolder, DirectoryReference>> ModuleRestrictedFolderCache, ILogger Logger)
```

AST · строки 629–694

```
632 Объявляет — Dictionary<UEBuildModule, UEBuildModule?> ModuleReferencedBy = new Dictionary<UEBuildModule, UEBuildModule?>();
633 Вызывает FindModuleReferences(ModuleReferencedBy)
636 Объявляет — bool bResult = true;
637 Перебор — foreach (FileReference OutputFilePath in OutputFilePaths)
640   Объявляет — DirectoryReference? BaseDir = RootDirectories.FirstOrDefault(x => OutputFilePath.IsUnderDirectory(x));
641   Если BaseDir == null
643     Переходит к следующей итерации — continue;
647   Объявляет — List<RestrictedFolder> BinaryFolders = RestrictedFolders.FindPermittedRestrictedFolderReferences(BaseDir, OutputFilePath.Directory);
649   Объявляет — List<RestrictedFolder> AliasedBinaryFolders = new List<RestrictedFolder>();
650   Перебор — foreach (RestrictedFolder BinaryFolder in BinaryFolders)
652     Объявляет — string? Alias;
653     Если PrimaryModule.AliasRestrictedFolders.TryGetValue(BinaryFolder.ToString(), out Alias)
655       Перебор — foreach (RestrictedFolder Folder in RestrictedFolder.GetValues())
657         Если Folder.ToString().Equals(Alias, StringComparison.Ordinal)
659           Вызывает AliasedBinaryFolders.Add(Folder)
664   Вызывает BinaryFolders.AddRange(AliasedBinaryFolders)
667   Перебор — foreach (UEBuildModule Module in ModuleReferencedBy.Keys)
670     Объявляет — Dictionary<RestrictedFolder, DirectoryReference>? ModuleRestrictedFolders;
671     Если !ModuleRestrictedFolderCache.TryGetValue(Module, out ModuleRestrictedFolders)
673       Записывает в ModuleRestrictedFolders значение Module.FindRestrictedFolderReferences(RootDirectories)
674       Вызывает ModuleRestrictedFolderCache.Add(Module, ModuleRestrictedFolders)
678     Перебор — foreach (KeyValuePair<RestrictedFolder, DirectoryReference> Pair in ModuleRestrictedFolders)
680       Если !BinaryFolders.Contains(Pair.Key)
682         Объявляет — List<string> ReferenceChain = new List<string>();
683         Цикл — for (UEBuildModule? ReferencedModule = Module; ReferencedModule != null; ReferencedModule = ModuleReferencedBy[ReferencedModule])
685           Вызывает ReferenceChain.Insert(0, ReferencedModule.Name)
687         Вызывает Logger.LogError("Output binary \"{OutputFilePath}\" is not in a {Folder} folder, but references \"{ReferenceFile}\" via {ReferenceChain}.", OutputFilePath, Pair.Key.ToString(), Pair.Value, String.Join(" -> ", ReferenceChain))
688         Записывает в bResult значение false
693 Возвращает bResult
```

<a id="sym-19947"></a>

## ExportJson

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 700 · method

```
ExportJson(JsonWriter Writer)
```

AST · строки 700–711

```
702 Вызывает Writer.WriteValue("File", OutputFilePath.FullName)
703 Вызывает Writer.WriteValue("Type", Type.ToString())
705 Вызывает Writer.WriteArrayStart("Modules")
706 Перебор — foreach (UEBuildModule Module in Modules)
708   Вызывает Writer.WriteValue(Module.Name)
710 Вызывает Writer.WriteArrayEnd()
```

<a id="sym-19948"></a>

## IsBuildingDll

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 715 · method

```
IsBuildingDll(UEBuildBinaryType Type)
```

AST · строки 715–718

```
717 Возвращает Type == UEBuildBinaryType.DynamicLinkLibrary
```

<a id="sym-19949"></a>

## IsBuildingLibrary

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 720 · method

```
IsBuildingLibrary(UEBuildBinaryType Type)
```

AST · строки 720–723

```
722 Возвращает Type == UEBuildBinaryType.StaticLibrary
```

<a id="sym-19950"></a>

## CreateBinaryCompileEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 725 · method

```
CreateBinaryCompileEnvironment(CppCompileEnvironment GlobalCompileEnvironment)
```

AST · строки 725–731

```
727 Объявляет — CppCompileEnvironment BinaryCompileEnvironment = new CppCompileEnvironment(GlobalCompileEnvironment);
728 Записывает в BinaryCompileEnvironment.bIsBuildingDLL значение IsBuildingDll(Type)
729 Записывает в BinaryCompileEnvironment.bIsBuildingLibrary значение IsBuildingLibrary(Type)
730 Возвращает BinaryCompileEnvironment
```

<a id="sym-19951"></a>

## SetupBinaryLinkEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 733 · method

```
SetupBinaryLinkEnvironment(ReadOnlyTargetRules Target, UEToolChain ToolChain, LinkEnvironment LinkEnvironment, CppCompileEnvironment CompileEnvironment, ISourceFileWorkingSet WorkingSet, DirectoryReference ExeDir, IActionGraphBuilder Graph, ILogger Logger)
```

AST · строки 733–872

```
735 Объявляет — LinkEnvironment BinaryLinkEnvironment = new LinkEnvironment(LinkEnvironment);
736 Объявляет — List<UEBuildBinary> BinaryDependencies = new List<UEBuildBinary>();
738 Объявляет — using Pooled<HashSet<UEBuildModule>> rented = HashSetPool<UEBuildModule>.Rent();
739 Объявляет — HashSet<UEBuildModule> LinkEnvironmentVisitedModules = rented.Value;
741 Объявляет — CppCompileEnvironment BinaryCompileEnvironment = CreateBinaryCompileEnvironment(CompileEnvironment);
743 Если BinaryCompileEnvironment.bUseSharedBuildEnvironment && Target.ProjectFile != null && IntermediateDirectory.IsUnderDirectory(Target.ProjectFile.Directory)
745   Записывает в BinaryCompileEnvironment.bUseSharedBuildEnvironment значение false
748 Объявляет — using Pooled<HashSet<FileItem>> rented2 = HashSetPool<FileItem>.Rent();
749 Объявляет — HashSet<FileItem> InputFilesLookup = rented2.Value;
751 Объявляет — List<UEBuildModule> CompiledModules = [];
752 Перебор — foreach (UEBuildModule Module in UEBuildModule.StableTopologicalSort(Modules))
754   Если Module.Binary == null || Module.Binary == this
756     Вызывает CompiledModules.Add(Module)
759   Иначе
760     Вызывает BinaryDependencies.Add(Module.Binary)
763     Вызывает Module.SetupPrivateLinkEnvironment(this, BinaryLinkEnvironment, BinaryDependencies, LinkEnvironmentVisitedModules, ExeDir, Logger)
767 Объявляет — List<FileItem>[] LinkInputFilesArray = new List<FileItem>[CompiledModules.Count];
770 Вызывает Parallel2.For(0, CompiledModules.Count, index => { LinkInputFilesArray[index] = CompiledModules[index].Compile(Target, ToolChain, BinaryCompileEnvironment, WorkingSet, Graph, Logger); })
775 Цикл — for (int index = 0, e = CompiledModules.Count; index != e; ++index)
777   Объявляет — UEBuildModule Module = CompiledModules[index];
780   Вызывает BinaryCompileEnvironment.AutoRTFMExternalMappingFiles.UnionWith(Module.PublicAutoRTFMExternalMappingFiles)
782   Объявляет — List<FileItem> LinkInputFiles = LinkInputFilesArray[index];
784   Вызывает InputObjects.UnionWith(LinkInputFiles.Where(x => x.HasExtension(".obj") || x.HasExtension(".o")))
787   Если Target.LinkType == TargetLinkType.Monolithic
789     Вызывает Graph.SetOutputItemsForModule(Module.Name, LinkInputFiles.ToArray())
793   Перебор — foreach (FileItem LinkInputFile in LinkInputFiles)
795     Если InputFilesLookup.Add(LinkInputFile)
797       Вызывает BinaryLinkEnvironment.InputFiles.Add(LinkInputFile)
802   Если Target.ProjectFile != null && BinaryLinkEnvironment.InputFiles.Any(x => x.Location.IsUnderDirectory(Target.ProjectFile.Directory))
804     Записывает в BinaryLinkEnvironment.RootPaths[CppRootPathFolder.Project] значение Target.ProjectFile.Directory
808   Если Module.Rules.bRequiresImplementModule ?? true
810     Вызывает BinaryLinkEnvironment.IncludeFunctions.Add($"IMPLEMENT_MODULE_{Module.Name}")
814   Вызывает Module.SetupPrivateLinkEnvironment(this, BinaryLinkEnvironment, BinaryDependencies, LinkEnvironmentVisitedModules, ExeDir, Logger)
818 Перебор — foreach (UEBuildBinary BinaryDependency in BinaryDependencies)
820   Вызывает BinaryDependency.SetupDependentLinkEnvironment(BinaryLinkEnvironment)
824 Перебор — foreach (UEBuildModule VisitedModule in LinkEnvironmentVisitedModules)
826   Вызывает VisitedModule.LinkDebuggerVisualizers(BinaryLinkEnvironment.DebuggerVisualizerFiles, ToolChain)
830 Записывает в BinaryLinkEnvironment.OutputFilePaths значение [.. OutputFilePaths]
833 Записывает в BinaryLinkEnvironment.LinkType значение Target.LinkType
836 Записывает в BinaryLinkEnvironment.bHasExports значение bAllowExports
839 Записывает в BinaryLinkEnvironment.IntermediateDirectory значение IntermediateDirectory
842 Записывает в BinaryLinkEnvironment.OutputDirectory значение OutputFilePaths[0].Directory
845 Записывает в BinaryLinkEnvironment.bIsBuildingDLL значение IsBuildingDll(Type)
846 Записывает в BinaryLinkEnvironment.bIsBuildingLibrary значение IsBuildingLibrary(Type)
849 Вызывает CompileResourceFiles(ToolChain, BinaryCompileEnvironment, BinaryLinkEnvironment, [.. CompiledModules.SelectMany(x => x.ResourceFiles)], Graph)
852 Если Target.bStripExports
854   Записывает в bStripUnusedExports значение true
856   Объявляет — string Name = OutputFilePaths.First().GetFileNameWithoutExtension();
857   Объявляет — string Ext = ToolChain.GetExtraLinkFileExtension();
858   Объявляет — FileReference extraObj = FileReference.Combine(IntermediateDirectory!, $"{Name}.exports.{Ext}");
859   Вызывает BinaryLinkEnvironment.InputFiles.Add(FileItem.GetItemByFileReference(extraObj))
863 Записывает в BinaryLinkEnvironment.bCodeCoverage значение CompileEnvironment.bCodeCoverage
866 Записывает в BinaryLinkEnvironment.RuntimeDependencies значение RuntimeDependencies
869 Вызывает UEBuildPlatform.GetBuildPlatform(Target.Platform).ModifyBinaryLinkEnvironment(BinaryLinkEnvironment, BinaryCompileEnvironment, Target, ToolChain, Graph)
871 Возвращает BinaryLinkEnvironment
```

<a id="sym-19952"></a>

## CompileResourceFiles

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 874 · method

```
CompileResourceFiles(UEToolChain ToolChain, CppCompileEnvironment BinaryCompileEnvironment, LinkEnvironment BinaryLinkEnvironment, IEnumerable<FileItem> InputFiles, IActionGraphBuilder Graph)
```

AST · строки 874–924

```
877 Если !BinaryLinkEnvironment.Platform.IsInGroup(UnrealPlatformGroup.Windows)
879   Завершает вызов без значения
883 Объявляет — IEnumerable<FileItem> DefaultResourceFiles = [];
885 Объявляет — FileItem PCLaunchResource = FileItem.GetItemByFileReference(FileReference.Combine(Unreal.EngineSourceDirectory, "Runtime", "Launch", "Resources", "Windows", "PCLaunch.rc"));
886 Если !InputFiles.Any(x => x != PCLaunchResource)
888   Если BinaryLinkEnvironment.DefaultResourceFiles.Count > 0 && (BinaryLinkEnvironment.bIsBuildingDLL || BinaryLinkEnvironment.bIsBuildingLibrary)
891     Если !InputFiles.Any()
893       Вызывает BinaryLinkEnvironment.InputFiles.AddRange(BinaryLinkEnvironment.DefaultConvertedResourceFiles)
894       Завершает вызов без значения
897     Записывает в DefaultResourceFiles значение BinaryLinkEnvironment.DefaultResourceFiles
900   Иначе
902     Объявляет — FileItem DefaultResourceFile = FileItem.GetItemByFileReference(FileReference.Combine(Unreal.EngineDirectory, "Build", "Windows", "Resources", "Default.rc2"));
903     Если !BinaryLinkEnvironment.bIsBuildingDLL && !BinaryLinkEnvironment.bIsBuildingLibrary
905       Объявляет — FileItem ExecutableResourceFile = FileItem.GetItemByFileReference(FileReference.Combine(IntermediateDirectory, $"{OutputFilePaths[0].GetFileNameWithoutAnyExtensions()}-{DefaultResourceFile.Location.GetFileName()}"));
906       Вызывает Graph.CreateCopyAction(DefaultResourceFile, ExecutableResourceFile)
907       Записывает в DefaultResourceFile значение ExecutableResourceFile
909     Записывает в InputFiles значение [.. InputFiles, DefaultResourceFile]
914 Объявляет — CppCompileEnvironment ResourceCompileEnvironment = new(BinaryCompileEnvironment);
917 Вызывает ResourceCompileEnvironment.Definitions.Add($"ORIGINAL_FILE_NAME=\"{OutputFilePaths[0].GetFileName()}\"")
920 Объявляет — List<FileItem> ObjectFiles = ToolChain.CompileRCFiles(ResourceCompileEnvironment, InputFiles, IntermediateDirectory, Graph).ObjectFiles;
923 Вызывает BinaryLinkEnvironment.InputFiles.AddRange(ToolChain.ConvertRCFiles(BinaryLinkEnvironment, [.. ObjectFiles, .. DefaultResourceFiles], IntermediateDirectory, Graph).ObjectFiles)
```

<a id="sym-19953"></a>

## ToString

Source/Programs/UnrealBuildTool/Configuration/UEBuildBinary.cs, строка 930 · method

```
ToString()
```

AST · строки 930–933

```
932 Возвращает OutputFilePath.FullName
```

<a id="sym-19954"></a>

## UEBuildBundleResource

Source/Programs/UnrealBuildTool/Configuration/UEBuildBundleResource.cs, строка 14 · method

```
UEBuildBundleResource(ModuleRules.BundleResource BundleResource)
```

Границы Ctags · строки 14–19

```
16 Записывает в ResourcePath значение BundleResource.ResourcePath
17 Записывает в BundleContentsSubdir значение BundleResource.BundleContentsSubdir
18 Записывает в bShouldLog значение BundleResource.bShouldLog
```

<a id="sym-19955"></a>

## UEBuildDeploy

Source/Programs/UnrealBuildTool/Configuration/UEBuildDeploy.cs, строка 16 · method

```
UEBuildDeploy(ILogger InLogger)
```

Границы Ctags · строки 16–19

```
18 Записывает в Logger значение InLogger
```

<a id="sym-19956"></a>

## CopyFilesRecursively

Source/Programs/UnrealBuildTool/Configuration/UEBuildDeploy.cs, строка 21 · method

```
CopyFilesRecursively(string FromDir, string ToDir)
```

AST · строки 21–60

```
23 Объявляет — DirectoryInfo FromDirInfo = new DirectoryInfo(FromDir);
25 Если !FromDirInfo.Exists
27   Вызывает Logger.LogError("Cannot copy files, source directory not found: {FromDir}", FromDirInfo.FullName)
28   Возвращает false
31 Объявляет — DirectoryInfo[] DirsToCopy = FromDirInfo.GetDirectories();
33 Вызывает Directory.CreateDirectory(ToDir)
35 Перебор — foreach (FileInfo FromFile in FromDirInfo.GetFiles())
37   Защищённый блок — try
40     Объявляет — string ToDestFile = Path.Combine(ToDir, FromFile.Name);
41     Если File.Exists(ToDestFile)
43       Вызывает File.SetAttributes(ToDestFile, File.GetAttributes(ToDestFile) & ~FileAttributes.ReadOnly)
46     Вызывает FromFile.CopyTo(ToDestFile, true)
48     Обработчик исключения — catch (Exception ex)
50       Вызывает Logger.LogError(ex, "Error while copying {FromFile} from {FromDir} to {ToDir}: {Ex}", FromFile, FromDir, ToDir, ex)
51       Возвращает false
55 Перебор — foreach (DirectoryInfo SubDir in DirsToCopy)
57   Вызывает CopyFilesRecursively(SubDir.FullName, Path.Combine(ToDir, SubDir.Name))
59 Возвращает true
```

<a id="sym-19957"></a>

## PrepTargetForDeployment

Source/Programs/UnrealBuildTool/Configuration/UEBuildDeploy.cs, строка 67 · method

```
PrepTargetForDeployment(TargetReceipt Receipt)
```

AST · строки 67–82

```
69 Объявляет — bool Result = true;
70 Если Receipt.IsTestTarget && Receipt.Launch != null
72   Перебор — foreach (ReceiptProperty TestResourcesFolder in Receipt.AdditionalProperties.FindAll(Prop => Prop.Name == "ResourcesFolder"))
74     Объявляет — DirectoryInfo ResourceDirectoryInfo = new DirectoryInfo(TestResourcesFolder.Value);
75     Если ResourceDirectoryInfo.Exists
77       Обновляет Result операцией &= с CopyFilesRecursively(TestResourcesFolder.Value, Path.Combine(Receipt.Launch.Directory.FullName, ResourceDirectoryInfo.Name))
81 Возвращает Result
```

<a id="sym-19958"></a>

## UEBuildFramework

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 73 · method

```
UEBuildFramework(string Name, string? CopyBundledAssets = null)
```

Границы Ctags · строки 73–77

```
75 Записывает в this.Name значение Name
76 Записывает в this.CopyBundledAssets значение CopyBundledAssets
```

<a id="sym-19959"></a>

## UEBuildFramework

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 89 · method

```
UEBuildFramework(string Name, FileReference? ZipFile, DirectoryReference OutputDirectory, string? CopyBundledAssets, bool bLinkFramework, bool bCopyFramework, ILogger Logger)
```

Границы Ctags · строки 89–102

```
91 Записывает в this.Name значение Name
92 Записывает в this.ZipFile значение ZipFile
93 Записывает в ZipOutputDirectory значение OutputDirectory
94 Записывает в FrameworkDirectory значение OutputDirectory
95 Записывает в this.CopyBundledAssets значение CopyBundledAssets
96 Записывает в this.bCopyFramework значение bCopyFramework
97 Записывает в this.bLinkFramework значение bLinkFramework
98 Если this.ZipFile != null && this.ZipFile.FullName.EndsWith(".xcframework.zip", System.StringComparison.Ordinal)
100   Записывает в XCFrameworkVariants значение LoadXCFrameworkVariantsFromZipFile(Logger)
```

<a id="sym-19960"></a>

## UEBuildFramework

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 113 · method

```
UEBuildFramework(string Name, DirectoryReference FrameworkDirectory, string? CopyBundledAssets, bool bLinkFramework, bool bCopyFramework, ILogger Logger)
```

Границы Ctags · строки 113–124

```
115 Записывает в this.Name значение Name
116 Записывает в this.FrameworkDirectory значение FrameworkDirectory
117 Записывает в this.CopyBundledAssets значение CopyBundledAssets
118 Записывает в this.bCopyFramework значение bCopyFramework
119 Записывает в this.bLinkFramework значение bLinkFramework
120 Если this.FrameworkDirectory.FullName.EndsWith(".xcframework", System.StringComparison.Ordinal)
122   Записывает в XCFrameworkVariants значение LoadXCFrameworkVariants(Logger)
```

<a id="sym-19961"></a>

## LoadXCFrameworkVariants

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 150 · method

```
LoadXCFrameworkVariants(ILogger Logger)
```

AST · строки 150–155

```
152 Объявляет — XmlDocument PlistDoc = new XmlDocument();
153 Вызывает PlistDoc.Load(FileReference.Combine(FrameworkDirectory!, "Info.plist").FullName)
154 Возвращает LoadXCFrameworkVariants(PlistDoc, Logger)
```

<a id="sym-19962"></a>

## LoadXCFrameworkVariantsFromZipFile

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 161 · method

```
LoadXCFrameworkVariantsFromZipFile(ILogger Logger)
```

AST · строки 161–179

```
163 Область использования — using (ZipArchive Archive = System.IO.Compression.ZipFile.OpenRead(ZipFile!.FullName))
165   Объявляет — ZipArchiveEntry? Entry = Archive.GetEntry($"{Name}.xcframework/Info.plist");
166   Если Entry == null
168     Вызывает Logger.LogError("Failed find Info.plist in XCFramework {Name}", Name)
169     Возвращает null
172   Иначе
173     Объявляет — Stream InfoPlist = Entry.Open();
174     Объявляет — XmlDocument PlistDoc = new XmlDocument();
175     Вызывает PlistDoc.Load(InfoPlist)
176     Возвращает LoadXCFrameworkVariants(PlistDoc, Logger)
```

<a id="sym-19963"></a>

## LoadXCFrameworkVariants

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 186 · method

```
LoadXCFrameworkVariants(XmlDocument PlistDoc, ILogger Logger)
```

AST · строки 186–219

```
189 Объявляет — XmlNode? CFBundlePackageType = PlistDoc.SelectSingleNode("/plist/dict[key='CFBundlePackageType']/string[1]");
190 Если CFBundlePackageType == null || CFBundlePackageType.NodeType != XmlNodeType.Element || CFBundlePackageType.InnerText != "XFWK"
192   Вызывает Logger.LogWarning("CFBundlePackageType is not set to XFWK in Info.plist for XCFramework {Name}", Name)
193   Возвращает null
197 Объявляет — XmlNodeList? FrameworkVariantDicts = PlistDoc.SelectNodes("/plist/dict[key='AvailableLibraries']/array/dict");
198 Если FrameworkVariantDicts == null
200   Вызывает Logger.LogWarning("Invalid Info.plist file for XCFramework {Name}. It will be used as a regular Framework", Name)
201   Возвращает null
204 Объявляет — List<XCFrameworkVariantEntry> Variants = new List<XCFrameworkVariantEntry>();
205 Перебор — foreach (XmlNode VariantDict in FrameworkVariantDicts)
207   Объявляет — XCFrameworkVariantEntry? Variant = XCFrameworkVariantEntry.Parse(VariantDict, Logger);
208   Если Variant == null
210     Вызывает Logger.LogWarning("Failed to load variant from Info.plist file for XCFramework {Name}", Name)
213   Иначе
214     Вызывает Logger.LogTrace("Found {LibraryIdentifier} variant in XCFramework {Name}", Variant.LibraryIdentifier, Name)
215     Вызывает Variants.Add(Variant)
218 Возвращает Variants
```

<a id="sym-19964"></a>

## XCFrameworkVariantEntry

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 261 · method

```
XCFrameworkVariantEntry(string LibraryIdentifier, string LibraryPath, List<string> SupportedArchitectures, string SupportedPlatform, string? SupportedPlatformVariant)
```

Границы Ctags · строки 261–268

```
263 Записывает в this.LibraryIdentifier значение LibraryIdentifier
264 Записывает в this.LibraryPath значение LibraryPath
265 Записывает в this.SupportedArchitectures значение SupportedArchitectures
266 Записывает в this.SupportedPlatform значение SupportedPlatform
267 Записывает в this.SupportedPlatformVariant значение SupportedPlatformVariant
```

<a id="sym-19965"></a>

## Matches

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 275 · method

```
Matches(UnrealTargetPlatform Platform, UnrealArch Architecture)
```

AST · строки 275–292

```
277 Если (Platform == UnrealTargetPlatform.IOS && SupportedPlatform == "ios") || (Platform == UnrealTargetPlatform.Mac && SupportedPlatform == "macos") || (Platform == UnrealTargetPlatform.TVOS && SupportedPlatform == "tvos")
281   Если Architecture == UnrealArch.IOSSimulator || Architecture == UnrealArch.TVOSSimulator
284     Возвращает (SupportedPlatformVariant == "simulator") && SupportedArchitectures.Contains("arm64")
287   Иначе
288     Возвращает (SupportedPlatformVariant == null) && SupportedArchitectures.Contains(Architecture.AppleName)
291 Возвращает false
```

<a id="sym-19966"></a>

## Parse

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 299 · method

```
Parse(XmlNode DictNode, ILogger Logger)
```

AST · строки 299–351

```
302 Если (DictNode.ChildNodes.Count % 2) != 0
304   Вызывает Logger.LogDebug("Invalid dict in Info.plist file for XCFramework")
305   Возвращает null
308 Объявляет — string? LibraryIdentifier = null;
309 Объявляет — string? LibraryPath = null;
310 Объявляет — List<string>? SupportedArchitectures = null;
311 Объявляет — string? SupportedPlatform = null;
312 Объявляет — string? SupportedPlatformVariant = null;
314 Цикл — for (int i = 0; i < DictNode.ChildNodes.Count; i += 2)
316   Объявляет — XmlNode? Key = DictNode.ChildNodes[i];
317   Объявляет — XmlNode? Value = DictNode.ChildNodes[i + 1];
319   Если Value != null && Key != null && Key.Name == "key"
321     Выбор ветви — switch (Key.InnerText)
322       Операция — { case "LibraryIdentifier": LibraryIdentifier = ParseString(Value, Logger); break; case "LibraryPath": LibraryPath = ParseString(Value, Logger); break; case "SupportedPlatform": SupportedPlatform = ParseString(Value, Logger); break; case "SupportedPlatformVariant": SupportedPlatformVariant = ParseString(Value, Logger); break; case "SupportedArchitectures": SupportedArchitectures = ParseListOfStrings(Value, Logger); break; default: break; }
345 Если LibraryIdentifier == null || LibraryPath == null || SupportedArchitectures == null || SupportedPlatform == null
347   Вызывает Logger.LogDebug("Missing data in Info.plist file for XCFramework")
348   Возвращает null
350 Возвращает new XCFrameworkVariantEntry(LibraryIdentifier, LibraryPath, SupportedArchitectures, SupportedPlatform, SupportedPlatformVariant)
```

<a id="sym-19967"></a>

## ParseString

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 358 · method

```
ParseString(XmlNode ValueNode, ILogger Logger)
```

AST · строки 358–366

```
360 Если ValueNode.Name != "string"
362   Вызывает Logger.LogDebug("Unexpected tag \"{Tag}\" while expecting \"string\" in Info.plist file for XCFramework", ValueNode.Name)
363   Возвращает null
365 Возвращает ValueNode.InnerText
```

<a id="sym-19968"></a>

## ParseListOfStrings

Source/Programs/UnrealBuildTool/Configuration/UEBuildFramework.cs, строка 373 · method

```
ParseListOfStrings(XmlNode ValueNode, ILogger Logger)
```

AST · строки 373–391

```
375 Если ValueNode.Name != "array"
377   Вызывает Logger.LogDebug("Unexpected tag \"{Name}\" while expecting \"array\" in Info.plist file for XCFramework", ValueNode.Name)
378   Возвращает null
381 Объявляет — List<string> ListOfStrings = new List<string>();
382 Перебор — foreach (XmlNode ChildNode in ValueNode.ChildNodes)
384   Объявляет — string? ParsedString = ParseString(ChildNode, Logger);
385   Если ParsedString != null
387     Вызывает ListOfStrings.Add(ParsedString)
390 Возвращает ListOfStrings
```

<a id="sym-19969"></a>

## UEBuildModule

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 235 · method

```
UEBuildModule(ModuleRules Rules, DirectoryReference IntermediateDirectory, DirectoryReference IntermediateDirectoryNoArch, ILogger Logger)
```

Границы Ctags · строки 235–379

```
237 Записывает в this.Rules значение Rules
238 Записывает в this.IntermediateDirectory значение IntermediateDirectory
239 Записывает в this.IntermediateDirectoryNoArch значение IntermediateDirectoryNoArch
241 Записывает в ModuleApiDefine значение Name.ToUpperInvariant() + "_API"
242 Записывает в ModuleNonAttributedDefine значение Name.ToUpperInvariant() + "_NON_ATTRIBUTED_API"
244 Объявляет — HashSet<string> PublicPreBuildLibraries = HashSetFromOptionalEnumerableStringParameter(Rules.PublicPreBuildLibraries);
245 Записывает в PublicDefinitions значение [.. HashSetFromOptionalEnumerableStringParameter(Rules.PublicDefinitions).Select(TrimDefinition)]
246 Записывает в PublicIncludePaths значение CreateDirectoryHashSet(Rules.PublicIncludePaths)
247 Записывает в InternalIncludePaths значение CreateDirectoryHashSet(Rules.InternalIncludePaths)
248 Записывает в PublicSystemIncludePaths значение CreateDirectoryHashSet(Rules.PublicSystemIncludePaths)
249 Записывает в PublicSystemLibraryPaths значение CreateDirectoryHashSet(Rules.PublicSystemLibraryPaths)
250 Объявляет — HashSet<string> PublicAdditionalLibraries = HashSetFromOptionalEnumerableStringParameter(Rules.PublicAdditionalLibraries.Union(PublicPreBuildLibraries));
251 Записывает в PublicSystemLibraries значение HashSetFromOptionalEnumerableStringParameter(Rules.PublicSystemLibraries)
252 Записывает в PublicFrameworks значение HashSetFromOptionalEnumerableStringParameter(Rules.PublicFrameworks)
253 Записывает в PublicWeakFrameworks значение HashSetFromOptionalEnumerableStringParameter(Rules.PublicWeakFrameworks)
254 Записывает в PublicAutoRTFMExternalMappingFiles значение [.. Rules.AutoRTFMExternalMappingFiles.Select(FileItem.GetItemByPath)]
256 Перебор — foreach (string LibraryName in PublicAdditionalLibraries)
258   Объявляет — FileItem Library = FileItem.GetItemByPath(LibraryName);
259   Если Library.Exists
262     Объявляет — FileReference Location = Library.Location;
263     Вызывает PublicLibraries.Add(Location)
265   Иначе
265     Если PublicPreBuildLibraries.Contains(LibraryName)
267       Вызывает Logger.LogDebug("Library '{LibraryName}' was not resolvable to a file when used in Module '{Name}'.  Be sure to add either a TargetRules.PreBuildSteps entry or a TargetRules.PreBuildTargets entry to assure it is built for your target.", LibraryName, Name)
268       Вызывает PublicLibraries.Add(Library.Location)
271     Иначе
273       Вызывает LogWarningOrThrowError(Logger, Rules.Target.DefaultWarningLevel, "Library '{0}' was not resolvable to a file when used in Module '{1}', assuming it is a filename and will search library paths for it. This is slow and dependency checking will not work for it. Please update reference to be fully qualified alternatively use PublicSystemLibraryPaths if you do intended to use this slow path to suppress this warning. ", LibraryName, Name)
274       Вызывает PublicSystemLibraries.Add(LibraryName)
278 Записывает в PublicAdditionalFrameworks значение new HashSet<UEBuildFramework>()
279 Если Rules.PublicAdditionalFrameworks != null
281   Перебор — foreach (ModuleRules.Framework FrameworkRules in Rules.PublicAdditionalFrameworks)
283     Объявляет — bool bLinkFramework = FrameworkRules.Mode == ModuleRules.Framework.FrameworkMode.Link || FrameworkRules.Mode == ModuleRules.Framework.FrameworkMode.LinkAndCopy;
284     Объявляет — bool bCopyFramework = FrameworkRules.Mode == ModuleRules.Framework.FrameworkMode.Copy || FrameworkRules.Mode == ModuleRules.Framework.FrameworkMode.LinkAndCopy;
286     Объявляет — UEBuildFramework Framework;
287     Если FrameworkRules.IsZipFile()
289       Объявляет — FileReference ZipFile = FileReference.Combine(ModuleDirectory, FrameworkRules.Path);
291       Записывает в Framework значение new UEBuildFramework( Name: FrameworkRules.Name, ZipFile: ZipFile, OutputDirectory: DirectoryReference.Combine(Unreal.EngineDirectory, "Intermediate", "UnzippedFrameworks", FrameworkRules.Name, ZipFile.GetFileNameWithoutExtension()), CopyBundledAssets: FrameworkRules.CopyBundledAssets, bLinkFramework, bCopyFramework, Logger)
299     Иначе
301       Записывает в Framework значение new UEBuildFramework( Name: FrameworkRules.Name, FrameworkDirectory: DirectoryReference.Combine(ModuleDirectory, FrameworkRules.Path), CopyBundledAssets: FrameworkRules.CopyBundledAssets, bLinkFramework, bCopyFramework, Logger)
307     Вызывает PublicAdditionalFrameworks.Add(Framework)
311 Записывает в PublicAdditionalBundleResources значение Rules.AdditionalBundleResources == null ? new HashSet<UEBuildBundleResource>() : new HashSet<UEBuildBundleResource>(Rules.AdditionalBundleResources.Select(x => new UEBuildBundleResource(x)))
312 Записывает в PublicDelayLoadDLLs значение HashSetFromOptionalEnumerableStringParameter(Rules.PublicDelayLoadDLLs)
313 Если Rules.bUsePrecompiled
315   Записывает в PrivateIncludePaths значение new HashSet<DirectoryReference>()
318 Иначе
319   Записывает в PrivateIncludePaths значение CreateDirectoryHashSet(Rules.PrivateIncludePaths)
322 Записывает в RestrictedFoldersAllowList значение new HashSet<DirectoryReference>(Rules.AllowedRestrictedFolders.Select(x => DirectoryReference.Combine(ModuleDirectory, x)))
324 Записывает в AliasRestrictedFolders значение new Dictionary<string, string>(Rules.AliasRestrictedFolders)
326 Записывает в DependenciesToSkipPerArchitecture значение Rules.DependenciesToSkipPerArchitecture
329 Записывает в ModuleDirectories значение Rules.GetAllModuleDirectories().Select(dirRef => DirectoryItem.GetItemByDirectoryReference(dirRef)).ToArray()
332 Перебор — foreach (string natVisPath in HashSetFromOptionalEnumerableStringParameter(Rules.PublicDebugVisualizerPaths))
334   Объявляет — FileItem natVisItem = FileItem.GetItemByPath(natVisPath);
335   Если !natVisItem.HasExtension(".natvis") && !natVisItem.HasExtension(".natstepfilter") && !natVisItem.HasExtension(".natjmc")
337     Вызывает Log.TraceWarningTask(RulesFile, $"Referenced Debug Visualizer '{natVisItem}' is not a .natvis, .natstepfilter, or .natjmc file")
339   Иначе
339     Если !natVisItem.Exists
341       Вызывает Log.TraceWarningTask(RulesFile, $"Referenced Debug Visualizer '{natVisItem}' does not exist")
344     Иначе
345       Вызывает NatvisFiles.Add(natVisItem)
350 Перебор — foreach (DirectoryItem directory in ModuleDirectories)
352   Вызывает NatvisFiles.UnionWith(directory.EnumerateFiles().Where(x => x.HasExtension(".natvis") || x.HasExtension(".natstepfilter") || x.HasExtension(".natjmc")))
355 Записывает в ModuleApiDefinitionStrings значение new string[3]
356 Записывает в ModuleNonAttributedApiDefinitionStrings значение new string[3]
363 Вызывает Debug.Assert(Rules.Target.StaticAnalyzer == StaticAnalyzer.None || Rules.Target.StaticAnalyzer == StaticAnalyzer.Default)
364 Объявляет — bool bNonClangSA = Rules.Target.StaticAnalyzer == StaticAnalyzer.Default && Rules.Target.Platform.IsInGroup(UnrealPlatformGroup.Microsoft) && !Rules.Target.WindowsPlatform.Compiler.IsClang();
365 Объявляет — string AutoRTFMDisable = (Rules.Target.bUseAutoRTFMCompiler && Rules.bDisableAutoRTFMInstrumentation && Rules.bInjectAutoRTFMAttributeDisables && !bNonClangSA) ? "__attribute__((autortfm(/*autortfm_mode_disable*/ 1)))" : String.Empty;
369 Цикл — for (int i=0; i!=3; ++i)
371   Объявляет — string ApiDefinition = ApiDefinitions[i];
374   Объявляет — string Spacer = ApiDefinition.Length == 0 ? String.Empty : " ";
376   Записывает в ModuleApiDefinitionStrings[i] значение $"{ModuleApiDefine}={ApiDefinition}{Spacer}{AutoRTFMDisable}"
377   Записывает в ModuleNonAttributedApiDefinitionStrings[i] значение $"{ModuleNonAttributedDefine}={ApiDefinition}"
```

<a id="sym-19970"></a>

## LogWarningOrThrowError

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 388 · method

```
LogWarningOrThrowError(ILogger Logger, WarningLevel Level, string Format, params object[] Args)
```

AST · строки 388–398

```
390 Если Level == WarningLevel.Error
392   Выбрасывает исключение — throw new BuildException(Format, Args);
394 Иначе
394   Если Level == WarningLevel.Warning
396     Вызывает Logger.LogWarning("{Message}", String.Format(Format, Args))
```

<a id="sym-19971"></a>

## ContainsFile

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 405 · method

```
ContainsFile(FileReference Location)
```

AST · строки 405–408

```
407 Возвращает ModuleDirectories.Any(x => Location.IsUnderDirectory(x.Location))
```

<a id="sym-19972"></a>

## GetDependencies

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 414 · method

```
GetDependencies(bool bWithIncludePathModules, bool bWithDynamicallyLoadedModules)
```

AST · строки 414–429

```
416 Объявляет — HashSet<UEBuildModule> Modules = new HashSet<UEBuildModule>();
417 Вызывает Modules.UnionWith(PublicDependencyModules ?? new())
418 Вызывает Modules.UnionWith(PrivateDependencyModules ?? new())
419 Если bWithIncludePathModules
421   Вызывает Modules.UnionWith(PublicIncludePathModules ?? new())
422   Вызывает Modules.UnionWith(PrivateIncludePathModules ?? new())
424 Если bWithDynamicallyLoadedModules
426   Вызывает Modules.UnionWith(DynamicallyLoadedModules ?? new())
428 Возвращает Modules
```

<a id="sym-19973"></a>

## GetPublicFrameworks

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 435 · method

```
GetPublicFrameworks()
```

AST · строки 435–438

```
437 Возвращает new List<string>(PublicFrameworks)
```

<a id="sym-19974"></a>

## GetDirectDependencyModules

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 444 · method

```
GetDirectDependencyModules()
```

AST · строки 444–451

```
446 Возвращает [ .. PublicDependencyModules ?? [], .. PrivateDependencyModules ?? [], .. DynamicallyLoadedModules ?? [] ]
```

<a id="sym-19975"></a>

## CreateDirectoryHashSet

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 456 · method

```
CreateDirectoryHashSet(List<string> InEnumerableStrings)
```

AST · строки 456–472

```
458 Объявляет — HashSet<DirectoryReference> Directories = new (InEnumerableStrings.Count);
459 Перебор — foreach (string InputString in InEnumerableStrings)
461   Объявляет — DirectoryReference Dir = new DirectoryReference(ExpandPathVariables(InputString, null, null));
462   Если DirectoryLookupCache.DirectoryExists(Dir)
464     Вызывает Directories.Add(Dir)
467   Иначе
468     Вызывает Log.TraceWarningTask(RulesFile, $"Referenced directory '{Dir}' does not exist.")
471 Возвращает Directories
```

<a id="sym-19976"></a>

## HashSetFromOptionalEnumerableStringParameter

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 477 · method

```
HashSetFromOptionalEnumerableStringParameter(IEnumerable<string> InEnumerableStrings)
```

AST · строки 477–486

```
479 Записывает в _ значение InEnumerableStrings.TryGetNonEnumeratedCount(out int estimatedCount)
480 Объявляет — HashSet<string> hashSet = new(estimatedCount);
481 Перебор — foreach (string s in InEnumerableStrings.Where(str => !String.IsNullOrWhiteSpace(str)))
483   Вызывает hashSet.Add(ExpandPathVariables(s, null, null))
485 Возвращает hashSet
```

<a id="sym-19977"></a>

## HasCircularDependencyOn

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 491 · method

```
HasCircularDependencyOn(UEBuildModule Module)
```

AST · строки 491–494

```
493 Возвращает Rules.CircularlyReferencedDependentModules.Contains(Module.Name)
```

<a id="sym-19978"></a>

## GetBuildProducts

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 501 · method

```
GetBuildProducts(UEToolChain ToolChain, Dictionary<FileReference, BuildProductType> BuildProducts)
```

AST · строки 501–514

```
503 Если Rules.bPrecompile
505   Перебор — foreach (FileItem NatvisSourceFile in NatvisFiles)
507     Объявляет — FileItem? Item = ToolChain.LinkDebuggerVisualizer(NatvisSourceFile, IntermediateDirectory);
508     Если Item != null
510       Вызывает BuildProducts.Add(Item.Location, BuildProductType.BuildResource)
```

<a id="sym-19979"></a>

## GatherAdditionalResources

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 522 · method

```
GatherAdditionalResources(List<string> Libraries, List<UEBuildBundleResource> BundleResources)
```

AST · строки 522–527

```
524 Вызывает Libraries.AddRange(PublicLibraries.Select(x => x.FullName))
525 Вызывает Libraries.AddRange(PublicSystemLibraries)
526 Вызывает BundleResources.AddRange(PublicAdditionalBundleResources)
```

<a id="sym-19980"></a>

## FindRestrictedFolderReferences

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 534 · method

```
FindRestrictedFolderReferences(List<DirectoryReference> RootDirectories)
```

AST · строки 534–571

```
536 Объявляет — Dictionary<RestrictedFolder, DirectoryReference> References = new Dictionary<RestrictedFolder, DirectoryReference>();
537 Если !Rules.bLegalToDistributeObjectCode
540   Объявляет — HashSet<DirectoryReference> ReferencedDirs = new HashSet<DirectoryReference>();
541   Вызывает GetReferencedDirectories(ReferencedDirs)
544   Вызывает ReferencedDirs.ExceptWith(RestrictedFoldersAllowList)
545   Вызывает ReferencedDirs.ExceptWith(PublicDependencyModules!.SelectMany(x => x.RestrictedFoldersAllowList))
546   Вызывает ReferencedDirs.ExceptWith(PrivateDependencyModules!.SelectMany(x => x.RestrictedFoldersAllowList))
549   Перебор — foreach (DirectoryReference ReferencedDir in ReferencedDirs)
552     Объявляет — DirectoryReference? BaseDir = RootDirectories.FirstOrDefault(x => ReferencedDir.IsUnderDirectory(x));
554     Если BaseDir == null
556       Переходит к следующей итерации — continue;
560     Объявляет — List<RestrictedFolder> Folders = RestrictedFolders.FindRestrictedFolders(BaseDir, ReferencedDir);
561     Перебор — foreach (RestrictedFolder Folder in Folders)
563       Если !References.ContainsKey(Folder)
565         Вызывает References.Add(Folder, ReferencedDir)
570 Возвращает References
```

<a id="sym-19981"></a>

## GetReferencedDirectories

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 577 · method

```
GetReferencedDirectories(HashSet<DirectoryReference> Directories)
```

AST · строки 577–601

```
579 Вызывает Directories.Add(ModuleDirectory)
581 Перебор — foreach (DirectoryReference PublicIncludePath in PublicIncludePaths)
583   Вызывает Directories.Add(PublicIncludePath)
585 Перебор — foreach (DirectoryReference InternalIncludePath in InternalIncludePaths)
587   Вызывает Directories.Add(InternalIncludePath)
589 Перебор — foreach (DirectoryReference PrivateIncludePath in PrivateIncludePaths)
591   Вызывает Directories.Add(PrivateIncludePath)
593 Перебор — foreach (DirectoryReference PublicSystemIncludePath in PublicSystemIncludePaths)
595   Вызывает Directories.Add(PublicSystemIncludePath)
597 Перебор — foreach (DirectoryReference PublicSystemLibraryPath in PublicSystemLibraryPaths)
599   Вызывает Directories.Add(PublicSystemLibraryPath)
```

<a id="sym-19982"></a>

## FindModulesInPrivateCompileEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 607 · method

```
FindModulesInPrivateCompileEnvironment(Dictionary<UEBuildModule, bool> ModuleToIncludePathsOnlyFlag)
```

AST · строки 607–621

```
610 Перебор — foreach (UEBuildModule PrivateDependencyModule in PrivateDependencyModules!)
612   Вызывает PrivateDependencyModule.FindModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
614 Перебор — foreach (UEBuildModule PrivateIncludePathModule in PrivateIncludePathModules!)
616   Вызывает PrivateIncludePathModule.FindIncludePathModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
620 Вызывает FindModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
```

<a id="sym-19983"></a>

## FindModulesInPublicCompileEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 627 · method

```
FindModulesInPublicCompileEnvironment(Dictionary<UEBuildModule, bool> ModuleToIncludePathsOnlyFlag)
```

AST · строки 627–648

```
630 Объявляет — bool bModuleIncludePathsOnly;
631 Если ModuleToIncludePathsOnlyFlag.TryGetValue(this, out bModuleIncludePathsOnly) && !bModuleIncludePathsOnly
633   Завершает вызов без значения
636 Записывает в ModuleToIncludePathsOnlyFlag[this] значение false
638 Перебор — foreach (UEBuildModule DependencyModule in PublicDependencyModules!)
640   Вызывает DependencyModule.FindModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
644 Перебор — foreach (UEBuildModule IncludePathModule in PublicIncludePathModules!)
646   Вызывает IncludePathModule.FindIncludePathModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
```

<a id="sym-19984"></a>

## FindIncludePathModulesInPublicCompileEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 654 · method

```
FindIncludePathModulesInPublicCompileEnvironment(Dictionary<UEBuildModule, bool> ModuleToIncludePathsOnlyFlag)
```

AST · строки 654–665

```
657 Если ModuleToIncludePathsOnlyFlag.TryAdd(this, true)
660   Перебор — foreach (UEBuildModule IncludePathModule in PublicIncludePathModules!)
662     Вызывает IncludePathModule.FindIncludePathModulesInPublicCompileEnvironment(ModuleToIncludePathsOnlyFlag)
```

<a id="sym-19985"></a>

## AddIncludePaths

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 667 · method

```
AddIncludePaths(HashSet<DirectoryReference> IncludePaths, HashSet<DirectoryReference> IncludePathsToAdd)
```

AST · строки 667–671

```
670 Вызывает IncludePaths.UnionWith(IncludePathsToAdd)
```

<a id="sym-19986"></a>

## TrimDefinition

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 678 · method

```
TrimDefinition(string Def)
```

AST · строки 678–693

```
680 Объявляет — int IndexOfAssign = Def.IndexOf('=', StringComparison.Ordinal);
681 Если IndexOfAssign != -1
683   Объявляет — ReadOnlySpan<char> DefSpan = Def.AsSpan();
684   Объявляет — ReadOnlySpan<char> Name = DefSpan[..IndexOfAssign];
685   Объявляет — ReadOnlySpan<char> NameTrim = Name.Trim();
686   Объявляет — ReadOnlySpan<char> Value = DefSpan[(IndexOfAssign + 1)..];
687   Объявляет — ReadOnlySpan<char> ValueTrim = Value.Trim();
688   Возвращает Name.Length != NameTrim.Length || Value.Length != ValueTrim.Length ? $"{NameTrim}={ValueTrim}" : Def
692 Возвращает Def.Trim()
```

<a id="sym-19987"></a>

## AddDefinitions

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 698 · method

```
AddDefinitions(List<string> Target, HashSet<string> Source)
```

AST · строки 698–701

```
700 Вызывает Target.AddRange(Source)
```

<a id="sym-19988"></a>

## SetupPrivateCompileEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 797 · method

```
SetupPrivateCompileEnvironment( HashSet<DirectoryReference> IncludePaths, HashSet<DirectoryReference> SystemIncludePaths, HashSet<DirectoryReference> ModuleInterfacePaths, List<string> Definitions, List<UEBuildFramework> AdditionalFrameworks, HashSet<FileItem> AutoRTFMExternalMappingFiles, List<FileItem> AdditionalPrerequisites, bool bWithLegacyPublicIncludePaths, bool bWithLegacyParentIncludePaths )
```

AST · строки 797–821

```
810 Вызывает IncludePaths.UnionWith(PrivateIncludePaths)
813 Объявляет — Dictionary<UEBuildModule, bool> ModuleToIncludePathsOnlyFlag = new Dictionary<UEBuildModule, bool>();
814 Вызывает FindModulesInPrivateCompileEnvironment(ModuleToIncludePathsOnlyFlag)
817 Перебор — foreach (UEBuildModule Module in ModuleToIncludePathsOnlyFlag.Keys)
819   Вызывает Module.AddModuleToCompileEnvironment(this, Binary, IncludePaths, SystemIncludePaths, ModuleInterfacePaths, Definitions, AdditionalFrameworks, AutoRTFMExternalMappingFiles, AdditionalPrerequisites, bWithLegacyPublicIncludePaths, bWithLegacyParentIncludePaths)
```

<a id="sym-19989"></a>

## ExpandPathVariables

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 830 · method

```
ExpandPathVariables(string Path, DirectoryReference? BinaryOutputDir, DirectoryReference? TargetOutputDir)
```

AST · строки 830–885

```
832 Если Path.StartsWith("$(", StringComparison.Ordinal)
834   Объявляет — int StartIdx = 2;
835   Цикл — for (int EndIdx = StartIdx; EndIdx < Path.Length; EndIdx++)
837     Если Path[EndIdx] == ')'
839       Если MatchVariableName(Path, StartIdx, EndIdx, "EngineDir")
841         Записывает в Path значение Unreal.EngineDirectory + Path.Substring(EndIdx + 1)
843       Иначе
843         Если MatchVariableName(Path, StartIdx, EndIdx, "ProjectDir")
845           Если Rules.Target.ProjectFile == null
847             Записывает в Path значение Unreal.EngineDirectory + Path.Substring(EndIdx + 1)
850           Иначе
851             Записывает в Path значение Rules.Target.ProjectFile.Directory + Path.Substring(EndIdx + 1)
854         Иначе
854           Если MatchVariableName(Path, StartIdx, EndIdx, "ModuleDir")
856             Записывает в Path значение Rules.ModuleDirectory + Path.Substring(EndIdx + 1)
858           Иначе
858             Если MatchVariableName(Path, StartIdx, EndIdx, "PluginDir")
860               Записывает в Path значение Rules.PluginDirectory + Path.Substring(EndIdx + 1)
862             Иначе
862               Если BinaryOutputDir != null && MatchVariableName(Path, StartIdx, EndIdx, "BinaryOutputDir")
864                 Записывает в Path значение BinaryOutputDir.FullName + Path.Substring(EndIdx + 1)
866               Иначе
866                 Если TargetOutputDir != null && MatchVariableName(Path, StartIdx, EndIdx, "TargetOutputDir")
868                   Записывает в Path значение TargetOutputDir.FullName + Path.Substring(EndIdx + 1)
871                 Иначе
872                   Объявляет — string Name = Path.Substring(StartIdx, EndIdx - StartIdx);
873                   Объявляет — string? Value = Environment.GetEnvironmentVariable(Name);
874                   Если String.IsNullOrEmpty(Value)
876                     Выбрасывает исключение — throw new BuildException("Environment variable '{0}' is not defined (referenced by {1})", Name, Rules.File);
878                   Записывает в Path значение Value + Path.Substring(EndIdx + 1)
880       Выходит из ближайшего цикла или switch — break;
884 Возвращает Path
```

<a id="sym-19990"></a>

## MatchVariableName

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 895 · method

```
MatchVariableName(string Path, int StartIdx, int EndIdx, string Name)
```

AST · строки 895–898

```
897 Возвращает Name.Length == EndIdx - StartIdx && String.Compare(Path, StartIdx, Name, 0, EndIdx - StartIdx, StringComparison.Ordinal) == 0
```

<a id="sym-19991"></a>

## ExpandPathVariables

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 907 · method

```
ExpandPathVariables(IEnumerable<string> Paths, DirectoryReference? BinaryDir, DirectoryReference? ExeDir)
```

AST · строки 907–913

```
909 Перебор — foreach (string Path in Paths)
911   Передаёт управление итератору — yield return ExpandPathVariables(Path, BinaryDir, ExeDir);
```

<a id="sym-19992"></a>

## SetupPrivateLinkEnvironment

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 999 · method

```
SetupPrivateLinkEnvironment( UEBuildBinary SourceBinary, LinkEnvironment LinkEnvironment, List<UEBuildBinary> BinaryDependencies, HashSet<UEBuildModule> VisitedModules, DirectoryReference ExeDir, ILogger Logger )
```

AST · строки 999–1027

```
1009 Вызывает LinkEnvironment.RuntimeLibraryPaths.AddRange(ExpandPathVariables(Rules.PrivateRuntimeLibraryPaths, SourceBinary.OutputDir, ExeDir))
1012 Вызывает SetupPublicLinkEnvironment(SourceBinary, LinkEnvironment.Libraries, LinkEnvironment.SystemLibraryPaths, LinkEnvironment.SystemLibraries, LinkEnvironment.RuntimeLibraryPaths, LinkEnvironment.Frameworks, LinkEnvironment.WeakFrameworks, LinkEnvironment.AdditionalFrameworks, LinkEnvironment.AdditionalBundleResources, LinkEnvironment.DelayLoadDLLs, BinaryDependencies, LinkEnvironment.DependenciesToSkipPerArchitecture, VisitedModules, ExeDir, LinkEnvironment.RootPaths, Logger)
1016 Перебор — foreach (UEBuildModule DependencyModule in PrivateDependencyModules!.Concat(PublicDependencyModules!))
1018   Вызывает DependencyModule.SetupPublicLinkEnvironment(SourceBinary, LinkEnvironment.Libraries, LinkEnvironment.SystemLibraryPaths, LinkEnvironment.SystemLibraries, LinkEnvironment.RuntimeLibraryPaths, LinkEnvironment.Frameworks, LinkEnvironment.WeakFrameworks, LinkEnvironment.AdditionalFrameworks, LinkEnvironment.AdditionalBundleResources, LinkEnvironment.DelayLoadDLLs, BinaryDependencies, LinkEnvironment.DependenciesToSkipPerArchitecture, VisitedModules, ExeDir, LinkEnvironment.RootPaths, Logger)
1023 Вызывает LinkEnvironment.AdditionalProperties.AddRange(Rules.AdditionalPropertiesForReceipt.Inner)
1026 Обновляет LinkEnvironment.bIgnoreUnresolvedSymbols операцией |= с Rules.bIgnoreUnresolvedSymbols
```

<a id="sym-19993"></a>

## Compile

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1032 · method

```
Compile(ReadOnlyTargetRules Target, UEToolChain ToolChain, CppCompileEnvironment CompileEnvironment, ISourceFileWorkingSet WorkingSet, IActionGraphBuilder Graph, ILogger Logger)
```

AST · строки 1032–1058

```
1034 Если Rules.TypeLibraries.Count == 0
1036   Возвращает []
1039 Объявляет — CppCompileEnvironment ModuleCompileEnvironment = new CppCompileEnvironment(CompileEnvironment);
1040 Объявляет — IEnumerable<DirectoryReference> AllIncludePaths = [.. ModuleCompileEnvironment.UserIncludePaths, .. ModuleCompileEnvironment.SystemIncludePaths];
1041 Если Target.ProjectFile != null && (Target.BuildEnvironment != TargetBuildEnvironment.Shared || AllIncludePaths.Any(x => x.IsUnderDirectory(Target.ProjectFile.Directory)))
1043   Записывает в ModuleCompileEnvironment.RootPaths[CppRootPathFolder.Project] значение Target.ProjectFile.Directory
1046 Вызывает ModuleCompileEnvironment.RootPaths.AddExtraPath(Rules.ExtraRootPath)
1047 Вызывает ModuleCompileEnvironment.RootPaths.AddExtraPath(("System32", Environment.SystemDirectory))
1050 Перебор — foreach (ModuleRules.TypeLibrary TypeLibrary in Rules.TypeLibraries)
1052   Объявляет — FileReference OutputFile = FileReference.Combine(IntermediateDirectory, TypeLibrary.Header);
1053   Объявляет — FileReference? OutputInclude = TypeLibrary.Include != null ? FileReference.Combine(IntermediateDirectory, TypeLibrary.Include) : null;
1054   Вызывает ToolChain.GenerateTypeLibraryHeader(ModuleCompileEnvironment, TypeLibrary, OutputFile, OutputInclude, Graph)
1057 Возвращает []
```

<a id="sym-19994"></a>

## CopyDebuggerVisualizers

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1060 · method

```
CopyDebuggerVisualizers(UEToolChain ToolChain, IActionGraphBuilder Graph)
```

AST · строки 1060–1072

```
1062 Объявляет — List<FileItem> Results = new();
1063 Перебор — foreach (FileItem NatvisSourceFile in NatvisFiles)
1065   Объявляет — FileItem? Item = ToolChain.CopyDebuggerVisualizer(NatvisSourceFile, IntermediateDirectory, Graph);
1066   Если Item != null
1068     Вызывает Results.Add(Item)
1071 Возвращает Results
```

<a id="sym-19995"></a>

## LinkDebuggerVisualizers

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1074 · method

```
LinkDebuggerVisualizers(List<FileItem> OutFiles, UEToolChain ToolChain)
```

AST · строки 1074–1084

```
1076 Перебор — foreach (FileItem NatvisSourceFile in NatvisFiles)
1078   Объявляет — FileItem? Item = ToolChain.LinkDebuggerVisualizer(NatvisSourceFile, IntermediateDirectory);
1079   Если Item != null
1081     Вызывает OutFiles.Add(Item)
```

<a id="sym-19996"></a>

## ToString

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1087 · method

```
ToString()
```

AST · строки 1087–1090

```
1089 Возвращает Name
```

<a id="sym-19997"></a>

## GetUnboundReferences

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1096 · method

```
GetUnboundReferences()
```

AST · строки 1096–1102

```
1098 Объявляет — List<UEBuildModule> Modules = new List<UEBuildModule>();
1099 Вызывает Modules.AddRange(PrivateDependencyModules!.Where(x => x.Binary == null))
1100 Вызывает Modules.AddRange(PublicDependencyModules!.Where(x => x.Binary == null))
1101 Возвращает Modules
```

<a id="sym-19998"></a>

## GetAllDependencyModules

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1112 · method

```
GetAllDependencyModules(List<UEBuildModule> ReferencedModules, HashSet<UEBuildModule> IgnoreReferencedModules, bool bIncludeDynamicallyLoaded, bool bForceCircular, bool bOnlyDirectDependencies)
```

AST · строки 1112–1148

```
1114 Объявляет — Stack<UEBuildModule> stack = new();
1115 Вызывает stack.Push(this)
1117 Вложенное определение — void QueueReferencedModules(List<UEBuildModule> Modules)
1137 Цикл с условием — while (stack.Count != 0)
1139   Объявляет — UEBuildModule module = stack.Pop();
1141   Вызывает QueueReferencedModules(module.PrivateDependencyModules!)
1142   Вызывает QueueReferencedModules(module.PublicDependencyModules!)
1143   Если bIncludeDynamicallyLoaded
1145     Вызывает QueueReferencedModules(module.DynamicallyLoadedModules!)
```

<a id="sym-19999"></a>

## GetAllDependencyModulesForPCH

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1155 · method

```
GetAllDependencyModulesForPCH(HashSet<UEBuildModule> outReferenced, bool bIncludePrivateModules)
```

AST · строки 1155–1161

```
1157 Объявляет — using Pooled<HashSet<UEBuildModule>> rented = HashSetPool<UEBuildModule>.Rent();
1158 Объявляет — HashSet<UEBuildModule> IgnoreReferencedModules = rented.Value;
1159 Вызывает IgnoreReferencedModules.Add(this)
1160 Вызывает InternalGetAllDependencyModulesForPCH(outReferenced, IgnoreReferencedModules, bIncludePrivateModules)
```

<a id="sym-20000"></a>

## InternalGetAllDependencyModulesForPCH

Source/Programs/UnrealBuildTool/Configuration/UEBuildModule.cs, строка 1169 · method

```
InternalGetAllDependencyModulesForPCH(HashSet<UEBuildModule> ReferencedModules, HashSet<UEBuildModule> IgnoreReferencedModules, bool bIncludePrivateModules)
```

AST · строки 1169–1209

```
1177 Объявляет — using Pooled<HashSet<UEBuildModule>> rented = HashSetPool<UEBuildModule>.Rent(((bIncludePrivateModules && PrivateDependencyModules != null) ? PrivateDependencyModules.Count : 0) + (PublicDependencyModules != null ? PublicDependencyModules.Count : 0) + (PublicIncludePathModules != null ? PublicIncludePathModules!.Count : 0));
1180 Объявляет — HashSet<UEBuildModule> AllDependencyModules = rented.Value;
1182 Если bIncludePrivateModules && PrivateDependencyModules != null
1184   Вызывает AllDependencyModules.UnionWith(PrivateDependencyModules)
1186 Если PublicDependencyModules != null
1188   Вызывает AllDependencyModules.UnionWith(PublicDependencyModules!)
1190 Если PublicIncludePathModules != null
1192   Вызывает AllDependencyModules.UnionWith(PublicIncludePathModules)
1195 Перебор — foreach (UEBuildModule DependencyModule in AllDependencyModules)
1198   Если !HasCircularDependencyOn(DependencyModule)
1200     Если IgnoreReferencedModules.Add(DependencyModule)
1203       Вызывает DependencyModule.InternalGetAllDependencyModulesForPCH(ReferencedModules, IgnoreReferencedModules, false)
1205       Вызывает ReferencedModules.Add(DependencyModule)
```

