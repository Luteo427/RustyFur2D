# Записи 15001–16000

[По модулям](README.md) · [Предыдущий том](symbols-0015.md) · [Следующий том](symbols-0017.md)

<a id="sym-15001"></a>

## FieldUpdate

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 38 · method

```
FieldUpdate(UpdateDefinition<TDocument> update, Action<object> apply)
```

Границы Ctags · строки 38–42

```
40 Записывает в _update значение update
41 Записывает в _apply значение apply
```

<a id="sym-15002"></a>

## GetIndexerProperty

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 60 · method

```
GetIndexerProperty()
```

AST · строки 60–70

```
62 Перебор — foreach (PropertyInfo property in typeof(T).GetProperties())
64   Если property.GetIndexParameters().Length > 0
66     Возвращает property
69 Возвращает null!
```

<a id="sym-15003"></a>

## Set

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 89 · method

```
Set(Expression<Func<TDocument, TField>> expr, TField value)
```

AST · строки 89–94

```
91 Объявляет — UpdateDefinition<TDocument> update = Builders<TDocument>.Update.Set(expr, value);
92 Вложенное определение — void Apply(object target) => Assign(target, expr, value);
93 Вызывает _fieldUpdates.Add(new FieldUpdate(update, Apply))
```

<a id="sym-15004"></a>

## Unset

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 100 · method

```
Unset(Expression<Func<TDocument, object>> expr)
```

AST · строки 100–105

```
102 Объявляет — UpdateDefinition<TDocument> update = Builders<TDocument>.Update.Unset(expr);
103 Вложенное определение — void Apply(object target) => Unassign(target, expr.Body);
104 Вызывает _fieldUpdates.Add(new FieldUpdate(update, Apply))
```

<a id="sym-15005"></a>

## ApplyTo

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 135 · method

```
ApplyTo(TDocument target)
```

AST · строки 135–141

```
137 Перебор — foreach (FieldUpdate setting in _fieldUpdates)
139   Вызывает setting._apply(target)
```

<a id="sym-15006"></a>

## Evaluate

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 245 · method

```
Evaluate(Expression expression, object? parameter)
```

AST · строки 245–290

```
247 Если expression.NodeType == ExpressionType.Call
249   Объявляет — MethodCallExpression callExpression = (MethodCallExpression)expression;
250   Объявляет — object? @object = Evaluate(callExpression.Object!, parameter);
251   Объявляет — object?[] arguments = [.. callExpression.Arguments.Select(x => Evaluate(x, parameter))];
252   Возвращает callExpression.Method.Invoke(@object, arguments)
254 Иначе
254   Если expression.NodeType == ExpressionType.Constant
256     Объявляет — ConstantExpression constantExpression = (ConstantExpression)expression;
257     Возвращает constantExpression.Value
259   Иначе
259     Если expression.NodeType == ExpressionType.MemberAccess
261       Объявляет — MemberExpression memberExpression = (MemberExpression)expression;
262       Объявляет — object? target = Evaluate(memberExpression.Expression!, parameter);
264       Объявляет — MemberInfo member = memberExpression.Member;
265       Выбор ветви — switch (member.MemberType)
266         Операция — { case MemberTypes.Property: return ((PropertyInfo)member).GetValue(target); case MemberTypes.Field: return ((FieldInfo)member).GetValue(target); default: throw new NotImplementedException("Unsupported expression type"); }
275     Иначе
275       Если expression.NodeType == ExpressionType.ArrayIndex
277         Объявляет — BinaryExpression binaryExpression = (BinaryExpression)expression;
278         Объявляет — System.Collections.IList list = (System.Collections.IList)Evaluate(binaryExpression.Left, parameter)!;
279         Объявляет — int index = (int)Evaluate(binaryExpression.Right, null)!;
280         Возвращает list[index]
282       Иначе
282         Если expression.NodeType == ExpressionType.Parameter
284           Возвращает parameter
287         Иначе
288           Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-15007"></a>

## ToUpdateDefinition

Source/Programs/Shared/EpicGames.MongoDB/TransactionBuilder.cs, строка 295 · method

```
ToUpdateDefinition()
```

AST · строки 295–298

```
297 Возвращает Builders<TDocument>.Update.Combine(_fieldUpdates.Select(x => x._update))
```

<a id="sym-15008"></a>

## ConstructBuildRecordPath

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 26 · method

```
ConstructBuildRecordPath(CsProjBuildHook hook, FileReference projectPath, IEnumerable<DirectoryReference> baseDirectories)
```

AST · строки 26–48

```
28 Объявляет — DirectoryReference? basePath = null;
30 Перебор — foreach (DirectoryReference scriptFolder in baseDirectories)
32   Если projectPath.IsUnderDirectory(scriptFolder)
34     Записывает в basePath значение scriptFolder
35     Выходит из ближайшего цикла или switch — break;
39 Если basePath == null
41   Выбрасывает исключение — throw new Exception($"Unable to map csproj {projectPath} to Engine, game, or an additional script folder. Candidates were:{Environment.NewLine} {String.Join(Environment.NewLine, baseDirectories)}");
44 Объявляет — DirectoryReference buildRecordDirectory = hook.GetBuildRecordDirectory(basePath);
45 Вызывает DirectoryReference.CreateDirectory(buildRecordDirectory)
47 Возвращает FileReference.Combine(buildRecordDirectory, projectPath.GetFileName()).ChangeExtension(".json")
```

<a id="sym-15009"></a>

## Build

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 60 · method

```
Build(HashSet<FileReference> foundProjects, bool bForceCompile, out bool bBuildSuccess, CsProjBuildHook hook, IEnumerable<DirectoryReference> baseDirectories, IReadOnlyDictionary<string, IEnumerable<string>> customGlobalProperties, ILogger logger)
```

AST · строки 60–69

```
67 Вызывает MsBuildSupport.RegisterMsBuildPath(hook)
68 Возвращает BuildInternal(foundProjects, bForceCompile, out bBuildSuccess, hook, baseDirectories, customGlobalProperties, logger)
```

<a id="sym-15010"></a>

## BuildInternal

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 81 · method

```
BuildInternal(HashSet<FileReference> foundProjects, bool bForceCompile, out bool bBuildSuccess, CsProjBuildHook hook, IEnumerable<DirectoryReference> baseDirectories, IReadOnlyDictionary<string, IEnumerable<string>> customGlobalProperties, ILogger logger)
```

AST с фрагментами · строки 81–407

```
85 Объявляет — Stopwatch stopwatch = Stopwatch.StartNew();
86 Объявляет — FileReference csharpTargetsFile = FileReference.Combine(hook.EngineDirectory, "Source", "Programs", "Shared", "UnrealEngine.CSharp.targets");
87 Объявляет — Dictionary<string, string> globalProperties = new() { { "EngineDir", hook.EngineDirectory.FullName }, { "EnginePath", hook.EngineDirectory.FullName }, { "EpicGamesMsBuild", "true" }, { "CustomAfterMicrosoftCommonProps", csharpTargetsFile.FullName }, { "UnrealEngineCSharpTargetsImported", "true" }, { "NoWarn", "$(NoWarn);MSB3026;NETSDK1206".Replace(";", "%3B", StringComparison.Ordinal) }, #if DEBUG { "Configuration", "Debug" }, #else { "Configuration", "Development" }, #endif };
102 Перебор — foreach (KeyValuePair<string, IEnumerable<string>> customProperty in customGlobalProperties)
104   Вызывает globalProperties.Add(customProperty.Key, String.Join("%3B", customProperty.Value))
107 Объявляет — ConcurrentDictionary<FileReference, CsProjBuildRecordEntry> buildRecords = new(hook.ValidBuildRecords);
108 Объявляет — IEnumerable<FileReference> outOfDateProjects = foundProjects.Except(buildRecords.Keys).Distinct();
110 Объявляет — using ProjectCollection projectCollection = new(globalProperties);
111 Объявляет — ConcurrentDictionary<FileReference, Project> projects = new();
112 Объявляет — ConcurrentBag<FileReference> platformSpecificProjects = [];
121 Объявляет — ConcurrentBag<FileReference> skippedProjects = [];
122 Вызывает logger.LogDebug("Setup {Count} projects time: {TimeSeconds:0.00} s", foundProjects.Count, stopwatch.Elapsed.TotalSeconds)
124 Вызывает stopwatch.Restart()
126 Объявляет — IEnumerable<FileReference> toProcess = outOfDateProjects;
127 Цикл с условием — while (toProcess.Any())
129   Объявляет — ConcurrentBag<FileReference> referencedProjects = [];
130   Вызывает Parallel.ForEach(toProcess, (foundProject) => { string projectPath = Path.GetFullPath(foundProject.FullName); Project project; // Microsoft.Build.Evaluation.Project doesn't give a lot of useful information if this fails,
					// so make sure to print our own diagnostic info if something goes wrong
					try
					{
						project = new Project(projectPath, globalProperties, toolsVersion: null, projectCollection: projectCollection);

						HashSet<string> targetFrameworks = [.. (project.GetProperty("TargetFrameworks")?.EvaluatedValue ?? String.Empty)
							.Split(';', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries)];
						if (targetFrameworks.Count > 0)
						{
							Dictionary<string, string> innerProps = project.GlobalProperties.ToDictionary(kvp => kvp.Key, kvp => kvp.Value);
#if NET10_0_OR_GREATER
							if (!innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net10.0"))
							{
								innerProps["TargetFramework"] = "net10.0";
							}
#endif
#if NET9_0_OR_GREATER
							if (!innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net9.0"))
							{
								innerProps["TargetFramework"] = "net9.0";
							}
#endif
#if NET8_0_OR_GREATER
							if (!innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net8.0"))
							{
								innerProps["TargetFramework"] = "net8.0";
							}
#endif
							if (!innerProps.ContainsKey("TargetFramework"))
							{
								innerProps["TargetFramework"] = targetFrameworks.Order().Last();
							}
							project = new Project(project.FullPath, innerProps, project.ToolsVersion, project.ProjectCollection);
						}
					}
					catch (Microsoft.Build.Exceptions.InvalidProjectFileException iPFEx)
					{
						logger.LogWarning(iPFEx, "Could not load project file {ProjectPath}: {Message}", projectPath, iPFEx.BaseMessage);
						return;
					}

					// check the TargetFramework for unsupported versions. see https://learn.microsoft.com/en-us/dotnet/standard/frameworks
					string targetFramework = project.GetProperty("TargetFramework")?.EvaluatedValue ?? String.Empty;
					bool skipFramework = String.IsNullOrEmpty(targetFramework)
						| targetFramework.Contains("netstandard", StringComparison.Ordinal)
						| targetFramework.Contains("netcoreapp", StringComparison.Ordinal)
						| targetFramework.Contains("uap", StringComparison.Ordinal)
						| targetFramework.Contains("netnano", StringComparison.Ordinal)
						| !targetFramework.Contains('.', StringComparison.Ordinal) // only .NET Core versions are supported and will always contain a period
#if NET8_0_OR_GREATER
						| targetFramework.Contains("net5.0", StringComparison.Ordinal)
						| targetFramework.Contains("net6.0", StringComparison.Ordinal)
						| targetFramework.Contains("net7.0", StringComparison.Ordinal)
#endif
#if NET9_0_OR_GREATER
						| targetFramework.Contains("net8.0", StringComparison.Ordinal)
#endif
#if NET10_0_OR_GREATER
						| targetFramework.Contains("net9.0", StringComparison.Ordinal)
#endif
					;

					// check the TargetFramework of the project: we can't build Windows-only projects on non-Windows platforms etc. if (targetFramework.Contains('-', StringComparison.Ordinal)) { skipFramework |= (OperatingSystem.IsWindows() && !targetFramework.Contains("windows", StringComparison.Ordinal)) || (OperatingSystem.IsMacOS() && !targetFramework.Contains("macos", StringComparison.Ordinal)) || (OperatingSystem.IsLinux()); platformSpecificProjects.Add(foundProject); } if (skipFramework) { logger.LogInformation("Skipping {Framework} project {ProjectPath}", targetFramework, projectPath); projects.TryAdd(foundProject, project); skippedProjects.Add(foundProject); return; } projects.TryAdd(foundProject, project); foreach (ProjectItem reference in project.GetItems("ProjectReference")) { referencedProjects.Add(new(Path.GetFullPath(reference.EvaluatedInclude, foundProject.Directory.FullName))); } })
224   Записывает в toProcess значение referencedProjects .Except(projects.Keys) .Except(buildRecords.Keys) .Distinct()
229 Вызывает logger.LogDebug("Load {Count} projects time: {TimeSeconds:0.00} s", projects.Count, stopwatch.Elapsed.TotalSeconds)
234 Вызывает stopwatch.Restart()
235 Вызывает Parallel.ForEach(projects.Values, (project) => { if (String.IsNullOrEmpty(project.FullPath)) { return; } string targetPath = Path.GetRelativePath(project.DirectoryPath, project.ExpandString(project.GetPropertyValue("TargetPath"))); FileReference projectPath = new(project.FullPath); FileReference buildRecordPath = ConstructBuildRecordPath(hook, projectPath, baseDirectories); CsProjBuildRecord buildRecord = new() { Version = CsProjBuildRecord.CurrentVersion, TargetPath = targetPath, TargetBuildTime = hook.GetLastWriteTime(project.DirectoryPath, targetPath), ProjectPath = Path.GetRelativePath(buildRecordPath.Directory.FullName, project.FullPath) }; // the .csproj buildRecord.Dependencies.Add(Path.GetRelativePath(project.DirectoryPath, project.FullPath)); // Imports: files included in the xml (typically props, targets, etc) foreach (ResolvedImport import in project.Imports) { string importPath = Path.GetRelativePath(project.DirectoryPath, import.ImportedProject.FullPath); // nuget.g.props and nuget.g.targets are generated by Restore, and are frequently re-written; // it should be safe to ignore these files - changes to references from a .csproj file will // show up as that file being out of date. if (importPath.Contains("nuget.g.", StringComparison.Ordinal) || importPath.Contains(".nuget", StringComparison.Ordinal)) { continue; } buildRecord.Dependencies.Add(importPath); } // Project references by dll buildRecord.Dependencies.UnionWith(project.GetItems("Reference") .Where(x => x.HasMetadata("HintPath")) .Select(x => x.GetMetadataValue("HintPath")) ); // Project references buildRecord.ProjectReferencesAndTimes.AddRange(project.GetItems("ProjectReference") .Select(x => new CsProjBuildRecordRef { ProjectPath = Path.IsPathRooted(x.EvaluatedInclude) ? Path.GetRelativePath(project.DirectoryPath, x.EvaluatedInclude) : x.EvaluatedInclude }) ); // Dependency files IEnumerable<ProjectItem> dependencyItems = [ .. project.GetItems("Compile"), .. project.GetItems("Content"), .. project.GetItems("EmbeddedResource"), ]; buildRecord.Dependencies.UnionWith(dependencyItems.Select(x => Path.IsPathRooted(x.EvaluatedInclude) ? Path.GetRelativePath(project.DirectoryPath, x.EvaluatedInclude) : x.EvaluatedInclude)); // Track any file globs, if they exist IEnumerable<GlobResult> globs = [ .. project.GetAllGlobs("Compile"), .. project.GetAllGlobs("Content"), .. project.GetAllGlobs("EmbeddedResource") ]; buildRecord.Globs.AddRange(globs.Select(glob => new CsProjBuildRecord.Glob() { ItemType = glob.ItemElement.ItemType, Include = [.. glob.IncludeGlobs.Select(CleanGlobString).Order()], Exclude = [.. glob.Excludes.Select(CleanGlobString).Order()], Remove = [.. glob.Removes.Select(CleanGlobString).Order()] })); CsProjBuildRecordEntry entry = new(projectPath, buildRecordPath, buildRecord); buildRecords.AddOrUpdate(entry.ProjectFile, entry, (key, oldValue) => entry); })
309 Вызывает logger.LogDebug("Generate {Count} projects build records time: {TimeSeconds:0.00} s", projects.Count, stopwatch.Elapsed.TotalSeconds)
313 Объявляет — Dictionary<DirectoryReference, HashSet<FileReference>> outputPaths = [];
314 Перебор — foreach (CsProjBuildRecordEntry entry in buildRecords.Values)
316   Объявляет — DirectoryReference outputDirectory = FileReference.Combine(entry.ProjectFile.Directory, entry.BuildRecord.TargetPath!).Directory;
317   Объявляет — FileReference projectPath = FileReference.Combine(entry.ProjectFile.Directory, entry.BuildRecord.ProjectPath!);
318   Если !outputPaths.TryAdd(outputDirectory, [projectPath])
320     Вызывает outputPaths[outputDirectory].Add(projectPath)
324 Перебор — foreach (KeyValuePair<DirectoryReference, HashSet<FileReference>> item in outputPaths.Where(x => x.Value.Count > 1).Order())
326   Вызывает logger.LogWarning("Multiple projects share the same output directory '{OutputPath}'. Please update <OutputPath> in the following projects to avoid build issues:{NewLine}{Projects}", item.Key, Environment.NewLine, String.Join(Environment.NewLine, item.Value.Order()))
330 Если bForceCompile
332   Вызывает logger.LogDebug("Script modules will build: '-Compile' on command line")
333   Записывает в outOfDateProjects значение projects.Keys
336 Иначе
337   Вызывает stopwatch.Restart()
338   Перебор — foreach (FileReference project in projects.Keys)
340     Вызывает hook.ValidateRecursively(buildRecords.ToDictionary(), project)
342   Вызывает logger.LogDebug("Validate {Count} projects time: {TimeSeconds:0.00} s", projects.Count, stopwatch.Elapsed.TotalSeconds)
345   Записывает в outOfDateProjects значение buildRecords.Where(x => x.Value.Status == CsProjBuildRecordStatus.Invalid).Select(x => x.Key)
352 Записывает в outOfDateProjects значение outOfDateProjects.Except(skippedProjects)
354 Если outOfDateProjects.Any()
356   Вызывает logger.LogInformation("Building {Count} projects...", outOfDateProjects.Count())
358   Объявляет — IEnumerable<FileReference> singleBuildProjects = outOfDateProjects.Intersect(platformSpecificProjects);
359   Записывает в bBuildSuccess значение RunDotnetBuildAsync(outOfDateProjects.Except(singleBuildProjects), globalProperties, hook, logger, default).Result
362   Перебор — foreach (FileReference project in singleBuildProjects)
364     Записывает в bBuildSuccess значение RunDotnetBuildAsync([project], globalProperties, hook, logger, default).Result && bBuildSuccess
368 Иначе
369   Записывает в bBuildSuccess значение true
372 Вызывает Parallel.ForEach(buildRecords.Values, entry => { // Update the target times FileReference fullPath = FileReference.Combine(entry.ProjectFile.Directory, entry.BuildRecord.TargetPath!); entry.BuildRecord.TargetBuildTime = FileReference.GetLastWriteTime(fullPath); })
380 Вызывает Parallel.ForEach(buildRecords.Values, entry => { foreach (CsProjBuildRecordRef referencedProject in entry.BuildRecord.ProjectReferencesAndTimes) { FileReference refProjectPath = new(Path.GetFullPath(referencedProject.ProjectPath!, entry.ProjectFile.Directory.FullName)); if (buildRecords.TryGetValue(refProjectPath, out CsProjBuildRecordEntry? refEntry)) { referencedProject.TargetBuildTime = refEntry.BuildRecord.TargetBuildTime; } } })
393 Объявляет — JsonSerializerOptions jsonOptions = new() { WriteIndented = true };
394 Вызывает Parallel.ForEach(buildRecords.Values, entry => { // write all build records if (FileReference.WriteAllTextIfDifferent(entry.BuildRecordFile, JsonSerializer.Serialize(entry.BuildRecord, jsonOptions))) { logger.LogTrace("Wrote script module build record to {BuildRecordPath}", entry.BuildRecordFile); } })
406 Возвращает buildRecords.Where(x => foundProjects.Contains(x.Key)).ToDictionary()
```

<a id="sym-15011"></a>

## CleanGlobString

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 411 · method

```
CleanGlobString(string globString)
```

AST · строки 411–438

```
413 Объявляет — char sep = Path.DirectorySeparatorChar;
414 Объявляет — char notSep = sep == '/' ? '\\' : '/';
416 Объявляет — char[] chars = globString.ToCharArray();
417 Объявляет — int p = 0;
418 Цикл — for (int i = 0; i < globString.Length; ++i, ++p)
421   Если chars[i] == notSep
423     Записывает в chars[p] значение sep
426   Иначе
427     Записывает в chars[p] значение chars[i]
431   Если i > 0 && chars[p] == sep && chars[p - 1] == sep
433     Обновляет p операцией -= с 1
437 Возвращает new string(chars, 0, p)
```

<a id="sym-15012"></a>

## WriteCsPropertiesAsync

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 440 · method

```
WriteCsPropertiesAsync(IEnumerable<FileReference> projects, CsProjBuildHook hook, CancellationToken cancellationToken)
```

AST · строки 440–476

```
442 Объявляет — FileReference projectPath = FileReference.Combine(hook.EngineDirectory, "Intermediate", "Build", "EpicGames.ScriptBuild.props");
444 Объявляет — XNamespace ns = XNamespace.Get("http://schemas.microsoft.com/developer/msbuild/2003");
445 Объявляет — XDocument document = new( new XElement(ns + "Project", new XAttribute("ToolsVersion", "Current"), new XElement(ns + "ItemGroup", projects.Order().Select(project => new XElement(ns + "ProjectReference", new XAttribute("Include", project), new XAttribute("PrivateAssets", "All"), new XElement(ns + "Private", "false") ) ) ) ) );
460 Объявляет — StringBuilder output = new();
461 Вызывает output.AppendLine("<?xml version=\"1.0\" encoding=\"utf-8\"?>")
463 Объявляет — XmlWriterSettings xmlSettings = new();
464 Записывает в xmlSettings.Async значение true
465 Записывает в xmlSettings.Encoding значение new UTF8Encoding(false)
466 Записывает в xmlSettings.Indent значение true
467 Записывает в xmlSettings.OmitXmlDeclaration значение true
469 Область использования — using (XmlWriter writer = XmlWriter.Create(output, xmlSettings))
471   Операция — await document.SaveAsync(writer, cancellationToken)
473 Операция — await FileReference.WriteAllTextIfDifferentAsync(projectPath, output.ToString(), cancellationToken)
475 Возвращает projectPath
```

<a id="sym-15013"></a>

## RunDotnetAsync

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 478 · method

```
RunDotnetAsync(IEnumerable<string> arguments, CsProjBuildHook hook, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 478–519

```
480 Объявляет — ProcessStartInfo startInfo = new() { FileName = hook.DotnetPath.FullName, Arguments = String.Join(' ', arguments), WorkingDirectory = DirectoryReference.Combine(hook.EngineDirectory, "Source").FullName, UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true, };
490 Записывает в startInfo.EnvironmentVariables["DOTNET_MULTILEVEL_LOOKUP"] значение "0"
492 Объявляет — using LogEventParser parser = new(logger);
493 Вызывает parser.AddMatchers(Log.EventParser.EnabledMatchers)
495 Вызывает logger.LogDebug("Running: {Application} {Arguments}", startInfo.FileName, startInfo.Arguments)
496 Объявляет — using Process dotnetProcess = new();
497 Записывает в dotnetProcess.StartInfo значение startInfo
498 Обновляет dotnetProcess.OutputDataReceived операцией += с (sender, args) => { string output = args.Data?.TrimEnd() ?? String.Empty; if (!String.IsNullOrEmpty(output)) { parser.WriteLine(output); } }
506 Обновляет dotnetProcess.ErrorDataReceived операцией += с (sender, args) => { string output = args.Data?.TrimEnd() ?? String.Empty; if (!String.IsNullOrEmpty(output)) { parser.WriteLine(output); } }
514 Вызывает dotnetProcess.Start()
515 Вызывает dotnetProcess.BeginOutputReadLine()
516 Вызывает dotnetProcess.BeginErrorReadLine()
517 Операция — await dotnetProcess.WaitForExitAsync(cancellationToken)
518 Возвращает dotnetProcess.ExitCode == 0
```

<a id="sym-15014"></a>

## RunDotnetBuildAsync

Source/Programs/Shared/EpicGames.MsBuild/CsProjBuilder.cs, строка 521 · method

```
RunDotnetBuildAsync(IEnumerable<FileReference> projects, Dictionary<string, string> globalProperties, CsProjBuildHook hook, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 521–605

```
523 Если !projects.Any()
525   Возвращает true
529 Объявляет — Task<IDisposable> mutexTask = SingleInstanceMutex.AcquireAsync($"Global\\CsProj_{Sha1Hash.Compute(Encoding.Default.GetBytes(hook.EngineDirectory.FullName))}", cancellationToken);
531 Объявляет — Task delayTask = Task.Delay(TimeSpan.FromSeconds(1.0), cancellationToken);
532 Если Task.WhenAny(mutexTask, delayTask) == delayTask
534   Вызывает logger.LogInformation("dotnet build is already running. Waiting for it to terminate...")
537 Объявляет — using IDisposable mutex = await mutexTask;
539 Объявляет — Stopwatch stopwatch = Stopwatch.StartNew();
541 Объявляет — FileReference buildProject;
542 Если projects.Count() > 1
544   Записывает в buildProject значение FileReference.Combine(hook.EngineDirectory, "Source", "Programs", "Shared", "EpicGames.ScriptBuild")
545   Операция — await WriteCsPropertiesAsync(projects, hook, cancellationToken)
548 Иначе
549   Записывает в buildProject значение projects.First()
552 Объявляет — IEnumerable<string> arguments = [ "build", $"\"{buildProject}\"", "-nologo", "-v:quiet", .. globalProperties.Select(x => $"\"/p:{x.Key}={x.Value}\""), ];
560 Объявляет — bool result = false;
561 Объявляет — CaptureLogger captureLogger = new();
564 Если OperatingSystem.IsMacOS()
566   Объявляет — int maxRetries = 3;
567   Объявляет — TimeSpan retryDelay = new(0, 0, 1);
568   Объявляет — int count = 0;
570   Цикл с условием — while (count < maxRetries && !cancellationToken.IsCancellationRequested)
572     Записывает в captureLogger значение new()
573     Записывает в result значение await RunDotnetAsync(arguments, hook, captureLogger, cancellationToken)
574     Если result
576       Выходит из ближайшего цикла или switch — break;
578     Операция — count++
579     Если count < maxRetries
581       Вызывает logger.LogInformation("dotnet command failed. Retrying in {Seconds} seconds... ({Count}/{MaxRetries})", retryDelay.Seconds, count, maxRetries)
582       Операция — await Task.Delay(retryDelay, cancellationToken)
585     Иначе
586       Вызывает logger.LogInformation("dotnet command failed after {MaxRetries} attempts", maxRetries)
591 Иначе
592   Записывает в result значение await RunDotnetAsync(arguments, hook, captureLogger, cancellationToken)
596 Если result
598   Вызывает captureLogger.Events.ForEach(x => x.Level = LogLevel.Debug)
600 Вызывает captureLogger.RenderTo(logger)
602 Вызывает logger.LogInformation("Build {Count} projects time: {TimeSeconds:0.00} s", projects.Count(), stopwatch.Elapsed.TotalSeconds)
604 Возвращает result
```

<a id="sym-15015"></a>

## RegisterMsBuildPath

Source/Programs/Shared/EpicGames.MsBuild/MsBuildSupport.cs, строка 24 · method

```
RegisterMsBuildPath(IMsBuildRegistration hook)
```

AST · строки 24–78

```
26 Если s_hasRegisteredMsBuildPath
28   Завершает вызов без значения
31 Под блокировкой — lock (s_lock)
33   Если s_hasRegisteredMsBuildPath
35     Завершает вызов без значения
39   Объявляет — List<string> listOfSdks = [];
41   Объявляет — ProcessStartInfo startInfo = new() { FileName = hook.DotnetPath.FullName, RedirectStandardOutput = true, UseShellExecute = false, ArgumentList = { "--list-sdks" } };
48   Записывает в startInfo.EnvironmentVariables["DOTNET_MULTILEVEL_LOOKUP"] значение "0"
50   Объявляет — using Process? dotnetProcess = Process.Start(startInfo) ?? throw new Exception("Failed to start dotnet process");
51   Объявляет — string? line;
52   Цикл с условием — while ((line = dotnetProcess.StandardOutput.ReadLine()) != null)
54     Вызывает listOfSdks.Add(line)
56   Вызывает dotnetProcess.WaitForExit()
59   Если listOfSdks.Count != 1
61     Выбрасывает исключение — throw new Exception("Expected only one sdk installed for bundled dotnet");
66   Объявляет — string sdkVersion = listOfSdks[0].Split(' ')[0];
68   Объявляет — DirectoryReference dotnetSdkDirectory = DirectoryReference.Combine(hook.DotnetDirectory, "sdk", sdkVersion);
69   Если !DirectoryReference.Exists(dotnetSdkDirectory)
71     Выбрасывает исключение — throw new Exception($"Failed to find .NET SDK directory: {dotnetSdkDirectory.FullName}");
74   Вызывает MSBuildLocator.RegisterMSBuildPath(dotnetSdkDirectory.FullName)
76   Записывает в s_hasRegisteredMsBuildPath значение true
```

<a id="sym-15016"></a>

## FakeOidcTokenManager

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 46 · method

```
FakeOidcTokenManager(Func<DateTimeOffset> utcNow)
```

Границы Ctags · строки 46–49

```
48 Записывает в _utcNow значение utcNow
```

<a id="sym-15017"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 52 · method

```
LoginAsync(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 52–57

```
54 Записывает в RefreshToken значение "fakeRefreshToken-" + _refreshCounter++
55 Вызывает RefreshAccessToken()
56 Возвращает Task.FromResult(GetOidcTokenInfo())
```

<a id="sym-15018"></a>

## GetAccessToken

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 60 · method

```
GetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 60–63

```
62 Выбрасывает исключение — throw new NotImplementedException("Method not in use");
```

<a id="sym-15019"></a>

## TryGetAccessToken

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 66 · method

```
TryGetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 66–86

```
68 Если String.IsNullOrEmpty(RefreshToken)
70   Выбрасывает исключение — throw new NotLoggedInException();
73 Объявляет — IOidcTokenInfo tokenInfo = GetOidcTokenInfo();
76 Если tokenInfo.IsValid(_utcNow().AddMinutes(-2))
78   Возвращает Task.FromResult<IOidcTokenInfo?>(tokenInfo)
82 Вызывает RefreshAccessToken()
85 Возвращает Task.FromResult<IOidcTokenInfo?>(GetOidcTokenInfo())
```

<a id="sym-15020"></a>

## GetStatusForProvider

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 89 · method

```
GetStatusForProvider(string providerIdentifier, CancellationToken cancellationToken)
```

AST · строки 89–92

```
91 Возвращает Task.FromResult(OidcTokenClient.GetStatus(RefreshToken, AccessToken, AccessTokenExpiry))
```

<a id="sym-15021"></a>

## ValidateAccessToken

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 99 · method

```
ValidateAccessToken(string? token)
```

AST · строки 99–125

```
101 Если String.IsNullOrEmpty(token)
103   Выбрасывает исключение — throw new Exception($"Empty or null token: {token}");
106 Объявляет — string[] parts = token.Split('-');
107 Объявляет — string prefix = parts[0];
108 Объявляет — int id = Convert.ToInt32(parts[1]);
109 Объявляет — long expireUnixTime = Convert.ToInt64(parts[2]);
110 Объявляет — DateTimeOffset expireTime = DateTimeOffset.FromUnixTimeMilliseconds(expireUnixTime);
111 Объявляет — DateTimeOffset utcNow = _utcNow();
113 Если prefix != AccessTokenPrefix
115   Выбрасывает исключение — throw new Exception($"Bad prefix for token: {token}");
118 Если utcNow > expireTime
120   Вызывает Console.WriteLine($"_clock.UtcNow: {utcNow}")
121   Вызывает Console.WriteLine($"   expireTime: {expireTime}")
122   Объявляет — int totalSeconds = (int)(_utcNow() - expireTime).TotalSeconds;
123   Выбрасывает исключение — throw new Exception($"Access token expired ({totalSeconds} seconds ago). Token: {token}");
```

<a id="sym-15022"></a>

## RefreshAccessToken

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 130 · method

```
RefreshAccessToken()
```

AST · строки 130–134

```
132 Записывает в AccessTokenExpiry значение _utcNow() + AccessTokenTtl
133 Записывает в AccessToken значение $"{AccessTokenPrefix}-{_accessCounter++}-{AccessTokenExpiry.ToUnixTimeMilliseconds()}-{AccessTokenExpiry}"
```

<a id="sym-15023"></a>

## GetOidcTokenInfo

Source/Programs/Shared/EpicGames.OIDC/FakeOidcTokenManager.cs, строка 136 · method

```
GetOidcTokenInfo()
```

AST · строки 136–139

```
138 Возвращает new OidcTokenInfo { RefreshToken = RefreshToken, AccessToken = AccessToken, TokenExpiry = AccessTokenExpiry }
```

<a id="sym-15024"></a>

## HttpOidcAuthHandler

Source/Programs/Shared/EpicGames.OIDC/HttpOidcAuthHandler.cs, строка 21 · method

```
HttpOidcAuthHandler(HttpMessageHandler innerHandler, IOidcAuthState authState, HttpOidcAuthHandlerConfig config, ILogger<HttpOidcAuthHandler>? logger = null)
```

Границы Ctags · строки 21–28

```
24 Записывает в _authState значение authState
25 Записывает в _config значение config
26 Записывает в _logger значение logger
27 Записывает в _allowInteractiveLogin значение new(_config.AllowInteractiveLoginHeaderKey)
```

<a id="sym-15025"></a>

## SendAsync

Source/Programs/Shared/EpicGames.OIDC/HttpOidcAuthHandler.cs, строка 36 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 36–87

```
39 Если request.Headers.Authorization != null
41   Возвращает await base.SendAsync(request, cancellationToken)
45 Объявляет — bool allowInteractiveLogin;
46 Если !request.Options.TryGetValue(_allowInteractiveLogin, out allowInteractiveLogin)
48   Записывает в allowInteractiveLogin значение _config.AllowInteractiveLogin
52 Объявляет — string? accessToken = await _authState.GetAccessTokenAsync(allowInteractiveLogin, cancellationToken);
53 Цикл — for (int attempt = 0; ; attempt++)
56   Записывает в request.Headers.Authorization значение (accessToken == null) ? null : new AuthenticationHeaderValue(_config.AuthenticationScheme, accessToken)
57   Объявляет — HttpResponseMessage response = await base.SendAsync(request, cancellationToken);
59   Если response.StatusCode != HttpStatusCode.Unauthorized || attempt >= _config.MaxAttempts
61     Если response.StatusCode == HttpStatusCode.Unauthorized && attempt >= _config.MaxAttempts
63       Вызывает _logger?.LogWarning("Received HTTP 401 from {Uri} after {Attempts} attempt(s). Auth failed.", request.RequestUri, attempt + 1)
65     Возвращает response
68   Вызывает _logger?.LogWarning("Received HTTP 401 from {Uri}. Invalidating token and retrying (attempt {Attempt}/{MaxAttempts}).", request.RequestUri, attempt + 1, _config.MaxAttempts)
71   Если accessToken != null
73     Вызывает _authState.Invalidate(accessToken)
77   Объявляет — string? nextAccessToken = await _authState.GetAccessTokenAsync(allowInteractiveLogin, cancellationToken);
78   Если String.Equals(accessToken, nextAccessToken, StringComparison.Ordinal)
80     Вызывает _logger?.LogWarning("New access token is identical to the invalidated one. Cannot recover auth for {Uri}.", request.RequestUri)
81     Возвращает response
85   Записывает в accessToken значение nextAccessToken
```

<a id="sym-15026"></a>

## HttpOidcAuthHandlerConfig

Source/Programs/Shared/EpicGames.OIDC/HttpOidcAuthHandlerConfig.cs, строка 8 · method

```
HttpOidcAuthHandlerConfig( string AllowInteractiveLoginHeaderKey, bool AllowInteractiveLogin = true, string AuthenticationScheme = "Bearer", int MaxAttempts = 3 )
```

Комментарий исходника

```
<summary>
Configuration for a <see cref="HttpOidcAuthHandler"/>.
</summary>
```

<a id="sym-15027"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.OIDC/ITokenStore.cs, строка 18 · method

```
TryGetRefreshToken(string oidcProvider, [MaybeNullWhen(false)] out string refreshToken)
```

Комментарий исходника

```
<summary>Always reads fresh from the backing store (disk/keychain).</summary>
```

<a id="sym-15028"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.OIDC/ITokenStore.cs, строка 21 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

Комментарий исходника

```
<summary>Persists immediately to the backing store.</summary>
```

<a id="sym-15029"></a>

## Fingerprint

Source/Programs/Shared/EpicGames.OIDC/ITokenStore.cs, строка 30 · method

```
Fingerprint(string token)
```

AST · строки 30–30

```
30 Результат выражения — Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(token)))[..8]
```

<a id="sym-15030"></a>

## CreateTokenStore

Source/Programs/Shared/EpicGames.OIDC/ITokenStore.cs, строка 35 · method

```
CreateTokenStore(IServiceProvider provider)
```

AST · строки 35–51

```
37 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
39   Возвращает ActivatorUtilities.CreateInstance<WindowsTokenStore>(provider)
41 Иначе
41   Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
43     Возвращает ActivatorUtilities.CreateInstance<MacOSTokenStore>(provider)
45   Иначе
45     Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
47       Возвращает ActivatorUtilities.CreateInstance<FilesystemTokenStore>(provider)
50 Выбрасывает исключение — throw new NotSupportedException("Unknown platform when attempting to create ITokenStore");
```

<a id="sym-15031"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.OIDC/InMemoryTokenStore.cs, строка 15 · method

```
TryGetRefreshToken(string oidcProvider, out string refreshToken)
```

AST · строки 15–25

```
17 Если !_providerToRefreshToken.TryGetValue(oidcProvider, out string? result)
19   Записывает в refreshToken значение ""
20   Возвращает false
23 Записывает в refreshToken значение result
24 Возвращает true
```

<a id="sym-15032"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.OIDC/InMemoryTokenStore.cs, строка 28 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

AST · строки 28–31

```
30 Записывает в _providerToRefreshToken[oidcProvider] значение refreshToken
```

<a id="sym-15033"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/InMemoryTokenStore.cs, строка 34 · method

```
Dispose()
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-15034"></a>

## MacOSTokenStore

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 14 · method

```
MacOSTokenStore()
```

Границы Ctags · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-15035"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 18 · method

```
TryGetRefreshToken(string oidcProvider, out string refreshToken)
```

AST · строки 18–30

```
20 Объявляет — string? token = KeychainHelper.GetKeychainItem(oidcProvider);
22 Если token == null
24   Записывает в refreshToken значение ""
25   Возвращает false
28 Записывает в refreshToken значение token
29 Возвращает true
```

<a id="sym-15036"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 32 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

AST · строки 32–35

```
34 Вызывает KeychainHelper.AddKeychainItem(refreshToken, oidcProvider)
```

<a id="sym-15037"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 37 · method

```
Dispose()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-15038"></a>

## RunKeychainHandler

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 46 · method

```
RunKeychainHandler(string verb, List<string> args)
```

AST · строки 46–83

```
48 Объявляет — ProcessStartInfo startInfo = new() { FileName = "security", RedirectStandardOutput = true, RedirectStandardError = true };
54 Вызывает startInfo.ArgumentList.Add(verb)
55 Перебор — foreach (string s in args)
57   Вызывает startInfo.ArgumentList.Add(s)
60 Объявляет — using Process p = Process.Start(startInfo) ?? throw new Exception("Failed to run \"security\" to interact with keychain");
62 Объявляет — StringBuilder sb = new();
63 Обновляет p.OutputDataReceived операцией += с (o, e) => { sb.Append(e.Data); }
64 Вызывает p.BeginOutputReadLine()
65 Вызывает p.WaitForExit()
67 Если p.ExitCode == 44
69   Возвращает null
72 Если p.ExitCode == 36
74   Возвращает null
77 Если p.ExitCode != 0
79   Выбрасывает исключение — throw new Exception($"Unhandled exitcode {p.ExitCode} when interacting with keychain");
82 Возвращает sb.ToString()
```

<a id="sym-15039"></a>

## AddKeychainItem

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 85 · method

```
AddKeychainItem(string dataToEncrypt, string itemIdentifier)
```

AST · строки 85–96

```
87 Вызывает RunKeychainHandler("add-generic-password", [ "-a", itemIdentifier, "-s", OidcTokenIdentifier, "-U", "-w", dataToEncrypt ])
```

<a id="sym-15040"></a>

## GetKeychainItem

Source/Programs/Shared/EpicGames.OIDC/MacOSTokenStore.cs, строка 98 · method

```
GetKeychainItem(string itemIdentifier)
```

AST · строки 98–109

```
100 Объявляет — string? output = RunKeychainHandler("find-generic-password", [ "-a", itemIdentifier, "-s", OidcTokenIdentifier, "-w" ]);
108 Возвращает output
```

<a id="sym-15041"></a>

## Reset

Source/Programs/Shared/EpicGames.OIDC/OidcAuthState.cs, строка 35 · method

```
Reset()
```

Комментарий исходника

```
<summary>
Reset the current auth state.
</summary>
```

<a id="sym-15042"></a>

## Invalidate

Source/Programs/Shared/EpicGames.OIDC/OidcAuthState.cs, строка 41 · method

```
Invalidate(string? accessToken)
```

Комментарий исходника

```
<summary>
Marks the given access token as invalid, typically after having attempted to use it and got an unauthorized response.
</summary>
<param name="accessToken">The access token to invalidate.</param>
```

<a id="sym-15043"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.OIDC/OidcAuthState.cs, строка 46 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Get a valid access token, if possible.
</summary>
```

<a id="sym-15044"></a>

## OidcAuthState

Source/Programs/Shared/EpicGames.OIDC/OidcAuthState.cs, строка 52 · method

```
OidcAuthState( IOidcTokenManager oidcTokenManager, IStaticAccessTokenProvider staticAccessTokenProvider, IClock clock, IOidcAuthStateConfig config, ILogger<OidcAuthState> logger )
```

Границы Ctags с фрагментами · строки 52–313

```
61 Объявляет — public event Action? OnStateChanged;
64 Вложенное определение — public async ValueTask DisposeAsync()
74 Объявляет — public bool IsLoggedIn
76 Фрагмент с неоднозначным синтаксисом — get
78 Если _staticAccessTokenProvider.AccessToken != null
80   Возвращает true
83 Если TryGetCurrentAuthState(out AuthState? authState) && authState.IsAuthorized()
85   Возвращает true
88 Возвращает false
93 Объявляет — public string? CurrentAccessToken
95 Фрагмент с неоднозначным синтаксисом — get
97 Объявляет — string? accessToken = _staticAccessTokenProvider.AccessToken;
98 Если accessToken != null
100   Возвращает accessToken
103 Если TryGetCurrentAuthState(out AuthState? authState) && authState.IsAuthorized()
105   Возвращает authState.TokenInfo?.AccessToken
108 Возвращает null
113 Вложенное определение — public void Reset()
130 Вложенное определение — public void Invalidate(string? accessToken)
150 Вложенное определение — public async Task<string?> GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken)
185 Объявляет — private readonly Lock _lockObject = new();
186 Объявляет — private readonly IOidcTokenManager _oidcTokenManager = oidcTokenManager;
187 Объявляет — private readonly IStaticAccessTokenProvider _staticAccessTokenProvider = staticAccessTokenProvider;
188 Объявляет — private readonly IClock _clock = clock;
189 Объявляет — private readonly IOidcAuthStateConfig _config = config;
190 Объявляет — private readonly ILogger _logger = logger;
193 Объявляет — private int _currentAuthTaskId;
194 Объявляет — private bool _currentAuthInteractive;
195 Объявляет — private BackgroundTask? _currentAuthWorker;
196 Объявляет — private TaskCompletionSource<AuthState>? _currentAuthResult;
201 Вложенное определение — private bool TryGetCurrentAuthState([NotNullWhen(true)] out AuthState? authState)
216 Вложенное определение — private async Task GetAuthStateHandlerAsync(int authTaskId, bool interactive, BackgroundTask? prevAuthTask, CancellationToken cancellationToken)
276 Вложенное определение — private async Task<AuthState> GetAuthStateInternalAsync(bool interactive, CancellationToken cancellationToken)
306 Вложенное определение — private record AuthState(IClock Clock, IOidcTokenInfo? TokenInfo, bool Interactive)
```

<a id="sym-15045"></a>

## GetOidcProviderAsync

Source/Programs/Shared/EpicGames.OIDC/OidcAuthStateConfig.cs, строка 16 · method

```
GetOidcProviderAsync(CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
The OIDC provider associated with this auth state.
</summary>
```

<a id="sym-15046"></a>

## OidcAuthStateConfig

Source/Programs/Shared/EpicGames.OIDC/OidcAuthStateConfig.cs, строка 22 · method

```
OidcAuthStateConfig(string oidcProvider)
```

Границы Ctags · строки 22–26

```
25 Вложенное определение — public Task<string> GetOidcProviderAsync(CancellationToken cancellationToken) => Task.FromResult(oidcProvider);
```

<a id="sym-15047"></a>

## IsValid

Source/Programs/Shared/EpicGames.OIDC/OidcTokenInfo.cs, строка 29 · method

```
IsValid(DateTimeOffset currentTime)
```

Комментарий исходника

```
<summary>
Determine if the token is valid at the given time.
</summary>
```

<a id="sym-15048"></a>

## IsValid

Source/Programs/Shared/EpicGames.OIDC/OidcTokenInfo.cs, строка 47 · method

```
IsValid(DateTimeOffset currentTime)
```

AST · строки 47–61

```
49 Если String.IsNullOrEmpty(RefreshToken) || String.IsNullOrEmpty(AccessToken)
51   Возвращает false
55 Если TokenExpiry == DateTimeOffset.MinValue
57   Возвращает true
60 Возвращает currentTime <= TokenExpiry
```

<a id="sym-15049"></a>

## TokenRefreshResult

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 32 · method

```
TokenRefreshResult( bool IsError, string? Error, string? ErrorDescription, string? AccessToken, string? RefreshToken, DateTimeOffset AccessTokenExpiration)
```

Комментарий исходника

```
<summary>
Result of an OIDC token refresh operation.
</summary>
```

<a id="sym-15050"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 38 · method

```
LoginAsync(string providerIdentifier, CancellationToken cancellationToken = default)
```

Явное объявление · строки 38–38

```
38 Объявляет член интерфейса IOidcTokenManager. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-15051"></a>

## GetAccessToken

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 40 · method

```
GetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

Явное объявление · строки 40–40

```
40 Объявляет член интерфейса IOidcTokenManager. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-15052"></a>

## TryGetAccessToken

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 42 · method

```
TryGetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

Явное объявление · строки 42–42

```
42 Объявляет член интерфейса IOidcTokenManager. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-15053"></a>

## GetStatusForProvider

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 44 · method

```
GetStatusForProvider(string providerIdentifier, CancellationToken cancellationToken = default)
```

Явное объявление · строки 44–44

```
44 Объявляет член интерфейса IOidcTokenManager. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-15054"></a>

## OidcTokenManager

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 53 · method

```
OidcTokenManager(ITokenStore tokenStore)
```

Границы Ctags · строки 53–56

```
55 Записывает в _tokenStore значение tokenStore
```

<a id="sym-15055"></a>

## FindOrAddClient

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 58 · method

```
FindOrAddClient(string name, ProviderInfo providerInfo)
```

AST · строки 58–70

```
60 Под блокировкой — lock (_lockObject)
62   Объявляет — OidcTokenClient? client;
63   Если !_tokenClients.TryGetValue(name, out client)
65     Записывает в client значение new OidcTokenClient(name, providerInfo, TimeSpan.FromMinutes(20), _tokenStore)
66     Вызывает _tokenClients.Add(name, client)
68   Возвращает client
```

<a id="sym-15056"></a>

## OidcTokenManager

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 72 · method

```
OidcTokenManager(IOptionsMonitor<OidcTokenOptions> settings, ITokenStore tokenStore, IOidcTokenClientFactory tokenClientFactory, List<string>? allowedProviders = null)
```

Границы Ctags · строки 72–87

```
75 Объявляет — List<string> providerKeys = [.. settings.CurrentValue.Providers.Keys.Where(k => allowedProviders == null || allowedProviders.Contains(k))];
77 Перебор — foreach ((string key, ProviderInfo providerInfo) in settings.CurrentValue.Providers)
79   Если providerKeys != null && !providerKeys.Contains(key)
81     Переходит к следующей итерации — continue;
84   Объявляет — OidcTokenClient tokenClient = tokenClientFactory.CreateTokenClient(key, providerInfo, settings.CurrentValue.LoginTimeout);
85   Вызывает _tokenClients.Add(key, tokenClient)
```

<a id="sym-15057"></a>

## CreateTokenManager

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 89 · method

```
CreateTokenManager(IConfiguration providerConfiguration, ITokenStore tokenStore, List<string>? allowedProviders = null, ILoggerFactory? loggerFactory = null)
```

AST · строки 89–92

```
91 Возвращает new OidcTokenManager(providerConfiguration, tokenStore, allowedProviders, loggerFactory)
```

<a id="sym-15058"></a>

## OidcTokenManager

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 94 · method

```
OidcTokenManager(IConfiguration providerConfiguration, ITokenStore tokenStore, List<string>? allowedProviders = null, ILoggerFactory? loggerFactory = null)
```

Границы Ctags · строки 94–112

```
97 Объявляет — OidcTokenOptions options = new();
98 Вызывает providerConfiguration.Bind(options)
100 Объявляет — List<string> providerKeys = [.. options.Providers.Keys.Where(k => allowedProviders == null || allowedProviders.Contains(k))];
102 Перебор — foreach ((string key, ProviderInfo providerInfo) in options.Providers)
104   Если providerKeys != null && !providerKeys.Contains(key)
106     Переходит к следующей итерации — continue;
109   Объявляет — OidcTokenClient tokenClient = new(key, providerInfo, options.LoginTimeout, _tokenStore, loggerFactory?.CreateLogger<OidcTokenClient>());
110   Вызывает _tokenClients.Add(key, tokenClient)
```

<a id="sym-15059"></a>

## HasUnfinishedLogin

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 114 · method

```
HasUnfinishedLogin()
```

AST · строки 114–117

```
116 Возвращает _tokenClients.Any(pair => pair.Value.GetStatus() == OidcStatus.NotLoggedIn)
```

<a id="sym-15060"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 120 · method

```
LoginAsync(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 120–123

```
122 Возвращает _tokenClients[providerIdentifier].LoginAsync(cancellationToken)
```

<a id="sym-15061"></a>

## GetAccessToken

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 126 · method

```
GetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 126–129

```
128 Возвращает _tokenClients[providerIdentifier].GetAccessTokenAsync(cancellationToken)
```

<a id="sym-15062"></a>

## TryGetAccessToken

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 132 · method

```
TryGetAccessToken(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 132–135

```
134 Возвращает _tokenClients[providerIdentifier].TryGetAccessTokenAsync(cancellationToken)
```

<a id="sym-15063"></a>

## GetStatusForProvider

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 138 · method

```
GetStatusForProvider(string providerIdentifier, CancellationToken cancellationToken = default)
```

AST · строки 138–141

```
140 Возвращает Task.FromResult(_tokenClients[providerIdentifier].GetStatus())
```

<a id="sym-15064"></a>

## CreateTokenClient

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 146 · method

```
CreateTokenClient(string key, ProviderInfo providerInfo, TimeSpan loginTimeout)
```

Явное объявление · строки 146–146

```
146 Объявляет член интерфейса IOidcTokenClientFactory. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-15065"></a>

## OidcTokenClientFactory

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 149 · method

```
OidcTokenClientFactory(IServiceProvider provider)
```

Границы Ctags · строки 149–155

```
151 Вложенное определение — public OidcTokenClient CreateTokenClient(string key, ProviderInfo providerInfo, TimeSpan loginTimeout)
```

<a id="sym-15066"></a>

## OidcHttpRequest

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 180 · method

```
OidcHttpRequest(HttpListenerContext context)
```

Границы Ctags · строки 180–189

```
182 Объявляет — HttpListenerRequest request = context.Request;
183 Записывает в HasBody значение request.HasEntityBody
184 Записывает в HttpMethod значение request.HttpMethod
185 Записывает в RawUrl значение request.RawUrl
186 Записывает в ContentType значение request.ContentType
187 Записывает в Body значение request.InputStream
188 Записывает в BodyEncoding значение request.ContentEncoding
```

<a id="sym-15067"></a>

## OidcHttpRequest

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 192 · method

```
OidcHttpRequest(string rawUrl, string contentType, string httpMethod, Stream body, bool hasBody, Encoding bodyEncoding)
```

Границы Ctags · строки 192–201

```
195 Записывает в RawUrl значение rawUrl
196 Записывает в ContentType значение contentType
197 Записывает в HttpMethod значение httpMethod
198 Записывает в Body значение body
199 Записывает в HasBody значение hasBody
200 Записывает в BodyEncoding значение bodyEncoding
```

<a id="sym-15068"></a>

## Close

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 235 · method

```
Close()
```

AST · строки 235–238

```
237 Вызывает Dispose()
```

<a id="sym-15069"></a>

## OidcHttpResponse

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 245 · method

```
OidcHttpResponse(HttpListenerContext context)
```

Комментарий исходника

```
<summary>
Implementation of a response writer for http listener
</summary>
<param name="context"></param>
```

<a id="sym-15070"></a>

## NullOidcHttpResponse

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 270 · method

```
NullOidcHttpResponse(Stream outputStream)
```

Комментарий исходника

```
a response writer that does not actually use the response in any way, just buffering it internally
```

<a id="sym-15071"></a>

## Start

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 307 · method

```
Start()
```

AST · строки 307–310

```
309 Вызывает _http.Start()
```

<a id="sym-15072"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 316 · method

```
Dispose(bool disposing)
```

AST · строки 316–322

```
318 Если disposing
320   Вызывает ((IDisposable)_http).Dispose()
```

<a id="sym-15073"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 325 · method

```
Dispose()
```

AST · строки 325–329

```
327 Вызывает Dispose(true)
328 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-15074"></a>

## Stop

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 332 · method

```
Stop()
```

AST · строки 332–336

```
335 Вызывает _http.Stop()
```

<a id="sym-15075"></a>

## AddPrefixes

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 338 · method

```
AddPrefixes(string prefix)
```

AST · строки 338–341

```
340 Вызывает _http.Prefixes.Add(prefix)
```

<a id="sym-15076"></a>

## ProcessNextRequestAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 343 · method

```
ProcessNextRequestAsync()
```

AST · строки 343–347

```
345 Объявляет — HttpListenerContext context = await _http.GetContextAsync();
346 Возвращает (new OidcHttpRequest(context), new OidcHttpResponse(context))
```

<a id="sym-15077"></a>

## OidcTokenClient

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 377 · method

```
OidcTokenClient(string name, ProviderInfo providerInfo, TimeSpan loginTimeout, ITokenStore tokenStore, ILogger<OidcTokenClient>? logger = null)
```

Границы Ctags · строки 377–408

```
379 Записывает в _name значение name
380 Записывает в _providerInfo значение providerInfo
381 Записывает в _loginTimeout значение loginTimeout
382 Записывает в _tokenStore значение tokenStore
383 Записывает в _logger значение logger
385 Записывает в _authorityUri значение providerInfo.ServerUri
386 Записывает в _clientId значение providerInfo.ClientId
388 Объявляет — List<Uri> possibleRedirectUris = [];
389 Если providerInfo.RedirectUri != null
391   Вызывает possibleRedirectUris.Add(providerInfo.RedirectUri)
393 Если providerInfo.PossibleRedirectUri != null
395   Вызывает possibleRedirectUris.AddRange(providerInfo.PossibleRedirectUri)
397 Записывает в _redirectUris значение possibleRedirectUris
399 Записывает в _scopes значение providerInfo.Scopes
400 Записывает в _useDiscoveryDocument значение providerInfo.UseDiscoveryDocument
402 Записывает в _genericErrorInformation значение providerInfo.GenericErrorInformation
403 Если _logger?.IsEnabled(LogLevel.Debug) == true
405   Вызывает _tokenStore.TryGetRefreshToken(name, out string? existingToken)
406   Вызывает _logger.LogDebug("OidcTokenClient created for provider '{Name}'. Refresh token from store: {HasToken}", name, !String.IsNullOrEmpty(existingToken))
```

<a id="sym-15078"></a>

## BuildClientOptionsAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 410 · method

```
BuildClientOptionsAsync(Uri redirectUri, CancellationToken cancellationToken)
```

AST · строки 410–443

```
412 Объявляет — OidcClientOptions options = new() { Authority = _authorityUri.ToString(), Policy = new Policy { Discovery = new DiscoveryPolicy { Authority = _authorityUri.ToString() } }, ClientId = _clientId, Scope = _scopes, FilterClaims = false, RedirectUri = redirectUri.ToString(), LoadProfile = _providerInfo.LoadClaimsFromUserProfile, };
426 Если _useDiscoveryDocument
428   Объявляет — DiscoveryDocumentResponse discoveryDocument = await GetDiscoveryDocumentAsync(cancellationToken);
429   Записывает в options.ProviderInformation значение new ProviderInformation { IssuerName = discoveryDocument.Issuer, KeySet = discoveryDocument.KeySet, AuthorizeEndpoint = discoveryDocument.AuthorizeEndpoint, TokenEndpoint = discoveryDocument.TokenEndpoint, EndSessionEndpoint = discoveryDocument.EndSessionEndpoint, UserInfoEndpoint = discoveryDocument.UserInfoEndpoint, TokenEndPointAuthenticationMethods = discoveryDocument.TokenEndpointAuthenticationMethodsSupported }
442 Возвращает options
```

<a id="sym-15079"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 445 · method

```
LoginAsync(CancellationToken cancellationToken)
```

AST · строки 445–466

```
447 Вызывает _logger?.LogInformation("Starting interactive login for provider '{Name}'.", _name)
448 Объявляет — IOidcTokenInfo tokenInfo = await DoLoginAsync(cancellationToken);
450 Если String.IsNullOrEmpty(tokenInfo.RefreshToken)
452   Выбрасывает исключение — throw new Exception("No refresh token was provided in response.");
455 Записывает в _accessToken значение tokenInfo.AccessToken
456 Записывает в _tokenExpiry значение tokenInfo.TokenExpiry
458 Вызывает _logger?.LogDebug("Saving refresh token to store after interactive login for provider '{Name}'.", _name)
460 Объявляет — using CancellationTokenSource loginPersistCts = new(TimeSpan.FromSeconds(LockAcquireTimeoutSeconds));
461 Объявляет — using IDisposable _ = await AcquireRefreshLockAsync(loginPersistCts.Token);
462 Вызывает _tokenStore.AddRefreshToken(_name, tokenInfo.RefreshToken)
464 Вызывает _logger?.LogInformation("Interactive login completed for provider '{Name}'. Token expiry: {Expiry}", _name, tokenInfo.TokenExpiry)
465 Возвращает tokenInfo
```

<a id="sym-15080"></a>

## DoLoginAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 468 · method

```
DoLoginAsync(CancellationToken cancellationToken)
```

AST · строки 468–550

```
471 Объявляет — LoginResult? loginResult = null;
472 Перебор — foreach (Uri uri in _redirectUris)
474   Защищённый блок — try
476     Операция — #pragma warning disable CA2000 // Dispose objects before losing scope <-- FALSE POSITIVE?
477     Объявляет — using OidcHttpServer http = CreateHttpServer();
478     Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
481     Объявляет — string prefix = $"{uri.Scheme}{Uri.SchemeDelimiter}{uri.Authority}/";
482     Вызывает http.AddPrefixes(prefix)
483     Вызывает http.Start()
485     Объявляет — OidcClientOptions options = await BuildClientOptionsAsync(uri, cancellationToken);
486     Объявляет — OidcClient oidcClient = DoCreateOidcClient(options);
488     Объявляет — AuthorizeState loginState = await oidcClient!.PrepareLoginAsync(cancellationToken: cancellationToken);
491     Операция — #pragma warning disable CA2000 // Dispose objects before losing scope <-- FALSE POSITIVE?
492     Область использования — using (Process? process = OpenBrowser(loginState.StartUrl))
494       Область использования — using (IDisposable _ = cancellationToken.Register(() => http.Stop()))
496         Объявляет — CancellationTokenSource tokenSource = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
498         Защищённый блок — try
500           Объявляет — Task<LoginResult> processHttpTask = ProcessHttpRequestAsync(http, loginState, oidcClient, tokenSource.Token);
501           Объявляет — Task finishedTask = await Task.WhenAny(Task.Delay(_loginTimeout, cancellationToken), processHttpTask);
502           Если finishedTask == processHttpTask
504             Записывает в loginResult значение await processHttpTask
507           Иначе
509             Записывает в loginResult значение new LoginResult($"Login timed out after: {_loginTimeout.TotalMinutes} minutes")
510             Операция — await tokenSource.CancelAsync()
514           Обработчик исключения — catch when (cancellationToken.IsCancellationRequested)
516             Записывает в loginResult значение new LoginResult("Operation cancelled")
520         Операция — await Task.Delay(2000, cancellationToken)
522         Вызывает http.Stop()
525     Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
527     Выходит из ближайшего цикла или switch — break;
529     Обработчик исключения — catch (HttpListenerException)
531       Переходит к следующей итерации — continue;
535 Если loginResult == null
537   Выбрасывает исключение — throw new HttpServerException("Unable to login as none of the possible redirect uris were successful. Uris used: " + String.Join(' ', _redirectUris));
539 Если loginResult.IsError
541   Выбрасывает исключение — throw new LoginFailedException("Failed to login due to error: " + loginResult.Error, loginResult.ErrorDescription);
544 Возвращает new OidcTokenInfo { RefreshToken = loginResult.RefreshToken, AccessToken = loginResult.AccessToken, TokenExpiry = loginResult.AccessTokenExpiration }
```

<a id="sym-15081"></a>

## CreateHttpServer

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 552 · method

```
CreateHttpServer()
```

AST · строки 552–555

```
554 Возвращает new OidcHttpServer()
```

<a id="sym-15082"></a>

## DoCreateOidcClient

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 557 · method

```
DoCreateOidcClient(OidcClientOptions options)
```

AST · строки 557–560

```
559 Возвращает new OidcClient(options)
```

<a id="sym-15083"></a>

## ProcessHttpRequestAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 562 · method

```
ProcessHttpRequestAsync(OidcHttpServer http, AuthorizeState loginState, OidcClient oidcClient, CancellationToken cancellationToken)
```

AST · строки 562–641

```
564 Объявляет — const int MaxAttempts = 5;
565 Цикл — for (int i = 0; i < MaxAttempts; i++)
567   Если cancellationToken.IsCancellationRequested
569     Возвращает new LoginResult("Login cancelled")
572   Записывает в (OidcHttpRequest request, IOidcHttpResponse response) значение await http.ProcessNextRequestAsync()
574   Если cancellationToken.IsCancellationRequested
576     Возвращает new LoginResult("Login cancelled")
579   Объявляет — LoginResult loginResult;
580   Объявляет — string? responseData;
581   Выбор ветви — switch (request.HttpMethod)
582     Операция — { case "GET": responseData = request.RawUrl; // parse the returned url for the tokens needed to complete the login loginResult = await oidcClient!.ProcessResponseAsync(responseData, loginState, cancellationToken: cancellationToken); break; case "POST": { if (request.ContentType != null && !request.ContentType.Equals("application/x-www-form-urlencoded", StringComparison.OrdinalIgnoreCase)) { // we do not support url encoded return types response.StatusCode = 415; throw new Exception("URL encoded responses not support"); } // attempt to parse the body // if there is no body we can not handle the post if (!request.HasBody) { response.StatusCode = 415; throw new Exception("Empty body not supported"); } await using Stream body = request.Body; using StreamReader reader = new(body, request.BodyEncoding); responseData = await reader.ReadToEndAsync(cancellationToken); loginResult = await oidcClient!.ProcessResponseAsync(responseData, loginState, cancellationToken: cancellationToken); break; } case "OPTIONS": response.StatusCode = 200; response.Close(); continue; default: // if we receive any other http method something is very odd. Tell them to use a different method. response.StatusCode = 415; throw new Exception("Unsupported method used: " + request.HttpMethod); }
624   Если cancellationToken.IsCancellationRequested
626     Возвращает new LoginResult("Login cancelled")
630   Объявляет — string httpPage = loginResult.IsError ? GetFailurePage(loginResult, _genericErrorInformation) : GetSuccessPage();
631   Объявляет — byte[] buffer = Encoding.UTF8.GetBytes(httpPage);
632   Записывает в response.ContentLength64 значение buffer.Length
633   Объявляет — Stream responseOutput = response.OutputStream;
634   Операция — await responseOutput.WriteAsync(buffer, 0, buffer.Length, cancellationToken)
635   Вызывает responseOutput.Close()
637   Возвращает loginResult
640 Выбрасывает исключение — throw new Exception("Failed to process login after multiple attempts");
```

<a id="sym-15084"></a>

## GetSuccessPage

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 643 · method

```
GetSuccessPage()
```

AST · строки 643–651

```
645 Объявляет — string httpPageSuccess = String.Format("<html><head></head><body style=\"background-color: black; color: white; \"><div style=\"text-align: center; \"><img style=\"object-fit:contain; width: 40 %; height: 30 %; opacity: 0.5; margin-top: 64px;\" alt=\"Unreal Engine Logo\" src=\"{0}\" /></div><br /><br /><h1 style=\"margin:1%; text-align: center;font-family: sans-serif;font-style: normal;font-weight: 400;font-size: 25.236px;line-height: 36px;color: #FFFFFF;\"><img style=\"object-fit:contain; vertical-align:middle;\" alt=\"\" src=\"{1}\" />You have been successfully logged in.<h1></body><p style=\"text-align: center; font-family: sans-serif;font-style: normal;font-weight: 400;font-size: 16px;line-height: 30px;letter-spacing: 0.371118px;color: #FFFFFF;opacity: 0.5; \">You may safely close this page to continue.</p><script>setTimeout(function() {{window.close()}}, 1000);</script></html>" , "data:image/png; base64,iVBORw0KGgoAAAANSUhEUgAAAqUAAAIhCAMAAABAJzPOAAAAM1BMVEUAAAD///////////////////////////////////////////////////////////////+3leKCAAAAEHRSTlMAQMCAEPCgYNAw4CCQcFCwJwL4owAAHPRJREFUeNrs3dl62jAQBeDRvlnL+z9t268UbIxpAsjRcv77AI4PkmZkGwIAAAAAAAAAAAAA+KjAdgigAY4ZsXBuyxHFuRYCgYWfEJjQXJVv4FkYhBVOwqLm5VU+CyYJoJ5gFlve53PEqAo1uJhV+SAukFT4JGm0LxXw6AjgA1y05X8853wRdzjnX/hLnQjgLW7x5ZjlQiTm6BnJWBT5WT9AaYOCCipElC+RBfoWZgQ/fL2MERVeEKI/6NOLFOhVkol88Loa1RR8j+GPF5HG0ftkWh6/vAgE8DVhUQ8T+tEMpcVi5odXJX5Wy0garco9H1FKwXNyvxpVuWYJzpb9G2pM/HAsCLVLTKIDNVsJGZUUPBb0LixnNTLdbiXMkVPYC/pnF4gp3+fUEMCzjCrt6GwheoyncEjqRurslJFTeEje1Uw80dmOe7Uc9T78Zrax+PE2kBS+rGn0T6fHbIOtSrPJqRIEMwt5G4dmhq1tTj2WpxMTqs2M7nOamxjj4XzMNrUefZ5TFQnmI5fmx6pt88HiHqnpMN9DW3L7VUIVNZfN2fctb0UGjuF0UpuBtK2iaS95DKczEn3t7cjOPi98QLDlSrU82d843t1Hho9tiObGJ/ubqLBlOo/11U+qpzvhAkcRNYtgexxI/4oKs/4UkupzIN1/xRaCQYneS+XVAdjOZgL4Gpn7bzuuGr0Ki9MBreZL1eqG6P/JjMXpwJy6zfZdT5ax/xkBDhg1zLllt0PRBAMxPdf296QdZFqADT1YQ1yj1B+PHm7siYN97UDqAddxSaEjNZLVKm6kW4ccYjoQaQftL0qLmI5i4HM58KFNZuwzqUc+uHlIO3YpjJgOQNrR24qIaffGDyli2j89fkiJFsS0a1OEdHVltBr6MAc1SUgnOtABmXnOHWLaq4lCSqTHu05hCtddbtXlXXiI6QyCmqzwzeVirGsVhibtZCFdtYb7vfFwNhOOLPN9MXsn5gspkVMTlYsDSHOWEq5cZILmOTXp2TIj3pIwKGmnnfkWVFC90OdWESxq3szz7zJ29PtgykWi2oLRf8Zt3k5RfZ1HOEHDnDrnMTsyad/g83ycGuQpQ0OT9ozKKcTc6o0qBkvT9v2rH7ykWmRs+qHn1/9Ac58MLli5cFRJyq3/4qKdslncEanqNgyD8OWPpre2rhfa9P9swTHlqhUu06W0H1Iig3ZUy1LN08N46SOkRHnSvbcuyIpTHePl50IaksiRvk56zPnN0quyoV5GT94rdzH7b78bw5zfKlarBRNy2dNUn4tZvTZuL6jz2yR9nXa2FOUBK6mypP3td39a+WfAm0SdXz5MquzUv+UvabV6M/fGxELQkFBlKRZ4eShSRW65RfTla7uWhvcd5sVrlLVRlYc4VSONLeX9kJJUM93o3YlUIT+BlwOBKgmLKm+F9CahafqLvXtdchOGoQAs38EGovd/2nZIOr0kgRALo8L5/u/uDDkrLBkTdbJ85UiB3xhoHyXyE0PfsmiglHHiqzB/4yf7TiFL5GepfqXeEajgg3RH22fmilIqlFFOVMFp38m9mEG6dUqB3yskzjt+JVZOkPGkqSJFunWKvOBG4lLYZZSQMI1SJMoWOd/xkomE9R3zPvtbFtv5ahTZTes+85JAsvzAT6ROahsUUzWs6BSqD8wNb/gmL9VsFNOzkC0YiVeMJGnYd5JQ+E7Nay0uS7ReJF5j9liRPutkl+wopsfqJUtp4lVEu7b2wq8PKliZqhAFS2niVZmk+MjvjRovD2goFonXWRJSOn7Pqrw+oKBWJG6YUhP4vVBUXiD4kpcrFYkbpjTxEkdyCnbzD+fEKkUfGqZ04CWZJEWcLTla4NnQKqRsZYKzyJCkHofzD5b4rkjv3VfMMav/1o1kWbx491id1A6+5U/tHlIuJMvwHU5AHcNIvQdy4I+VvUMaSVrGKySOFIXuZYk/N+0W0t1KXsIw6kCe71KbzmlLo1aMGd1oTL85pJHE+YBh1HFGnoU2ndND3vhAXheT3/KnCsmLOKd3nE5mDDXwJmb7GdRb+jikkXZQ+E7ZN1VcQi9TfSbexn4T/jzntNvwP6Dx/xm+roG2etG20bhtQfKQDcWKcaxM/0TQmkxPcOPNEj2UTVtM3YZfLcwH7D8dYxKZr0z8hVjmjLpAyyxv5WkfESPTj+i88D7zVzprO2aWXk1E2onByPQYIjexgaush2ObifaSMTI9wiTxQFrPdWhN5E1oNwPeE3mEKDFcsVxHbIKwe4Z6viNoKQgMqieuRKtcxYxLVEaX/wmFN/zMlYTHsYX2M6DLb28QuOGPXItEi2mgHfUY7H9G2Q3MhxYpLSqWpT9lvMB8nb7K4LiabIfm6AVd7SZ8cbOOx5ZSll1XGNrThMf3WrP1Q2rHbVJaVDRPP+H4U2sC296hUUopHD/Tn92w/dSWqb97JW6VUltxCkDZKgm2cPWdQGYBoksLS/vq8ZKTtmx1u2H4cimlgIVpU/ULuZu+lA60s4iFaUumuvgU1pdSRztLWJi25Ko/VnfFlPaYmLZ0q94ezVdMKQV8FcR7+q624Uum9Iat/HZK9Z0r8t9yHI0xYwznTqnDO/bbmXgWpfadcqJfUj5zSg2OlbTjap9snxbSMZw4pR5z/RWaZvqRfwuG/pbOm1LKaJ+aCbUz/bz4JXXpvClF+9SMr22e+sWQEt1Om1K0T4tU9QBu5cFjH86aUoPdp1bG2g/Vrh0tHs6a0oKvK2llqNx58qvH4cpZU0p4d0Qrlmd99Rwqe3ojnzWlFk1+I7myHrj103C3s6Y0oslvpHY0bdef53RnTanDI6Zt9LUdAN8Ff8GUThhFtWF4NtROSxNdMKUYRS1RNIhKPLN0xZR6jKLacDybKgdZ5pIpJTxvskBRm2of1eSaKe0wMG3C8qzUPatSLppSi5S+ou06+0f7oC+lkd7CU1H/m8Czui63KEyppQYcUtpE5Uea7hv4F08pXq//D2UpdfyTuWxKR4z139Oz9TTMP3zZlBqkdImWrSfLzAkpJfiDustsmTNdPqXYIv2HspQG5vHCKcXT+q8pSykz+wunlJDSRUqOQTJHQkqR0pfUjKWZDVKKlP5LV0oNZ0JKkdJ/aUvpiJQipU+0pbQgpUjpE2UptYSUIqVPlKU0IaVI6TNdKe09UoqUPtOVUiKkFCl9ASlFSq8GKUVK9UNKkVL9Xh+JQEqRUk3eHIlASpFSRQxSipT+YO9esNyEYSiACix/sPlo/6vtOXDaSUNmQmsBgry7hORhW7LB5iGlVTqk9DWk1FBK8d7Tty734g5SCva/bYiUgv3l/31T6mQ2EOzq9c15SKmhTRH45ooSpBQptaRFSjUuy4JHl/ydT0mp0GuXe8bhmzkLKd3II6U/utLFWvdNKbaefnSpi7Vum1J8JuqdC20+3Taljcx6grWrbT7dNqX4FPRRZObpL0ipnTPk8N3FWp+UUh7of7Vo6v/sSlcWmU4pJ2f5CYfvWlGflFJO0uAaUvPiiwrgc1LKSQQn9e1r1j/156SUk8hk+QGH74v8T0kpJxEZLC+W4O8SgOnLh6R0DqkUlPgX8KLI/4yULiHNOGtyBetrSj4jpZwqtzeLzBLB/hqZTfTHR6S0S7Una0dcnHccXpdPH5DSzlc3O3u8mnegJPJURdw/pZ2XxWD7NQf4LawaKrdPaZRZ3bMpKJ4OFFfrq7un1Mlvk+ntEPjSrVZo904pB/ljtNwbgUf+efK7dUqX4r7+yWxxuPRQ0/PC9M4pHb3MqgdCWTDBIYbnhel9U8pBHviKiDXo6b91qYWpakon2YhprcmyqH8ue7yZd7D81Pmzm1JuZavmzUBauRJPOGpysFDR4VZMKdM7XZbN0lMG2XkRtaG0oFt6tFixxlJMqduygN7OD/SlOC/PSv1PNhEchSvqVcWUeq6a7dfyUJaIxknWAlWYsIl/uFTRi1JJ6YaRafTyH3zbtvJaUXiuC8FhhlVKjk7pu6GptKKspwoj+lDHK7tO+U42i/QSOy/KPFOFgD7UCfKeU76TypjGLOoGquFxau8E/Z5TvqubiGMWfZlqjPhexBm6iilfN6WSIz0ovZc9NFRjwoS/2VWmfCf/JvdLhrjpk+xjohosmPBP0e94preV/9A+BdRQ6UQRE/45yo4NwCTWRKrSYsI/Sdrt6HkRa1q7TzT8aNhtFnNijGeq0qOlfxaWxUjKihdjRqqTsYd/mmmflimbW5UGqjPiXZLzjEqrrWEaOvojmhtJE1OdFl/eOVFWqp9aEd/2rmmaIWSxxnfVxSBO6Z/IKX0wiu1F80GkSgHN0jMVrf+xMzfLf+mpEnvUTqcKWh2WKFa1Wh07j9rpJI0smvu1SDUqp0VG7XSypLaZH8QiX6hWxL7T2aIsujvu3c/lfbWML+2dLsss3LGZL9JYWhRBbWkg5Y4xjVSvxRb++dh/DaZ3a5tGlfoSF5EZ4B4G03u1TSMpaNHRt0BzMKXO0GgaCUPpfThZdBc4D+UPDillDKU2sJdZa//YXuB0VAtqETGUWuFk0ViPaSDq/NaQYii9F/aPzRa7u1Bhc4GWCqkYMJTa4WQRTb/2FGg2ylsT23x8QaPPmZl0RC/qwubjVz0p6bHtZEl8/DSzzY5U2DpU+0hKimAH35Skfe6HJ1EVti58U0daWnx1x5ZGf9gYRFHYerdOz6RlFJwrNWbSfze/S6IlbOx2+ZHUcMYRfWuKLDKTGu71QropphOTnl5wN645TrdAXjRZP6SLzqsOpGudoKFvD+c9agV2KiHdEtPApCmhC2VRI7u0sEurHtJX3f3caE8tuIPMpGmnhdiYlUO67u77gXR1gtLJJvZ79QedVw7pwq3aT2qS4EMRRg0Kr7ArX94UNhxrCYW0Oew62dU+1PkmchroZ9Mqo7rzPV7BN6j4HQtbdlk7pMSukD7OmO8tG/YtGmKqCOlxAuZ729qd/6AuePMhjZjvjWO/92THsbUd0s7jgL51o+y/51KGZDeknNDPt68/pJ9dhslmSCnIIqOfbxino2qHsU/2QhoF+/dX0Hk57DZDblzrLYW0E5zX+8XOnSC5DQJRGDarAG3v/qdNUklsVeyZeMaLBPzfAabGpWfR3WDqMOi97cNoXLThECH1gSFULaL2+MFPNoNzk/1pOu3EJ4rSeqROJ4ZR/B6vHued0tTVO2USk9KaGHVYnw27l8Xgif2HkbhvpzLxcp1NH3Kgc6qP7atIO4c00DlVxKeeYuoDe05V8qGfmPb1lWxKPsd0ObXNJzZGq5XVR63mU38TjYYMXcSUkFauh5j61OMWRlMGtd5W+KQut4Ob0npMCWkTXNMxzYWQNmGSmr1EIQdC2ohh/zP0L2IIaTs2MW3qYQ4ipA1p83E6/WUb+lQdu8S0NDM4jc0WMt1agv4IbWzq+0RI25NDU61+DuKASYNyaaiHGtT0FLhjmzUyVV6cRjVWv+DMbx5uzW+gMTXYC+LM6WyqdtVfQpNzNZwNofZV308HuI4KL7XtoUKNvX5OampWgZv8qoq3bJzUwblunE5OtXbIo635G4YvMUFna0UPew5ilN8Pb1XfTCpv/2muhujBrAtbwyWn3onVvjs56cId/qmborpnE3h47qhy7C5qXKXa57z4HlPqWPa9C6Jt6pafJB3+oNRQeJH2zSRdhCOWp6aIirR7LujAUyljVUdVgtcarTbKkXJqrOrp8PBaSzlkTo2VqpqW4bVc0EY5QiD+yejKYg8ftRXczqEYirYsG6K4Lk+luF8wvCs6ZA2C/RkrbaXBn3Zgosgo7s9piPn0Xn4uko4+w8WernOqNL8xJcsq6XB9HI7nKqda37Py5xjEWo87jVFvD2qeiv6RyCg+M7pwHdR5PL3IEoOkw4wYUI0h6Uqanh+dPK/65VjjWtQix6Br1j0vqeMQi65Zlnrczw9Wt1i3+NODzLwG3VB4jeKrxrnoprK65Xt58maOSTcFqlE82n5fs9Et5v6/ZNxkgz4QIifz8IDskj5j7eRmY8wH2TSDc/Z3PIkoXmicV90l2Iuiu6SJHzPhWcyU9GwlDrRLeC6/TJaEogJmXoseE6xbOEiCF/NmjlbfkVa38ArF+3gzu9UG3SXZyRn6JOxlNMY5t1prk7aK/WlybjGM6wEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAf7NFBCsMwEANAe1NSTB3w/1/bcyCUddnjzAMkkAAAAAAAAAAAAAAAAACAf8x4Vhg12l0kzLZjJJtHVDiP4+j9lRuk3mybPvHLVf90vVjPCqN6u1sZ77ahJ5v7qhTnNRKDVIu26ctO3a04EMJgGK6j8bd2vvu/2t0934x2QiGheU8FkfiQjKtofOCnv0UpNfVK/6L80q504LrsSm8rRU0WlAKgmFQrzVg0XOltpchGlAJUFCsN6wtd6X2lmFaUAmdSq/TAsuBK7ytFM6MUNSlVGnZudKUCpT2ZUYqadCqt2OjlSu8rxWlHKbJKpQU7dVcqUIppRymCRqUdWxVXKlCKYEdpV6h0Yq+eXKlAKSUzShHUKU2EzaIrFSjFYUdpVqc0YjdKrlSgFNGMUtKmNBG2i65UohQvK0rRlCnNeKPhSiVKaVhROnUpHXin7EolSlGtKH3qUprxVs2VSpTiaUTpoUppw/+d3L2uVKQU5cNKc1hWYoznQbiq7w5EVJN9R+ef5UpFSql9Vml87NZmB59gtsL2Z1LYk8OVrpV28NWkROlv04ZSdpXy7yqudKk0ZvBlPUovmDY9SgsrkR9Dd6VrpamCr+hR+qhgCnqUdhbi1TJ1pUulj0Fgo6ZH6dSvlF2ll3Og5Ep/2LeXJDthIIiipT9IfHL/q3V45klCyUZW2aG7AqJ1XvbrBl6VygVejWaUOvNK2b3R+nJlYSl9VyoBvNuM0mheaXj5lb7TMV1K35WKB++0olSsK6VT+npf6lhKFUpjAm9fSnUdr38dNZDaUvquVHbwUlxKFVGCVXGTPy+lCqVygueXUppCYFFIhltKFUolgxeW0j+YUhVlv5RqlMYNPGda6finTdofnENRWYZbShVKZU+gpfYfKFXXf6Xq+598TLelVKNUCnibAaWRfYRMKPXKN3MaSGUp1SiVA7xjvlL66JsFpRe/OOWY1qVUpVQ28K7pSk/2AbKgtKoFNZDOpVSlND5/NTX6TFQxoLTwKVWPaYpLqUapOPC2OFdpAanNVxprB6AGUlhKVUrlBC/PVMqRVpmvNPAp7RrTpVR3ADd4ZZ7Si9M75yuNqctPAykvpboDiBW0tI97h5QXQvbgpThfad+U8jFFW0p1B7An0LZo7338INOVNpBc7/bmpVR5AAW825zSGucr7b83H6jrpVR5ABm805jStMt0pYopVY+pX0q1B7CBt9tSWmS+0lshTj+mS6nyAFoCrUZDStMu85U6BTj9mNZ/QWm0oPSRlbej9I5iQKnXTKl+TMs/oNSZUCoBvGBE6e1EDChVTql+TJdS9QF48JwBpf5s/eP2+xWhVd2U6ocgLKX8h9Lxz/04XekWrn6lMqIC0h2eO/iP939UWkcolR08P13pz+rhDCit+LxgXmmR7jBEqRTwDgtKAdQyW2nA96VmXWkwo1QyeJcNpYCPU5XGhAFl60qz9OZGKY0baKkZUYot9im1P6UAmnGlVXo7RymVlkDbrCiFn6i0JQzpNq4UTTq7hymVC7xsRSmueUozBuWMKw3SV8M4pXKAV6wo9dOUNozKG1eaopB6ITW1Up4HLe1GlKJ1KP03phS4TCjluLL0tIMmHyiNj49E/6nS6l/aoKlMUuowrmpCaQDt7EGaxiqVHbz8N957iu4KHo/lSUo9BlYsKD3Bu5soO5+mrldp/4X6j5XyLg+eVyv9Z6YUqNGAUoen8qXZ0VDxkP9GqdzgDVDKuhJYaY7SDUMLBpRGvORDcTvz6Uq4E547PlIaNxNKn77caO/r/WGN3EEeUxr3QpfedoKy5H+tQlvpVcp5mFAqF/qVDjzWCt4/8XKsRumNwe1fKZViQyk/pDZB6YnhtflKT4wtyWdK5bChtIDk/r7SmDC8PF9pw9jyh0plM6E0GlIaQKq+tw2sNl2peAzNfak0JgtKpZpRGhPGP8YOP1/phZFV+VKpOBNKvRmlmcPqr4Dlpiv9wd6d7TYSQlEUvcxQ4/3/r+10px9MYjBUgQzyWY8ZkdlCiHIIee7Ita2U1AiV2lEqXXNf03IxfX+lgvvx1LhSOgeoVI1SaW4pbbqYHm+vlDbuJjSvVC+olP4LuS9pupgu769Ue+7EUfNKKRhU+uoXSKLGi6l7e6XdMt2oQ6XkUOmrrZro8Hbjt1faKdOdulRKFpX2WErz4av3V9pjb2oO6lQpeVRacHDUejEdoFISnpuymrpVuhpUmj836rCYbiNUSuR8w0ZXSmqQyoFKeyyl+UGvQ1RKFLaFG/C7powWqaiPr1SbzFLaZTG1g1T6JSjJdyzWrZTXJBX56ZWqdrNeOuowTKV/Baek51pGWiU0RfpVqpfPrjS7lHZaTOVQlX7TQjilNvmX4ae8/HIqpQ4RCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA+mPimCT4d15K5e0eWdFIFl5xooZSUMvmPL61ygX5z6lH+7hBTPUAt6uBejy9jV8rn5UoPu3CJ0+nshUv5SlnWDlDUv0AweKW8X6pUK8PFzKavV8oKlc6ndaUsLlR6GK5iwvVK+UCl02leqdHVlTquZcL1Ss2KSmfTvFKWtZU6rrdcr5Q9Kp1N+0p5q6t0NXyBu14pW1Q6mQ6V8lFVqeUr/I1K2aHSufSo1KwVlWq+Zr1RqQmodCo9KmVfUanja8SNStlrVDoTfrSo11xBpWzLKz2fNCQ3Fdnkwj+pO5WyRaUzufwCK85xxZUajp0HPaOdaVkp79cqFQQlxqxUccyEwgg0xw5KWT0/snWV7vxDQKXzaFSpUBzz+koEvFFaHLSsq1TsHFs0Kp1Gq0rp5Jgti8DF6VCOvFMpWY6dqHQazSrVC8f2oghU/PGOlWrPMYVKZ9GsUgqGY6G+0oNynHrgSirND1Cg0km0q5RcYueXr/RyBNWV0sExo1HpHLiOzOVlOSYLIjj5ke5aKW0c89WVWvWCIyAauVLK7fzKDjv7VkqSY1tBpTjTf7+mla6GY+JOpYqzxIVKteHYgUpn0LRSEhwzeqxKKXDMrKh0Aq0qTZTlB6uUdo55jUrH17DS5zu/wSolyzGLSsfXulK9cOwYrFLtOeZQ6fAaVpra+Y1V6a/DfRNQ6eiaV0qOY16PVemTAaLSwfEjI1/ZMpUmd36DVUobx05UOriGT0jzO784gkTSa8dKH3iO7cWV7rglqsj4ldL6bOdX/xx/FT+1qlQbjgU8xx9aj0rp4JjXhZU6ympQaerpAyodWZdKSXHsLKzUdq80cbgvUenI+lRKkmN7KoKDI4EyQrtK6eSYQqUD61SpXjgWiiJgrynNxjneqlR7jglUOq7GlaYP9wv/hvRcKWXjBpWmD/dR6biqb41QoqhSchxLREAL/3Aq8btUcWwLR5b6SvMDrDiJylsJGuNqqqxSsmWVWk6Q//nEp+9WSlthpbUUwTSVal80kQdfo25XSh6VTqJfpbSaook0fEm4X6k2qHQOHSulo2giVc/7S/MDFKh0Dj0rpa1kIvXCF4gWldKOSqfQtVKSJRMZDFez1KRSOlHpDPpWqk3qZ9zL1FKjSvWCSifQt1IKRRO5ytohtKqUgkGl4+tcKe1lEylOLmW2ldpVSg6Vjq93pWQLJ1I76/kluR0UuV0pWVQ6PFFtffYeZU0puuYhYhC7Uqf8Z+Fvi/xHqV2ExDc9SvxiXfcSrKnx4wkpAAAAAAAAAMCf9uCABAAAAEDQ/9ftCFQAAICjAKAG6mKYnP9DAAAAAElFTkSuQmCC" , "data:image/png; base64,iVBORw0KGgoAAAANSUhEUgAAADEAAAAwCAYAAAC4wJK5AAAACXBIWXMAAAsTAAALEwEAmpwYAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAV7SURBVHgB7VlNcts2FH6AJGfqdKbaplUd+gR1ThB5l8SdqXICOyewfALbJ7BzAts3UGdSuzurJ7BzgsCuO96yi6iNKOHlARRJgCREipKcLPKtSIIA3gfg/QLgG74OMFgwvA8dD2qfNoCzJo3+NG5AuAHkAkb1a7He82GBmJsECd2ER6NtQNlG5G2StlncC68ZsGtAdiZ+fteHOVGZhHdPKz4OdhHYTjnBnRAkxIFo/XEGFTEzCb3y9dEBMtx1/OJrwRgTgGgeGw8BFNkNR7/KZGYi4f39axs5ntD59lJNPpE65hz74snFX1PH+NBuwsrqcwnQYah2MSPQKQSNQ9IbASVRmgQRUKu/b3+ls13DbpHgzjHvX3gg+TbpUjd1JAULGptliZQikUPARy4Pbn+8eAsLgCIjJd9P7YzPADdF6/y6qH8hiSwBpFWStEp/ClgwvLutLunNkfGpFBE226B0fIIBEegv1M7bc3Y2EEaXxvEqPFrcORiZ0IcmoCBaPfIh9U1a32geDxvBybQ+ThIog0vjTR2h18smECEkIveMT23v7mXX9X/ucfLuXu2QE4vZs2C8vgwdKMLa3dYRCRgJ77Pg43reQubuBDK2nzzjwZcgoMDJXwBDMXltypXVXAebIaF2IXFmKPhQVg4HyoCs3/HTuy0kI3KUblOBIkM4jN7JBHe1s0whQ8LeBThd5i5MzLdeXUyOjQUyr6fmbsCj77bT/1gklHkzQ4pl7oK2fob/QcBT1786FIn+k7yTbrd3go+eG2/9Ze2CCiLT1o8Hgz1nh+GKGRm000fKJoHQjh4Zlz1YFlaCI3PHwwjAbb51EpUcKVABpNlukUBEL35hUBizVIGOAhB24jlLWj9KovrGqxXOpxU7afz/v/ewYIRRQGI4aHV7tz+dH5bqzFiyqMg8s4knE7ywGpbhnUM9iGIiigKGcq90Zyn/jccBO5+p5/cwzt+CoPyBeVwpD9kRrRkMhyoykNPIQx1mFeb2ZQd5jUIS9MsmLmEYk6SzSg9uKiZSeXAEgMxz9qjVtidHQkWXl7pEMwWhP2BmQtUvrQeWSNJzNcUkxBN7a/Pcu8YYTAdYSETrgRHGUDD5BqqA8x/iZ2YVIFI7Ydri+ve5VQmx9q5H2ZYpiJOICissfyBxr7IDRYzlIQ9umX+LBAOeNNbGv4ADKp4pIqJ1xwwrlD9Yu6jsQMm3mIvqJkEs+nGnnBjFxDQiWg9q3MwKRSU9iAa+14uTkBhKy4fZJGTdtBhtp15M4CJClcETWw/kJsyD8bBtvGViOm4LpdLCZDdcSYjdJ4cIGDEYsLmTKtO6mRFthKyJ5Sw+t64kJI0cIuHkII/nqbEq2EkaIRhn/EuWxKf6mVFpaELj8T6UQJYI6UHronxYkQMdsptJGuUcebuaIaFTQsDDpCN0VQ0WSsAg4s+tBwpUuDZ2weeBzDUOzuIZ5b1XkFgEUs6Pz8oGhSqYTDvPWZGuuCgT7bJwzD1IuhL3MMUz19w3rfNnrv+dxbPQUqHBnG1gY/WyjKLPgxwCunA3rQ+f1kiW5ZjRNiZfFJHHV0VBX1WEtd/gyqjDkn7C6yITXa60/8+rfUR2YHyiweWhaF0cwwKgb59WRieUb3TsORZU2o8nyhJRmOu+bXJ11qX61q59yTLb9UFpEnpSfd0lT9I5LoRkevT996LbUC14Y9ihcspvqKsrqUtLyrvZcPBmFgMyEwkthLrVGdd2maNiF4IsGQNBpHxDuCYqk51dgKiP0KF6hUh3ZhIRHFdUFYBClUv5cPC2qvmuTCKCNrmN1cnxwDaE17wFs5LgiD1eg55YQK49N4k0yNNuQA0plUR1M+qFs3Cq4I18GPP3EAzEQ13WfMND4zMnXf+pw+Ue3wAAAABJRU5ErkJggg==" );
650 Возвращает httpPageSuccess
```

<a id="sym-15085"></a>

## GetFailurePage

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 653 · method

```
GetFailurePage(LoginResult loginResult, string? generalErrorMessage = null)
```

AST · строки 653–663

```
655 Обновляет generalErrorMessage операцией ??= с ""
656 Объявляет — string httpPageFailure = String.Format("<html><head></head><body style=\"background-color: black; color: white; \"><div style=\"text-align: center; \"><img style=\"object-fit:contain; width: 40 %; height: 30 %; opacity: 0.5; margin-top: 64px; \" alt=\"Unreal Engine Logo\" src=\"{0}\" /></div><br /><br /><h1 style=\"margin:1%; text-align: center;font-family: sans-serif;font-style: normal;font-weight: 400;font-size: 25.236px;line-height: 36px;color: #EF3535;\"><img style=\"object-fit:contain; vertical-align:middle; padding-right: 10px;\" alt=\"Error:&nbsp;\" src=\"{1}\" />An error occurred while logging you in: {2}<h1><h3 style=\"margin:1%; text-align: center;font-family: sans-serif;font-style: normal;font-weight: 400;font-size: 16px;line-height: 24px;color: #F3F6F8;\">{3}</h3></body></html>" , "data:image/png; base64,iVBORw0KGgoAAAANSUhEUgAAAqUAAAIhCAMAAABAJzPOAAAAM1BMVEUAAAD///////////////////////////////////////////////////////////////+3leKCAAAAEHRSTlMAQMCAEPCgYNAw4CCQcFCwJwL4owAAHPRJREFUeNrs3dl62jAQBeDRvlnL+z9t268UbIxpAsjRcv77AI4PkmZkGwIAAAAAAAAAAAAA+KjAdgigAY4ZsXBuyxHFuRYCgYWfEJjQXJVv4FkYhBVOwqLm5VU+CyYJoJ5gFlve53PEqAo1uJhV+SAukFT4JGm0LxXw6AjgA1y05X8853wRdzjnX/hLnQjgLW7x5ZjlQiTm6BnJWBT5WT9AaYOCCipElC+RBfoWZgQ/fL2MERVeEKI/6NOLFOhVkol88Loa1RR8j+GPF5HG0ftkWh6/vAgE8DVhUQ8T+tEMpcVi5odXJX5Wy0garco9H1FKwXNyvxpVuWYJzpb9G2pM/HAsCLVLTKIDNVsJGZUUPBb0LixnNTLdbiXMkVPYC/pnF4gp3+fUEMCzjCrt6GwheoyncEjqRurslJFTeEje1Uw80dmOe7Uc9T78Zrax+PE2kBS+rGn0T6fHbIOtSrPJqRIEMwt5G4dmhq1tTj2WpxMTqs2M7nOamxjj4XzMNrUefZ5TFQnmI5fmx6pt88HiHqnpMN9DW3L7VUIVNZfN2fctb0UGjuF0UpuBtK2iaS95DKczEn3t7cjOPi98QLDlSrU82d843t1Hho9tiObGJ/ubqLBlOo/11U+qpzvhAkcRNYtgexxI/4oKs/4UkupzIN1/xRaCQYneS+XVAdjOZgL4Gpn7bzuuGr0Ki9MBreZL1eqG6P/JjMXpwJy6zfZdT5ax/xkBDhg1zLllt0PRBAMxPdf296QdZFqADT1YQ1yj1B+PHm7siYN97UDqAddxSaEjNZLVKm6kW4ccYjoQaQftL0qLmI5i4HM58KFNZuwzqUc+uHlIO3YpjJgOQNrR24qIaffGDyli2j89fkiJFsS0a1OEdHVltBr6MAc1SUgnOtABmXnOHWLaq4lCSqTHu05hCtddbtXlXXiI6QyCmqzwzeVirGsVhibtZCFdtYb7vfFwNhOOLPN9MXsn5gspkVMTlYsDSHOWEq5cZILmOTXp2TIj3pIwKGmnnfkWVFC90OdWESxq3szz7zJ29PtgykWi2oLRf8Zt3k5RfZ1HOEHDnDrnMTsyad/g83ycGuQpQ0OT9ozKKcTc6o0qBkvT9v2rH7ykWmRs+qHn1/9Ac58MLli5cFRJyq3/4qKdslncEanqNgyD8OWPpre2rhfa9P9swTHlqhUu06W0H1Iig3ZUy1LN08N46SOkRHnSvbcuyIpTHePl50IaksiRvk56zPnN0quyoV5GT94rdzH7b78bw5zfKlarBRNy2dNUn4tZvTZuL6jz2yR9nXa2FOUBK6mypP3td39a+WfAm0SdXz5MquzUv+UvabV6M/fGxELQkFBlKRZ4eShSRW65RfTla7uWhvcd5sVrlLVRlYc4VSONLeX9kJJUM93o3YlUIT+BlwOBKgmLKm+F9CahafqLvXtdchOGoQAs38EGovd/2nZIOr0kgRALo8L5/u/uDDkrLBkTdbJ85UiB3xhoHyXyE0PfsmiglHHiqzB/4yf7TiFL5GepfqXeEajgg3RH22fmilIqlFFOVMFp38m9mEG6dUqB3yskzjt+JVZOkPGkqSJFunWKvOBG4lLYZZSQMI1SJMoWOd/xkomE9R3zPvtbFtv5ahTZTes+85JAsvzAT6ROahsUUzWs6BSqD8wNb/gmL9VsFNOzkC0YiVeMJGnYd5JQ+E7Nay0uS7ReJF5j9liRPutkl+wopsfqJUtp4lVEu7b2wq8PKliZqhAFS2niVZmk+MjvjRovD2goFonXWRJSOn7Pqrw+oKBWJG6YUhP4vVBUXiD4kpcrFYkbpjTxEkdyCnbzD+fEKkUfGqZ04CWZJEWcLTla4NnQKqRsZYKzyJCkHofzD5b4rkjv3VfMMav/1o1kWbx491id1A6+5U/tHlIuJMvwHU5AHcNIvQdy4I+VvUMaSVrGKySOFIXuZYk/N+0W0t1KXsIw6kCe71KbzmlLo1aMGd1oTL85pJHE+YBh1HFGnoU2ndND3vhAXheT3/KnCsmLOKd3nE5mDDXwJmb7GdRb+jikkXZQ+E7ZN1VcQi9TfSbexn4T/jzntNvwP6Dx/xm+roG2etG20bhtQfKQDcWKcaxM/0TQmkxPcOPNEj2UTVtM3YZfLcwH7D8dYxKZr0z8hVjmjLpAyyxv5WkfESPTj+i88D7zVzprO2aWXk1E2onByPQYIjexgaush2ObifaSMTI9wiTxQFrPdWhN5E1oNwPeE3mEKDFcsVxHbIKwe4Z6viNoKQgMqieuRKtcxYxLVEaX/wmFN/zMlYTHsYX2M6DLb28QuOGPXItEi2mgHfUY7H9G2Q3MhxYpLSqWpT9lvMB8nb7K4LiabIfm6AVd7SZ8cbOOx5ZSll1XGNrThMf3WrP1Q2rHbVJaVDRPP+H4U2sC296hUUopHD/Tn92w/dSWqb97JW6VUltxCkDZKgm2cPWdQGYBoksLS/vq8ZKTtmx1u2H4cimlgIVpU/ULuZu+lA60s4iFaUumuvgU1pdSRztLWJi25Ko/VnfFlPaYmLZ0q94ezVdMKQV8FcR7+q624Uum9Iat/HZK9Z0r8t9yHI0xYwznTqnDO/bbmXgWpfadcqJfUj5zSg2OlbTjap9snxbSMZw4pR5z/RWaZvqRfwuG/pbOm1LKaJ+aCbUz/bz4JXXpvClF+9SMr22e+sWQEt1Om1K0T4tU9QBu5cFjH86aUoPdp1bG2g/Vrh0tHs6a0oKvK2llqNx58qvH4cpZU0p4d0Qrlmd99Rwqe3ojnzWlFk1+I7myHrj103C3s6Y0oslvpHY0bdef53RnTanDI6Zt9LUdAN8Ff8GUThhFtWF4NtROSxNdMKUYRS1RNIhKPLN0xZR6jKLacDybKgdZ5pIpJTxvskBRm2of1eSaKe0wMG3C8qzUPatSLppSi5S+ou06+0f7oC+lkd7CU1H/m8Czui63KEyppQYcUtpE5Uea7hv4F08pXq//D2UpdfyTuWxKR4z139Oz9TTMP3zZlBqkdImWrSfLzAkpJfiDustsmTNdPqXYIv2HspQG5vHCKcXT+q8pSykz+wunlJDSRUqOQTJHQkqR0pfUjKWZDVKKlP5LV0oNZ0JKkdJ/aUvpiJQipU+0pbQgpUjpE2UptYSUIqVPlKU0IaVI6TNdKe09UoqUPtOVUiKkFCl9ASlFSq8GKUVK9UNKkVL9Xh+JQEqRUk3eHIlASpFSRQxSipT+YO9esNyEYSiACix/sPlo/6vtOXDaSUNmQmsBgry7hORhW7LB5iGlVTqk9DWk1FBK8d7Tty734g5SCva/bYiUgv3l/31T6mQ2EOzq9c15SKmhTRH45ooSpBQptaRFSjUuy4JHl/ydT0mp0GuXe8bhmzkLKd3II6U/utLFWvdNKbaefnSpi7Vum1J8JuqdC20+3Taljcx6grWrbT7dNqX4FPRRZObpL0ipnTPk8N3FWp+UUh7of7Vo6v/sSlcWmU4pJ2f5CYfvWlGflFJO0uAaUvPiiwrgc1LKSQQn9e1r1j/156SUk8hk+QGH74v8T0kpJxEZLC+W4O8SgOnLh6R0DqkUlPgX8KLI/4yULiHNOGtyBetrSj4jpZwqtzeLzBLB/hqZTfTHR6S0S7Una0dcnHccXpdPH5DSzlc3O3u8mnegJPJURdw/pZ2XxWD7NQf4LawaKrdPaZRZ3bMpKJ4OFFfrq7un1Mlvk+ntEPjSrVZo904pB/ljtNwbgUf+efK7dUqX4r7+yWxxuPRQ0/PC9M4pHb3MqgdCWTDBIYbnhel9U8pBHviKiDXo6b91qYWpakon2YhprcmyqH8ue7yZd7D81Pmzm1JuZavmzUBauRJPOGpysFDR4VZMKdM7XZbN0lMG2XkRtaG0oFt6tFixxlJMqduygN7OD/SlOC/PSv1PNhEchSvqVcWUeq6a7dfyUJaIxknWAlWYsIl/uFTRi1JJ6YaRafTyH3zbtvJaUXiuC8FhhlVKjk7pu6GptKKspwoj+lDHK7tO+U42i/QSOy/KPFOFgD7UCfKeU76TypjGLOoGquFxau8E/Z5TvqubiGMWfZlqjPhexBm6iilfN6WSIz0ovZc9NFRjwoS/2VWmfCf/JvdLhrjpk+xjohosmPBP0e94preV/9A+BdRQ6UQRE/45yo4NwCTWRKrSYsI/Sdrt6HkRa1q7TzT8aNhtFnNijGeq0qOlfxaWxUjKihdjRqqTsYd/mmmflimbW5UGqjPiXZLzjEqrrWEaOvojmhtJE1OdFl/eOVFWqp9aEd/2rmmaIWSxxnfVxSBO6Z/IKX0wiu1F80GkSgHN0jMVrf+xMzfLf+mpEnvUTqcKWh2WKFa1Wh07j9rpJI0smvu1SDUqp0VG7XSypLaZH8QiX6hWxL7T2aIsujvu3c/lfbWML+2dLsss3LGZL9JYWhRBbWkg5Y4xjVSvxRb++dh/DaZ3a5tGlfoSF5EZ4B4G03u1TSMpaNHRt0BzMKXO0GgaCUPpfThZdBc4D+UPDillDKU2sJdZa//YXuB0VAtqETGUWuFk0ViPaSDq/NaQYii9F/aPzRa7u1Bhc4GWCqkYMJTa4WQRTb/2FGg2ylsT23x8QaPPmZl0RC/qwubjVz0p6bHtZEl8/DSzzY5U2DpU+0hKimAH35Skfe6HJ1EVti58U0daWnx1x5ZGf9gYRFHYerdOz6RlFJwrNWbSfze/S6IlbOx2+ZHUcMYRfWuKLDKTGu71QropphOTnl5wN645TrdAXjRZP6SLzqsOpGudoKFvD+c9agV2KiHdEtPApCmhC2VRI7u0sEurHtJX3f3caE8tuIPMpGmnhdiYlUO67u77gXR1gtLJJvZ79QedVw7pwq3aT2qS4EMRRg0Kr7ArX94UNhxrCYW0Oew62dU+1PkmchroZ9Mqo7rzPV7BN6j4HQtbdlk7pMSukD7OmO8tG/YtGmKqCOlxAuZ729qd/6AuePMhjZjvjWO/92THsbUd0s7jgL51o+y/51KGZDeknNDPt68/pJ9dhslmSCnIIqOfbxino2qHsU/2QhoF+/dX0Hk57DZDblzrLYW0E5zX+8XOnSC5DQJRGDarAG3v/qdNUklsVeyZeMaLBPzfAabGpWfR3WDqMOi97cNoXLThECH1gSFULaL2+MFPNoNzk/1pOu3EJ4rSeqROJ4ZR/B6vHued0tTVO2USk9KaGHVYnw27l8Xgif2HkbhvpzLxcp1NH3Kgc6qP7atIO4c00DlVxKeeYuoDe05V8qGfmPb1lWxKPsd0ObXNJzZGq5XVR63mU38TjYYMXcSUkFauh5j61OMWRlMGtd5W+KQut4Ob0npMCWkTXNMxzYWQNmGSmr1EIQdC2ohh/zP0L2IIaTs2MW3qYQ4ipA1p83E6/WUb+lQdu8S0NDM4jc0WMt1agv4IbWzq+0RI25NDU61+DuKASYNyaaiHGtT0FLhjmzUyVV6cRjVWv+DMbx5uzW+gMTXYC+LM6WyqdtVfQpNzNZwNofZV308HuI4KL7XtoUKNvX5OampWgZv8qoq3bJzUwblunE5OtXbIo635G4YvMUFna0UPew5ilN8Pb1XfTCpv/2muhujBrAtbwyWn3onVvjs56cId/qmborpnE3h47qhy7C5qXKXa57z4HlPqWPa9C6Jt6pafJB3+oNRQeJH2zSRdhCOWp6aIirR7LujAUyljVUdVgtcarTbKkXJqrOrp8PBaSzlkTo2VqpqW4bVc0EY5QiD+yejKYg8ftRXczqEYirYsG6K4Lk+luF8wvCs6ZA2C/RkrbaXBn3Zgosgo7s9piPn0Xn4uko4+w8WernOqNL8xJcsq6XB9HI7nKqda37Py5xjEWo87jVFvD2qeiv6RyCg+M7pwHdR5PL3IEoOkw4wYUI0h6Uqanh+dPK/65VjjWtQix6Br1j0vqeMQi65Zlnrczw9Wt1i3+NODzLwG3VB4jeKrxrnoprK65Xt58maOSTcFqlE82n5fs9Et5v6/ZNxkgz4QIifz8IDskj5j7eRmY8wH2TSDc/Z3PIkoXmicV90l2Iuiu6SJHzPhWcyU9GwlDrRLeC6/TJaEogJmXoseE6xbOEiCF/NmjlbfkVa38ArF+3gzu9UG3SXZyRn6JOxlNMY5t1prk7aK/WlybjGM6wEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAf7NFBCsMwEANAe1NSTB3w/1/bcyCUddnjzAMkkAAAAAAAAAAAAAAAAACAf8x4Vhg12l0kzLZjJJtHVDiP4+j9lRuk3mybPvHLVf90vVjPCqN6u1sZ77ahJ5v7qhTnNRKDVIu26ctO3a04EMJgGK6j8bd2vvu/2t0934x2QiGheU8FkfiQjKtofOCnv0UpNfVK/6L80q504LrsSm8rRU0WlAKgmFQrzVg0XOltpchGlAJUFCsN6wtd6X2lmFaUAmdSq/TAsuBK7ytFM6MUNSlVGnZudKUCpT2ZUYqadCqt2OjlSu8rxWlHKbJKpQU7dVcqUIppRymCRqUdWxVXKlCKYEdpV6h0Yq+eXKlAKSUzShHUKU2EzaIrFSjFYUdpVqc0YjdKrlSgFNGMUtKmNBG2i65UohQvK0rRlCnNeKPhSiVKaVhROnUpHXin7EolSlGtKH3qUprxVs2VSpTiaUTpoUppw/+d3L2uVKQU5cNKc1hWYoznQbiq7w5EVJN9R+ef5UpFSql9Vml87NZmB59gtsL2Z1LYk8OVrpV28NWkROlv04ZSdpXy7yqudKk0ZvBlPUovmDY9SgsrkR9Dd6VrpamCr+hR+qhgCnqUdhbi1TJ1pUulj0Fgo6ZH6dSvlF2ll3Og5Ep/2LeXJDthIIiipT9IfHL/q3V45klCyUZW2aG7AqJ1XvbrBl6VygVejWaUOvNK2b3R+nJlYSl9VyoBvNuM0mheaXj5lb7TMV1K35WKB++0olSsK6VT+npf6lhKFUpjAm9fSnUdr38dNZDaUvquVHbwUlxKFVGCVXGTPy+lCqVygueXUppCYFFIhltKFUolgxeW0j+YUhVlv5RqlMYNPGda6finTdofnENRWYZbShVKZU+gpfYfKFXXf6Xq+598TLelVKNUCnibAaWRfYRMKPXKN3MaSGUp1SiVA7xjvlL66JsFpRe/OOWY1qVUpVQ28K7pSk/2AbKgtKoFNZDOpVSlND5/NTX6TFQxoLTwKVWPaYpLqUapOPC2OFdpAanNVxprB6AGUlhKVUrlBC/PVMqRVpmvNPAp7RrTpVR3ADd4ZZ7Si9M75yuNqctPAykvpboDiBW0tI97h5QXQvbgpThfad+U8jFFW0p1B7An0LZo7338INOVNpBc7/bmpVR5AAW825zSGucr7b83H6jrpVR5ABm805jStMt0pYopVY+pX0q1B7CBt9tSWmS+0lshTj+mS6nyAFoCrUZDStMu85U6BTj9mNZ/QWm0oPSRlbej9I5iQKnXTKl+TMs/oNSZUCoBvGBE6e1EDChVTql+TJdS9QF48JwBpf5s/eP2+xWhVd2U6ocgLKX8h9Lxz/04XekWrn6lMqIC0h2eO/iP939UWkcolR08P13pz+rhDCit+LxgXmmR7jBEqRTwDgtKAdQyW2nA96VmXWkwo1QyeJcNpYCPU5XGhAFl60qz9OZGKY0baKkZUYot9im1P6UAmnGlVXo7RymVlkDbrCiFn6i0JQzpNq4UTTq7hymVC7xsRSmueUozBuWMKw3SV8M4pXKAV6wo9dOUNozKG1eaopB6ITW1Up4HLe1GlKJ1KP03phS4TCjluLL0tIMmHyiNj49E/6nS6l/aoKlMUuowrmpCaQDt7EGaxiqVHbz8N957iu4KHo/lSUo9BlYsKD3Bu5soO5+mrldp/4X6j5XyLg+eVyv9Z6YUqNGAUoen8qXZ0VDxkP9GqdzgDVDKuhJYaY7SDUMLBpRGvORDcTvz6Uq4E547PlIaNxNKn77caO/r/WGN3EEeUxr3QpfedoKy5H+tQlvpVcp5mFAqF/qVDjzWCt4/8XKsRumNwe1fKZViQyk/pDZB6YnhtflKT4wtyWdK5bChtIDk/r7SmDC8PF9pw9jyh0plM6E0GlIaQKq+tw2sNl2peAzNfak0JgtKpZpRGhPGP8YOP1/phZFV+VKpOBNKvRmlmcPqr4Dlpiv9wd6d7TYSQlEUvcxQ4/3/r+10px9MYjBUgQzyWY8ZkdlCiHIIee7Ita2U1AiV2lEqXXNf03IxfX+lgvvx1LhSOgeoVI1SaW4pbbqYHm+vlDbuJjSvVC+olP4LuS9pupgu769Ue+7EUfNKKRhU+uoXSKLGi6l7e6XdMt2oQ6XkUOmrrZro8Hbjt1faKdOdulRKFpX2WErz4av3V9pjb2oO6lQpeVRacHDUejEdoFISnpuymrpVuhpUmj836rCYbiNUSuR8w0ZXSmqQyoFKeyyl+UGvQ1RKFLaFG/C7powWqaiPr1SbzFLaZTG1g1T6JSjJdyzWrZTXJBX56ZWqdrNeOuowTKV/Baek51pGWiU0RfpVqpfPrjS7lHZaTOVQlX7TQjilNvmX4ae8/HIqpQ4RCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA+mPimCT4d15K5e0eWdFIFl5xooZSUMvmPL61ygX5z6lH+7hBTPUAt6uBejy9jV8rn5UoPu3CJ0+nshUv5SlnWDlDUv0AweKW8X6pUK8PFzKavV8oKlc6ndaUsLlR6GK5iwvVK+UCl02leqdHVlTquZcL1Ss2KSmfTvFKWtZU6rrdcr5Q9Kp1N+0p5q6t0NXyBu14pW1Q6mQ6V8lFVqeUr/I1K2aHSufSo1KwVlWq+Zr1RqQmodCo9KmVfUanja8SNStlrVDoTfrSo11xBpWzLKz2fNCQ3Fdnkwj+pO5WyRaUzufwCK85xxZUajp0HPaOdaVkp79cqFQQlxqxUccyEwgg0xw5KWT0/snWV7vxDQKXzaFSpUBzz+koEvFFaHLSsq1TsHFs0Kp1Gq0rp5Jgti8DF6VCOvFMpWY6dqHQazSrVC8f2oghU/PGOlWrPMYVKZ9GsUgqGY6G+0oNynHrgSirND1Cg0km0q5RcYueXr/RyBNWV0sExo1HpHLiOzOVlOSYLIjj5ke5aKW0c89WVWvWCIyAauVLK7fzKDjv7VkqSY1tBpTjTf7+mla6GY+JOpYqzxIVKteHYgUpn0LRSEhwzeqxKKXDMrKh0Aq0qTZTlB6uUdo55jUrH17DS5zu/wSolyzGLSsfXulK9cOwYrFLtOeZQ6fAaVpra+Y1V6a/DfRNQ6eiaV0qOY16PVemTAaLSwfEjI1/ZMpUmd36DVUobx05UOriGT0jzO784gkTSa8dKH3iO7cWV7rglqsj4ldL6bOdX/xx/FT+1qlQbjgU8xx9aj0rp4JjXhZU6ympQaerpAyodWZdKSXHsLKzUdq80cbgvUenI+lRKkmN7KoKDI4EyQrtK6eSYQqUD61SpXjgWiiJgrynNxjneqlR7jglUOq7GlaYP9wv/hvRcKWXjBpWmD/dR6biqb41QoqhSchxLREAL/3Aq8btUcWwLR5b6SvMDrDiJylsJGuNqqqxSsmWVWk6Q//nEp+9WSlthpbUUwTSVal80kQdfo25XSh6VTqJfpbSaook0fEm4X6k2qHQOHSulo2giVc/7S/MDFKh0Dj0rpa1kIvXCF4gWldKOSqfQtVKSJRMZDFez1KRSOlHpDPpWqk3qZ9zL1FKjSvWCSifQt1IKRRO5ytohtKqUgkGl4+tcKe1lEylOLmW2ldpVSg6Vjq93pWQLJ1I76/kluR0UuV0pWVQ6PFFtffYeZU0puuYhYhC7Uqf8Z+Fvi/xHqV2ExDc9SvxiXfcSrKnx4wkpAAAAAAAAAMCf9uCABAAAAEDQ/9ftCFQAAICjAKAG6mKYnP9DAAAAAElFTkSuQmCC" , "data:image/png; base64,iVBORw0KGgoAAAANSUhEUgAAADAAAAAwCAYAAABXAvmHAAAACXBIWXMAAAsTAAALEwEAmpwYAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAPfSURBVHgB1VpdctowEF5BeC7M9L3kBmSGMHmrc4JOThBygqQnKD1BkxOUnqC5Qdy3zJAfblDfwE4feMAYdyVkW/4DyVrS9JvRxF7LRPt9QrtawYAYvuN0YbG4gjg+x9u+NM+xudBu3/Tu7z0gBANC+MfHA2DsJw6+X9mBMQ+fnfVmszkQgcwB/+SkD+v1Xe3gMwTYTqmcaAEV1uuxMngPmwNh2OMtiqILaePoYr9vQAQSBUrsh+Fhbz73cn349AJ4Tg1xfNp7eHDBEjQK5NmfFgfPIaeMq5i+AAGsHRDsA5ynhjD8Wts5jrNnjDn+cOiAJewViCJnF/sJ5JRxFZO1CvYOMJYNYhv7CYhVsHIAv5jZ3I9jdxv7CahVsFNAZZ+xie5rlCo0dqDE/mz2S/ddShWaK9CU/QREKjRyIMc+RlgT9hNQqdBMAZX99XoCTVFUYRNTjGDsQIn9x8cflf1Gown29UUbDitzn5IKUWSsgrkCGuzjoK/RSd6vKxpjV+hE5eAw0VMJGJuqYOSALvugphYJ0Imqju+fnqaQZarGKpgpoD/3u5o2AVRBjeBGKmg7YMC+MaQKQWqIokvdd/UVoFp56j//Wrkb+4NBV+c1LQf2yX6K5fIGMhW6cHCgpYKeAvtmH4GJYJBTga9cGirsdOBV2E/QQIXdCqjsx/EU9ogmKmx1oMg+rFb7Yz+BoQrbFSiwr7NhsYWpCrUOFNiHV2E/gYEK9Qqo7O/YrFPDRIVKB8TmQmVfZ7Oeh1uyxLFZKVFThWoF7Nn/DGpqEMcBTsELg/e1VSg5ILd2TmowZ39ThQvDI8xprkRbrXip0byYu1yq37tKFUq1Ufzy3kHmwBQHY8QcNXA83/HPWN4Gsu6aqptTgIJ9cuTHUFIhP4X+4cpTBzEGxm5TQ6s1Vp+nDlCzz4+aeEmdooCLCeRNeo2r45/RKN3xZQoQsi/OAhYLfhbwjJ97hxv83/J8oBGKm/8IYJJcCwfkFs5J37Cd+8VzMn6NNt1NSiXUEoyiwkYBdSOtWaStQykIKv8UOp0+NESdCi3J/jjt2aRMqIKxYMvTd2CDggqcrBZOl4FidJuUCXMIQw/UMkkGz/azS4Uwxj61cFn6oPRxwRIyyJxB3gkPHTsDCiDJynX/AGsyL+12e2NgrA8EkAd6h7jyfAwBXjqoiho9raCOEacrEytDp+NLUwDt9hH1zwGoUDrOxdPRlmQmyfq6vIMaKN4CRFDkq1v+lwCiwCCSOakCDzx9+B+wSc9PeYYr4oBQgae/GIHh7WOeDJ7flNPpwYAHnEsZPZtHTkpwxvkvXQBui0vxX27MR88d8RHHAAAAAElFTkSuQmCC" , loginResult.ErrorDescription, generalErrorMessage );
662 Возвращает httpPageFailure
```

<a id="sym-15086"></a>

## OpenBrowser

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 666 · method

```
OpenBrowser(string url)
```

AST · строки 666–713

```
669 Вызывает _logger?.LogDebug("Opening browser.")
670 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
672   Возвращает Process.Start(new ProcessStartInfo(url) { UseShellExecute = true })
674 Иначе
674   Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
676     Объявляет — List<string> browsers = ["xdg-open"];
677     Объявляет — bool isWsl = IsRunningWsl();
678     Если isWsl
680       Вызывает browsers.Add("wslview")
683     Перебор — foreach (string browser in browsers)
685       Защищённый блок — try
687         Возвращает Process.Start(browser, url)
689         Обработчик исключения — catch (Exception e)
691           Вызывает _logger?.LogDebug("Failed to launch {Browser}", e)
695     Если isWsl
697       Вызывает _logger?.LogInformation("Did not find a browser, use 'sudo apt install xdg-utils' or 'sudo apt install wslu'.")
700     Иначе
701       Вызывает _logger?.LogInformation("Did not find a browser, use 'sudo apt install xdg-utils'.")
703     Возвращает null
705   Иначе
705     Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
707       Возвращает Process.Start("open", url)
710     Иначе
711       Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-15087"></a>

## IsRunningWsl

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 715 · method

```
IsRunningWsl()
```

AST · строки 715–725

```
717 Объявляет — string versionFile = "/proc/version";
718 Если !RuntimeInformation.IsOSPlatform(OSPlatform.Linux) || !File.Exists(versionFile)
720   Возвращает false
723 Объявляет — string version = File.ReadAllText(versionFile);
724 Возвращает version.Contains("microsoft", StringComparison.InvariantCultureIgnoreCase) || version.Contains("wsl2", StringComparison.InvariantCultureIgnoreCase)
```

<a id="sym-15088"></a>

## DoRefreshAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 730 · method

```
DoRefreshAsync(string refreshToken, CancellationToken cancellationToken)
```

AST · строки 730–736

```
732 Объявляет — OidcClientOptions options = await BuildClientOptionsAsync(_redirectUris.First(), cancellationToken);
733 Объявляет — OidcClient oidcClient = new(options);
734 Объявляет — RefreshTokenResult r = await oidcClient.RefreshTokenAsync(refreshToken, cancellationToken: cancellationToken);
735 Возвращает new TokenRefreshResult(r.IsError, r.Error, r.ErrorDescription, r.AccessToken, r.RefreshToken, r.AccessTokenExpiration)
```

<a id="sym-15089"></a>

## AcquireRefreshLockAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 741 · method

```
AcquireRefreshLockAsync(CancellationToken cancellationToken)
```

AST · строки 741–759

```
743 Объявляет — using CancellationTokenSource timeoutCts = new(TimeSpan.FromSeconds(LockAcquireTimeoutSeconds));
744 Объявляет — using CancellationTokenSource linkedCts = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken, timeoutCts.Token);
746 Объявляет — Stopwatch sw = Stopwatch.StartNew();
747 Объявляет — IDisposable handle;
748 Защищённый блок — try
750   Записывает в handle значение await SingleInstanceMutex.AcquireAsync(@"Global\OidcRefreshLock", linkedCts.Token)
752   Обработчик исключения — catch (OperationCanceledException) when (timeoutCts.IsCancellationRequested && !cancellationToken.IsCancellationRequested)
754     Выбрасывает исключение — throw new TimeoutException($"Timed out after {LockAcquireTimeoutSeconds}s waiting to acquire OIDC refresh lock.");
757 Вызывает _logger?.LogInformation("Acquired refresh lock for '{Name}' (waited {Elapsed}ms).", _name, sw.ElapsedMilliseconds)
758 Возвращает handle
```

<a id="sym-15090"></a>

## TryDoRefreshTokenAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 761 · method

```
TryDoRefreshTokenAsync(string refreshToken, CancellationToken cancellationToken)
```

AST · строки 761–826

```
763 Защищённый блок — try
765   Вызывает _logger?.LogDebug("Starting OIDC refresh HTTP call for '{Name}' (token: {Fingerprint}).", _name, TokenUtils.Fingerprint(refreshToken))
768   Объявляет — TokenRefreshResult result = await DoRefreshAsync(refreshToken, cancellationToken);
769   Вызывает _logger?.LogDebug("OIDC refresh HTTP call completed for '{Name}'. IsError={IsError}.", _name, result.IsError)
772   Если result is { IsError: true, Error: "invalid_grant" }
774     Вызывает _logger?.LogWarning("Refresh token for provider '{Name}' returned invalid_grant. May have been rotated by another process.", _name)
776     Если _tokenStore.TryGetRefreshToken(_name, out string? freshToken) && !String.Equals(freshToken, refreshToken, StringComparison.Ordinal)
779       Вызывает _logger?.LogInformation("Found rotated refresh token for provider '{Name}'. Retrying.", _name)
780       Записывает в result значение await DoRefreshAsync(freshToken, cancellationToken)
784   Если result.IsError
786     Если result.Error == "invalid_grant"
788       Вызывает _logger?.LogWarning("Refresh token for provider '{Name}' still invalid. User must re-authenticate.", _name)
789       Возвращает null
791     Вызывает _logger?.LogWarning("Refresh token error for provider '{Name}': {Error} - {Description}", _name, result.Error, result.ErrorDescription)
792     Выбрасывает исключение — throw new Exception($"Error using the refresh token: {result.Error} , details: {result.ErrorDescription}");
796   Если String.IsNullOrEmpty(result.RefreshToken)
798     Выбрасывает исключение — throw new Exception("No refresh token was provided in response to refresh.");
800   Вызывает _logger?.LogDebug("Persisting new refresh token to store for '{Name}' (token: {Fingerprint}).", _name, TokenUtils.Fingerprint(result.RefreshToken))
802   Вызывает _tokenStore.AddRefreshToken(_name, result.RefreshToken)
803   Вызывает _logger?.LogDebug("Refresh token persisted successfully for '{Name}'.", _name)
806   Записывает в _accessToken значение result.AccessToken
807   Записывает в _tokenExpiry значение result.AccessTokenExpiration
809   Вызывает _logger?.LogInformation("Successfully refreshed token for provider '{Name}'. New expiry: {Expiry}", _name, result.AccessTokenExpiration)
811   Возвращает new OidcTokenInfo { RefreshToken = result.RefreshToken, AccessToken = result.AccessToken, TokenExpiry = result.AccessTokenExpiration }
818   Обработчик исключения — catch (OperationCanceledException) when (cancellationToken.IsCancellationRequested)
820     Вызывает _logger?.LogWarning( "OIDC refresh for '{Name}' timed out after {TimeoutSeconds}s (token: {Fingerprint}). " + "If Okta already rotated the token, the old token on disk may now be invalid.", _name, RefreshHttpTimeoutSeconds, TokenUtils.Fingerprint(refreshToken))
824     Выбрасывает исключение — throw;
```

<a id="sym-15091"></a>

## GetDiscoveryDocumentAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 828 · method

```
GetDiscoveryDocumentAsync(CancellationToken cancellationToken)
```

AST · строки 828–851

```
830 Объявляет — string baseUrl = _authorityUri.ToString().TrimEnd('/');
831 Объявляет — string discoUrl = $"{baseUrl}/.well-known/openid-configuration";
833 Объявляет — using HttpClient client = new();
834 Объявляет — using DiscoveryDocumentRequest doc = new() { Address = discoUrl, Policy = { ValidateEndpoints = false, RequireHttps = _authorityUri.Scheme == "https" } };
843 Объявляет — DiscoveryDocumentResponse disco = await client.GetDiscoveryDocumentAsync(doc, cancellationToken);
845 Если disco.IsError
847   Выбрасывает исключение — throw new Exception(disco.Error);
850 Возвращает disco
```

<a id="sym-15092"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 853 · method

```
GetAccessTokenAsync(CancellationToken cancellationToken)
```

AST · строки 853–856

```
855 Возвращает await TryGetAccessTokenAsync(cancellationToken) ?? throw new NotLoggedInException()
```

<a id="sym-15093"></a>

## TryGetAccessTokenAsync

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 858 · method

```
TryGetAccessTokenAsync(CancellationToken cancellationToken)
```

AST · строки 858–918

```
861 Если !_tokenStore.TryGetRefreshToken(_name, out string? refreshToken) || String.IsNullOrEmpty(refreshToken)
863   Вызывает _logger?.LogDebug("No refresh token for provider '{Name}'.", _name)
864   Выбрасывает исключение — throw new NotLoggedInException();
868 Объявляет — OidcTokenInfo tokenInfo = new() { RefreshToken = refreshToken, AccessToken = _accessToken, TokenExpiry = _tokenExpiry };
875 Если tokenInfo.IsValid(DateTime.Now.AddMinutes(-2))
877   Возвращает tokenInfo
880 Вызывает _logger?.LogInformation("Access token for provider '{Name}' expired or expiring. Attempting refresh.", _name)
883 Объявляет — using IDisposable refreshLock = await AcquireRefreshLockAsync(cancellationToken);
886 Если !_tokenStore.TryGetRefreshToken(_name, out refreshToken) || String.IsNullOrEmpty(refreshToken)
888   Выбрасывает исключение — throw new NotLoggedInException();
892 Объявляет — OidcTokenInfo freshCheck = new() { RefreshToken = refreshToken, AccessToken = _accessToken, TokenExpiry = _tokenExpiry };
898 Если freshCheck.IsValid(DateTime.Now.AddMinutes(-2))
900   Вызывает _logger?.LogInformation("Access token for '{Name}' became valid while waiting for lock. Skipping refresh.", _name)
901   Возвращает freshCheck
906 Если cancellationToken.IsCancellationRequested
908   Вызывает _logger?.LogInformation("Cancellation requested before starting refresh for '{Name}'. Releasing lock without refreshing.", _name)
909   Вызывает cancellationToken.ThrowIfCancellationRequested()
912 Вызывает _logger?.LogInformation("Starting refresh for '{Name}' with timeout-only cancellation ({Timeout}s)", _name, RefreshHttpTimeoutSeconds)
914 Объявляет — using CancellationTokenSource refreshCts = new();
915 Вызывает refreshCts.CancelAfter(TimeSpan.FromSeconds(RefreshHttpTimeoutSeconds))
917 Возвращает await TryDoRefreshTokenAsync(refreshToken, refreshCts.Token)
```

<a id="sym-15094"></a>

## GetStatus

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 920 · method

```
GetStatus()
```

AST · строки 920–924

```
922 Вызывает _tokenStore.TryGetRefreshToken(_name, out string? rt)
923 Возвращает GetStatus(rt, _accessToken, _tokenExpiry)
```

<a id="sym-15095"></a>

## GetStatus

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 926 · method

```
GetStatus(string? refreshToken, string? accessToken, DateTimeOffset accessTokenExpiry)
```

AST · строки 926–944

```
928 Если String.IsNullOrEmpty(refreshToken)
930   Возвращает OidcStatus.NotLoggedIn
933 Если String.IsNullOrEmpty(accessToken)
935   Возвращает OidcStatus.TokenRefreshRequired
938 Если accessTokenExpiry < DateTime.Now
940   Возвращает OidcStatus.TokenRefreshRequired
943 Возвращает OidcStatus.Connected
```

<a id="sym-15096"></a>

## LoginFailedException

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 949 · method

```
LoginFailedException(string message, string errorDescription)
```

Границы Ctags · строки 949–952

```
951 Записывает в ErrorDescription значение errorDescription
```

<a id="sym-15097"></a>

## HttpServerException

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 958 · method

```
HttpServerException(string message)
```

Границы Ctags · строки 958–960

```
959 Пустое тело функции.
```

<a id="sym-15098"></a>

## Bind

Source/Programs/Shared/EpicGames.OIDC/OidcTokenManager.cs, строка 973 · method

```
Bind(IConfiguration config)
```

AST · строки 973–978

```
975 Объявляет — OidcTokenOptions options = new();
976 Вызывает config.GetSection("OidcToken").Bind(options)
977 Возвращает options
```

<a id="sym-15099"></a>

## ReadConfiguration

Source/Programs/Shared/EpicGames.OIDC/ProviderConfigurationFactory.cs, строка 29 · method

```
ReadConfiguration(DirectoryInfo engineDir, DirectoryInfo? gameDir)
```

AST · строки 29–52

```
32 Если !engineDir.Exists
34   Выбрасывает исключение — throw new Exception($"Failed to locate engine dir at {engineDir}");
37 Объявляет — ConfigurationBuilder configBuilder = new();
38 Вызывает configBuilder .AddJsonFile($"{engineDir}/Programs/OidcToken/{ConfigFileName}", true, false) .AddJsonFile($"{engineDir}/Restricted/NoRedist/Programs/OidcToken/{ConfigFileName}", true, false) .AddJsonFile($"{engineDir}/Restricted/NotForLicensees/Programs/OidcToken/{ConfigFileName}", true, false)
43 Если gameDir?.Exists ?? false
45   Вызывает configBuilder.AddJsonFile($"{gameDir}/Programs/OidcToken/{ConfigFileName}", true, false) .AddJsonFile($"{gameDir}/Restricted/NoRedist/Programs/OidcToken/{ConfigFileName}", true, false) .AddJsonFile($"{gameDir}/Restricted/NotForLicensees/Programs/OidcToken/{ConfigFileName}", true, false)
50 Объявляет — IConfiguration config = configBuilder.Build();
51 Возвращает config.GetSection("OidcToken")
```

<a id="sym-15100"></a>

## MergeConfiguration

Source/Programs/Shared/EpicGames.OIDC/ProviderConfigurationFactory.cs, строка 54 · method

```
MergeConfiguration(IEnumerable<(DirectoryInfo, DirectoryInfo?)> configurationPaths)
```

AST · строки 54–64

```
56 Объявляет — ConfigurationBuilder builder = new();
57 Перебор — foreach ((DirectoryInfo engineDir, DirectoryInfo? gameDir) in configurationPaths)
59   Объявляет — IConfiguration newConfiguration = ReadConfiguration(engineDir, gameDir);
60   Вызывает builder.AddConfiguration(newConfiguration)
63 Возвращает builder.Build()
```

<a id="sym-15101"></a>

## ReadRemoteAuthConfigurationAsync

Source/Programs/Shared/EpicGames.OIDC/ProviderConfigurationFactory.cs, строка 66 · method

```
ReadRemoteAuthConfigurationAsync(Uri remoteUrl, string encryptionKey)
```

AST · строки 66–103

```
68 Объявляет — using HttpClient httpClient = new();
69 Объявляет — const int MaxAttempts = 3;
70 Объявляет — byte[]? b = null;
71 Цикл — for (int i = 0; i < MaxAttempts; i++)
73   Объявляет — using HttpRequestMessage request = new(HttpMethod.Get, new Uri(remoteUrl, "api/v1/auth/oidc-configuration"));
74   Объявляет — using HttpResponseMessage response = await httpClient.SendAsync(request);
75   Если response.StatusCode == HttpStatusCode.NotFound
77     Возвращает null
80   Если response.IsSuccessStatusCode
82     Записывает в b значение await response.Content.ReadAsByteArrayAsync()
86 Если b == null
88   Выбрасывает исключение — throw new Exception($"Failed to read config after {MaxAttempts} attempts. Unable to read configuration");
91 Объявляет — using Aes aes = Aes.Create();
92 Объявляет — int ivLength = aes.IV.Length;
93 Объявляет — byte[] iv = new byte[ivLength];
95 Вызывает Array.Copy(b, iv, ivLength)
97 Объявляет — byte[] key = Convert.FromHexString(encryptionKey);
98 Объявляет — MemoryStream ms = new(b, ivLength, b.Length - ivLength);
99 Объявляет — await using CryptoStream cryptoStream = new(ms, aes.CreateDecryptor(key, iv), CryptoStreamMode.Read);
100 Объявляет — using StreamReader decryptReader = new(cryptoStream);
102 Возвращает await JsonSerializer.DeserializeAsync<ClientAuthConfigurationV1>(cryptoStream, ProviderConfigurationStateContext.Default.ClientAuthConfigurationV1)
```

<a id="sym-15102"></a>

## BindOptions

Source/Programs/Shared/EpicGames.OIDC/ProviderConfigurationFactory.cs, строка 107 · method

```
BindOptions(ClientAuthConfigurationV1 remoteAuthConfig)
```

AST · строки 107–117

```
109 Объявляет — using MemoryStream ms = new();
111 Объявляет — using Utf8JsonWriter jsonWriter = new(ms);
112 Вызывает JsonSerializer.Serialize(jsonWriter, remoteAuthConfig, ProviderConfigurationStateContext.Default.ClientAuthConfigurationV1)
113 Записывает в ms.Position значение 0
115 Объявляет — IConfigurationRoot config = new ConfigurationBuilder().AddJsonStream(ms).Build();
116 Возвращает config
```

<a id="sym-15103"></a>

## TokenStoreState

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 26 · method

```
TokenStoreState(string key, Dictionary<string, string> providers)
```

Границы Ctags · строки 26–30

```
28 Записывает в Key значение key
29 Записывает в Providers значение providers
```

<a id="sym-15104"></a>

## TokenStoreState

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 32 · method

```
TokenStoreState(byte[] key, Dictionary<string, byte[]> providers)
```

Границы Ctags · строки 32–40

```
34 Записывает в Key значение Convert.ToBase64String(key)
36 Перебор — foreach (KeyValuePair<string, byte[]> pair in providers)
38   Записывает в Providers[pair.Key] значение Convert.ToBase64String(pair.Value)
```

<a id="sym-15105"></a>

## FilesystemTokenStore

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 50 · method

```
FilesystemTokenStore()
```

Границы Ctags · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-15106"></a>

## GetStorePath

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 54 · method

```
GetStorePath()
```

AST · строки 54–57

```
56 Возвращает new FileInfo(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Epic", "UnrealEngine", "Common", "OidcToken", "tokenStore-v2.dat"))
```

<a id="sym-15107"></a>

## ReadStoreFromDisk

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 59 · method

```
ReadStoreFromDisk(out Dictionary<string, byte[]> providers, out byte[]? iv)
```

AST · строки 59–94

```
61 Объявляет — FileInfo fi = GetStorePath();
62 Если !fi.Exists
64   Записывает в providers значение []
65   Записывает в iv значение null
66   Завершает вызов без значения
69 Объявляет — using FileStream fs = fi.OpenRead();
70 Объявляет — TokenStoreState? state;
71 Защищённый блок — try
73   Записывает в state значение JsonSerializer.Deserialize(fs, TokenStoreStateContext.Default.TokenStoreState)
75   Обработчик исключения — catch (JsonException)
77     Записывает в state значение null
80 Если state == null
82   Записывает в providers значение []
83   Записывает в iv значение null
84   Завершает вызов без значения
87 Записывает в providers значение []
88 Перебор — foreach ((string key, string value) in state.Providers)
90   Записывает в providers[key] значение Convert.FromBase64String(value)
93 Записывает в iv значение Convert.FromBase64String(state.Key)
```

<a id="sym-15108"></a>

## WriteStoreToDisk

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 96 · method

```
WriteStoreToDisk(byte[] iv, Dictionary<string, byte[]> providers)
```

AST · строки 96–113

```
98 Объявляет — FileInfo fi = GetStorePath();
100 Если !fi.Directory?.Exists ?? false
102   Вызывает Directory.CreateDirectory(fi.Directory!.FullName)
105 Объявляет — string tempFile = Path.GetTempFileName();
107 Объявляет — using FileStream fs = new(tempFile, FileMode.Create, FileAccess.Write);
108 Объявляет — using Utf8JsonWriter writer = new(fs);
109 Вызывает JsonSerializer.Serialize<TokenStoreState>(writer, new TokenStoreState(iv, providers), TokenStoreStateContext.Default.TokenStoreState)
112 Вызывает File.Move(tempFile, fi.FullName, true)
```

<a id="sym-15109"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 115 · method

```
TryGetRefreshToken(string oidcProvider, out string refreshToken)
```

AST · строки 115–129

```
117 Вызывает ReadStoreFromDisk(out Dictionary<string, byte[]> providers, out byte[]? iv)
119 Если !providers.TryGetValue(oidcProvider, out byte[]? encryptedToken)
121   Записывает в refreshToken значение ""
122   Возвращает false
125 Объявляет — ICryptoTransform decryptor = _crypt.CreateDecryptor(GetSeed(), iv ?? _crypt.IV);
126 Объявляет — byte[] bytes = decryptor.TransformFinalBlock(encryptedToken, 0, encryptedToken.Length);
127 Записывает в refreshToken значение Encoding.Unicode.GetString(bytes)
128 Возвращает true
```

<a id="sym-15110"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 131 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

AST · строки 131–145

```
133 Вызывает ReadStoreFromDisk(out Dictionary<string, byte[]> providers, out byte[]? iv)
134 Объявляет — byte[] encryptIv = iv ?? _crypt.IV;
136 Объявляет — byte[] bytes = Encoding.Unicode.GetBytes(refreshToken);
137 Операция — #pragma warning disable CA5401 // Do not use CreateEncryptor with non-default IV
138 Объявляет — ICryptoTransform encryptor = _crypt.CreateEncryptor(GetSeed(), encryptIv);
139 Операция — #pragma warning restore CA5401 // Do not use CreateEncryptor with non-default IV
141 Объявляет — byte[] encryptedToken = encryptor.TransformFinalBlock(bytes, 0, bytes.Length);
143 Записывает в providers[oidcProvider] значение encryptedToken
144 Вызывает WriteStoreToDisk(encryptIv, providers)
```

<a id="sym-15111"></a>

## GetSeed

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 147 · method

```
GetSeed()
```

AST · строки 147–154

```
149 Возвращает [ 0x1e, 0x72, 0x5e, 0xe7, 0x08, 0x9e, 0x29, 0x5e, 0xcb, 0xbe, 0x1b, 0xdf, 0x0e, 0xf9, 0x4a, 0x30, 0xd1, 0xa9, 0x9b, 0xa2, 0xee, 0x58, 0xc4, 0x8e ]
```

<a id="sym-15112"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/TokenStore.cs, строка 156 · method

```
Dispose()
```

AST · строки 156–159

```
158 Вызывает _crypt.Dispose()
```

<a id="sym-15113"></a>

## WindowsTokenStoreState

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 29 · method

```
WindowsTokenStoreState(Dictionary<string, string> providers)
```

Границы Ctags · строки 29–32

```
31 Записывает в Providers значение providers
```

<a id="sym-15114"></a>

## WindowsTokenStoreState

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 34 · method

```
WindowsTokenStoreState(Dictionary<string, byte[]> providers)
```

Границы Ctags · строки 34–40

```
36 Перебор — foreach (KeyValuePair<string, byte[]> pair in providers)
38   Записывает в Providers[pair.Key] значение Convert.ToBase64String(pair.Value)
```

<a id="sym-15115"></a>

## WindowsTokenStore

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 48 · method

```
WindowsTokenStore()
```

Границы Ctags · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-15116"></a>

## WindowsTokenStore

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 53 · method

```
WindowsTokenStore(ILogger<WindowsTokenStore> logger)
```

Границы Ctags · строки 53–56

```
55 Записывает в _logger значение logger
```

<a id="sym-15117"></a>

## GetStorePath

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 65 · method

```
GetStorePath()
```

AST · строки 65–69

```
68 Возвращает new FileInfo(_storePathOverride ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "UnrealEngine", "Common", "OidcToken", "oidcTokenStore-v2.dat"))
```

<a id="sym-15118"></a>

## ReadStoreFromDisk

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 71 · method

```
ReadStoreFromDisk()
```

AST · строки 71–130

```
73 Объявляет — FileInfo fi = GetStorePath();
74 Если !fi.Exists
76   Вызывает _logger?.LogDebug("No existing token store found at {Path}. Assuming empty store.", fi.FullName)
77   Возвращает []
80 Объявляет — string json;
81 Защищённый блок — try
83   Объявляет — using FileStream fs = fi.Open(FileMode.Open, FileAccess.Read, FileShare.Read);
84   Объявляет — using TextReader tr = new StreamReader(fs);
85   Записывает в json значение tr.ReadToEnd()
87   Обработчик исключения — catch (IOException ex)
89     Вызывает _logger?.LogWarning(ex, "Unable to read token store file at {Path}. Assuming empty store.", fi.FullName)
90     Возвращает []
92   Обработчик исключения — catch (UnauthorizedAccessException ex)
94     Вызывает _logger?.LogWarning(ex, "Access denied reading token store file at {Path}. Assuming empty store.", fi.FullName)
95     Возвращает []
98 Объявляет — WindowsTokenStoreState? state;
99 Защищённый блок — try
101   Записывает в state значение JsonSerializer.Deserialize(json, WindowsTokenStoreStateContext.Default.WindowsTokenStoreState)
103   Обработчик исключения — catch (JsonException ex)
105     Вызывает _logger?.LogWarning(ex, "Failed to deserialize token store JSON. Dropping the existing state.")
106     Записывает в state значение null
109 Если state == null
111   Вызывает _logger?.LogDebug("Token store deserialized to null. Dropping the existing state.")
112   Возвращает []
115 Объявляет — Dictionary<string, byte[]> providers = [];
116 Перебор — foreach ((string key, string value) in state.Providers)
118   Защищённый блок — try
120     Записывает в providers[key] значение Convert.FromBase64String(value)
122     Обработчик исключения — catch (FormatException ex)
124       Вызывает _logger?.LogWarning(ex, "Corrupt Base64 data for provider '{Provider}'. Skipping entry.", key)
128 Вызывает _logger?.LogDebug("Loaded token store with {Count} provider(s).", providers.Count)
129 Возвращает providers
```

<a id="sym-15119"></a>

## WriteStoreToDisk

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 132 · method

```
WriteStoreToDisk(Dictionary<string, byte[]> providers, ILogger? logger)
```

AST · строки 132–165

```
134 Объявляет — FileInfo fi = GetStorePath();
136 Если !fi.Directory?.Exists ?? false
138   Вызывает Directory.CreateDirectory(fi.Directory!.FullName)
141 Объявляет — string tempFile = Path.GetTempFileName();
142 Защищённый блок — try
145   Объявляет — using FileStream fs = new(tempFile, FileMode.Create, FileAccess.Write);
146   Объявляет — using Utf8JsonWriter writer = new(fs);
147   Вызывает JsonSerializer.Serialize(writer, new WindowsTokenStoreState(providers), WindowsTokenStoreStateContext.Default.WindowsTokenStoreState)
150   Вызывает File.Move(tempFile, fi.FullName, true)
152   Обработчик исключения — catch
154     Защищённый блок — try
156       Вызывает File.Delete(tempFile)
158       Обработчик исключения — catch (Exception deleteEx)
160         Вызывает logger?.LogDebug(deleteEx, "Failed to clean up temp file {TempFile}.", tempFile)
163     Выбрасывает исключение — throw;
```

<a id="sym-15120"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 167 · method

```
TryGetRefreshToken(string oidcProvider, out string refreshToken)
```

AST · строки 167–199

```
169 Защищённый блок — try
171   Объявляет — Dictionary<string, byte[]> providers = ReadStoreFromDisk();
172   Если !providers.TryGetValue(oidcProvider, out byte[]? encryptedToken)
174     Вызывает _logger?.LogDebug("No refresh token found in store for provider '{Provider}'.", oidcProvider)
175     Записывает в refreshToken значение ""
176     Возвращает false
179   Защищённый блок — try
181     Объявляет — byte[] bytes = CryptProtectDataHelper.DoCryptUnprotectData(encryptedToken, $"OidcToken-{oidcProvider}", GetEntropy(oidcProvider));
182     Записывает в refreshToken значение Encoding.Unicode.GetString(bytes)
183     Вызывает _logger?.LogInformation("Read refresh token for '{Provider}': {Fingerprint}", oidcProvider, TokenUtils.Fingerprint(refreshToken))
184     Возвращает true
186     Обработчик исключения — catch (Win32Exception e)
188       Вызывает _logger?.LogWarning(e, "Unable to decrypt refresh token for provider '{Provider}' (Win32 error 0x{ErrorCode:X}). Discarding stored token.", oidcProvider, e.NativeErrorCode)
189       Записывает в refreshToken значение ""
190       Возвращает false
193   Обработчик исключения — catch (Exception ex)
195     Вызывает _logger?.LogError(ex, "Failed to read refresh token for provider '{Provider}'. Treating as not logged in.", oidcProvider)
196     Записывает в refreshToken значение ""
197     Возвращает false
```

<a id="sym-15121"></a>

## GetEntropy

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 201 · method

```
GetEntropy(string oidcProvider)
```

AST · строки 201–204

```
203 Возвращает Encoding.UTF8.GetBytes(oidcProvider)
```

<a id="sym-15122"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 206 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

AST · строки 206–242

```
208 Защищённый блок — try
210   Объявляет — byte[] bytes = Encoding.Unicode.GetBytes(refreshToken);
211   Объявляет — byte[] encryptedToken = CryptProtectDataHelper.DoCryptProtectData(bytes, $"OidcToken-{oidcProvider}", GetEntropy(oidcProvider));
215   Объявляет — using Mutex mutex = new(false, "oidcTokenStoreDat");
216   Защищённый блок — try
218     Вызывает mutex.WaitOne()
220     Обработчик исключения — catch (AbandonedMutexException)
225   Защищённый блок — try
227     Объявляет — Dictionary<string, byte[]> providers = ReadStoreFromDisk();
228     Записывает в providers[oidcProvider] значение encryptedToken
229     Вызывает WriteStoreToDisk(providers, _logger)
231   finally
233     Вызывает mutex.ReleaseMutex()
236   Вызывает _logger?.LogInformation("Saved refresh token for '{Provider}': {Fingerprint}", oidcProvider, TokenUtils.Fingerprint(refreshToken))
238   Обработчик исключения — catch (Exception ex)
240     Вызывает _logger?.LogError(ex, "Failed to persist refresh token for provider '{Provider}'", oidcProvider)
```

<a id="sym-15123"></a>

## Dispose

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 244 · method

```
Dispose()
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-15124"></a>

## LocalFree

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 253 · method

```
LocalFree(IntPtr hMem)
```

Явное объявление · строки 253–253

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15125"></a>

## CryptProtectData

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 313 · method

```
CryptProtectData( ref DataBlob pDataIn, string szDataDescr, ref DataBlob pOptionalEntropy, IntPtr pvReserved, IntPtr pPromptStruct, CryptProtectFlags dwFlags, ref DataBlob pDataOut )
```

Явное объявление · строки 313–313

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15126"></a>

## CryptUnprotectData

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 329 · method

```
CryptUnprotectData( ref DataBlob pDataIn, string szDataDescr, ref DataBlob pOptionalEntropy, IntPtr pvReserved, IntPtr pPromptStruct, CryptProtectFlags dwFlags, ref DataBlob pDataOut )
```

Явное объявление · строки 329–329

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15127"></a>

## DoCryptProtectData

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 339 · method

```
DoCryptProtectData(byte[] dataToProtect, string description, byte[] entropy)
```

AST · строки 339–388

```
341 Объявляет — DataBlob dataOut = new();
343 Объявляет — GCHandle dataHandle = GCHandle.Alloc(dataToProtect, GCHandleType.Pinned);
344 Объявляет — GCHandle entropyHandle = GCHandle.Alloc(entropy, GCHandleType.Pinned);
345 Защищённый блок — try
347   Вызывает Marshal.Copy(dataToProtect, 0, dataHandle.AddrOfPinnedObject(), dataToProtect.Length)
348   Вызывает Marshal.Copy(entropy, 0, entropyHandle.AddrOfPinnedObject(), entropy.Length)
350   Объявляет — DataBlob data = new() { cbData = dataToProtect.Length, pbData = dataHandle.AddrOfPinnedObject() };
356   Объявляет — DataBlob entropyBlob = new() { cbData = entropy.Length, pbData = entropyHandle.AddrOfPinnedObject() };
362   Объявляет — CryptProtectFlags flags = 0;
364   Если !CryptProtectData(ref data, description, ref entropyBlob, IntPtr.Zero, IntPtr.Zero, flags, ref dataOut)
366     Выбрасывает исключение — throw new Win32Exception();
369 finally
371   Вызывает dataHandle.Free()
372   Вызывает entropyHandle.Free()
375 Защищённый блок — try
377   Объявляет — byte[] buf = new byte[dataOut.cbData];
378   Вызывает Marshal.Copy(dataOut.pbData, buf, 0, dataOut.cbData)
379   Возвращает buf
381 finally
383   Если dataOut.pbData != IntPtr.Zero
385     Вызывает LocalFree(dataOut.pbData)
```

<a id="sym-15128"></a>

## DoCryptUnprotectData

Source/Programs/Shared/EpicGames.OIDC/WindowsTokenStore.cs, строка 390 · method

```
DoCryptUnprotectData(byte[] dataToDecrypt, string description, byte[] entropy)
```

AST · строки 390–439

```
392 Объявляет — DataBlob dataOut = new();
394 Объявляет — GCHandle dataHandle = GCHandle.Alloc(dataToDecrypt, GCHandleType.Pinned);
395 Объявляет — GCHandle entropyHandle = GCHandle.Alloc(entropy, GCHandleType.Pinned);
396 Защищённый блок — try
398   Вызывает Marshal.Copy(dataToDecrypt, 0, dataHandle.AddrOfPinnedObject(), dataToDecrypt.Length)
399   Вызывает Marshal.Copy(entropy, 0, entropyHandle.AddrOfPinnedObject(), entropy.Length)
401   Объявляет — DataBlob data = new() { cbData = dataToDecrypt.Length, pbData = dataHandle.AddrOfPinnedObject() };
407   Объявляет — DataBlob entropyBlob = new() { cbData = entropy.Length, pbData = entropyHandle.AddrOfPinnedObject() };
413   Объявляет — CryptProtectFlags flags = 0;
415   Если !CryptUnprotectData(ref data, description, ref entropyBlob, IntPtr.Zero, IntPtr.Zero, flags, ref dataOut)
417     Выбрасывает исключение — throw new Win32Exception();
420 finally
422   Вызывает dataHandle.Free()
423   Вызывает entropyHandle.Free()
426 Защищённый блок — try
428   Объявляет — byte[] buf = new byte[dataOut.cbData];
429   Вызывает Marshal.Copy(dataOut.pbData, buf, 0, dataOut.cbData)
430   Возвращает buf
432 finally
434   Если dataOut.pbData != IntPtr.Zero
436     Вызывает LocalFree(dataOut.pbData)
```

<a id="sym-15129"></a>

## OodleException

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 149 · method

```
OodleException(string message)
```

Границы Ctags · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-15130"></a>

## OodleLZ_Compress

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 208 · method

```
OodleLZ_Compress(OodleCompressorType compressor, byte* rawBuf, long rawLen, byte* compBuf, OodleCompressionLevel level, long pOptions, byte[]? dictionaryBase, byte[]? lrm, byte* scratchMem, long scratchSize)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-15130)

<a id="sym-15131"></a>

## OodleLZ_GetCompressedBufferSizeNeeded

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 211 · method

```
OodleLZ_GetCompressedBufferSizeNeeded(OodleCompressorType compressor, long rawSize)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-15131)

<a id="sym-15132"></a>

## OodleLZDecoder_MemorySizeNeeded

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 214 · method

```
OodleLZDecoder_MemorySizeNeeded(OodleCompressorType compressor, long rawLen = -1)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-15132)

<a id="sym-15133"></a>

## OodleLZ_GetCompressScratchMemBound

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 217 · method

```
OodleLZ_GetCompressScratchMemBound(OodleCompressorType compressor, OodleCompressionLevel level, int rawLen, OodleConfigValues configValues)
```

Явное объявление · строки 217–217

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15134"></a>

## OodleLZ_Decompress

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 220 · method

```
OodleLZ_Decompress(byte* compBuf, long compBufSize, byte* rawBuf, long rawLen, OodleLZ_FuzzSafe fuzzSafe = OodleLZ_FuzzSafe.OodleLZ_FuzzSafe_Yes, OodleLZ_CheckCRC checkCRC = OodleLZ_CheckCRC.OodleLZ_CheckCRC_No, OodleLZ_Verbosity verbosity = OodleLZ_Verbosity.OodleLZ_Verbosity_None, byte* decBufBase = null, long decBufSize = 0, long fpCallback = 0, long callbackUserData = 0, byte* decoderMemory = null, long decoderMemorySize = 0, OodleLZ_Decode_ThreadPhase threadPhase = OodleLZ_Decode_ThreadPhase.OodleLZ_Decode_Unthreaded)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-15134)

<a id="sym-15135"></a>

## Oodle_GetConfigValues

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 223 · method

```
Oodle_GetConfigValues(OodleConfigValues configValues)
```

Явное объявление · строки 223–223

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15136"></a>

## Oodle_SetConfigValues

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 226 · method

```
Oodle_SetConfigValues(OodleConfigValues configValues)
```

Явное объявление · строки 226–226

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15137"></a>

## Oodle

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 233 · method

```
Oodle()
```

Границы Ctags · строки 233–238

```
235 Вызывает Oodle_GetConfigValues(s_configValues)
236 Записывает в s_configValues.m_OodleLZ_BackwardsCompatible_MajorVersion значение 9
237 Вызывает Oodle_SetConfigValues(s_configValues)
```

<a id="sym-15138"></a>

## Compress

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 248 · method

```
Compress(OodleCompressorType compressor, ReadOnlySpan<byte> inputData, Span<byte> outputData, OodleCompressionLevel compressionLevel = OodleCompressionLevel.Normal)
```

AST · строки 248–260

```
250 Операция — fixed (byte* rawBufPtr = inputData) fixed (byte* compBufPtr = outputData) { long result = OodleLZ_Compress(compressor, rawBufPtr, inputData.Length, compBufPtr, compressionLevel, 0, null, null, null, 0); if (result == 0) { throw new OodleException($"Unable to compress data (result: {result})"); } return (int)result; }
```

<a id="sym-15139"></a>

## MaximumOutputSize

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 268 · method

```
MaximumOutputSize(OodleCompressorType compressor, int uncompressedLength)
```

AST · строки 268–272

```
270 Объявляет — long bufferSizeNeeded = OodleLZ_GetCompressedBufferSizeNeeded(compressor, uncompressedLength);
271 Возвращает (int)bufferSizeNeeded
```

<a id="sym-15140"></a>

## Decompress

Source/Programs/Shared/EpicGames.Oodle/Oodle.cs, строка 280 · method

```
Decompress(ReadOnlySpan<byte> inputData, Span<byte> outputData)
```

AST · строки 280–292

```
282 Операция — fixed (byte* inputPtr = inputData) fixed (byte* outputPtr = outputData) { long result = OodleLZ_Decompress(inputPtr, inputData.Length, outputPtr, outputData.Length); if (result == 0) { throw new OodleException($"Unable to decompress data (result: {result})"); } return (int)result; }
```

<a id="sym-15141"></a>

## BasePerforceFixtureTest

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 56 · method

```
BasePerforceFixtureTest()
```

Границы Ctags · строки 56–67

```
58 Записывает в LoggerFactory значение Microsoft.Extensions.Logging.LoggerFactory.Create(builder => builder.AddConsole())
62 Записывает в PerforceConnection значение null!
64 Записывает в TestGuid значение Guid.NewGuid().ToString()[..8]
65 Записывает в _clientName значение "test-fixture-" + TestGuid
66 Записывает в TempDir значение CreateTempDir()
```

<a id="sym-15142"></a>

## SetUpPerforceConnection

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 70 · method

```
SetUpPerforceConnection()
```

AST · строки 70–80

```
72 Объявляет — string? serverUrl = Environment.GetEnvironmentVariable(EnvVar);
73 Если serverUrl == null
76   Вызывает Assert.Inconclusive($"P4 fixture server not configured. Set env var {EnvVar} to enable. See {nameof(BasePerforceFixtureTest)}.")
79 Записывает в PerforceConnection значение GetPerforceConnection(serverUrl!)
```

<a id="sym-15143"></a>

## CreateTempDir

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 82 · method

```
CreateTempDir()
```

AST · строки 82–88

```
84 Объявляет — DirectoryReference dir = new(Path.Join(Path.GetTempPath(), "p4-" + _clientName));
85 Вызывает DirectoryReference.CreateDirectory(dir)
86 Записывает в TempDir значение dir
87 Возвращает dir
```

<a id="sym-15144"></a>

## RemoveTempDir

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 91 · method

```
RemoveTempDir()
```

AST · строки 91–94

```
93 Вызывает DeletePerforceDir(TempDir.FullName)
```

<a id="sym-15145"></a>

## DeletePerforceDir

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 96 · method

```
DeletePerforceDir(string dirPath)
```

AST · строки 96–109

```
98 Если Directory.Exists(dirPath)
101   Перебор — foreach (string filePath in Directory.EnumerateFiles(dirPath, "*", SearchOption.AllDirectories))
103     Объявляет — FileInfo fileInfo = new(filePath);
104     Записывает в fileInfo.IsReadOnly значение false
107   Вызывает Directory.Delete(dirPath, true)
```

<a id="sym-15146"></a>

## GetPerforceConnection

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 111 · method

```
GetPerforceConnection(string connectionString)
```

AST · строки 111–114

```
113 Возвращает GetPerforceConnection(connectionString, _clientName, LoggerFactory.CreateLogger<PerforceConnection>())
```

<a id="sym-15147"></a>

## GetPerforceConnection

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 116 · method

```
GetPerforceConnection(string connectionString, string clientName, ILogger logger)
```

AST · строки 116–139

```
118 Записывает в connectionString значение connectionString == UseDefaultMarker ? DefaultUrl : connectionString
119 Объявляет — Uri uri = new(connectionString);
121 Вызывает Assert.AreEqual("p4", uri.Scheme, "P4 fixture server URL must start with p4://")
123 Объявляет — string serverAndPort = $"{uri.Host}:{uri.Port}";
124 Записывает в (string username, string? password) значение GetCredentialsFromUri(uri)
126 Объявляет — PerforceSettings perforceSettings = new(serverAndPort, username) { AppName = "Perforce Test Fixture", ClientName = clientName, PreferNativeClient = true };
133 Если password != null
135   Записывает в perforceSettings.Password значение password
138 Возвращает new PerforceConnection(perforceSettings, logger)
```

<a id="sym-15148"></a>

## GetCredentialsFromUri

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 141 · method

```
GetCredentialsFromUri(Uri uri)
```

AST · строки 141–150

```
143 Если !uri.UserInfo.Contains(':', StringComparison.Ordinal)
145   Возвращает (uri.UserInfo, null)
148 Объявляет — string[] parts = uri.UserInfo.Split(":");
149 Возвращает (parts[0], parts[1])
```

<a id="sym-15149"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 152 · method

```
Dispose()
```

AST · строки 152–156

```
154 Вызывает Dispose(true)
155 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-15150"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce.Fixture/BasePerforceFixtureTest.cs, строка 162 · method

```
Dispose(bool disposing)
```

AST · строки 162–168

```
164 Если disposing
166   Вызывает LoggerFactory.Dispose()
```

<a id="sym-15151"></a>

## DepotFileFixture

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 26 · method

```
DepotFileFixture(string depotFile, string clientFile, string content, int revision)
```

Границы Ctags · строки 26–34

```
28 Записывает в DepotFile значение depotFile
29 Записывает в ClientFile значение clientFile
30 Записывает в Size значение content.Length
31 Записывает в Revision значение revision
32 Записывает в Digest значение PerforceFixture.CalcMd5(content).ToUpperInvariant()
33 Записывает в Content значение content
```

<a id="sym-15152"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 36 · method

```
ToString()
```

AST · строки 36–39

```
38 Возвращает $"DepotFile={DepotFile}, Size={Size}, Revision={Revision}, Digest={Digest}, Content={Content}"
```

<a id="sym-15153"></a>

## ChangelistFixture

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 56 · method

```
ChangelistFixture(int number, string description, List<DepotFileFixture> streamFiles, bool isShelved = false)
```

Границы Ctags · строки 56–62

```
58 Записывает в Number значение number
59 Записывает в Description значение description
60 Записывает в StreamFiles значение streamFiles
61 Записывает в IsShelved значение isShelved
```

<a id="sym-15154"></a>

## AssertDepotFiles

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 68 · method

```
AssertDepotFiles(string clientRoot)
```

AST · строки 68–72

```
70 Записывает в (FileSet actual, FileSet expected) значение GetFileSets(clientRoot)
71 Вызывает AssertFileSets(actual, expected)
```

<a id="sym-15155"></a>

## AssertFileSets

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 79 · method

```
AssertFileSets(FileSet actual, FileSet expected)
```

AST · строки 79–104

```
81 Если !expected.SetEquals(actual)
83   Объявляет — List<(string clientFile, long size, string digest)> expectedList = [.. expected];
84   Объявляет — List<(string clientFile, long size, string digest)> actualList = [.. actual];
86   Вызывает expectedList.Sort()
87   Вызывает actualList.Sort()
89   Вызывает Console.WriteLine("Expected ------------------------------------------------------")
90   Перебор — foreach ((string clientFile, long size, string digest) in expectedList)
92     Вызывает Console.WriteLine($"{clientFile,-20} | {size,5} | {digest}")
95   Вызывает Console.WriteLine("")
96   Вызывает Console.WriteLine("Actual --------------------------------------------------------")
97   Перебор — foreach ((string clientFile, long size, string digest) in actualList)
99     Вызывает Console.WriteLine($"{clientFile,-20} | {size,5} | {digest}")
102   Вызывает Assert.Fail("Files on disk does not match files in stream at given CL")
```

<a id="sym-15156"></a>

## AssertHaveTableAsync

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 111 · method

```
AssertHaveTableAsync(IPerforceConnection perforce, bool useHaveTable = true)
```

AST · строки 111–145

```
113 Объявляет — List<HaveRecord> haveRecords = await perforce.HaveAsync(new FileSpecList(), CancellationToken.None).ToListAsync();
114 Объявляет — HashSet<(string depotFile, int rev)> actual = [.. haveRecords.Select((x) => (x.DepotFile, x.HaveRev))];
115 Объявляет — HashSet<(string depotFile, int rev)> expected = [.. StreamFiles.Select((x) => (x.DepotFile, x.Revision))];
117 Если !useHaveTable
119   Вызывает expected.Clear()
122 Если !expected.SetEquals(actual)
124   Объявляет — List<(string depotFile, int rev)> expectedList = [.. expected];
125   Объявляет — List<(string depotFile, int rev)> actualList = [.. actual];
127   Вызывает expectedList.Sort()
128   Вызывает actualList.Sort()
130   Вызывает Console.WriteLine("Expected ------------------------------------------------------")
131   Перебор — foreach ((string depotFile, int rev) in expectedList)
133     Вызывает Console.WriteLine($"{depotFile,-30} | {rev,5}")
136   Вызывает Console.WriteLine("")
137   Вызывает Console.WriteLine("Actual --------------------------------------------------------")
138   Перебор — foreach ((string depotFile, int rev) in actualList)
140     Вызывает Console.WriteLine($"{depotFile,-30} | {rev,5}")
143   Вызывает Assert.Fail("Files in stream does not match files in client's have table")
```

<a id="sym-15157"></a>

## GetFileSets

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 147 · method

```
GetFileSets(string clientRoot)
```

AST · строки 147–152

```
149 Объявляет — FileSet streamFiles = [.. StreamFiles.Select(x => (x.ClientFile, x.Size, x.Digest))];
150 Объявляет — FileSet localFiles = GetLocalFileSet(clientRoot);
151 Возвращает (localFiles, streamFiles)
```

<a id="sym-15158"></a>

## GetLocalFileSet

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 154 · method

```
GetLocalFileSet(string clientRoot)
```

AST · строки 154–174

```
156 Объявляет — EnumerationOptions options = new() { RecurseSubdirectories = true };
158 Объявляет — FileSet localFiles = [.. Directory.EnumerateFiles(clientRoot, "*", options) .Select(x => Path.GetRelativePath(clientRoot, x)) .Select(x => x.Replace("\\", "/", StringComparison.Ordinal)) .Select(clientFile => { string absPath = Path.Join(clientRoot, clientFile); string content = File.ReadAllText(absPath); // Since content of files in fixture are only single lines, the trick below works to workaround // differences in line endings after sync (client vs server). content = content.Replace("\r\n", "\n", StringComparison.Ordinal); long size = content.Length; return (clientFile, size, PerforceFixture.CalcMd5(content).ToUpperInvariant()); })];
173 Возвращает localFiles
```

<a id="sym-15159"></a>

## GetFiles

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 176 · method

```
GetFiles(string clientRoot)
```

AST · строки 176–188

```
178 Объявляет — EnumerationOptions options = new() { RecurseSubdirectories = true };
179 Объявляет — List<string> localFiles = [.. Directory.EnumerateFiles(clientRoot, "*", options) .Select(x => Path.GetRelativePath(clientRoot, x)) .Select(x => x.Replace("\\", "/", StringComparison.Ordinal))];
182 Объявляет — List<string> streamFiles = [.. StreamFiles.Select(x => x.ClientFile)];
184 Вызывает localFiles.Sort()
185 Вызывает streamFiles.Sort()
187 Возвращает (localFiles, streamFiles)
```

<a id="sym-15160"></a>

## GetFile

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 190 · method

```
GetFile(string depotPath)
```

AST · строки 190–193

```
192 Возвращает new List<DepotFileFixture>(StreamFiles).Find(x => x.DepotFile == depotPath)
```

<a id="sym-15161"></a>

## StreamFixture

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 203 · method

```
StreamFixture(string root, int headCl, IReadOnlyList<ChangelistFixture> changelists)
```

Границы Ctags · строки 203–208

```
205 Записывает в Root значение root
206 Записывает в _changelists значение changelists
207 Записывает в Head значение changelists.FirstOrDefault(x => x.Number == headCl) ?? throw new Exception($"Head CL {headCl} not found")
```

<a id="sym-15162"></a>

## GetChangelist

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 212 · method

```
GetChangelist(int changeNum)
```

AST · строки 212–223

```
214 Перебор — foreach (ChangelistFixture changelist in _changelists)
216   Если changelist.Number == changeNum
218     Возвращает changelist
222 Выбрасывает исключение — throw new Exception($"Change {changeNum} not found in {Root}");
```

<a id="sym-15163"></a>

## CalcMd5

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 327 · method

```
CalcMd5(string content)
```

AST · строки 327–331

```
329 Объявляет — byte[] data = Encoding.ASCII.GetBytes(content);
330 Возвращает Md5Hash.Compute(data).ToString()
```

<a id="sym-15164"></a>

## AssertCacheEquals

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 338 · method

```
AssertCacheEquals(string cacheDir, params string[] digests)
```

AST · строки 338–368

```
340 Объявляет — HashSet<(string cacheId, string digest, long fileSize)> cachedFiles = GetCachedFiles(cacheDir);
342 Объявляет — HashSet<string> actual = [.. cachedFiles.Select(x => x.digest)];
343 Объявляет — HashSet<string> expected = [.. digests];
345 Если !expected.SetEquals(actual)
347   Объявляет — List<string> expectedList = [.. expected];
348   Объявляет — List<string> actualList = [.. actual];
350   Вызывает expectedList.Sort()
351   Вызывает actualList.Sort()
353   Вызывает Console.WriteLine("Expected ------------------------------------------------------")
354   Перебор — foreach (string digest in expectedList)
356     Вызывает Console.WriteLine($"{digest}")
359   Вызывает Console.WriteLine("")
360   Вызывает Console.WriteLine("Actual --------------------------------------------------------")
361   Перебор — foreach (string digest in actual)
363     Вызывает Console.WriteLine($"{digest}")
366   Вызывает Assert.Fail("Digests in cache does not match given list")
```

<a id="sym-15165"></a>

## GetCachedFiles

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceFixture.cs, строка 370 · method

```
GetCachedFiles(string cacheDir)
```

AST · строки 370–393

```
372 Объявляет — EnumerationOptions options = new() { RecurseSubdirectories = true };
374 Возвращает [.. Directory.EnumerateFiles(cacheDir, "*", options) .Select(x => Path.GetRelativePath(cacheDir, x)) .Select(clientFile => { string absPath = Path.Join(cacheDir, clientFile); string content = File.ReadAllText(absPath); // Since content of files in fixture are only single lines, the trick below works to workaround // differences in line endings after sync (client vs server). content = content.Replace("\r\n", "\n", StringComparison.Ordinal); long size = content.Length; string fileName = Path.GetFileName(clientFile); string digest = CalcMd5(content).ToUpperInvariant(); // This is a simplification. The fileName/cache ID can theoretically differ if they collide. // See cache ID implementation in ManagedWorkspace Assert.AreEqual(fileName, digest[..16]); return (fileName, digest, size); })]
```

<a id="sym-15166"></a>

## ServerSnapshot

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 19 · method

```
ServerSnapshot(Dictionary<string, StreamSnapshot> StreamSnapshots)
```

Границы Ctags · строки 19–25

```
21 Вложенное определение — public StreamSnapshot GetStream(string stream)
```

<a id="sym-15167"></a>

## StreamSnapshot

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 27 · method

```
StreamSnapshot(string Name, List<Changelist> Changelists, List<WorkspaceSnapshot> WorkspaceSnapshots)
```

Границы Ctags · строки 27–34

```
29 Вложенное определение — public WorkspaceSnapshot GetWorkspace(int cl, int shelvedCl = -1)
```

<a id="sym-15168"></a>

## Changelist

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 36 · method

```
Changelist(int Change, string Description)
```

Явное объявление · строки 36–36

```
36 Первичный конструктор типа Changelist. При создании экземпляра передаются параметры (int Change, string Description). Вид объявления — record_declaration.
```

<a id="sym-15169"></a>

## WorkspaceFile

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 38 · method

```
WorkspaceFile( string Path, long Size, string Content, string Digest, int Revision )
```

Границы Ctags · строки 38–55

```
46 Вложенное определение — public static WorkspaceFile Create(string path, string content)
```

<a id="sym-15170"></a>

## WorkspaceSnapshot

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 57 · method

```
WorkspaceSnapshot(int Change, int ShelvedChange, HashSet<WorkspaceFile> Files)
```

Границы Ctags · строки 57–103

```
63 Вложенное определение — public void AssertDepotFiles(string clientRoot)
75 Вложенное определение — public static void AssertFileSets(HashSet<WorkspaceFile> actual, HashSet<WorkspaceFile> expected)
```

<a id="sym-15171"></a>

## WorkspaceState

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 105 · method

```
WorkspaceState(string Stream, int Cl, int ShelvedCl = 0, bool RemoveUntracked = true, Action? OnPreSync = null, Action? OnPostSync = null)
```

Явное объявление · строки 105–105

```
105 Первичный конструктор типа WorkspaceState. При создании экземпляра передаются параметры (string Stream, int Cl, int ShelvedCl = 0, bool RemoveUntracked = true, Action? OnPreSync = null, Action? OnPostSync = null). Вид объявления — record_declaration.
```

<a id="sym-15172"></a>

## PerforceSnapshot

Source/Programs/Shared/EpicGames.Perforce.Fixture/PerforceSnapshot.cs, строка 107 · method

```
PerforceSnapshot(PerforceConnection perforce)
```

Границы Ctags · строки 107–249

```
109 Объявляет — public const string SnapshotJsonFile = "snapshot.json";
111 Объявляет — public const string FooMain = "//Foo/Main";
112 Объявляет — public const string FooRelease = "//Foo/Release";
113 Объявляет — public const string FooMainSparseDev = "//Foo/Main-SparseDev";
114 Объявляет — public const string FooMainSparseRel = "//Foo/Main-SparseRel";
116 Объявляет — public static readonly IReadOnlyList<WorkspaceState> FooMainStates = [ // Normal changelists Main(2), Main(3), Main(4), Main(5), Main(6), Main(7), Main(9), // Shelved changelists Main(2, 8), Main(3, 8), Main(7, 8), Main(9, 8) ];
124 Объявляет — public static readonly IReadOnlyList<WorkspaceState> FooReleaseStates = [Release(11), Release(12)];
125 Объявляет — public static readonly IReadOnlyList<WorkspaceState> FooMainSparseDevStates = [SparseDev(9), SparseDev(13)];
127 Объявляет — private static readonly JsonSerializerOptions s_jsonSerializerOptions = new() { WriteIndented = true };
128 Объявляет — private static readonly Lazy<ServerSnapshot> s_serverSnapshot = new(LoadSnapshot);
130 Вложенное определение — public static ServerSnapshot GetSnapshot() => s_serverSnapshot.Value;
131 Вложенное определение — public static WorkspaceState Main(int cl, int shelvedCl = -1) => new(FooMain, cl, shelvedCl);
132 Вложенное определение — public static WorkspaceState Release(int cl, int shelvedCl = -1) => new(FooRelease, cl, shelvedCl);
133 Вложенное определение — public static WorkspaceState SparseDev(int cl, int shelvedCl = -1) => new(FooMainSparseDev, cl, shelvedCl);
135 Вложенное определение — private static ServerSnapshot LoadSnapshot()
149 Вложенное определение — public async Task TakeSnapshotsAsync(string snapshotJsonFile)
165 Вложенное определение — private async Task<StreamSnapshot> TakeStreamSnapshotAsync(string stream, IReadOnlyList<WorkspaceState> streamStates)
175 Вложенное определение — private async Task<WorkspaceSnapshot> TakeWorkspaceSnapshotAsync(WorkspaceState ss)
205 Вложенное определение — public static HashSet<WorkspaceFile> GetLocalFileSet(string clientRoot)
228 Вложенное определение — private async Task<(IPerforceConnection perforce, string clientRoot)> CreateClientAsync(string stream, CancellationToken ct)
```

<a id="sym-15173"></a>

## Main

Source/Programs/Shared/EpicGames.Perforce.Fixture/Program.cs, строка 11 · method

```
Main()
```

AST · строки 11–28

```
13 Вызывает Console.WriteLine("Generate snapshot data from Perforce server for use in tests")
15 Объявляет — string? serverUrl = Environment.GetEnvironmentVariable(BasePerforceFixtureTest.EnvVar);
16 Если serverUrl == null
18   Вызывает Console.WriteLine($"Set env var {BasePerforceFixtureTest.EnvVar} to configure Perforce connection settings")
19   Возвращает 1
22 Объявляет — string guid = Guid.NewGuid().ToString()[..8];
23 Объявляет — string clientName = "p4-snapshot-generator-" + guid;
24 Объявляет — using PerforceConnection perforce = BasePerforceFixtureTest.GetPerforceConnection(serverUrl, clientName, new DefaultConsoleLogger());
25 Объявляет — PerforceSnapshot snapshot = new(perforce);
26 Операция — await snapshot.TakeSnapshotsAsync(PerforceSnapshot.SnapshotJsonFile)
27 Возвращает 0
```

<a id="sym-15174"></a>

## ManagedWorkspaceTest

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 28 · method

```
ManagedWorkspaceTest()
```

Границы Ctags · строки 28–31

```
30 Записывает в _mwLogger значение LoggerFactory.CreateLogger<ManagedWorkspace>()
```

<a id="sym-15175"></a>

## SyncSingleChangelistAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 36 · method

```
SyncSingleChangelistAsync(bool useHaveTable)
```

AST · строки 36–44

```
38 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
39 Операция — await AssertHaveTableFileCountAsync(0)
41 Операция — await SyncAsync(ws, 6)
42 Вызывает Stream.GetChangelist(6).AssertDepotFiles(SyncDir)
43 Операция — await Stream.GetChangelist(6).AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15176"></a>

## OnClean

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 52 · method

```
OnClean(int numFiles, int numDirs)
```

AST · строки 52–58

```
54 Обновляет NumCleans операцией += с 1
55 Обновляет NumFilesDeleted операцией += с numFiles
56 Обновляет NumDirsDeleted операцией += с numDirs
57 Вызывает Console.WriteLine($"Clean performed: numFiles={numFiles} numDirs={numDirs}")
```

<a id="sym-15177"></a>

## Reset

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 60 · method

```
Reset()
```

AST · строки 60–66

```
62 Записывает в NumCleans значение 0
63 Записывает в NumFilesDeleted значение 0
64 Записывает в NumDirsDeleted значение 0
65 Возвращает this
```

<a id="sym-15178"></a>

## Assert

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 68 · method

```
Assert(int expectedCount, int expectedNumFilesCleaned, int expectedNumDirsCleaned)
```

AST · строки 68–74

```
70 Вызывает Microsoft.VisualStudio.TestTools.UnitTesting.Assert.AreEqual(expectedCount, NumCleans)
71 Вызывает Microsoft.VisualStudio.TestTools.UnitTesting.Assert.AreEqual(expectedNumFilesCleaned, NumFilesDeleted)
72 Вызывает Microsoft.VisualStudio.TestTools.UnitTesting.Assert.AreEqual(expectedNumDirsCleaned, NumDirsDeleted)
73 Возвращает this
```

<a id="sym-15179"></a>

## SyncSkipCleanIfPossibleAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 79 · method

```
SyncSkipCleanIfPossibleAsync(bool useHaveTable)
```

AST · строки 79–101

```
81 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
82 Операция — await AssertHaveTableFileCountAsync(0)
84 Объявляет — CleanCounter cc = new();
85 Обновляет ws.OnClean операцией += с cc.OnClean
88 Операция — await SyncAsync(ws, 6, assertFiles: true, useHaveTable: useHaveTable)
89 Вызывает cc.Assert(1, 0, 0).Reset()
92 Операция — await File.WriteAllTextAsync(Path.Join(SyncDir, "build-output.obj"), "somecontent")
95 Операция — await ws.CleanAsync(PerforceConnection, true, CancellationToken.None)
96 Вызывает cc.Assert(1, 1, 0).Reset()
99 Операция — await SyncAsync(ws, 7, assertFiles: true, useHaveTable: useHaveTable)
100 Вызывает cc.Assert(0, 0, 0).Reset()
```

<a id="sym-15180"></a>

## SyncBackwardsToOlderChangelistRemoveUntrackedAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 104 · method

```
SyncBackwardsToOlderChangelistRemoveUntrackedAsync()
```

AST · строки 104–119

```
106 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(true);
108 Операция — await SyncAsync(ws, 6, removeUntracked: false)
109 Вызывает Stream.GetChangelist(6).AssertDepotFiles(SyncDir)
110 Операция — await Stream.GetChangelist(6).AssertHaveTableAsync(PerforceConnection)
112 Операция — await SyncAsync(ws, 7, removeUntracked: false)
113 Вызывает Stream.GetChangelist(7).AssertDepotFiles(SyncDir)
114 Операция — await Stream.GetChangelist(7).AssertHaveTableAsync(PerforceConnection)
116 Операция — await SyncAsync(ws, 6, removeUntracked: false)
117 Вызывает Stream.GetChangelist(6).AssertDepotFiles(SyncDir)
118 Операция — await Stream.GetChangelist(6).AssertHaveTableAsync(PerforceConnection)
```

<a id="sym-15181"></a>

## SyncBackwardsToOlderChangelistAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 124 · method

```
SyncBackwardsToOlderChangelistAsync(bool useHaveTable)
```

AST · строки 124–140

```
126 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
128 Операция — await SyncAsync(ws, 6)
129 Вызывает Stream.GetChangelist(6).AssertDepotFiles(SyncDir)
130 Операция — await Stream.GetChangelist(6).AssertHaveTableAsync(PerforceConnection, useHaveTable)
132 Операция — await SyncAsync(ws, 7)
133 Вызывает Stream.GetChangelist(7).AssertDepotFiles(SyncDir)
134 Операция — await Stream.GetChangelist(7).AssertHaveTableAsync(PerforceConnection, useHaveTable)
137 Операция — await SyncAsync(ws, 6)
138 Вызывает Stream.GetChangelist(6).AssertDepotFiles(SyncDir)
139 Операция — await Stream.GetChangelist(6).AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15182"></a>

## SyncUsingCacheFilesAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 145 · method

```
SyncUsingCacheFilesAsync(bool useHaveTable)
```

AST · строки 145–169

```
147 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
149 Вложенное определение — FileReference GetCacheFilePath(int changeNumber)
155 Перебор — foreach (ChangelistFixture cl in Stream.Changelists)
157   Операция — await SyncAsync(ws, cl.Number, cacheFile: GetCacheFilePath(cl.Number))
158   Вызывает cl.AssertDepotFiles(SyncDir)
159   Операция — await cl.AssertHaveTableAsync(PerforceConnection, useHaveTable)
163 Перебор — foreach (ChangelistFixture cl in Stream.Changelists.Reverse())
165   Операция — await SyncAsync(ws, cl.Number, cacheFile: GetCacheFilePath(cl.Number))
166   Вызывает cl.AssertDepotFiles(SyncDir)
167   Операция — await cl.AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15183"></a>

## SyncWithViewExclusivePathFirstAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 174 · method

```
SyncWithViewExclusivePathFirstAsync(bool useHaveTable)
```

AST · строки 174–189

```
176 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
177 Объявляет — ChangelistFixture cl = Stream.GetChangelist(6);
179 Объявляет — List<string> view = ["-/Data/...", "-/shared.h",];
180 Операция — await ws.SyncAsync(PerforceConnection, StreamName, cl.Number, view, true, false, null, CancellationToken.None)
182 Объявляет — List<DepotFileFixture> filtered = [.. cl.StreamFiles .Where(x => !x.DepotFile.Contains("shared.h", StringComparison.Ordinal)) .Where(x => !x.DepotFile.Contains("Data/", StringComparison.Ordinal))];
186 Объявляет — ChangelistFixture clViewApplied = new(cl.Number, cl.Description, filtered, cl.IsShelved);
187 Вызывает clViewApplied.AssertDepotFiles(SyncDir)
188 Операция — await clViewApplied.AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15184"></a>

## SyncWithViewInclusivePathFirstAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 194 · method

```
SyncWithViewInclusivePathFirstAsync(bool useHaveTable)
```

AST · строки 194–207

```
196 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
197 Объявляет — ChangelistFixture cl = Stream.GetChangelist(6);
199 Объявляет — List<string> view = ["/...", "-/Data/..."];
200 Операция — await ws.SyncAsync(PerforceConnection, StreamName, cl.Number, view, true, false, null, CancellationToken.None)
202 Объявляет — List<DepotFileFixture> filtered = [.. cl.StreamFiles.Where(x => !x.DepotFile.Contains("Data/", StringComparison.Ordinal))];
204 Объявляет — ChangelistFixture clViewApplied = new(cl.Number, cl.Description, filtered, cl.IsShelved);
205 Вызывает clViewApplied.AssertDepotFiles(SyncDir)
206 Операция — await clViewApplied.AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15185"></a>

## PopulateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 212 · method

```
PopulateAsync(bool useHaveTable)
```

AST · строки 212–219

```
214 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
215 Объявляет — List<PopulateRequest> populateRequests = [new PopulateRequest(PerforceConnection, StreamName, [])];
216 Операция — await ws.PopulateAsync(populateRequests, false, CancellationToken.None)
217 Вызывает Stream.LatestChangelist.AssertDepotFiles(SyncDir)
218 Операция — await Stream.LatestChangelist.AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15186"></a>

## PopulateWithViewAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 224 · method

```
PopulateWithViewAsync(bool useHaveTable)
```

AST · строки 224–239

```
226 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
227 Объявляет — List<string> view = ["-/Data/...", "-/shared.h"];
228 Объявляет — ChangelistFixture cl = Stream.LatestChangelist;
229 Объявляет — List<DepotFileFixture> filtered = [.. cl.StreamFiles .Where(x => !x.DepotFile.Contains("shared.h", StringComparison.Ordinal)) .Where(x => !x.DepotFile.Contains("Data/", StringComparison.Ordinal))];
233 Объявляет — List<PopulateRequest> populateRequests = [new PopulateRequest(PerforceConnection, StreamName, view)];
234 Операция — await ws.PopulateAsync(populateRequests, false, CancellationToken.None)
236 Объявляет — ChangelistFixture clViewApplied = new(cl.Number, cl.Description, filtered, cl.IsShelved);
237 Вызывает clViewApplied.AssertDepotFiles(SyncDir)
238 Операция — await clViewApplied.AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15187"></a>

## UnshelveAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 244 · method

```
UnshelveAsync(bool useHaveTable)
```

AST · строки 244–253

```
246 Объявляет — ManagedWorkspace mw = await CreateManagedWorkspaceAsync(useHaveTable);
247 Операция — await SyncAsync(mw, 7)
248 Операция — await mw.UnshelveAsync(PerforceConnection, 8, CancellationToken.None)
249 Вызывает Stream.GetChangelist(8).AssertDepotFiles(SyncDir)
252 Операция — await Stream.GetChangelist(7).AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15188"></a>

## Unshelve_WithDeletedFiles_NextSync_RestoresDeletedFilesAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 258 · method

```
Unshelve_WithDeletedFiles_NextSync_RestoresDeletedFilesAsync(bool useHaveTable)
```

AST · строки 258–274

```
260 Объявляет — ManagedWorkspace mw = await CreateManagedWorkspaceAsync(useHaveTable);
263 Операция — await SyncAsync(mw, 7)
264 Вызывает Stream.GetChangelist(7).AssertDepotFiles(SyncDir)
267 Операция — await mw.UnshelveAsync(PerforceConnection, 8, CancellationToken.None)
268 Вызывает Stream.GetChangelist(8).AssertDepotFiles(SyncDir)
271 Операция — await SyncAsync(mw, 7)
272 Вызывает Stream.GetChangelist(7).AssertDepotFiles(SyncDir)
273 Операция — await Stream.GetChangelist(7).AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15189"></a>

## Caching_SyncingNewChangelist_UnusedFilesMovedToCacheAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 279 · method

```
Caching_SyncingNewChangelist_UnusedFilesMovedToCacheAsync(bool useHaveTable)
```

AST · строки 279–290

```
282 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
283 Операция — await SyncAsync(ws, 7)
286 Операция — await SyncAsync(ws, 1)
289 Вызывает PerforceFixture.AssertCacheEquals(CacheDir, [.. Stream.GetChangelist(7).StreamFiles.Select(x => x.Digest)])
```

<a id="sym-15190"></a>

## Caching_SyncingWithCachedData_FilesPopulatedFromCacheAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 295 · method

```
Caching_SyncingWithCachedData_FilesPopulatedFromCacheAsync(bool useHaveTable)
```

AST · строки 295–307

```
298 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable);
299 Операция — await SyncAsync(ws, 7)
300 Операция — await SyncAsync(ws, 1)
303 Операция — await SyncAsync(ws, 7)
306 Вызывает PerforceFixture.AssertCacheEquals(CacheDir, [])
```

<a id="sym-15191"></a>

## ModTime_NormalSync_PreservesDepotTimestamp_Async

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 312 · method

```
ModTime_NormalSync_PreservesDepotTimestamp_Async(bool useHaveTable)
```

AST · строки 312–325

```
315 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable, true);
318 Операция — await SyncAsync(ws, 7)
321 Объявляет — ChangelistFixture cl = Stream.GetChangelist(7);
322 Объявляет — DepotFileFixture file = cl.GetFile("//Foo/Main/main.cpp")!;
323 Вызывает Assert.IsNotNull(file)
324 Вызывает Assert.AreEqual(await GetDepotFileModTimeAsync(file), GetLocalFileModTime(file))
```

<a id="sym-15192"></a>

## ModTime_CachedSync_PreservesDepotTimestamp_Async

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 330 · method

```
ModTime_CachedSync_PreservesDepotTimestamp_Async(bool useHaveTable)
```

AST · строки 330–345

```
333 Объявляет — ManagedWorkspace ws = await CreateManagedWorkspaceAsync(useHaveTable, true);
334 Операция — await SyncAsync(ws, 7)
335 Операция — await SyncAsync(ws, 1)
338 Операция — await SyncAsync(ws, 7)
341 Объявляет — ChangelistFixture cl = Stream.GetChangelist(7);
342 Объявляет — DepotFileFixture file = cl.GetFile("//Foo/Main/main.cpp")!;
343 Вызывает Assert.IsNotNull(file)
344 Вызывает Assert.AreEqual(await GetDepotFileModTimeAsync(file), GetLocalFileModTime(file))
```

<a id="sym-15193"></a>

## GetLocalFileModTime

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 347 · method

```
GetLocalFileModTime(DepotFileFixture file)
```

AST · строки 347–351

```
349 Объявляет — FileInfo fi = new(Path.Join(SyncDir, file.ClientFile));
350 Возвращает fi.LastWriteTimeUtc
```

<a id="sym-15194"></a>

## GetDepotFileModTimeAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 353 · method

```
GetDepotFileModTimeAsync(DepotFileFixture file)
```

AST · строки 353–358

```
355 Объявляет — List<FStatRecord> fstatRecords = await PerforceConnection.FStatAsync($"{file.DepotFile}#{file.Revision}").ToListAsync();
356 Вызывает Assert.AreEqual(1, fstatRecords.Count)
357 Возвращает fstatRecords[0].HeadModTime
```

<a id="sym-15195"></a>

## FixtureMetadataMatchesServerMetadataAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 361 · method

```
FixtureMetadataMatchesServerMetadataAsync()
```

AST · строки 361–401

```
363 Объявляет — FStatOptions options = FStatOptions.IncludeFileSizes;
365 Объявляет — string fileSpec = "//Foo/Main/...";
366 Объявляет — List<ChangesRecord> submittedChanges = await PerforceConnection.GetChangesAsync(ChangesOptions.None, -1, ChangeStatus.Submitted, fileSpec);
367 Объявляет — List<ChangesRecord> shelvedChanges = await PerforceConnection.GetChangesAsync(ChangesOptions.None, -1, ChangeStatus.Shelved, fileSpec);
368 Перебор — foreach (ChangesRecord cr in submittedChanges.Concat(shelvedChanges).OrderBy(x => x.Number))
370   Объявляет — HashSet<(string clientFile, int rev, long size, string digest)> depotFiles = [];
371   Объявляет — List<FStatRecord> fstatRecords = await PerforceConnection.FStatAsync(options, fileSpec + "@" + cr.Number).ToListAsync();
372   Перебор — foreach (FStatRecord fsr in fstatRecords)
374     Если fsr.HeadAction is FileAction.Add or FileAction.MoveAdd or FileAction.Edit
376       Вызывает depotFiles.Add((fsr.DepotFile!, fsr.HeadRevision, fsr.FileSize, fsr.Digest!))
380   Объявляет — HashSet<(string clientFile, int rev, long size, string digest)> fixtureFiles = [];
381   Объявляет — ChangelistFixture changelist = Stream.GetChangelist(cr.Number);
382   Если changelist.IsShelved
384     Переходит к следующей итерации — continue;
387   Перебор — foreach (DepotFileFixture depotFile in changelist.StreamFiles)
389     Вызывает fixtureFiles.Add((depotFile.DepotFile, depotFile.Revision, depotFile.Size, depotFile.Digest))
392   Вызывает Assert.AreEqual(depotFiles.Count, fixtureFiles.Count)
393   Перебор — foreach ((string clientFile, int rev, long size, string digest) tuple in fixtureFiles)
395     Если !depotFiles.Contains(tuple)
397       Вызывает Assert.Fail("File in fixtures does not exist in depot: " + tuple)
```

<a id="sym-15196"></a>

## ReusePerforceClientWithoutHaveTableAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 404 · method

```
ReusePerforceClientWithoutHaveTableAsync()
```

AST · строки 404–422

```
407 Объявляет — ManagedWorkspace wsWithHave = await CreateManagedWorkspaceAsync(true);
408 Операция — await wsWithHave.SetupAsync(PerforceConnection, StreamName, CancellationToken.None)
409 Объявляет — ChangelistFixture cl = Stream.GetChangelist(6);
410 Операция — await SyncAsync(wsWithHave, cl.Number)
411 Вызывает cl.AssertDepotFiles(SyncDir)
412 Операция — await cl.AssertHaveTableAsync(PerforceConnection)
416 Объявляет — ManagedWorkspace wsWithoutHave = await CreateManagedWorkspaceAsync(false);
417 Операция — await wsWithoutHave.SetupAsync(PerforceConnection, StreamName, CancellationToken.None)
418 Операция — await SyncAsync(wsWithoutHave, cl.Number)
419 Операция — await AssertHaveTableFileCountAsync(0)
420 Операция — await cl.AssertHaveTableAsync(PerforceConnection, useHaveTable: false)
421 Вызывает cl.AssertDepotFiles(SyncDir)
```

<a id="sym-15197"></a>

## CreateManagedWorkspaceAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 424 · method

```
CreateManagedWorkspaceAsync(bool useHaveTable, bool useModTime = false)
```

AST · строки 424–430

```
426 Объявляет — ManagedWorkspaceOptions options = new() { UseHaveTable = useHaveTable, UseModTime = useModTime };
427 Объявляет — ManagedWorkspace ws = await ManagedWorkspace.CreateAsync(Environment.MachineName, TempDir, options, TracerProvider.Default.GetTracer("Test"), _mwLogger, CancellationToken.None);
428 Операция — await ws.SetupAsync(PerforceConnection, StreamName, CancellationToken.None)
429 Возвращает ws
```

<a id="sym-15198"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 432 · method

```
SyncAsync(ManagedWorkspace managedWorkspace, int changeNumber, FileReference? cacheFile = null, bool removeUntracked = true, bool assertFiles = false, bool useHaveTable = true)
```

AST · строки 432–440

```
434 Операция — await managedWorkspace.SyncAsync(PerforceConnection, StreamName, changeNumber, [], removeUntracked, false, cacheFile, CancellationToken.None)
435 Если assertFiles
437   Вызывает Stream.GetChangelist(changeNumber).AssertDepotFiles(SyncDir)
438   Операция — await Stream.GetChangelist(changeNumber).AssertHaveTableAsync(PerforceConnection, useHaveTable)
```

<a id="sym-15199"></a>

## AssertHaveTableFileCountAsync

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/ManagedWorkspaceTest.cs, строка 442 · method

```
AssertHaveTableFileCountAsync(int expected)
```

AST · строки 442–455

```
444 Объявляет — List<HaveRecord> haveRecords = await PerforceConnection.HaveAsync(new FileSpecList(), CancellationToken.None).ToListAsync();
446 Если haveRecords.Count != expected
448   Вызывает Console.WriteLine("Have table contains:")
449   Перебор — foreach (HaveRecord haveRecord in haveRecords)
451     Вызывает Console.WriteLine(haveRecord.DepotFile + "#" + haveRecord.HaveRev)
453   Вызывает Assert.Fail($"Actual have table file count does not match expected count. Actual={haveRecords.Count} Expected={expected}")
```

<a id="sym-15200"></a>

## Basic

Source/Programs/Shared/EpicGames.Perforce.Managed.Tests/StreamTreeBuilderTest.cs, строка 17 · method

```
Basic()
```

AST · строки 17–56

```
19 Объявляет — DepotStreamTreeBuilder builder = new();
20 Вызывает builder.AddFile("/main.cpp", _file1)
21 Вызывает builder.AddFile("Data/data2.bin", _file2)
22 Вызывает builder.AddFile("Data/data3.bin", _file3)
23 Вызывает builder.AddFile("Data/Audio/Samples/data4.bin", _file4)
24 Объявляет — StreamSnapshotFromMemory snapshot = new(builder);
26 Объявляет — StreamTree root = snapshot.Lookup(snapshot.Root);
28 Вызывает Assert.AreEqual(1, root.NameToFile.Count)
29 Вызывает Assert.AreEqual(100, root.NameToFile[new Utf8String("main.cpp")].Length)
31 Вызывает Assert.AreEqual(1, root.NameToTree.Count)
34 Объявляет — StreamTree data = snapshot.Lookup(root.NameToTree[new Utf8String("Data")]);
36 Вызывает Assert.AreEqual(2, data.NameToFile.Count)
37 Вызывает Assert.AreEqual(1, data.NameToTree.Count)
39 Вызывает Assert.AreEqual(_file2.Length, data.NameToFile[new Utf8String("data2.bin")].Length)
40 Вызывает Assert.AreEqual(_file3.Length, data.NameToFile[new Utf8String("data3.bin")].Length)
43 Объявляет — StreamTree audio = snapshot.Lookup(data.NameToTree[new Utf8String("Audio")]);
45 Вызывает Assert.AreEqual(0, audio.NameToFile.Count)
46 Вызывает Assert.AreEqual(1, audio.NameToTree.Count)
49 Объявляет — StreamTree samples = snapshot.Lookup(audio.NameToTree[new Utf8String("Samples")]);
51 Вызывает Assert.AreEqual(1, samples.NameToFile.Count)
52 Вызывает Assert.AreEqual(0, samples.NameToTree.Count)
54 Вызывает Assert.AreEqual(_file4.Length, samples.NameToFile[new Utf8String("data4.bin")].Length)
```

<a id="sym-15201"></a>

## CachedFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 26 · method

```
CachedFileInfo(DirectoryReference cacheDir, FileContentId contentId, ulong cacheId, long length, long lastModifiedTicks, bool readOnly, uint sequenceNumber)
```

Границы Ctags · строки 26–35

```
28 Записывает в CacheDir значение cacheDir
29 Записывает в ContentId значение contentId
30 Записывает в CacheId значение cacheId
31 Записывает в Length значение length
32 Записывает в LastModifiedTicks значение lastModifiedTicks
33 Записывает в ReadOnly значение readOnly
34 Записывает в SequenceNumber значение sequenceNumber
```

<a id="sym-15202"></a>

## CheckIntegrity

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 37 · method

```
CheckIntegrity(ILogger logger)
```

AST · строки 37–64

```
39 Объявляет — FileReference location = GetLocation();
41 Объявляет — FileInfo info = new(location.FullName);
42 Если !info.Exists
44   Вызывает logger.LogWarning("warning: {File} was missing from cache.", location)
45   Возвращает false
47 Если info.Length != Length
49   Вызывает logger.LogWarning("warning: {File} was {Size:n} bytes; expected {ExpectedSize:n} bytes", location, info.Length, Length)
50   Возвращает false
52 Если info.LastWriteTimeUtc.Ticks != LastModifiedTicks
54   Вызывает logger.LogWarning("warning: {File} was last modified at {Time}; expected {ExpectedTime}", location, info.LastWriteTimeUtc, new DateTime(LastModifiedTicks, DateTimeKind.Utc))
55   Возвращает false
57 Если info.Attributes.HasFlag(FileAttributes.ReadOnly) != ReadOnly
59   Вызывает logger.LogWarning("warning: {File} readonly flag is {Flag}; expected {ExpectedFlag}", location, info.Attributes.HasFlag(FileAttributes.ReadOnly), ReadOnly)
60   Возвращает false
63 Возвращает true
```

<a id="sym-15203"></a>

## GetLocation

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 66 · method

```
GetLocation()
```

AST · строки 66–78

```
68 Объявляет — StringBuilder fullName = new(CacheDir.FullName);
69 Вызывает fullName.Append(Path.DirectorySeparatorChar)
70 Вызывает fullName.AppendFormat("{0:X}", (CacheId >> 60) & 0xf)
71 Вызывает fullName.Append(Path.DirectorySeparatorChar)
72 Вызывает fullName.AppendFormat("{0:X}", (CacheId >> 56) & 0xf)
73 Вызывает fullName.Append(Path.DirectorySeparatorChar)
74 Вызывает fullName.AppendFormat("{0:X}", (CacheId >> 62) & 0xf)
75 Вызывает fullName.Append(Path.DirectorySeparatorChar)
76 Вызывает fullName.AppendFormat("{0:X}", CacheId)
77 Возвращает new FileReference(fullName.ToString())
```

<a id="sym-15204"></a>

## ReadCachedFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 83 · method

```
ReadCachedFileInfo(this MemoryReader reader, DirectoryReference cacheDir)
```

AST · строки 83–92

```
85 Объявляет — FileContentId contentId = reader.ReadFileContentId();
86 Объявляет — ulong cacheId = reader.ReadUInt64();
87 Объявляет — long length = reader.ReadInt64();
88 Объявляет — long lastModifiedTicks = reader.ReadInt64();
89 Объявляет — bool readOnly = reader.ReadBoolean();
90 Объявляет — uint sequenceNumber = reader.ReadUInt32();
91 Возвращает new CachedFileInfo(cacheDir, contentId, cacheId, length, lastModifiedTicks, readOnly, sequenceNumber)
```

<a id="sym-15205"></a>

## WriteCachedFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 94 · method

```
WriteCachedFileInfo(this MemoryWriter writer, CachedFileInfo fileInfo)
```

AST · строки 94–102

```
96 Вызывает writer.WriteFileContentId(fileInfo.ContentId)
97 Вызывает writer.WriteUInt64(fileInfo.CacheId)
98 Вызывает writer.WriteInt64(fileInfo.Length)
99 Вызывает writer.WriteInt64(fileInfo.LastModifiedTicks)
100 Вызывает writer.WriteBoolean(fileInfo.ReadOnly)
101 Вызывает writer.WriteUInt32(fileInfo.SequenceNumber)
```

<a id="sym-15206"></a>

## GetSerializedSize

Source/Programs/Shared/EpicGames.Perforce.Managed/CachedFileInfo.cs, строка 104 · method

```
GetSerializedSize(this CachedFileInfo fileInfo)
```

AST · строки 104–107

```
106 Возвращает fileInfo.ContentId.GetSerializedSize() + sizeof(ulong) + sizeof(long) + sizeof(long) + sizeof(byte) + sizeof(uint)
```

<a id="sym-15207"></a>

## FileContentId

Source/Programs/Shared/EpicGames.Perforce.Managed/FileContentId.cs, строка 34 · method

```
FileContentId(Md5Hash digest, Utf8String type)
```

Границы Ctags · строки 34–38

```
36 Записывает в Digest значение digest
37 Записывает в Type значение type
```

<a id="sym-15208"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Perforce.Managed/FileContentId.cs, строка 47 · method

```
GetHashCode()
```

AST · строки 47–50

```
49 Возвращает HashCode.Combine(Digest.GetHashCode(), Type.GetHashCode())
```

<a id="sym-15209"></a>

## ReadFileContentId

Source/Programs/Shared/EpicGames.Perforce.Managed/FileContentId.cs, строка 55 · method

```
ReadFileContentId(this MemoryReader reader)
```

AST · строки 55–60

```
57 Объявляет — Md5Hash digest = reader.ReadMd5Hash();
58 Объявляет — Utf8String type = reader.ReadNullTerminatedUtf8String();
59 Возвращает new FileContentId(digest, type)
```

<a id="sym-15210"></a>

## WriteFileContentId

Source/Programs/Shared/EpicGames.Perforce.Managed/FileContentId.cs, строка 62 · method

```
WriteFileContentId(this MemoryWriter writer, FileContentId fileContentId)
```

AST · строки 62–66

```
64 Вызывает writer.WriteMd5Hash(fileContentId.Digest)
65 Вызывает writer.WriteNullTerminatedUtf8String(fileContentId.Type)
```

<a id="sym-15211"></a>

## GetSerializedSize

Source/Programs/Shared/EpicGames.Perforce.Managed/FileContentId.cs, строка 68 · method

```
GetSerializedSize(this FileContentId fileContentId)
```

AST · строки 68–71

```
70 Возвращает Digest<Md5>.Length + fileContentId.Type.GetNullTerminatedSize()
```

<a id="sym-15212"></a>

## ManagedWorkspaceException

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 29 · method

```
ManagedWorkspaceException(string message)
```

Границы Ctags · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-15213"></a>

## InsufficientSpaceException

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 43 · method

```
InsufficientSpaceException(string message)
```

Границы Ctags · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-15214"></a>

## PopulateRequest

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 75 · method

```
PopulateRequest(IPerforceConnection perforceClient, string streamName, IReadOnlyList<string> view)
```

Границы Ctags · строки 75–80

```
77 Записывает в PerforceClient значение perforceClient
78 Записывает в StreamName значение streamName
79 Записывает в View значение view
```

<a id="sym-15215"></a>

## ManagedWorkspaceOptions

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 99 · method

```
ManagedWorkspaceOptions( int NumParallelSyncThreads, int MaxFileConcurrency, int MaxFileScanConcurrency, long MinScratchSpace, bool UseHaveTable, bool Partitioned, bool PreferNativeClient, bool UseModTime )
```

AST · строки 99–126

```
113 Инициализирует — : this( numParallelSyncThreads ?? GetDefaultThreadCount(4), maxFileConcurrency ?? GetDefaultThreadCount(4), maxFileScanConcurrency ?? GetDefaultThreadCount(4), minScratchSpace, useHaveTable, partitioned, preferNativeClient, useModTime)
122 Пустое тело функции.
```

<a id="sym-15216"></a>

## OnCleanDelegate

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 266 · method

```
OnCleanDelegate(int numFilesDeleted, int numDirsDeleted)
```

Явное объявление · строки 266–266

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-15217"></a>

## ManagedWorkspace

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 282 · method

```
ManagedWorkspace(string hostName, uint nextSequenceNumber, DirectoryReference baseDir, ManagedWorkspaceOptions options, Tracer tracer, ILogger logger)
```

Границы Ctags · строки 282–303

```
285 Записывает в _hostName значение hostName
286 Записывает в _nextSequenceNumber значение nextSequenceNumber
287 Записывает в _tracer значение tracer
288 Записывает в _logger значение logger
289 Записывает в _options значение options
292 Записывает в _baseDir значение baseDir
293 Вызывает DirectoryReference.CreateDirectory(baseDir)
295 Записывает в _cacheDir значение DirectoryReference.Combine(baseDir, "Cache")
296 Вызывает DirectoryReference.CreateDirectory(_cacheDir)
298 Записывает в _workspaceDir значение DirectoryReference.Combine(baseDir, "Sync")
299 Вызывает DirectoryReference.CreateDirectory(_workspaceDir)
302 Записывает в _workspace значение new WorkspaceDirectoryInfo(_workspaceDir)
```

<a id="sym-15218"></a>

## LoadOrCreateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 316 · method

```
LoadOrCreateAsync(string hostName, DirectoryReference baseDir, bool overwrite, ManagedWorkspaceOptions options, Tracer tracer, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 316–338

```
318 Если Exists(baseDir)
320   Защищённый блок — try
322     Возвращает await LoadAsync(hostName, baseDir, options, tracer, logger, cancellationToken)
324     Обработчик исключения — catch (Exception ex)
326       Если overwrite
328         Вызывает logger.LogWarning(ex, "Unable to load existing repository.")
331       Иначе
332         Выбрасывает исключение — throw;
337 Возвращает await CreateAsync(hostName, baseDir, options, tracer, logger, cancellationToken)
```

<a id="sym-15219"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 375 · method

```
CreateAsync(string hostName, DirectoryReference baseDir, ManagedWorkspaceOptions options, Tracer tracer, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 375–395

```
377 Объявляет — using TelemetrySpan span = tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(CreateAsync)}");
378 Вызывает logger.LogInformation("Creating repository at {Location}...", baseDir)
381 Вызывает DirectoryReference.CreateDirectory(baseDir)
382 Вызывает FileUtils.ForceDeleteDirectoryContents(baseDir)
384 Объявляет — ManagedWorkspace repo = new(hostName, 1, baseDir, options, tracer, logger);
385 Операция — await repo.SaveAsync(TransactionState.Clean, cancellationToken)
386 Вызывает repo.CreateCacheHierarchy()
388 Объявляет — FileReference signatureFile = FileReference.Combine(baseDir, SignatureFileName);
389 Область использования — using (BinaryWriter writer = new(File.Open(signatureFile.FullName, FileMode.Create, FileAccess.Write, FileShare.Read)))
391   Вызывает writer.Write(CurrentSignature)
394 Возвращает repo
```

<a id="sym-15220"></a>

## Exists

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 402 · method

```
Exists(DirectoryReference baseDir)
```

AST · строки 402–417

```
404 Объявляет — FileReference signatureFile = FileReference.Combine(baseDir, SignatureFileName);
405 Если FileReference.Exists(signatureFile)
407   Область использования — using (BinaryReader reader = new(File.Open(signatureFile.FullName, FileMode.Open, FileAccess.Read, FileShare.Read)))
409     Объявляет — int signature = reader.ReadInt32();
410     Если signature == CurrentSignature
412       Возвращает true
416 Возвращает false
```

<a id="sym-15221"></a>

## LoadAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 428 · method

```
LoadAsync(string hostName, DirectoryReference baseDir, ManagedWorkspaceOptions options, Tracer tracer, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 428–467

```
430 Объявляет — using TelemetrySpan span = tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(LoadAsync)}");
432 Если !Exists(baseDir)
434   Выбрасывает исключение — throw new FatalErrorException("No valid repository found at {0}", baseDir);
437 Объявляет — FileReference dataFile = FileReference.Combine(baseDir, DataFileName);
438 Вызывает RestoreBackup(dataFile)
440 Объявляет — byte[] data = await FileReference.ReadAllBytesAsync(dataFile, cancellationToken);
441 Объявляет — MemoryReader reader = new(data.AsMemory());
443 Объявляет — int version = reader.ReadInt32();
444 Если version > CurrentVersion
446   Выбрасывает исключение — throw new FatalErrorException("Unsupported data format (version {0}, current {1})", version, CurrentVersion);
449 Объявляет — bool requiresRepair = reader.ReadBoolean();
450 Объявляет — uint nextSequenceNumber = reader.ReadUInt32();
452 Объявляет — ManagedWorkspace repo = new(hostName, nextSequenceNumber, baseDir, options, tracer, logger);
453 Записывает в repo._requiresRepair значение requiresRepair
455 Объявляет — int numTrackedFiles = reader.ReadInt32();
456 Цикл — for (int idx = 0; idx < numTrackedFiles; idx++)
458   Объявляет — CachedFileInfo trackedFile = reader.ReadCachedFileInfo(repo._cacheDir);
459   Вызывает repo._contentIdToTrackedFile.Add(trackedFile.ContentId, trackedFile)
460   Вызывает repo._cacheEntries.Add(trackedFile.CacheId)
463 Вызывает reader.ReadWorkspaceDirectoryInfo(repo._workspace, (ManagedWorkspaceVersion)version)
465 Операция — await repo.RunOptionalCacheRepairAsync(cancellationToken)
466 Возвращает repo
```

<a id="sym-15222"></a>

## SaveAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 472 · method

```
SaveAsync(TransactionState state, CancellationToken cancellationToken)
```

AST · строки 472–498

```
474 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(SaveAsync)}");
477 Объявляет — int serializedSize = sizeof(int) + sizeof(byte) + sizeof(int) + sizeof(int) + _contentIdToTrackedFile.Values.Sum(x => x.GetSerializedSize()) + _workspace.GetSerializedSize();
478 Объявляет — byte[] buffer = new byte[serializedSize];
481 Объявляет — MemoryWriter writer = new(buffer.AsMemory());
482 Вызывает writer.WriteInt32(CurrentVersion)
483 Вызывает writer.WriteBoolean(_requiresRepair || (state != TransactionState.Clean))
484 Вызывает writer.WriteUInt32(_nextSequenceNumber)
485 Вызывает writer.WriteInt32(_contentIdToTrackedFile.Count)
486 Перебор — foreach (CachedFileInfo trackedFile in _contentIdToTrackedFile.Values)
488   Вызывает writer.WriteCachedFileInfo(trackedFile)
490 Вызывает writer.WriteWorkspaceDirectoryInfo(_workspace)
491 Вызывает writer.CheckEmpty()
494 Объявляет — FileReference dataFile = FileReference.Combine(_baseDir, DataFileName);
495 Вызывает BeginTransaction(dataFile)
496 Операция — await FileReference.WriteAllBytesAsync(dataFile, buffer, cancellationToken)
497 Вызывает CompleteTransaction(dataFile)
```

<a id="sym-15223"></a>

## SaveUntrackedStateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 504 · method

```
SaveUntrackedStateAsync(IPerforceConnection connection, bool containsUntrackedFiles, CancellationToken cancellationToken)
```

AST · строки 504–522

```
506 Если connection.Settings.ClientName == null
508   Выбрасывает исключение — throw new ArgumentException("Unable to save untracked state as P4 client name is not set");
511 Объявляет — using MemoryStream ms = new(300);
512 Объявляет — await using BinaryWriter bw = new(ms);
513 Вызывает bw.Write(UntrackedFileVersion)
514 Вызывает bw.Write(connection.Settings.ClientName)
515 Вызывает bw.Write(containsUntrackedFiles)
518 Объявляет — FileReference dataFile = FileReference.Combine(_baseDir, UntrackedStateFileName);
519 Вызывает BeginTransaction(dataFile)
520 Операция — await FileReference.WriteAllBytesAsync(dataFile, ms.ToArray(), cancellationToken)
521 Вызывает CompleteTransaction(dataFile)
```

<a id="sym-15224"></a>

## LoadUntrackedStateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 529 · method

```
LoadUntrackedStateAsync(IPerforceConnection connection, CancellationToken cancellationToken)
```

AST · строки 529–557

```
531 Защищённый блок — try
533   Объявляет — FileReference dataFile = FileReference.Combine(_baseDir, UntrackedStateFileName);
534   Если !File.Exists(dataFile.FullName)
536     Возвращает true
539   Объявляет — byte[] data = await File.ReadAllBytesAsync(dataFile.FullName, cancellationToken);
540   Объявляет — using MemoryStream ms = new(data);
541   Объявляет — using BinaryReader br = new(ms);
543   Объявляет — int version = br.ReadInt32();
544   Если version != UntrackedFileVersion
546     Возвращает true
549   Объявляет — string clientName = br.ReadString();
550   Объявляет — bool containsUntrackedFiles = br.ReadBoolean();
551   Возвращает clientName != connection.Settings.ClientName || containsUntrackedFiles
553   Обработчик исключения — catch (Exception)
555     Возвращает true
```

<a id="sym-15225"></a>

## CleanInternalAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 590 · method

```
CleanInternalAsync(bool removeUntracked, CancellationToken cancellationToken)
```

AST · строки 590–661

```
592 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(CleanInternalAsync)}");
594 Объявляет — FileInfo[] filesToDelete;
595 Объявляет — DirectoryInfo[] directoriesToDelete;
596 Область использования — using (Trace("FindFilesToClean"))
597   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Finding files to clean..."))
599     Объявляет — using TelemetrySpan findFilesSpan = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.FindFilesToClean");
600     Объявляет — Stopwatch timer = Stopwatch.StartNew();
602     Объявляет — (FileInfo[] filesToDelete, DirectoryInfo[] directoriesToDelete) refreshResult = await _workspace.RefreshAsync(removeUntracked, _options.MaxFileScanConcurrency);
603     Записывает в filesToDelete значение refreshResult.filesToDelete
604     Записывает в directoriesToDelete значение refreshResult.directoriesToDelete
605     Вызывает findFilesSpan.SetAttribute("horde.mw.num_delete_files", filesToDelete.Length)
606     Вызывает findFilesSpan.SetAttribute("horde.mw.num_delete_dirs", directoriesToDelete.Length)
608     Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
611 Если filesToDelete.Length > 0 || directoriesToDelete.Length > 0
613   Объявляет — List<string> paths = [ .. directoriesToDelete.Select(x => String.Format("/{0}/...", new DirectoryReference(x).MakeRelativeTo(_workspaceDir).Replace(Path.DirectorySeparatorChar, '/'))), .. filesToDelete.Select(x => String.Format("/{0}", new FileReference(x).MakeRelativeTo(_workspaceDir).Replace(Path.DirectorySeparatorChar, '/'))), ];
619   Объявляет — const int MaxDisplay = 1000;
620   Перебор — foreach (string path in paths.OrderBy(x => x).Take(MaxDisplay))
622     Вызывает _logger.LogInformation("  {Path}", path)
624   Если paths.Count > MaxDisplay
626     Вызывает _logger.LogInformation("  +{NumPaths:n0} more", paths.Count - MaxDisplay)
629   Область использования — using (Trace("CleanFiles"))
630     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Cleaning files..."))
632       Объявляет — using TelemetrySpan cleanSpan = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.CleaningFilesAndDirs");
633       Объявляет — Stopwatch timer = Stopwatch.StartNew();
635       Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileConcurrency, CancellationToken = cancellationToken };
637       Объявляет — using TelemetrySpan cleanFilesSpan = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.CleaningFiles");
638       Операция — await Parallel.ForEachAsync(filesToDelete, options, (fileToDelete, ct) => { FileUtils.ForceDeleteFile(fileToDelete); return ValueTask.CompletedTask; })
646       Объявляет — using TelemetrySpan cleanDirsSpan = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.CleaningDirs");
647       Операция — await Parallel.ForEachAsync(directoriesToDelete, options, (directoryToDelete, ct) => { FileUtils.ForceDeleteDirectory(directoryToDelete); return ValueTask.CompletedTask; })
654       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
657   Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
660 Вызывает OnClean?.Invoke(filesToDelete.Length, directoriesToDelete.Length)
```

<a id="sym-15226"></a>

## ClearAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 666 · method

```
ClearAsync(CancellationToken cancellationToken)
```

AST · строки 666–680

```
668 Объявляет — Stopwatch timer = Stopwatch.StartNew();
670 Вызывает _logger.LogInformation("Clearing workspace...")
671 Область использования — using (Trace("Clear"))
672   Область использования — using (_logger.BeginIndentScope("  "))
674     Операция — await CleanInternalAsync(true, cancellationToken)
675     Операция — await RemoveFilesFromWorkspaceAsync(StreamSnapshot.Empty, cancellationToken)
676     Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
679 Вызывает _logger.LogInformation("Completed in {ElapsedTime}s", $"{timer.Elapsed.TotalSeconds:0.0}")
```

<a id="sym-15227"></a>

## Dump

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 685 · method

```
Dump()
```

AST · строки 685–711

```
687 Объявляет — Stopwatch timer = Stopwatch.StartNew();
689 Вызывает _logger.LogInformation("Dumping repository to log...")
691 Объявляет — WorkspaceFileInfo[] workspaceFiles = [.. _workspace.GetFiles().OrderBy(x => x.GetLocation().FullName)];
692 Если workspaceFiles.Length > 0
694   Вызывает _logger.LogDebug("  Workspace:")
695   Перебор — foreach (WorkspaceFileInfo file in workspaceFiles)
697     Вызывает _logger.LogDebug("    {File,-128} [{ContentId,-48}] [{Length,20:n0}] [{LastModified,20}]{Writable}", file.GetClientPath(), file.ContentId, file._length, file._lastModifiedTicks, file._readOnly ? "" : " [ writable ]")
701 Если _contentIdToTrackedFile.Count > 0
703   Вызывает _logger.LogDebug("  Cache:")
704   Перебор — foreach (KeyValuePair<FileContentId, CachedFileInfo> pair in _contentIdToTrackedFile)
706     Вызывает _logger.LogDebug("    {File,-128} [{ContentId,-48}] [{Length,20:n0}] [{LastModified,20}]{Writable}", pair.Value.GetLocation(), pair.Key, pair.Value.Length, pair.Value.LastModifiedTicks, pair.Value.ReadOnly ? "" : "[ writable ]")
710 Вызывает _logger.LogInformation("Completed in {ElapsedTime}s", $"{timer.Elapsed.TotalSeconds:0.0}")
```

<a id="sym-15228"></a>

## RepairCacheAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 716 · method

```
RepairCacheAsync(CancellationToken cancellationToken)
```

AST · строки 716–751

```
718 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(RepairCacheAsync)}");
720 Область использования — using (Trace("Repair"))
721   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Checking cache..."))
724     Вызывает CreateCacheHierarchy()
726     Объявляет — List<CachedFileInfo> trackedFiles = [.. _contentIdToTrackedFile.Values];
729     Объявляет — const int MaxLoggedMissingFiles = 250;
730     Объявляет — int numMissingFiles = 0;
731     Перебор — foreach (CachedFileInfo trackedFile in trackedFiles)
733       Если !trackedFile.CheckIntegrity((numMissingFiles < MaxLoggedMissingFiles) ? _logger : NullLogger.Instance)
735         Вызывает RemoveTrackedFile(trackedFile)
736         Операция — numMissingFiles++
739     Если numMissingFiles > MaxLoggedMissingFiles
741       Вызывает _logger.LogWarning("+ {Count} more", numMissingFiles - MaxLoggedMissingFiles)
745     Записывает в _requiresRepair значение false
747     Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
749     Записывает в status.Progress значение "Done"
```

<a id="sym-15229"></a>

## RevertAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 756 · method

```
RevertAsync(IPerforceConnection perforceClient, CancellationToken cancellationToken)
```

AST · строки 756–763

```
758 Объявляет — Stopwatch timer = Stopwatch.StartNew();
760 Операция — await RevertInternalAsync(perforceClient, cancellationToken)
762 Вызывает _logger.LogInformation("Completed in {ElapsedTime}s", $"{timer.Elapsed.TotalSeconds:0.0}")
```

<a id="sym-15230"></a>

## RunOptionalCacheRepairAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 768 · method

```
RunOptionalCacheRepairAsync(CancellationToken cancellationToken)
```

AST · строки 768–774

```
770 Если _requiresRepair
772   Операция — await RepairCacheAsync(cancellationToken)
```

<a id="sym-15231"></a>

## PurgeAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 781 · method

```
PurgeAsync(long maxSize, CancellationToken cancellationToken)
```

AST · строки 781–807

```
783 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(PurgeAsync)}");
784 Вызывает _logger.LogInformation("Purging cache (limit {MaxSize:n0} bytes)...", maxSize)
785 Область использования — using (Trace("Purge"))
786   Область использования — using (_logger.BeginIndentScope("  "))
788     Объявляет — List<CachedFileInfo> cachedFiles = [.. _contentIdToTrackedFile.Values.OrderBy(x => x.SequenceNumber)];
790     Объявляет — int numRemovedFiles = 0;
791     Объявляет — long totalSize = cachedFiles.Sum(x => x.Length);
793     Цикл с условием — while (maxSize < totalSize && numRemovedFiles < cachedFiles.Count)
795       Объявляет — CachedFileInfo file = cachedFiles[numRemovedFiles];
797       Вызывает RemoveTrackedFile(file)
798       Обновляет totalSize операцией -= с file.Length
800       Операция — numRemovedFiles++
803     Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
805     Вызывает _logger.LogInformation("{NumFilesRemoved} files removed, {NumFilesRemaining} files remaining, new size {NewSize:n0} bytes.", numRemovedFiles, cachedFiles.Count - numRemovedFiles, totalSize)
```

<a id="sym-15232"></a>

## SetupAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 815 · method

```
SetupAsync(IPerforceConnection perforceClient, string streamName, CancellationToken cancellationToken)
```

AST · строки 815–818

```
817 Операция — await UpdateClientAsync(perforceClient, streamName, cancellationToken)
```

<a id="sym-15233"></a>

## StatsAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 823 · method

```
StatsAsync(IPerforceConnection perforceClient, List<string> streamNames, List<string> view, CancellationToken cancellationToken)
```

AST · строки 823–926

```
825 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(StatsAsync)}");
827 Вызывает _logger.LogInformation("Finding stats for {NumStreams} streams", streamNames.Count)
828 Область использования — using (_logger.BeginIndentScope("  "))
831   Объявляет — Tuple<int, StreamSnapshot>[] streamState = new Tuple<int, StreamSnapshot>[streamNames.Count];
832   Цикл — for (int idx = 0; idx < streamNames.Count; idx++)
834     Объявляет — string streamName = streamNames[idx];
835     Вызывает _logger.LogInformation("Finding contents of {StreamName}:", streamName)
837     Область использования — using (_logger.BeginIndentScope("  "))
839       Вызывает _createdClients.Remove(perforceClient.Settings.ClientName!)
841       Операция — await UpdateClientAsync(perforceClient, streamName, cancellationToken)
843       Объявляет — int changeNumber = await GetLatestClientChangeAsync(perforceClient, cancellationToken);
844       Вызывает _logger.LogInformation("Latest change is CL {ChangeNumber}", changeNumber)
846       Операция — await RevertInternalAsync(perforceClient, cancellationToken)
847       Операция — await ClearClientHaveTableAsync(perforceClient, cancellationToken)
848       Операция — await UpdateClientHaveTableAsync(perforceClient, changeNumber, view, cancellationToken)
850       Объявляет — StreamSnapshot contents = await FindClientContentsAsync(perforceClient, changeNumber, cancellationToken);
851       Записывает в streamState[idx] значение Tuple.Create(changeNumber, contents)
853       Вызывает GC.Collect()
858   Область использования — using (Trace("Stats"))
859     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Finding usage stats..."))
861       Объявляет — Stopwatch timer = Stopwatch.StartNew();
864       Объявляет — HashSet<FileContentId>[] filesInStream = new HashSet<FileContentId>[streamNames.Count];
865       Цикл — for (int idx = 0; idx < streamNames.Count; idx++)
867         Объявляет — List<StreamFile> files = streamState[idx].Item2.GetFiles();
868         Записывает в filesInStream[idx] значение [.. files.Select(x => x.ContentId)]
872       Объявляет — string[][] cells = new string[streamNames.Count + 1][];
873       Цикл — for (int idx = 0; idx < cells.Length; idx++)
875         Записывает в cells[idx] значение new string[streamNames.Count + 1]
877       Записывает в cells[0][0] значение ""
878       Цикл — for (int idx = 0; idx < streamNames.Count; idx++)
880         Записывает в cells[idx + 1][0] значение streamNames[idx]
881         Записывает в cells[0][idx + 1] значение streamNames[idx]
885       Цикл — for (int rowIdx = 0; rowIdx < streamNames.Count; rowIdx++)
887         Объявляет — List<StreamFile> files = streamState[rowIdx].Item2.GetFiles();
888         Цикл — for (int colIdx = 0; colIdx < streamNames.Count; colIdx++)
890           Объявляет — long diffSize = files.Where(x => !filesInStream[colIdx].Contains(x.ContentId)).Sum(x => x.Length);
891           Записывает в cells[rowIdx + 1][colIdx + 1] значение String.Format("{0:0.0}mb", diffSize / (1024.0 * 1024.0))
896       Объявляет — int[] colWidths = new int[streamNames.Count + 1];
897       Цикл — for (int colIdx = 0; colIdx < streamNames.Count + 1; colIdx++)
899         Цикл — for (int rowIdx = 0; rowIdx < streamNames.Count + 1; rowIdx++)
901           Записывает в colWidths[colIdx] значение Math.Max(colWidths[colIdx], cells[rowIdx][colIdx].Length)
906       Вызывает _logger.LogInformation("")
907       Вызывает _logger.LogInformation("Each row shows the size of files in a stream which are unique to that stream compared to each column:")
908       Вызывает _logger.LogInformation("")
909       Цикл — for (int rowIdx = 0; rowIdx < streamNames.Count + 1; rowIdx++)
911         Объявляет — StringBuilder row = new();
912         Цикл — for (int colIdx = 0; colIdx < streamNames.Count + 1; colIdx++)
914           Объявляет — string cell = cells[rowIdx][colIdx];
915           Вызывает row.Append(' ', colWidths[colIdx] - cell.Length)
916           Вызывает row.Append(cell)
917           Вызывает row.Append(" | ")
919         Вызывает _logger.LogInformation("{Row}", row.ToString())
921       Вызывает _logger.LogInformation("")
923       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
```

<a id="sym-15234"></a>

## StatusAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 931 · method

```
StatusAsync()
```

AST · строки 931–966

```
933 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(StatusAsync)}");
936 Вызывает _logger.LogInformation("Cache contains {NumFiles:n0} files, {TotalSize:n1}mb", _contentIdToTrackedFile.Count, _contentIdToTrackedFile.Values.Sum(x => x.Length) / (1024.0 * 1024.0))
937 Вызывает _logger.LogInformation("Stage contains {NumFiles:n0} files, {TotalSize:n1}mb", _workspace.GetFiles().Count, _workspace.GetFiles().Sum(x => x._length) / (1024.0 * 1024.0))
940 Объявляет — string[] differences = await _workspace.FindDifferencesAsync(_options.MaxFileScanConcurrency);
941 Если differences.Length > 0
943   Вызывает _logger.LogInformation("Local changes:")
944   Перебор — foreach (string difference in differences)
946     Если difference.StartsWith('+')
948       Записывает в Console.ForegroundColor значение ConsoleColor.Green
950     Иначе
950       Если difference.StartsWith('-')
952         Записывает в Console.ForegroundColor значение ConsoleColor.Red
954       Иначе
954         Если difference.StartsWith('!')
956           Записывает в Console.ForegroundColor значение ConsoleColor.Yellow
959         Иначе
960           Вызывает Console.ResetColor()
962     Вызывает _logger.LogInformation("  {Line}", difference)
964   Вызывает Console.ResetColor()
```

<a id="sym-15235"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 979 · method

```
SyncAsync(IPerforceConnection perforce, string streamName, int changeNumber, IReadOnlyList<string> view, bool removeUntracked, bool fakeSync, FileReference? cacheFile, CancellationToken cancellationToken)
```

AST · строки 979–1054

```
981 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(SyncAsync)}");
982 Вызывает span.SetAttribute("horde.mw.use_have_table", _options.UseHaveTable)
984 Объявляет — Stopwatch timer = Stopwatch.StartNew();
985 Если changeNumber == -1
987   Вызывает _logger.LogInformation("Syncing to {StreamName} at latest (removeUntracked={RemoveUntracked})", streamName, removeUntracked)
990 Иначе
991   Вызывает _logger.LogInformation("Syncing to {StreamName} at CL {CL} (removeUntracked={RemoveUntracked})", streamName, changeNumber, removeUntracked)
994 Область использования — using (_logger.WithProperty("useHaveTable", _options.UseHaveTable).BeginScope())
995   Область использования — using (_logger.BeginIndentScope("  "))
998     Операция — await UpdateClientAsync(perforce, streamName, cancellationToken)
1001     Если changeNumber == -1
1003       Записывает в changeNumber значение await GetLatestClientChangeAsync(perforce, cancellationToken)
1006     Если _options.UseHaveTable
1009       Операция — await RevertInternalAsync(perforce, cancellationToken)
1012       Объявляет — Task updateHaveTableTask = Task.Run(() => UpdateClientHaveTableAsync(perforce, changeNumber, view, cancellationToken), cancellationToken);
1015       Объявляет — bool containsUntrackedFiles = await LoadUntrackedStateAsync(perforce, cancellationToken);
1016       Если containsUntrackedFiles
1018         Операция — await CleanInternalAsync(removeUntracked, cancellationToken)
1023       Операция — await SaveUntrackedStateAsync(perforce, true, cancellationToken)
1026       Операция — await updateHaveTableTask
1030     Объявляет — StreamSnapshot? contents;
1031     Если cacheFile == null
1033       Если _options.UseHaveTable
1035         Записывает в contents значение await FindClientContentsAsync(perforce, changeNumber, cancellationToken)
1038       Иначе
1039         Записывает в contents значение await FindClientContentsWithoutHaveTableAsync(perforce, streamName, view, changeNumber, cancellationToken)
1043     Иначе
1044       Записывает в contents значение await TryLoadClientContentsAsync(cacheFile, new Utf8String(streamName), cancellationToken)
1045       Обновляет contents операцией ??= с await FindAndSaveClientContentsAsync(perforce, new Utf8String(streamName), view, changeNumber, cacheFile, cancellationToken)
1049     Операция — await RemoveFilesFromWorkspaceAsync(contents, cancellationToken)
1050     Операция — await AddFilesToWorkspaceAsync(perforce, contents, fakeSync, cancellationToken)
1053 Вызывает _logger.LogInformation("Completed in {ElapsedTime}s", $"{timer.Elapsed.TotalSeconds:0.0}")
```

<a id="sym-15236"></a>

## UnshelveAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1060 · method

```
UnshelveAsync(IPerforceConnection perforce, int unshelveChangelist, CancellationToken cancellationToken)
```

AST · строки 1060–1154

```
1062 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(UnshelveAsync)}");
1067 Объявляет — Stopwatch timer = Stopwatch.StartNew();
1068 Вызывает _logger.LogInformation("Unshelving changelist {Change}...", unshelveChangelist)
1071 Объявляет — List<DescribeRecord> records = await perforce.DescribeAsync(DescribeOptions.Shelved, -1, [unshelveChangelist], cancellationToken);
1072 Если records.Count != 1
1074   Выбрасывает исключение — throw new PerforceException($"Changelist {unshelveChangelist} is not shelved");
1076 Объявляет — DescribeRecord lastRecord = records[0];
1077 Если lastRecord.Files.Count == 0
1079   Выбрасывает исключение — throw new PerforceException($"Changelist {unshelveChangelist} does not contain any shelved files");
1083 Объявляет — List<PerforceResponse<WhereRecord>> whereResponseList = await perforce.TryWhereAsync(lastRecord.Files.Select(x => x.DepotFile).ToArray(), cancellationToken).ToListAsync(cancellationToken);
1084 Объявляет — Dictionary<string, WhereRecord> whereRecords = whereResponseList.Where(x => x.Succeeded).Select(x => x.Data).ToDictionary(x => x.DepotFile, x => x, StringComparer.OrdinalIgnoreCase);
1087 Объявляет — List<WhereRecord> deleteFiles = [];
1088 Объявляет — List<WhereRecord> writeFiles = [];
1089 Перебор — foreach (DescribeFileRecord fileRecord in lastRecord.Files)
1091   Объявляет — WhereRecord? whereRecord = null;
1092   Если whereRecords.TryGetValue(fileRecord.DepotFile, out whereRecord) == false
1094     Вызывает _logger.LogInformation("Unable to get location of {File} in current workspace; ignoring.", fileRecord.DepotFile)
1095     Переходит к следующей итерации — continue;
1098   Выбор ветви — switch (fileRecord.Action)
1099     Операция — { case FileAction.Delete: case FileAction.MoveDelete: deleteFiles.Add(whereRecord); break; case FileAction.Add: case FileAction.Edit: case FileAction.MoveAdd: case FileAction.Branch: case FileAction.Integrate: writeFiles.Add(whereRecord); break; default: throw new Exception($"Unknown action '{fileRecord.Action}' for shelved file {fileRecord.DepotFile}"); }
1116 Если !_createdClients.TryGetValue(perforce.Settings.ClientName!, out ClientRecord? perforceClient)
1118   Выбрасывает исключение — throw new Exception($"Unknown client {perforce.Settings.ClientName}");
1122 Объявляет — List<WhereRecord> invalidateFiles = [..writeFiles, ..deleteFiles];
1123 Если invalidateFiles.Count > 0
1125   Вызывает _logger.LogInformation("Invalidating {NumFiles} files in tracked workspace", invalidateFiles.Count)
1126   Перебор — foreach (WhereRecord file in invalidateFiles)
1128     Объявляет — string path = Regex.Replace(file.ClientFile, "^//[^/]+/", "");
1129     Вызывает _workspace.AddFile(new Utf8String(path), 0, 0, false, new FileContentId(Md5Hash.Zero, default))
1131   Операция — await SaveAsync(TransactionState.Clean, CancellationToken.None)
1135 Перебор — foreach (WhereRecord deleteFile in deleteFiles)
1137   Объявляет — string localPath = deleteFile.Path;
1138   Если File.Exists(localPath)
1140     Вызывает _logger.LogInformation("  Deleting {LocalPath}", localPath)
1141     Вызывает FileUtils.ForceDeleteFile(localPath)
1146 Вызывает _logger.LogInformation("Writing files from shelved changelist {Change}", unshelveChangelist)
1147 Объявляет — PerforceResponseList<PrintRecord> printResponse = await perforce.TryPrintAsync($"{perforceClient.Root}{Path.DirectorySeparatorChar}...", $"//{perforceClient.Name}/...@={unshelveChangelist}", cancellationToken);
1148 Если !printResponse.Succeeded
1150   Вызывает _logger.LogWarning("Unable to print shelved changelist: {Error}", printResponse.FirstError?.ToString())
1153 Вызывает _logger.LogInformation("Completed in {TimeSeconds}s", $"{timer.Elapsed.TotalSeconds:0.0}")
```

<a id="sym-15237"></a>

## PopulateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1159 · method

```
PopulateAsync(List<PopulateRequest> requests, bool fakeSync, CancellationToken cancellationToken)
```

AST · строки 1159–1167

```
1161 Вызывает _logger.LogInformation("Populating with {NumStreams} streams", requests.Count)
1162 Область использования — using (_logger.BeginIndentScope("  "))
1164   Объявляет — Tuple<int, StreamSnapshot>[] streamState = await PopulateCleanAsync(requests, cancellationToken);
1165   Операция — await PopulateSyncAsync(requests, streamState, fakeSync, cancellationToken)
```

<a id="sym-15238"></a>

## PopulateCleanAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1172 · method

```
PopulateCleanAsync(List<PopulateRequest> requests, CancellationToken cancellationToken)
```

AST · строки 1172–1272

```
1174 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(PopulateCleanAsync)}");
1177 Перебор — foreach (PopulateRequest request in requests)
1179   Объявляет — using IPerforceConnection perforce = await request.PerforceClient.WithoutClientAsync();
1181   Объявляет — PerforceResponse<ClientRecord> response = await perforce.TryGetClientAsync(request.PerforceClient.Settings.ClientName!, cancellationToken);
1182   Если response.Succeeded
1184     Операция — await RevertInternalAsync(request.PerforceClient, cancellationToken)
1189 Операция — await CleanAsync(null, true, cancellationToken)
1192 Объявляет — Tuple<int, StreamSnapshot>[] streamState = new Tuple<int, StreamSnapshot>[requests.Count];
1193 Цикл — for (int idx = 0; idx < requests.Count; idx++)
1195   Объявляет — PopulateRequest request = requests[idx];
1196   Объявляет — string streamName = request.StreamName;
1197   Вызывает _logger.LogInformation("Finding contents of {StreamName}:", streamName)
1199   Область использования — using (_logger.BeginIndentScope("  "))
1201     Операция — await DeleteClientAsync(request.PerforceClient, cancellationToken)
1202     Операция — await UpdateClientAsync(request.PerforceClient, streamName, cancellationToken)
1204     Объявляет — int changeNumber = await GetLatestClientChangeAsync(request.PerforceClient, cancellationToken);
1205     Вызывает _logger.LogInformation("Latest change is CL {CL}", changeNumber)
1207     Если _options.UseHaveTable
1209       Операция — await UpdateClientHaveTableAsync(request.PerforceClient, changeNumber, request.View, cancellationToken)
1211       Объявляет — StreamSnapshot contents = await FindClientContentsAsync(request.PerforceClient, changeNumber, cancellationToken);
1212       Записывает в streamState[idx] значение Tuple.Create(changeNumber, contents)
1215     Иначе
1216       Объявляет — StreamSnapshot contents = await FindClientContentsWithoutHaveTableAsync(request.PerforceClient, streamName, request.View, changeNumber, cancellationToken);
1217       Записывает в streamState[idx] значение Tuple.Create(changeNumber, contents)
1220     Вызывает GC.Collect()
1225 Если requests.Count > 0
1227   Операция — await RemoveFilesFromWorkspaceAsync(streamState[0].Item2, cancellationToken)
1231 Область использования — using (Trace("UpdateCache"))
1232   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Updating cache..."))
1234     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1236     Объявляет — HashSet<FileContentId> commonContentIds = [];
1237     Объявляет — Dictionary<FileContentId, long> contentIdToLength = [];
1238     Цикл — for (int idx = 0; idx < requests.Count; idx++)
1240       Объявляет — List<StreamFile> files = streamState[idx].Item2.GetFiles();
1241       Перебор — foreach (StreamFile file in files)
1243         Записывает в contentIdToLength[file.ContentId] значение file.Length
1246       Если idx == 0
1248         Вызывает commonContentIds.UnionWith(files.Select(x => x.ContentId))
1251       Иначе
1252         Вызывает commonContentIds.IntersectWith(files.Select(x => x.ContentId))
1256     Объявляет — List<CachedFileInfo> trackedFiles = [.. _contentIdToTrackedFile.Values];
1257     Перебор — foreach (CachedFileInfo trackedFile in trackedFiles)
1259       Если !contentIdToLength.ContainsKey(trackedFile.ContentId)
1261         Вызывает RemoveTrackedFile(trackedFile)
1265     Вызывает GC.Collect()
1267     Объявляет — double totalSize = contentIdToLength.Sum(x => x.Value) / (1024.0 * 1024.0);
1268     Записывает в status.Progress значение String.Format("{0:n1}mb total, {1:n1}mb differences ({2:0.0}s)", totalSize, totalSize - commonContentIds.Sum(x => contentIdToLength[x]) / (1024.0 * 1024.0), timer.Elapsed.TotalSeconds)
1271 Возвращает streamState
```

<a id="sym-15239"></a>

## PopulateSyncAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1277 · method

```
PopulateSyncAsync(List<PopulateRequest> requests, Tuple<int, StreamSnapshot>[] streamState, bool fakeSync, CancellationToken cancellationToken)
```

AST · строки 1277–1307

```
1279 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(PopulateSyncAsync)}");
1282 Цикл — for (int idx = 0; idx < requests.Count; idx++)
1284   Объявляет — PopulateRequest request = requests[idx];
1285   Объявляет — string streamName = request.StreamName;
1286   Вызывает _logger.LogInformation("Syncing files for {StreamName}:", streamName)
1288   Область использования — using (_logger.BeginIndentScope("  "))
1290     Если _options.UseHaveTable
1292       Операция — await DeleteClientAsync(request.PerforceClient, cancellationToken)
1293       Операция — await UpdateClientAsync(request.PerforceClient, streamName, cancellationToken)
1295       Объявляет — int changeNumber = streamState[idx].Item1;
1296       Операция — await UpdateClientHaveTableAsync(request.PerforceClient, changeNumber, requests[idx].View, cancellationToken)
1299     Объявляет — StreamSnapshot contents = streamState[idx].Item2;
1300     Операция — await RemoveFilesFromWorkspaceAsync(contents, cancellationToken)
1301     Операция — await AddFilesToWorkspaceAsync(request.PerforceClient, contents, fakeSync, cancellationToken)
1306 Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
```

<a id="sym-15240"></a>

## DeleteClientAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1319 · method

```
DeleteClientAsync(IPerforceConnection perforceClient, CancellationToken cancellationToken)
```

AST · строки 1319–1338

```
1321 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(DeleteClientAsync)}");
1322 Вложенное определение — async Task DeleteAsync(string clientName)
1337 Операция — await DeleteAsync(perforceClient.Settings.ClientName!)
```

<a id="sym-15241"></a>

## GetOrCreateClientAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1340 · method

```
GetOrCreateClientAsync(IPerforceConnection perforceClient, string streamName, CancellationToken cancellationToken)
```

AST · строки 1340–1392

```
1342 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(GetOrCreateClientAsync)}");
1343 Объявляет — string clientName = perforceClient.Settings.ClientName!;
1344 Если _createdClients.TryGetValue(clientName, out ClientRecord? client) && client.Stream == streamName
1346   Возвращает client
1349 Записывает в client значение new ClientRecord(clientName, perforceClient.Settings.UserName!, _workspaceDir.FullName)
1350 Записывает в client.Host значение _hostName
1351 Записывает в client.Stream значение streamName
1353 Если _options.UseModTime
1355   Записывает в client.Options значение ClientOptions.ModTime
1358 Если _options.Partitioned
1362   Записывает в client.Type значение _options.UseHaveTable ? "partitioned" : "readonly"
1365 Вызывает _logger.LogInformation("Using client {ClientName} (Host: {HostName}, Stream: {StreamName}, Type: {Type}, Root: {Path})", client.Name, client.Host, client.Stream, client.Type ?? "full", client.Root)
1367 Область использования — using (Trace("UpdateClient"))
1368   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Updating client..."))
1370     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1372     Объявляет — using IPerforceConnection perforce = await perforceClient.WithoutClientAsync();
1374     Объявляет — PerforceResponse response = await perforce.TryCreateClientAsync(client, cancellationToken);
1375     Если !response.Succeeded
1377       Операция — await perforceClient.TryDeleteClientAsync(DeleteClientOptions.None, clientName, cancellationToken)
1378       Операция — await perforceClient.CreateClientAsync(client, cancellationToken)
1381     Если !_options.UseHaveTable
1384       Операция — await UpdateHaveTablePathAsync(perforceClient, $"//{clientName}/...#0", _tracer, cancellationToken)
1387     Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
1389 Записывает в _createdClients[clientName] значение client
1391 Возвращает client
```

<a id="sym-15242"></a>

## UpdateClientAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1400 · method

```
UpdateClientAsync(IPerforceConnection perforceClient, string streamName, CancellationToken cancellationToken)
```

AST · строки 1400–1411

```
1402 Операция — await GetOrCreateClientAsync(perforceClient, streamName, cancellationToken)
1405 Объявляет — FileReference configFile = FileReference.Combine(_baseDir, "p4.ini");
1406 Область использования — using (StreamWriter writer = new(configFile.FullName))
1408   Операция — await writer.WriteLineAsync($"P4PORT={perforceClient.Settings.ServerAndPort}")
1409   Операция — await writer.WriteLineAsync($"P4CLIENT={perforceClient.Settings.ClientName}")
```

<a id="sym-15243"></a>

## GetLatestChangeAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1420 · method

```
GetLatestChangeAsync(IPerforceConnection perforceClient, string streamName, CancellationToken cancellationToken)
```

AST · строки 1420–1427

```
1423 Операция — await UpdateClientAsync(perforceClient, streamName, cancellationToken)
1426 Возвращает await GetLatestClientChangeAsync(perforceClient, cancellationToken)
```

<a id="sym-15244"></a>

## GetLatestClientChangeAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1435 · method

```
GetLatestClientChangeAsync(IPerforceConnection perforceClient, CancellationToken cancellationToken)
```

AST · строки 1435–1454

```
1437 Объявляет — int changeNumber;
1438 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(GetLatestClientChangeAsync)}");
1439 Область использования — using (Trace("FindChange"))
1440   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Finding latest change..."))
1442     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1444     Объявляет — List<ChangesRecord> changes = await perforceClient.GetChangesAsync(ChangesOptions.None, 1, ChangeStatus.Submitted, new[] { String.Format("//{0}/...", perforceClient.Settings.ClientName) }, cancellationToken);
1445     Если changes.Count == 0
1447       Выбрасывает исключение — throw new ManagedWorkspaceException($"Unable to find latest change; no changes in view for {perforceClient.Settings.ClientName}.");
1449     Записывает в changeNumber значение changes[0].Number
1451     Записывает в status.Progress значение String.Format("CL {0} ({1:0.0}s)", changeNumber, timer.Elapsed.TotalSeconds)
1453 Возвращает changeNumber
```

<a id="sym-15245"></a>

## RevertInternalAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1461 · method

```
RevertInternalAsync(IPerforceConnection perforceClient, CancellationToken cancellationToken)
```

AST · строки 1461–1500

```
1463 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(RevertInternalAsync)}");
1464 Область использования — using (Trace("Revert"))
1465   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Reverting changes..."))
1467     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1470     Объявляет — List<OpenedRecord> openedFilesResponse = await perforceClient.OpenedAsync(OpenedOptions.ShortOutput, -1, perforceClient.Settings.ClientName!, null, 1, FileSpecList.Any, cancellationToken).ToListAsync(cancellationToken);
1473     Если openedFilesResponse.Count != 0
1475       Операция — await perforceClient.RevertAsync(-1, null, RevertOptions.KeepWorkspaceFiles, new[] { "//..." }, cancellationToken)
1479     Объявляет — List<ChangesRecord> changes = await perforceClient.GetChangesAsync(ChangesOptions.None, perforceClient.Settings.ClientName!, -1, ChangeStatus.Pending, null, Array.Empty<string>(), cancellationToken);
1482     Перебор — foreach (ChangesRecord change in changes)
1485       Объявляет — List<DescribeRecord> describeResponse = await perforceClient.DescribeAsync(DescribeOptions.Shelved, -1, [change.Number], cancellationToken);
1486       Перебор — foreach (DescribeRecord record in describeResponse)
1488         Если record.Files.Count > 0
1490           Операция — await perforceClient.DeleteShelvedFilesAsync(record.Number, Array.Empty<string>(), cancellationToken)
1495       Операция — await perforceClient.DeleteChangeAsync(DeleteChangeOptions.None, change.Number, cancellationToken)
1498     Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
```

<a id="sym-15246"></a>

## ClearClientHaveTableAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1507 · method

```
ClearClientHaveTableAsync(IPerforceConnection perforceClient, CancellationToken cancellationToken)
```

AST · строки 1507–1517

```
1509 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(ClearClientHaveTableAsync)}");
1510 Область использования — using (Trace("ClearHaveTable"))
1511   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Clearing have table..."))
1513     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1514     Операция — await perforceClient.SyncQuietAsync(SyncOptions.KeepWorkspaceFiles, -1, new[] { String.Format("//{0}/...#0", perforceClient.Settings.ClientName!) }, cancellationToken)
1515     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
```

<a id="sym-15247"></a>

## UpdateClientHaveTableAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1526 · method

```
UpdateClientHaveTableAsync(IPerforceConnection perforceClient, int changeNumber, IReadOnlyList<string> view, CancellationToken cancellationToken)
```

AST · строки 1526–1561

```
1528 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(UpdateClientHaveTableAsync)}");
1529 Область использования — using (Trace("UpdateHaveTable"))
1530   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Updating have table..."))
1532     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1535     Если view.Count == 0 || view[0].StartsWith('-')
1537       Операция — await UpdateHaveTablePathAsync(perforceClient, $"//{perforceClient.Settings.ClientName}/...@{changeNumber}", _tracer, cancellationToken)
1540     Иначе
1541       Операция — await UpdateHaveTablePathAsync(perforceClient, $"//{perforceClient.Settings.ClientName}/...#0", _tracer, cancellationToken)
1545     Перебор — foreach (string filter in view)
1547       Объявляет — string syncPath;
1548       Если filter.StartsWith('-')
1550         Записывает в syncPath значение String.Format("//{0}/{1}#0", perforceClient.Settings.ClientName, RemoveLeadingSlash(filter.Substring(1)))
1553       Иначе
1554         Записывает в syncPath значение String.Format("//{0}/{1}@{2}", perforceClient.Settings.ClientName, RemoveLeadingSlash(filter), changeNumber)
1556       Операция — await UpdateHaveTablePathAsync(perforceClient, syncPath, _tracer, cancellationToken)
1559     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
```

<a id="sym-15248"></a>

## UpdateHaveTablePathAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1571 · method

```
UpdateHaveTablePathAsync(IPerforceConnection perforceClient, string syncPath, Tracer tracer, CancellationToken cancellationToken)
```

AST · строки 1571–1585

```
1573 Объявляет — using TelemetrySpan span = tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(UpdateHaveTablePathAsync)}");
1574 Вызывает span.SetAttribute("horde.sync_path", syncPath)
1576 Объявляет — PerforceResponseList<SyncSummaryRecord> responseList = await perforceClient.TrySyncQuietAsync(SyncOptions.KeepWorkspaceFiles, -1, new[] { syncPath }, cancellationToken);
1577 Перебор — foreach (PerforceResponse<SyncSummaryRecord> response in responseList)
1579   Объявляет — PerforceError? error = response.Error;
1580   Если error != null && error.Generic != PerforceGenericCode.Empty
1582     Выбрасывает исключение — throw new PerforceException(error);
```

<a id="sym-15249"></a>

## FindClientContentsAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1630 · method

```
FindClientContentsAsync(IPerforceConnection perforceClient, int changeNumber, CancellationToken cancellationToken)
```

AST · строки 1630–1760

```
1632 Объявляет — StreamTreeBuilder builder = new();
1634 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(FindClientContentsAsync)}");
1635 Область использования — using (Trace("FetchMetadata"))
1636   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Fetching metadata..."))
1638     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1641     Объявляет — Utf8String clientPrefix = new($"//{perforceClient.Settings.ClientName}/");
1645     Объявляет — List<(Utf8String, StreamTreeBuilder)> fragments = [];
1647     Объявляет — int numFiles = 0;
1650     Объявляет — FStatIndexedRecord record = new();
1651     Вложенное определение — void HandleRecord(PerforceRecord rawRecord)
1743     Объявляет — List<string> arguments = [ "-Ol", // Output fileSize and digest field "-Op", // Output clientFile field in both server and local path syntax "-Os", // Shorten output by excluding client workspace data (for instance, the clientFile field). "-Rh", // Limit output to files on your have list; "-T", // Include only the fields listed below String.Join(",", FStatIndexedRecord.FieldNames), $"//{perforceClient.Settings.ClientName}/...@{changeNumber}", ];
1753     Операция — await perforceClient.RecordCommandAsync("fstat", arguments, null, HandleRecord, cancellationToken)
1756     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s {numFiles} files)"
1759 Возвращает new StreamSnapshotFromMemory(builder)
```

<a id="sym-15250"></a>

## FindClientContentsWithoutHaveTableAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1799 · method

```
FindClientContentsWithoutHaveTableAsync(IPerforceConnection perforceClient, string streamName, IReadOnlyList<string> view, int changeNumber, CancellationToken cancellationToken)
```

AST · строки 1799–1865

```
1801 Объявляет — DepotStreamTreeBuilder builder = new();
1803 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(FindClientContentsWithoutHaveTableAsync)}");
1804 Область использования — using (Trace("FetchMetadata"))
1805   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Fetching metadata (without have table)..."))
1807     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1809     Объявляет — StreamRecord streamRecord = await perforceClient.GetStreamAsync(streamName, true, cancellationToken);
1810     Объявляет — PerforceViewMap viewMap = PerforceViewMap.Parse(streamRecord.View);
1812     Объявляет — int numFiles = 0;
1815     Объявляет — PerforceViewFilter viewFilter = PerforceViewFilter.Parse(view);
1818     Объявляет — FStatRecordWithoutHaveTable record = new();
1820     Вложенное определение — void HandleRecord(PerforceRecord rawRecord)
1847     Объявляет — string fileSpec = $"//{perforceClient.Settings.ClientName}/...@{changeNumber}";
1848     Объявляет — List<string> arguments = [ "-Ol", // Output fileSize and digest field "-Os", // Shorten output by excluding client workspace data (for instance, the clientFile field). "-F", // Filter any files not existing at current revision (filter below) "^headAction=delete&^headAction=move/delete&^headAction=purge", "-T", // Include only the fields listed below String.Join(",", FStatRecordWithoutHaveTable.FieldNames), fileSpec, ];
1859     Операция — await perforceClient.RecordCommandAsync("fstat", arguments, null, HandleRecord, cancellationToken)
1861     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s {numFiles} files)"
1864 Возвращает new StreamSnapshotFromMemory(builder)
```

<a id="sym-15251"></a>

## TryLoadClientContentsAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1874 · method

```
TryLoadClientContentsAsync(FileReference cacheFile, Utf8String basePath, CancellationToken cancellationToken)
```

AST · строки 1874–1889

```
1876 Объявляет — StreamSnapshot? contents = null;
1877 Если FileReference.Exists(cacheFile)
1879   Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(TryLoadClientContentsAsync)}");
1880   Область использования — using (Trace("ReadMetadata"))
1881     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope($"Reading cached metadata from {cacheFile}..."))
1883       Объявляет — Stopwatch timer = Stopwatch.StartNew();
1884       Записывает в contents значение await StreamSnapshotFromMemory.TryLoadAsync(cacheFile, basePath, cancellationToken)
1885       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
1888 Возвращает contents
```

<a id="sym-15252"></a>

## FindAndSaveClientContentsAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1901 · method

```
FindAndSaveClientContentsAsync(IPerforceConnection perforceClient, Utf8String basePath, IReadOnlyList<string> view, int changeNumber, FileReference cacheFile, CancellationToken cancellationToken)
```

AST · строки 1901–1934

```
1903 Объявляет — StreamSnapshotFromMemory contents = _options.UseHaveTable ? await FindClientContentsAsync(perforceClient, changeNumber, cancellationToken) : await FindClientContentsWithoutHaveTableAsync(perforceClient, basePath.ToString(), view, changeNumber, cancellationToken);
1907 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(FindAndSaveClientContentsAsync)}");
1908 Область использования — using (Trace("WriteMetadata"))
1909   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope($"Saving metadata to {cacheFile}..."))
1911     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1914     Объявляет — FileReference tempCacheFile = new(String.Format("{0}.{1}", cacheFile, Guid.NewGuid()));
1915     Операция — await contents.SaveAsync(tempCacheFile, basePath)
1918     Защищённый блок — try
1920       Вызывает FileReference.Move(tempCacheFile, cacheFile)
1922       Обработчик исключения — catch (IOException)
1924         Если !FileReference.Exists(cacheFile)
1926           Выбрасывает исключение — throw;
1928         Вызывает FileReference.Delete(tempCacheFile)
1931     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
1933 Возвращает contents
```

<a id="sym-15253"></a>

## RemoveFilesFromWorkspaceAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 1941 · method

```
RemoveFilesFromWorkspaceAsync(StreamSnapshot contents, CancellationToken cancellationToken)
```

AST · строки 1941–2031

```
1944 Операция — await RunOptionalCacheRepairAsync(cancellationToken)
1947 Объявляет — RemoveTransaction transaction;
1948 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(RemoveFilesFromWorkspaceAsync)}");
1949 Область использования — using (Trace("GatherFilesToRemove"))
1950   Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope("Gathering files to remove..."))
1952     Объявляет — Stopwatch timer = Stopwatch.StartNew();
1954     Записывает в transaction значение await RemoveTransaction.CreateAsync(_workspace, contents, _contentIdToTrackedFile, _options.MaxFileScanConcurrency)
1956     Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
1960 Объявляет — KeyValuePair<FileContentId, WorkspaceFileInfo>[] filesToMove = [.. transaction._filesToMove];
1961 Если filesToMove.Length > 0
1963   Область использования — using (Trace("MoveToCache"))
1964     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope(String.Format("Moving {0} {1} to cache...", filesToMove.Length, (filesToMove.Length == 1) ? "file" : "files")))
1966       Объявляет — Stopwatch timer = Stopwatch.StartNew();
1969       Объявляет — List<(FileContentId ContentId, FileReference Source, FileReference Target)> files = [];
1970       Перебор — foreach (KeyValuePair<FileContentId, WorkspaceFileInfo> fileToMove in filesToMove)
1972         Объявляет — ulong cacheId = GetUniqueCacheId(fileToMove.Key);
1973         Объявляет — CachedFileInfo newTrackingInfo = new(_cacheDir, fileToMove.Key, cacheId, fileToMove.Value._length, fileToMove.Value._lastModifiedTicks, fileToMove.Value._readOnly, _nextSequenceNumber);
1974         Вызывает _contentIdToTrackedFile.Add(fileToMove.Key, newTrackingInfo)
1975         Вызывает files.Add((fileToMove.Key, fileToMove.Value.GetLocation(), newTrackingInfo.GetLocation()))
1977       Операция — _nextSequenceNumber++
1980       Операция — await SaveAsync(TransactionState.Dirty, cancellationToken)
1983       Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileConcurrency, CancellationToken = cancellationToken };
1984       Операция — await Parallel.ForEachAsync(files, options, (file, ctx) => MoveFileToCache(file.ContentId, file.Source, file.Target, _contentIdToTrackedFile, ctx))
1986       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
1991 Объявляет — WorkspaceFileInfo[] filesToDelete = [.. transaction._filesToDelete];
1992 Если filesToDelete.Length > 0
1994   Область использования — using (Trace("DeleteFiles"))
1995     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope(String.Format("Deleting {0} {1}...", filesToDelete.Length, (filesToDelete.Length == 1) ? "file" : "files")))
1997       Объявляет — Stopwatch timer = Stopwatch.StartNew();
1999       Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileConcurrency, CancellationToken = cancellationToken };
2000       Операция — await Parallel.ForEachAsync(filesToDelete, options, (fileToDelete, ct) => { RemoveFile(fileToDelete); return ValueTask.CompletedTask; })
2006       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
2011 Объявляет — WorkspaceDirectoryInfo[] directoriesToDelete = [.. transaction._directoriesToDelete];
2012 Если directoriesToDelete.Length > 0
2014   Область использования — using (Trace("DeleteDirectories"))
2015     Область использования — using (ILoggerProgress scope = _logger.BeginProgressScope(String.Format("Deleting {0} {1}...", directoriesToDelete.Length, (directoriesToDelete.Length == 1) ? "directory" : "directories")))
2017       Объявляет — Stopwatch timer = Stopwatch.StartNew();
2019       Перебор — foreach (string directoryToDelete in directoriesToDelete.Select(x => x.GetFullName()).OrderByDescending(x => x.Length))
2021         Вызывает RemoveDirectory(directoryToDelete)
2024       Записывает в scope.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
2029 Записывает в _workspace значение transaction._newWorkspaceRootDir
2030 Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
```

<a id="sym-15254"></a>

## MoveFileToCache

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2033 · method

```
MoveFileToCache(FileContentId contentId, FileReference sourceFile, FileReference targetFile, Dictionary<FileContentId, CachedFileInfo> contentIdToTrackedFile, CancellationToken cancellationToken)
```

AST · строки 2033–2051

```
2035 Вызывает cancellationToken.ThrowIfCancellationRequested()
2036 Защищённый блок — try
2038   Вызывает FileUtils.ForceMoveFile(sourceFile, targetFile)
2040   Обработчик исключения — catch (Exception ex)
2042     Объявляет — Exception innerException = (ex as WrappedFileOrDirectoryException)?.InnerException ?? ex;
2043     Вызывает _logger.LogWarning(KnownLogEvents.Systemic_ManagedWorkspace, innerException, "Unable to move {SourceFile} to {TargetFile}: {Error}", sourceFile, targetFile, innerException.Message)
2045     Под блокировкой — lock (contentIdToTrackedFile)
2047       Вызывает contentIdToTrackedFile.Remove(contentId)
2050 Возвращает default
```

<a id="sym-15255"></a>

## RemoveFile

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2057 · method

```
RemoveFile(WorkspaceFileInfo fileToDelete)
```

AST · строки 2057–2068

```
2059 Защищённый блок — try
2061   Вызывает FileUtils.ForceDeleteFile(fileToDelete.GetLocation())
2063   Обработчик исключения — catch (Exception ex)
2065     Вызывает _logger.LogWarning(ex, "warning: Unable to delete file {FileName}.", fileToDelete.GetFullName())
2066     Записывает в _requiresRepair значение true
```

<a id="sym-15256"></a>

## RemoveDirectory

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2074 · method

```
RemoveDirectory(string directoryToDelete)
```

AST · строки 2074–2085

```
2076 Защищённый блок — try
2078   Вызывает Directory.Delete(directoryToDelete, false)
2080   Обработчик исключения — catch (Exception ex)
2082     Вызывает _logger.LogWarning(ex, "warning: Unable to delete directory {Directory}", directoryToDelete)
2083     Записывает в _requiresRepair значение true
```

<a id="sym-15257"></a>

## GetDiskFreeSpaceEx

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2089 · method

```
GetDiskFreeSpaceEx( string lpDirectoryName, out ulong lpFreeBytesAvailable, out ulong lpTotalNumberOfBytes, out ulong lpTotalNumberOfFreeBytes )
```

Явное объявление · строки 2089–2089

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15258"></a>

## AddFilesToWorkspaceAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2103 · method

```
AddFilesToWorkspaceAsync(IPerforceConnection client, StreamSnapshot stream, bool fakeSync, CancellationToken cancellationToken)
```

AST · строки 2103–2284

```
2106 Операция — await RunOptionalCacheRepairAsync(cancellationToken)
2109 Объявляет — AddTransaction transaction;
2110 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(AddFilesToWorkspaceAsync)}");
2111 Область использования — using (Trace("GatherFilesToAdd"))
2112   Область использования — using (ILoggerProgress status = _logger.BeginProgressScope("Gathering files to add..."))
2114     Объявляет — Stopwatch timer = Stopwatch.StartNew();
2116     Записывает в transaction значение await AddTransaction.CreateAsync(_workspace, stream, _contentIdToTrackedFile, _options.MaxFileScanConcurrency)
2117     Записывает в _workspace значение transaction._newWorkspaceRootDir
2118     Операция — await SaveAsync(TransactionState.Dirty, cancellationToken)
2120     Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
2124 Объявляет — WorkspaceFileToMove[] filesToMove = [.. transaction._filesToMove.Values];
2125 Если filesToMove.Length > 0
2127   Область использования — using (Trace("MoveFromCache"))
2128     Область использования — using (ILoggerProgress status = _logger.BeginProgressScope(String.Format("Moving {0} {1} from cache...", filesToMove.Length, (filesToMove.Length == 1) ? "file" : "files")))
2130       Объявляет — Stopwatch timer = Stopwatch.StartNew();
2131       Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileConcurrency, CancellationToken = cancellationToken };
2132       Операция — await Parallel.ForEachAsync(filesToMove, options, (fileToMove, ct) => { MoveFileFromCache(fileToMove, transaction._filesToSync); return ValueTask.CompletedTask; })
2138       Записывает в _contentIdToTrackedFile значение _contentIdToTrackedFile.Where(x => !transaction._filesToMove.ContainsKey(x.Value)).ToDictionary(x => x.Key, x => x.Value)
2139       Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
2144 Объявляет — WorkspaceFileToCopy[] filesToCopy = [.. transaction._filesToCopy];
2145 Если filesToCopy.Length > 0
2147   Область использования — using (Trace("CopyFiles"))
2148     Область использования — using (ILoggerProgress status = _logger.BeginProgressScope(String.Format("Copying {0} {1} within workspace...", filesToCopy.Length, (filesToCopy.Length == 1) ? "file" : "files")))
2150       Объявляет — Stopwatch timer = Stopwatch.StartNew();
2151       Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileConcurrency, CancellationToken = cancellationToken };
2152       Операция — await Parallel.ForEachAsync(filesToCopy, options, (fileToCopy, ct) => { CopyFileWithinWorkspace(fileToCopy, transaction._filesToSync); return ValueTask.CompletedTask; })
2157       Записывает в status.Progress значение $"({timer.Elapsed.TotalSeconds:0.0}s)"
2162 Объявляет — WorkspaceFileToSync[] filesToSync = [.. transaction._filesToSync];
2163 Если filesToSync.Length > 0
2165   Объявляет — long syncSize = filesToSync.Sum(x => x._streamFile.Length);
2168   Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
2170     Объявляет — ulong freeSpace;
2171     Объявляет — bool success = GetDiskFreeSpaceEx(_baseDir.FullName, out _, out _, out freeSpace);
2172     Если !success
2174       Выбрасывает исключение — throw new InsufficientSpaceException($"Can't get free space for {_baseDir.FullName}");
2176     Объявляет — long minScratchSpaceBytes = _options.MinScratchSpace * 1024 * 1024;
2177     Если (long)freeSpace - syncSize < minScratchSpaceBytes
2179       Выбрасывает исключение — throw new InsufficientSpaceException($"Not enough space to sync new files (free space: {freeSpace / (1024.0 * 1024.0):n1}mb, sync size: {syncSize / (1024.0 * 1024.0):n1}mb, min scratch space: {minScratchSpaceBytes / (1024.0 * 1024.0):n1}mb)");
2184   Область использования — using (Trace("SyncFiles"))
2185     Область использования — using (ILoggerProgress status = _logger.BeginProgressScope(String.Format("Syncing {0} {1} using {2} threads...", filesToSync.Length, (filesToSync.Length == 1) ? "file" : "files", _options.NumParallelSyncThreads)))
2187       Объявляет — Stopwatch timer = Stopwatch.StartNew();
2190       Перебор — foreach (FileReference file in DirectoryReference.EnumerateFiles(_baseDir, "SyncList-*.txt"))
2192         Вызывает FileUtils.ForceDeleteFile(file)
2196       Объявляет — List<(int, int)> batches = [];
2197       Цикл — for (int endIdx = 0; endIdx < filesToSync.Length;)
2199         Объявляет — int beginIdx = endIdx;
2202         Объявляет — long batchSize = 0;
2203         Цикл — for (; endIdx < filesToSync.Length && batchSize < 256 * 1024 * 1024; endIdx++)
2205           Обновляет batchSize операцией += с filesToSync[endIdx]._streamFile.Length
2209         Вызывает batches.Add((beginIdx, endIdx))
2213       Объявляет — int nextBatchIdx = 0;
2216       Объявляет — long syncedSize = 0;
2219       Объявляет — Dictionary<Task, int> tasks = [];
2220       Объявляет — Stack<IPerforceConnection> connectionPool = new();
2221       Защищённый блок — try
2223         Цикл с условием — while (tasks.Count > 0 || nextBatchIdx < batches.Count)
2226           Цикл с условием — while (tasks.Count < _options.NumParallelSyncThreads && nextBatchIdx < batches.Count)
2228             Записывает в (int batchBeginIdx, int batchEndIdx) значение batches[nextBatchIdx]
2230             Объявляет — Task task = Task.Run(() => SyncBatchAsync(client, filesToSync, batchBeginIdx, batchEndIdx, fakeSync, connectionPool, cancellationToken), cancellationToken);
2231             Записывает в tasks[task] значение nextBatchIdx++
2235           Объявляет — Task completeTask = await Task.WhenAny(tasks.Keys);
2236           Операция — await completeTask
2238           Объявляет — int batchIdx = tasks[completeTask];
2239           Вызывает tasks.Remove(completeTask)
2242           Записывает в (int beginIdx, int endIdx) значение batches[batchIdx]
2244           Объявляет — int[] indexesToUpdate = [.. Enumerable.Range(beginIdx, endIdx - beginIdx)];
2245           Объявляет — ParallelOptions options = new() { MaxDegreeOfParallelism = _options.MaxFileScanConcurrency, CancellationToken = cancellationToken };
2246           Операция — await Parallel.ForEachAsync(indexesToUpdate, options, (idx, ct) => { filesToSync[idx]._workspaceFile.UpdateMetadata(); return ValueTask.CompletedTask; })
2253           Объявляет — TimeSpan elapsed = timer.Elapsed;
2254           Если elapsed > TimeSpan.FromMinutes(5.0)
2256             Операция — await SaveAsync(TransactionState.Dirty, cancellationToken)
2257             Вызывает _logger.LogInformation("Saved workspace state ({Elapsed:0.0}s)", (timer.Elapsed - elapsed).TotalSeconds)
2258             Вызывает timer.Restart()
2262           Цикл — for (int idx = beginIdx; idx < endIdx; idx++)
2264             Обновляет syncedSize операцией += с filesToSync[idx]._streamFile.Length
2266           Записывает в status.Progress значение String.Format("{0:n1}% ({1:n1}mb/{2:n1}mb)", syncedSize * 100.0 / syncSize, syncedSize / (1024.0 * 1024.0), syncSize / (1024.0 * 1024.0))
2269       finally
2271         Операция — await Task.WhenAll(tasks.Keys)
2273         Перебор — foreach (IPerforceConnection connection in connectionPool)
2275           Вызывает connection.Dispose()
2282 Записывает в _workspace значение transaction._newWorkspaceRootDir
2283 Операция — await SaveAsync(TransactionState.Clean, cancellationToken)
```

<a id="sym-15259"></a>

## SyncBatchAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2297 · method

```
SyncBatchAsync(IPerforceConnection client, WorkspaceFileToSync[] filesToSync, int beginIdx, int endIdx, bool fakeSync, Stack<IPerforceConnection> connectionPool, CancellationToken cancellationToken)
```

AST · строки 2297–2379

```
2299 Объявляет — using TelemetrySpan span = _tracer.StartActiveSpan($"{nameof(ManagedWorkspace)}.{nameof(SyncBatchAsync)}");
2300 Если fakeSync
2302   Цикл — for (int idx = beginIdx; idx < endIdx; idx++)
2304     Объявляет — FileReference localFile = filesToSync[idx]._workspaceFile.GetLocation();
2305     Вызывает DirectoryReference.CreateDirectory(localFile.Directory)
2306     Операция — await FileReference.WriteAllBytesAsync(localFile, [], cancellationToken)
2309 Иначе
2309   Если client is NativePerforceConnection
2311     Объявляет — List<string> files = [];
2312     Цикл — for (int idx = beginIdx; idx < endIdx; idx++)
2314       Вызывает files.Add($"{filesToSync[idx]._streamFile.Path}#{filesToSync[idx]._streamFile.Revision}")
2317     Объявляет — SyncOptions options = SyncOptions.FullDepotSyntax;
2318     Если _options.UseHaveTable
2320       Обновляет options операцией |= с SyncOptions.Force
2323     Иначе
2324       Обновляет options операцией |= с SyncOptions.DoNotUpdateHaveList
2328     Операция — #pragma warning disable CA2000
2329     Объявляет — IPerforceConnection? connection = null;
2330     Защищённый блок — try
2332       Под блокировкой — lock (connectionPool)
2334         Вызывает connectionPool.TryPop(out connection)
2336       Обновляет connection операцией ??= с await PerforceConnection.CreateAsync(client.Settings, client.Logger)
2339       Операция — await connection.SyncAsync(options, -1, 0, -1, -1, -1, -1, files, cancellationToken).ToListAsync(cancellationToken)
2341     finally
2343       Если connection != null
2345         Под блокировкой — lock (connectionPool)
2347           Вызывает connectionPool.Push(connection)
2351     Операция — #pragma warning restore CA2000
2354   Иначе
2355     Объявляет — FileReference syncFileName = FileReference.Combine(_baseDir, $"SyncList-{beginIdx}.txt");
2356     Область использования — using (StreamWriter writer = new(syncFileName.FullName))
2358       Цикл — for (int idx = beginIdx; idx < endIdx; idx++)
2360         Операция — await writer.WriteLineAsync($"{filesToSync[idx]._streamFile.Path}#{filesToSync[idx]._streamFile.Revision}")
2364     Если _options.UseHaveTable
2366       Объявляет — using PerforceConnection clientWithFileList = new(client.Settings, client.Logger);
2367       Вызывает clientWithFileList.GlobalOptions.Add($"-x\"{syncFileName}\"")
2368       Операция — await clientWithFileList.SyncAsync(SyncOptions.Force | SyncOptions.FullDepotSyntax, -1, Array.Empty<string>(), cancellationToken).ToListAsync(cancellationToken)
2371     Иначе
2373       Объявляет — using PerforceConnection clientWithFileList = new(client.Settings, client.Logger);
2374       Записывает в clientWithFileList.ClientName значение client.Settings.ClientName!
2375       Вызывает clientWithFileList.GlobalOptions.Add($"-x\"{syncFileName}\"")
2376       Операция — await clientWithFileList.SyncAsync(SyncOptions.DoNotUpdateHaveList | SyncOptions.FullDepotSyntax, -1, Array.Empty<string>(), cancellationToken).ToListAsync(cancellationToken)
```

<a id="sym-15260"></a>

## MoveFileFromCache

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2386 · method

```
MoveFileFromCache(WorkspaceFileToMove fileToMove, ConcurrentQueue<WorkspaceFileToSync> filesToSync)
```

AST · строки 2386–2412

```
2388 Защищённый блок — try
2390   Объявляет — FileReference targetFile = fileToMove._workspaceFile.GetLocation();
2391   Вызывает FileReference.Move(fileToMove._trackedFile.GetLocation(), targetFile)
2392   Защищённый блок — try
2394     Объявляет — DateTime lastWriteTime = _options.UseModTime ? new DateTime(fileToMove._workspaceFile._lastModifiedTicks, DateTimeKind.Utc) : DateTime.UtcNow;
2398     Вызывает FileReference.SetLastWriteTimeUtc(targetFile, lastWriteTime)
2399     Вызывает fileToMove._workspaceFile.UpdateMetadata()
2401     Обработчик исключения — catch
2403       Вызывает _logger.LogWarning("Unable to update timestamp on {TargetFile}", targetFile)
2406   Обработчик исключения — catch (Exception ex)
2408     Вызывает _logger.LogWarning(ex, "warning: Unable to move {CacheFile} from cache to {WorkspaceFile}. Syncing instead.", fileToMove._trackedFile.GetLocation(), fileToMove._workspaceFile.GetLocation())
2409     Вызывает filesToSync.Enqueue(new WorkspaceFileToSync(fileToMove._streamFile, fileToMove._workspaceFile))
2410     Записывает в _requiresRepair значение true
```

<a id="sym-15261"></a>

## CopyFileWithinWorkspace

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2419 · method

```
CopyFileWithinWorkspace(WorkspaceFileToCopy fileToCopy, ConcurrentQueue<WorkspaceFileToSync> filesToSync)
```

AST · строки 2419–2432

```
2421 Защищённый блок — try
2423   Вызывает FileReference.Copy(fileToCopy._sourceWorkspaceFile.GetLocation(), fileToCopy._targetWorkspaceFile.GetLocation())
2424   Вызывает fileToCopy._targetWorkspaceFile.UpdateMetadata()
2426   Обработчик исключения — catch (Exception ex)
2428     Вызывает _logger.LogWarning(ex, "warning: Unable to copy {SourceFile} to {TargetFile}. Syncing instead.", fileToCopy._sourceWorkspaceFile.GetLocation(), fileToCopy._targetWorkspaceFile.GetLocation())
2429     Вызывает filesToSync.Enqueue(new WorkspaceFileToSync(fileToCopy._streamFile, fileToCopy._targetWorkspaceFile))
2430     Записывает в _requiresRepair значение true
```

<a id="sym-15262"></a>

## RemoveTrackedFile

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2434 · method

```
RemoveTrackedFile(CachedFileInfo trackedFile)
```

AST · строки 2434–2439

```
2436 Вызывает _contentIdToTrackedFile.Remove(trackedFile.ContentId)
2437 Вызывает _cacheEntries.Remove(trackedFile.CacheId)
2438 Вызывает FileUtils.ForceDeleteFile(trackedFile.GetLocation())
```

<a id="sym-15263"></a>

## CreateCacheHierarchy

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2441 · method

```
CreateCacheHierarchy()
```

AST · строки 2441–2458

```
2443 Цикл — for (int idxA = 0; idxA < 16; idxA++)
2445   Объявляет — DirectoryReference dirA = DirectoryReference.Combine(_cacheDir, String.Format("{0:X}", idxA));
2446   Вызывает DirectoryReference.CreateDirectory(dirA)
2447   Цикл — for (int idxB = 0; idxB < 16; idxB++)
2449     Объявляет — DirectoryReference dirB = DirectoryReference.Combine(dirA, String.Format("{0:X}", idxB));
2450     Вызывает DirectoryReference.CreateDirectory(dirB)
2451     Цикл — for (int idxC = 0; idxC < 16; idxC++)
2453       Объявляет — DirectoryReference dirC = DirectoryReference.Combine(dirB, String.Format("{0:X}", idxC));
2454       Вызывает DirectoryReference.CreateDirectory(dirC)
```

<a id="sym-15264"></a>

## GetUniqueCacheId

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2465 · method

```
GetUniqueCacheId(FileContentId contentId)
```

AST · строки 2465–2478

```
2468 Объявляет — ulong cacheId = 0;
2469 Цикл — for (int idx = 0; idx < 8; idx++)
2471   Записывает в cacheId значение (cacheId << 8) | contentId.Digest.Span[idx]
2473 Цикл с условием — while (!_cacheEntries.Add(cacheId))
2475   Операция — cacheId++
2477 Возвращает cacheId
```

<a id="sym-15265"></a>

## RemoveLeadingSlash

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2485 · method

```
RemoveLeadingSlash(string path)
```

AST · строки 2485–2495

```
2487 Если path.Length > 0 && path[0] == '/'
2489   Возвращает path.Substring(1)
2492 Иначе
2493   Возвращает path
```

<a id="sym-15266"></a>

## GetBackupFile

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2502 · method

```
GetBackupFile(FileReference targetFile)
```

AST · строки 2502–2505

```
2504 Возвращает new FileReference(targetFile.FullName + ".transaction")
```

<a id="sym-15267"></a>

## BeginTransaction

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2511 · method

```
BeginTransaction(FileReference targetFile)
```

AST · строки 2511–2522

```
2513 Объявляет — FileReference transactionFile = GetBackupFile(targetFile);
2514 Если FileReference.Exists(targetFile)
2516   Вызывает FileUtils.ForceMoveFile(targetFile, transactionFile)
2518 Иначе
2518   Если FileReference.Exists(transactionFile)
2520     Вызывает FileUtils.ForceDeleteFile(transactionFile)
```

<a id="sym-15268"></a>

## CompleteTransaction

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2528 · method

```
CompleteTransaction(FileReference targetFile)
```

AST · строки 2528–2532

```
2530 Объявляет — FileReference transactionFile = GetBackupFile(targetFile);
2531 Вызывает FileUtils.ForceDeleteFile(transactionFile)
```

<a id="sym-15269"></a>

## RestoreBackup

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2538 · method

```
RestoreBackup(FileReference targetFile)
```

AST · строки 2538–2545

```
2540 Объявляет — FileReference transactionFile = GetBackupFile(targetFile);
2541 Если FileReference.Exists(transactionFile)
2543   Вызывает FileUtils.ForceMoveFile(transactionFile, targetFile)
```

<a id="sym-15270"></a>

## Trace

Source/Programs/Shared/EpicGames.Perforce.Managed/ManagedWorkspace.cs, строка 2552 · method

```
Trace(string operation)
```

AST · строки 2552–2555

```
2554 Возвращает TraceSpan.Create(operation, service: "hordeagent_repository")
```

<a id="sym-15271"></a>

## Lookup

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshot.cs, строка 27 · method

```
Lookup(StreamTreeRef treeRef)
```

Явное объявление · строки 27–27

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15272"></a>

## GetFiles

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshot.cs, строка 39 · method

```
GetFiles(this StreamSnapshot snapshot)
```

AST · строки 39–44

```
41 Объявляет — List<StreamFile> files = [];
42 Вызывает AppendFiles(snapshot, snapshot.Root, files)
43 Возвращает files
```

<a id="sym-15273"></a>

## AppendFiles

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshot.cs, строка 52 · method

```
AppendFiles(StreamSnapshot snapshot, StreamTreeRef treeRef, List<StreamFile> files)
```

AST · строки 52–60

```
54 Объявляет — StreamTree directoryInfo = snapshot.Lookup(treeRef);
55 Перебор — foreach (StreamTreeRef subDirRef in directoryInfo.NameToTree.Values)
57   Вызывает AppendFiles(snapshot, subDirRef, files)
59 Вызывает files.AddRange(directoryInfo.NameToFile.Values)
```

<a id="sym-15274"></a>

## StreamSnapshotFromMemory

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 38 · method

```
StreamSnapshotFromMemory(StreamTreeRef root, Dictionary<IoHash, CbObject> hashToTree)
```

Границы Ctags · строки 38–42

```
40 Записывает в Root значение root
41 Записывает в HashToTree значение hashToTree
```

<a id="sym-15275"></a>

## StreamSnapshotFromMemory

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 48 · method

```
StreamSnapshotFromMemory(StreamTreeBuilder builder)
```

Границы Ctags · строки 48–53

```
50 Объявляет — Dictionary<IoHash, CbObject> hashToTree = [];
51 Записывает в Root значение builder.EncodeRef(tree => EncodeObject(tree, hashToTree))
52 Записывает в HashToTree значение hashToTree
```

<a id="sym-15276"></a>

## EncodeObject

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 61 · method

```
EncodeObject(StreamTree tree, Dictionary<IoHash, CbObject> hashToTree)
```

AST · строки 61–69

```
63 Объявляет — CbObject @object = tree.ToCbObject();
65 Объявляет — IoHash hash = @object.GetHash();
66 Записывает в hashToTree[hash] значение @object
68 Возвращает hash
```

<a id="sym-15277"></a>

## Lookup

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 72 · method

```
Lookup(StreamTreeRef treeRef)
```

AST · строки 72–75

```
74 Возвращает new StreamTree(treeRef.Path, HashToTree[treeRef.Hash])
```

<a id="sym-15278"></a>

## TryLoadAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 84 · method

```
TryLoadAsync(FileReference inputFile, Utf8String defaultBasePath, CancellationToken cancellationToken)
```

AST · строки 84–110

```
86 Объявляет — byte[] data = await FileReference.ReadAllBytesAsync(inputFile, cancellationToken);
87 Если !data.AsSpan().StartsWith(s_currentSignature)
89   Возвращает null
92 Объявляет — CbObject rootObj = new(data.AsMemory(s_currentSignature.Length));
94 Объявляет — CbObject rootObj2 = rootObj["root"].AsObject();
95 Объявляет — Utf8String rootPath = rootObj2["path"].AsUtf8String(defaultBasePath);
96 Объявляет — StreamTreeRef root = new(rootPath, rootObj2);
98 Объявляет — CbArray array = rootObj["items"].AsArray();
100 Объявляет — Dictionary<IoHash, CbObject> hashToTree = new(array.Count);
101 Перебор — foreach (CbField element in array)
103   Объявляет — CbObject objectElement = element.AsObject();
104   Объявляет — IoHash hash = objectElement["hash"].AsHash();
105   Объявляет — CbObject tree = objectElement["tree"].AsObject();
106   Записывает в hashToTree[hash] значение tree
109 Возвращает new StreamSnapshotFromMemory(root, hashToTree)
```

<a id="sym-15279"></a>

## SaveAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamSnapshotFromMemory.cs, строка 117 · method

```
SaveAsync(FileReference outputFile, Utf8String basePath)
```

AST · строки 117–148

```
119 Объявляет — CbWriter writer = new();
120 Вызывает writer.BeginObject()
122 Вызывает writer.BeginObject("root")
123 Если Root.Path != basePath
125   Вызывает writer.WriteUtf8String("path", Root.Path)
127 Вызывает Root.Write(writer)
128 Вызывает writer.EndObject()
130 Вызывает writer.BeginArray("items")
131 Перебор — foreach ((IoHash hash, CbObject tree) in HashToTree)
133   Вызывает writer.BeginObject()
134   Вызывает writer.WriteHash("hash", hash)
135   Вызывает writer.WriteObject("tree", tree)
136   Вызывает writer.EndObject()
138 Вызывает writer.EndArray()
140 Вызывает writer.EndObject()
142 Объявляет — byte[] data = writer.ToByteArray();
143 Область использования — using (FileStream outputStream = FileReference.Open(outputFile, FileMode.Create, FileAccess.Write, FileShare.Read))
145   Операция — await outputStream.WriteAsync(s_currentSignature, 0, s_currentSignature.Length)
146   Операция — await outputStream.WriteAsync(data, 0, data.Length)
```

<a id="sym-15280"></a>

## StreamFile

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 48 · method

```
StreamFile(string path, long length, FileContentId contentId, int revision)
```

Границы Ctags · строки 48–51

```
50 Пустое тело функции.
```

<a id="sym-15281"></a>

## StreamFile

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 56 · method

```
StreamFile(Utf8String path, long length, FileContentId contentId, int revision)
```

Границы Ctags · строки 56–62

```
58 Записывает в Path значение path
59 Записывает в Length значение length
60 Записывает в ContentId значение contentId
61 Записывает в Revision значение revision
```

<a id="sym-15282"></a>

## StreamFile

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 70 · method

```
StreamFile(Utf8String path, CbObject field)
```

Границы Ctags · строки 70–80

```
72 Записывает в Path значение path
73 Записывает в Length значение field[s_lengthField].AsInt64()
75 Объявляет — Md5Hash digest = new(field[s_digestField].AsBinary());
76 Объявляет — Utf8String type = field[s_typeField].AsUtf8String();
77 Записывает в ContentId значение new FileContentId(digest, type)
79 Записывает в Revision значение field[s_revisionField].AsInt32()
```

<a id="sym-15283"></a>

## Write

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 86 · method

```
Write(CbWriter writer)
```

AST · строки 86–92

```
88 Вызывает writer.WriteInteger(s_lengthField, Length)
89 Вызывает writer.WriteBinarySpan(s_digestField, ContentId.Digest.Span)
90 Вызывает writer.WriteUtf8String(s_typeField, ContentId.Type)
91 Вызывает writer.WriteInteger(s_revisionField, Revision)
```

<a id="sym-15284"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 95 · method

```
ToString()
```

AST · строки 95–98

```
97 Возвращает $"StreamFile({Path}#{Revision} Len={Length} Digest={ContentId.Digest} Type={ContentId.Type})"
```

<a id="sym-15285"></a>

## StreamTreeRef

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 125 · method

```
StreamTreeRef(Utf8String path, IoHash hash)
```

Границы Ctags · строки 125–129

```
127 Записывает в Path значение path
128 Записывает в Hash значение hash
```

<a id="sym-15286"></a>

## StreamTreeRef

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 136 · method

```
StreamTreeRef(Utf8String path, CbObject field)
```

Границы Ctags · строки 136–140

```
138 Записывает в Path значение path
139 Записывает в Hash значение field[s_hashField].AsObjectAttachment()
```

<a id="sym-15287"></a>

## ComputeHash

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 146 · method

```
ComputeHash()
```

AST · строки 146–153

```
148 Объявляет — CbWriter writer = new();
149 Вызывает writer.BeginObject()
150 Вызывает Write(writer)
151 Вызывает writer.EndObject()
152 Возвращает writer.ToObject().GetHash()
```

<a id="sym-15288"></a>

## Write

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 159 · method

```
Write(CbWriter writer)
```

AST · строки 159–162

```
161 Вызывает writer.WriteObjectAttachment(s_hashField, Hash)
```

<a id="sym-15289"></a>

## StreamTree

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 195 · method

```
StreamTree()
```

Границы Ctags · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-15290"></a>

## StreamTree

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 202 · method

```
StreamTree(Utf8String path, Dictionary<Utf8String, StreamFile> nameToFile, Dictionary<Utf8String, StreamTreeRef> nameToTree)
```

Границы Ctags · строки 202–209

```
204 Вызывает CheckPath(path)
205 Записывает в Path значение path
207 Записывает в NameToFile значение nameToFile
208 Записывает в NameToTree значение nameToTree
```

<a id="sym-15291"></a>

## StreamTree

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 214 · method

```
StreamTree(Utf8String path, CbObject @object)
```

Границы Ctags · строки 214–242

```
216 Вызывает CheckPath(path)
217 Записывает в Path значение path
219 Объявляет — CbArray fileArray = @object[s_filesField].AsArray();
220 Перебор — foreach (CbField fileField in fileArray)
222   Объявляет — CbObject fileObject = fileField.AsObject();
224   Объявляет — Utf8String name = fileObject[s_nameField].AsUtf8String();
225   Объявляет — Utf8String filePath = ReadPath(fileObject, path, name);
226   Объявляет — StreamFile file = new(filePath, fileObject);
228   Вызывает NameToFile.Add(name, file)
231 Объявляет — CbArray treeArray = @object[s_treesField].AsArray();
232 Перебор — foreach (CbField treeField in treeArray)
234   Объявляет — CbObject treeObject = treeField.AsObject();
236   Объявляет — Utf8String name = treeObject[s_nameField].AsUtf8String();
237   Объявляет — Utf8String treePath = ReadPath(treeObject, path, name);
238   Объявляет — StreamTreeRef tree = new(treePath, treeObject);
240   Вызывает NameToTree.Add(name, tree)
```

<a id="sym-15292"></a>

## Write

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 248 · method

```
Write(CbWriter writer)
```

AST · строки 248–277

```
250 Если NameToFile.Count > 0
252   Вызывает writer.BeginArray(s_filesField)
253   Перебор — foreach ((Utf8String name, StreamFile file) in NameToFile.OrderBy(x => x.Key))
255     Вызывает writer.BeginObject()
256     Вызывает writer.WriteUtf8String(s_nameField, name)
257     Вызывает WritePath(writer, file.Path, Path, name)
258     Вызывает file.Write(writer)
259     Вызывает writer.EndObject()
261   Вызывает writer.EndArray()
264 Если NameToTree.Count > 0
266   Вызывает writer.BeginArray(s_treesField)
267   Перебор — foreach ((Utf8String name, StreamTreeRef tree) in NameToTree.OrderBy(x => x.Key))
269     Вызывает writer.BeginObject()
270     Вызывает writer.WriteUtf8String(s_nameField, name)
271     Вызывает WritePath(writer, tree.Path, Path, name)
272     Вызывает tree.Write(writer)
273     Вызывает writer.EndObject()
275   Вызывает writer.EndArray()
```

<a id="sym-15293"></a>

## WritePath

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 307 · method

```
WritePath(CbWriter writer, Utf8String path, Utf8String parentPath, Utf8String name)
```

AST · строки 307–313

```
309 Если path.Length != parentPath.Length + name.Length + 1 || !path.StartsWith(parentPath) || path[parentPath.Length] != '/' || !path.EndsWith(name)
311   Вызывает writer.WriteUtf8String(s_pathField, path)
```

<a id="sym-15294"></a>

## CheckPath

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 320 · method

```
CheckPath(Utf8String path)
```

AST · строки 320–326

```
322 Если path.Length > 0 && path[^1] == '/'
324   Выбрасывает исключение — throw new ArgumentException("BasePath must not end in a slash", nameof(path));
```

<a id="sym-15295"></a>

## ToCbObject

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTree.cs, строка 332 · method

```
ToCbObject()
```

AST · строки 332–339

```
334 Объявляет — CbWriter writer = new();
335 Вызывает writer.BeginObject()
336 Вызывает Write(writer)
337 Вызывает writer.EndObject()
338 Возвращает writer.ToObject()
```

<a id="sym-15296"></a>

## StreamTreeBuilder

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 37 · method

```
StreamTreeBuilder()
```

Границы Ctags · строки 37–41

```
39 Записывает в NameToFile значение new Dictionary<Utf8String, StreamFile>(FileUtils.PlatformPathComparerUtf8)
40 Записывает в NameToTree значение new Dictionary<Utf8String, StreamTreeRef>(FileUtils.PlatformPathComparerUtf8)
```

<a id="sym-15297"></a>

## StreamTreeBuilder

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 47 · method

```
StreamTreeBuilder(StreamTree tree)
```

Границы Ctags · строки 47–51

```
49 Записывает в NameToFile значение new Dictionary<Utf8String, StreamFile>(tree.NameToFile, FileUtils.PlatformPathComparerUtf8)
50 Записывает в NameToTree значение new Dictionary<Utf8String, StreamTreeRef>(tree.NameToTree, FileUtils.PlatformPathComparerUtf8)
```

<a id="sym-15298"></a>

## Encode

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 58 · method

```
Encode(Func<StreamTree, IoHash> writeTree)
```

AST · строки 58–77

```
61 Вызывает EncodeChildren(writeTree)
64 Объявляет — Dictionary<Utf8String, int> basePathToCount = [];
65 Перебор — foreach ((Utf8String name, StreamFile file) in NameToFile)
67   Вызывает AddBasePath(basePathToCount, file.Path, name)
69 Перебор — foreach ((Utf8String name, StreamTreeRef tree) in NameToTree)
71   Вызывает AddBasePath(basePathToCount, tree.Path, name)
75 Объявляет — Utf8String basePath = (basePathToCount.Count == 0) ? Utf8String.Empty : basePathToCount.MaxBy(x => x.Value).Key;
76 Возвращает new StreamTree(basePath, NameToFile, NameToTree)
```

<a id="sym-15299"></a>

## EncodeRef

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 84 · method

```
EncodeRef(Func<StreamTree, IoHash> writeTree)
```

AST · строки 84–88

```
86 Объявляет — StreamTree tree = Encode(writeTree);
87 Возвращает new StreamTreeRef(tree.Path, writeTree(tree))
```

<a id="sym-15300"></a>

## EncodeChildren

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 94 · method

```
EncodeChildren(Func<StreamTree, IoHash> writeTree)
```

AST · строки 94–106

```
96 Перебор — foreach ((Utf8String subTreeName, StreamTreeBuilder subTreeBuilder) in NameToTreeBuilder)
98   Объявляет — StreamTree subTree = subTreeBuilder.Encode(writeTree);
99   Если subTree.NameToFile.Count > 0 || subTree.NameToTree.Count > 0
101     Объявляет — IoHash hash = writeTree(subTree);
102     Записывает в NameToTree[subTreeName] значение new StreamTreeRef(subTree.Path, hash)
105 Вызывает NameToTreeBuilder.Clear()
```

<a id="sym-15301"></a>

## AddBasePath

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 114 · method

```
AddBasePath(Dictionary<Utf8String, int> basePathToCount, Utf8String path, Utf8String name)
```

AST · строки 114–122

```
116 Если path.EndsWith(name) && path[^(name.Length + 1)] == '/'
118   Объявляет — Utf8String basePath = path[..^(name.Length + 1)];
119   Вызывает basePathToCount.TryGetValue(basePath, out int count)
120   Записывает в basePathToCount[basePath] значение count + 1
```

<a id="sym-15302"></a>

## AddFile

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeBuilder.cs, строка 133 · method

```
AddFile(string clientFile, StreamFile depotFile)
```

AST · строки 133–161

```
135 Если clientFile[0] == '/'
138   Записывает в clientFile значение clientFile[1..]
141 Объявляет — StreamTreeBuilder currentStreamDirectory = this;
142 Объявляет — string[] pathFragments = clientFile.Split('/');
146 Цикл — for (int i = 0; i < pathFragments.Length - 1; i++)
148   Объявляет — string pathFragment = pathFragments[i];
149   Объявляет — Utf8String unescapedFragment = new(PerforceUtils.UnescapePath(pathFragment));
151   Если !currentStreamDirectory.NameToTreeBuilder.TryGetValue(unescapedFragment, out StreamTreeBuilder? nextStreamDirectory)
153     Записывает в nextStreamDirectory значение new StreamTreeBuilder()
154     Вызывает currentStreamDirectory.NameToTreeBuilder.Add(unescapedFragment, nextStreamDirectory)
156   Записывает в currentStreamDirectory значение nextStreamDirectory
159 Объявляет — Utf8String filename = new(PerforceUtils.UnescapePath(pathFragments[^1]));
160 Записывает в currentStreamDirectory.NameToFile[filename] значение depotFile
```

<a id="sym-15303"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeReader.cs, строка 20 · method

```
ReadAsync(StreamTreeRef treeRef)
```

Явное объявление · строки 20–20

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15304"></a>

## StreamTreeMemoryReader

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeReader.cs, строка 37 · method

```
StreamTreeMemoryReader(Dictionary<IoHash, CbObject> hashToTree)
```

Границы Ctags · строки 37–40

```
39 Записывает в _hashToTree значение hashToTree
```

<a id="sym-15305"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/StreamTreeReader.cs, строка 43 · method

```
ReadAsync(StreamTreeRef treeRef)
```

AST · строки 43–46

```
45 Возвращает Task.FromResult(new StreamTree(treeRef.Path, _hashToTree[treeRef.Hash]))
```

<a id="sym-15306"></a>

## WorkspaceFileToMove

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 17 · method

```
WorkspaceFileToMove(StreamFile streamFile, CachedFileInfo trackedFile, WorkspaceFileInfo workspaceFile)
```

Границы Ctags · строки 17–22

```
19 Записывает в _streamFile значение streamFile
20 Записывает в _trackedFile значение trackedFile
21 Записывает в _workspaceFile значение workspaceFile
```

<a id="sym-15307"></a>

## WorkspaceFileToCopy

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 31 · method

```
WorkspaceFileToCopy(StreamFile streamFile, WorkspaceFileInfo sourceWorkspaceFile, WorkspaceFileInfo targetWorkspaceFile)
```

Границы Ctags · строки 31–36

```
33 Записывает в _streamFile значение streamFile
34 Записывает в _sourceWorkspaceFile значение sourceWorkspaceFile
35 Записывает в _targetWorkspaceFile значение targetWorkspaceFile
```

<a id="sym-15308"></a>

## WorkspaceFileToSync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 44 · method

```
WorkspaceFileToSync(StreamFile streamFile, WorkspaceFileInfo workspaceFile)
```

Границы Ctags · строки 44–48

```
46 Записывает в _streamFile значение streamFile
47 Записывает в _workspaceFile значение workspaceFile
```

<a id="sym-15309"></a>

## AddTransaction

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 61 · method

```
AddTransaction(WorkspaceDirectoryInfo workspaceRootDir, StreamSnapshot streamSnapshot, Dictionary<FileContentId, CachedFileInfo> contentIdToTrackedFile)
```

Границы Ctags · строки 61–73

```
63 Записывает в _streamSnapshot значение streamSnapshot
64 Записывает в _newWorkspaceRootDir значение new WorkspaceDirectoryInfo(workspaceRootDir.GetLocation())
66 Записывает в _contentIdToTrackedFile значение contentIdToTrackedFile
68 Объявляет — List<WorkspaceFileInfo> workspaceFiles = workspaceRootDir.GetFiles();
69 Перебор — foreach (WorkspaceFileInfo workspaceFile in workspaceFiles)
71   Записывает в _contentIdToWorkspaceFile[workspaceFile.ContentId] значение workspaceFile
```

<a id="sym-15310"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 75 · method

```
CreateAsync(WorkspaceDirectoryInfo workspaceRootDir, StreamSnapshot streamSnapshot, Dictionary<FileContentId, CachedFileInfo> contentIdToTrackedFile, int numWorkers)
```

AST · строки 75–82

```
77 Объявляет — AddTransaction transaction = new(workspaceRootDir, streamSnapshot, contentIdToTrackedFile);
78 Объявляет — using AsyncThreadPoolWorkQueue queue = new(numWorkers);
79 Операция — await queue.EnqueueAsync(_ => transaction.MergeDirectoryAsync(workspaceRootDir, transaction._newWorkspaceRootDir, streamSnapshot.Root, queue))
80 Операция — await queue.ExecuteAsync()
81 Возвращает transaction
```

<a id="sym-15311"></a>

## MergeDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 84 · method

```
MergeDirectoryAsync(WorkspaceDirectoryInfo workspaceDir, WorkspaceDirectoryInfo newWorkspaceDir, StreamTreeRef streamTreeRef, AsyncThreadPoolWorkQueue queue)
```

AST · строки 84–117

```
87 Вызывает Directory.CreateDirectory(workspaceDir.GetFullName())
90 Объявляет — StreamTree streamDir = _streamSnapshot.Lookup(streamTreeRef);
91 Перебор — foreach ((Utf8String subDirName, StreamTreeRef subDirRef) in streamDir.NameToTree)
93   Объявляет — WorkspaceDirectoryInfo? workspaceSubDir;
94   Если workspaceDir.NameToSubDirectory.TryGetValue(subDirName, out workspaceSubDir)
96     Операция — await MergeSubDirectoryAsync(subDirName, workspaceSubDir, subDirRef, newWorkspaceDir, queue)
99   Иначе
100     Операция — await AddSubDirectoryAsync(subDirName, newWorkspaceDir, subDirRef, queue)
105 Перебор — foreach ((Utf8String name, StreamFile streamFile) in streamDir.NameToFile)
107   Объявляет — WorkspaceFileInfo? workspaceFile;
108   Если workspaceDir.NameToFile.TryGetValue(name, out workspaceFile)
110     Вызывает newWorkspaceDir.NameToFile.Add(workspaceFile.Name, workspaceFile)
113   Иначе
114     Вызывает AddFile(newWorkspaceDir, name, streamFile)
```

<a id="sym-15312"></a>

## AddDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 119 · method

```
AddDirectoryAsync(WorkspaceDirectoryInfo newWorkspaceDir, StreamTreeRef streamTreeRef, AsyncThreadPoolWorkQueue queue)
```

AST · строки 119–135

```
121 Объявляет — StreamTree streamDir = _streamSnapshot.Lookup(streamTreeRef);
124 Вызывает Directory.CreateDirectory(newWorkspaceDir.GetFullName())
127 Перебор — foreach ((Utf8String subDirName, StreamTreeRef subDirRef) in streamDir.NameToTree)
129   Операция — await AddSubDirectoryAsync(subDirName, newWorkspaceDir, subDirRef, queue)
131 Перебор — foreach ((Utf8String name, StreamFile streamFile) in streamDir.NameToFile)
133   Вызывает AddFile(newWorkspaceDir, name, streamFile)
```

<a id="sym-15313"></a>

## MergeSubDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 137 · method

```
MergeSubDirectoryAsync(Utf8String name, WorkspaceDirectoryInfo workspaceSubDir, StreamTreeRef streamSubTreeRef, WorkspaceDirectoryInfo newWorkspaceDir, AsyncThreadPoolWorkQueue queue)
```

AST · строки 137–142

```
139 Объявляет — WorkspaceDirectoryInfo newWorkspaceSubDir = new(newWorkspaceDir, name, streamSubTreeRef);
140 Вызывает newWorkspaceDir.NameToSubDirectory.Add(name, newWorkspaceSubDir)
141 Операция — await queue.EnqueueAsync(_ => MergeDirectoryAsync(workspaceSubDir, newWorkspaceSubDir, streamSubTreeRef, queue))
```

<a id="sym-15314"></a>

## AddSubDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 144 · method

```
AddSubDirectoryAsync(Utf8String name, WorkspaceDirectoryInfo newWorkspaceDir, StreamTreeRef streamSubTreeRef, AsyncThreadPoolWorkQueue queue)
```

AST · строки 144–149

```
146 Объявляет — WorkspaceDirectoryInfo newWorkspaceSubDir = new(newWorkspaceDir, name, streamSubTreeRef);
147 Вызывает newWorkspaceDir.NameToSubDirectory.Add(name, newWorkspaceSubDir)
148 Операция — await queue.EnqueueAsync(_ => AddDirectoryAsync(newWorkspaceSubDir, streamSubTreeRef, queue))
```

<a id="sym-15315"></a>

## AddFile

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/AddTransaction.cs, строка 151 · method

```
AddFile(WorkspaceDirectoryInfo newWorkspaceDir, Utf8String name, StreamFile streamFile)
```

AST · строки 151–182

```
154 Объявляет — WorkspaceFileInfo workspaceFile = new(newWorkspaceDir, name, streamFile.ContentId);
155 Вызывает newWorkspaceDir.NameToFile.Add(name, workspaceFile)
158 Объявляет — CachedFileInfo? trackedFile;
159 Если _contentIdToTrackedFile.TryGetValue(streamFile.ContentId, out trackedFile)
161   Если _filesToMove.TryAdd(trackedFile, new WorkspaceFileToMove(streamFile, trackedFile, workspaceFile))
163     Вызывает workspaceFile.SetMetadata(trackedFile.Length, trackedFile.LastModifiedTicks, trackedFile.ReadOnly)
166   Иначе
167     Вызывает _filesToCopy.Enqueue(new WorkspaceFileToCopy(streamFile, _filesToMove[trackedFile]._workspaceFile, workspaceFile))
171 Иначе
172   Объявляет — WorkspaceFileInfo? sourceWorkspaceFile;
173   Если _contentIdToWorkspaceFile.TryGetValue(streamFile.ContentId, out sourceWorkspaceFile)
175     Вызывает _filesToCopy.Enqueue(new WorkspaceFileToCopy(streamFile, sourceWorkspaceFile, workspaceFile))
178   Иначе
179     Вызывает _filesToSync.Enqueue(new WorkspaceFileToSync(streamFile, workspaceFile))
```

<a id="sym-15316"></a>

## RemoveTransaction

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 20 · method

```
RemoveTransaction(WorkspaceDirectoryInfo workspaceRootDir, StreamSnapshot streamSnapshot, Dictionary<FileContentId, CachedFileInfo> contentIdToTrackedFile)
```

Границы Ctags · строки 20–25

```
22 Записывает в _newWorkspaceRootDir значение new WorkspaceDirectoryInfo(workspaceRootDir.GetLocation())
23 Записывает в _streamSnapshot значение streamSnapshot
24 Записывает в _contentIdToTrackedFile значение contentIdToTrackedFile
```

<a id="sym-15317"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 27 · method

```
CreateAsync(WorkspaceDirectoryInfo workspaceRootDir, StreamSnapshot streamSnapshot, Dictionary<FileContentId, CachedFileInfo> contentIdToTrackedFile, int numWorkers)
```

AST · строки 27–35

```
29 Объявляет — RemoveTransaction transaction = new(workspaceRootDir, streamSnapshot, contentIdToTrackedFile);
31 Объявляет — using AsyncThreadPoolWorkQueue queue = new(numWorkers);
32 Операция — await queue.EnqueueAsync(_ => transaction.MergeAsync(workspaceRootDir, transaction._newWorkspaceRootDir, streamSnapshot.Root, queue))
33 Операция — await queue.ExecuteAsync()
34 Возвращает transaction
```

<a id="sym-15318"></a>

## MergeAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 37 · method

```
MergeAsync(WorkspaceDirectoryInfo workspaceDir, WorkspaceDirectoryInfo newWorkspaceDir, StreamTreeRef streamTreeRef, AsyncThreadPoolWorkQueue queue)
```

AST · строки 37–68

```
39 Объявляет — StreamTree streamDir = _streamSnapshot.Lookup(streamTreeRef);
42 Перебор — foreach (WorkspaceDirectoryInfo workspaceSubDir in workspaceDir.NameToSubDirectory.Values)
44   Объявляет — StreamTreeRef? streamSubTreeRef;
45   Если streamDir.NameToTree.TryGetValue(workspaceSubDir.Name, out streamSubTreeRef)
47     Операция — await MergeSubDirectoryAsync(workspaceSubDir.Name, newWorkspaceDir, workspaceSubDir, streamSubTreeRef, queue)
50   Иначе
51     Операция — await RemoveDirectoryAsync(workspaceSubDir, queue)
56 Перебор — foreach (WorkspaceFileInfo workspaceFile in workspaceDir.NameToFile.Values)
58   Объявляет — StreamFile? streamFile;
59   Если streamDir != null && streamDir.NameToFile.TryGetValue(workspaceFile.Name, out streamFile) && streamFile.ContentId.Equals(workspaceFile.ContentId)
61     Вызывает newWorkspaceDir.NameToFile.Add(workspaceFile.Name, workspaceFile)
64   Иначе
65     Вызывает RemoveFile(workspaceFile)
```

<a id="sym-15319"></a>

## MergeSubDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 70 · method

```
MergeSubDirectoryAsync(Utf8String name, WorkspaceDirectoryInfo newWorkspaceDir, WorkspaceDirectoryInfo workspaceSubDir, StreamTreeRef streamSubTreeRef, AsyncThreadPoolWorkQueue queue)
```

AST · строки 70–75

```
72 Объявляет — WorkspaceDirectoryInfo newWorkspaceSubDir = new(newWorkspaceDir, name, streamSubTreeRef);
73 Вызывает newWorkspaceDir.NameToSubDirectory.Add(newWorkspaceSubDir.Name, newWorkspaceSubDir)
74 Операция — await queue.EnqueueAsync(_ => MergeAsync(workspaceSubDir, newWorkspaceSubDir, streamSubTreeRef, queue))
```

<a id="sym-15320"></a>

## RemoveDirectoryAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 77 · method

```
RemoveDirectoryAsync(WorkspaceDirectoryInfo workspaceDir, AsyncThreadPoolWorkQueue queue)
```

AST · строки 77–89

```
79 Вызывает _directoriesToDelete.Enqueue(workspaceDir)
81 Перебор — foreach (WorkspaceDirectoryInfo workspaceSubDir in workspaceDir.NameToSubDirectory.Values)
83   Операция — await queue.EnqueueAsync(_ => RemoveDirectoryAsync(workspaceSubDir, queue))
85 Перебор — foreach (WorkspaceFileInfo workspaceFile in workspaceDir.NameToFile.Values)
87   Вызывает RemoveFile(workspaceFile)
```

<a id="sym-15321"></a>

## RemoveFile

Source/Programs/Shared/EpicGames.Perforce.Managed/Transactions/RemoveTransaction.cs, строка 91 · method

```
RemoveFile(WorkspaceFileInfo workspaceFile)
```

AST · строки 91–97

```
93 Если _contentIdToTrackedFile.ContainsKey(workspaceFile.ContentId) || !_filesToMove.TryAdd(workspaceFile.ContentId, workspaceFile)
95   Вызывает _filesToDelete.Enqueue(workspaceFile)
```

<a id="sym-15322"></a>

## WorkspaceDirectoryInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 48 · method

```
WorkspaceDirectoryInfo(DirectoryReference rootDir)
```

Границы Ctags · строки 48–51

```
50 Пустое тело функции.
```

<a id="sym-15323"></a>

## AddFile

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 76 · method

```
AddFile(Utf8String path, long length, long lastModifiedTicks, bool readOnly, FileContentId contentId)
```

AST · строки 76–98

```
78 Записывает в StreamDirectoryDigest значение IoHash.Zero
80 Объявляет — int idx = path.Span.IndexOf((byte)'/');
81 Если idx == -1
83   Записывает в NameToFile[path] значение new WorkspaceFileInfo(this, path, length, lastModifiedTicks, readOnly, contentId)
86 Иначе
87   Объявляет — Utf8String name = path.Slice(0, idx);
89   Объявляет — WorkspaceDirectoryInfo? subDirectory;
90   Если !NameToSubDirectory.TryGetValue(name, out subDirectory)
92     Записывает в subDirectory значение new WorkspaceDirectoryInfo(this, name, null)
93     Записывает в NameToSubDirectory[name] значение subDirectory
96   Вызывает subDirectory.AddFile(path.Slice(idx + 1), length, lastModifiedTicks, readOnly, contentId)
```

<a id="sym-15324"></a>

## GetFiles

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 104 · method

```
GetFiles()
```

AST · строки 104–109

```
106 Объявляет — List<WorkspaceFileInfo> files = [];
107 Вызывает GetFilesInternal(files)
108 Возвращает files
```

<a id="sym-15325"></a>

## GetFilesInternal

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 115 · method

```
GetFilesInternal(List<WorkspaceFileInfo> files)
```

AST · строки 115–123

```
117 Вызывает files.AddRange(NameToFile.Values)
119 Перебор — foreach (KeyValuePair<Utf8String, WorkspaceDirectoryInfo> pair in NameToSubDirectory)
121   Вызывает pair.Value.GetFilesInternal(files)
```

<a id="sym-15326"></a>

## RefreshAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 130 · method

```
RefreshAsync(bool removeUntracked, int numWorkers)
```

AST · строки 130–138

```
132 Объявляет — ConcurrentQueue<FileInfo> concurrentFilesToDelete = new();
133 Объявляет — ConcurrentQueue<DirectoryInfo> concurrentDirectoriesToDelete = new();
134 Объявляет — using AsyncThreadPoolWorkQueue queue = new(numWorkers);
135 Операция — await queue.EnqueueAsync(_ => RefreshAsync(new DirectoryInfo(GetFullName()), removeUntracked, concurrentFilesToDelete, concurrentDirectoriesToDelete, queue))
136 Операция — await queue.ExecuteAsync()
137 Возвращает (concurrentFilesToDelete.ToArray(), concurrentDirectoriesToDelete.ToArray())
```

<a id="sym-15327"></a>

## RefreshAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 148 · method

```
RefreshAsync(DirectoryInfo info, bool removeUntracked, ConcurrentQueue<FileInfo> filesToDelete, ConcurrentQueue<DirectoryInfo> directoriesToDelete, AsyncThreadPoolWorkQueue queue)
```

AST · строки 148–208

```
151 Объявляет — Dictionary<Utf8String, WorkspaceDirectoryInfo> newNameToSubDirectory = new(NameToSubDirectory.Count, NameToSubDirectory.Comparer);
154 Объявляет — Dictionary<Utf8String, WorkspaceFileInfo> newNameToFile = new(NameToFile.Count, NameToFile.Comparer);
156 Перебор — foreach (FileSystemInfo fileSystemInfo in info.EnumerateFileSystemInfos())
158   Если fileSystemInfo is DirectoryInfo subDirectoryInfo
160     Объявляет — WorkspaceDirectoryInfo? subDirectory;
161     Если NameToSubDirectory.TryGetValue(new Utf8String(subDirectoryInfo.Name), out subDirectory)
163       Вызывает newNameToSubDirectory.Add(subDirectory.Name, subDirectory)
164       Операция — await queue.EnqueueAsync(_ => subDirectory.RefreshAsync(subDirectoryInfo, removeUntracked, filesToDelete, directoriesToDelete, queue))
166     Иначе
166       Если removeUntracked
168         Вызывает directoriesToDelete.Enqueue(subDirectoryInfo)
172   Иначе
173     Объявляет — FileInfo file = (FileInfo)fileSystemInfo;
174     Объявляет — WorkspaceFileInfo? stagedFile;
175     Если NameToFile.TryGetValue(new Utf8String(file.Name), out stagedFile)
177       Если stagedFile.MatchesAttributes(file)
179         Вызывает newNameToFile.Add(stagedFile.Name, stagedFile)
182       Иначе
183         Вызывает filesToDelete.Enqueue(file)
187     Иначе
188       Если removeUntracked
190         Вызывает filesToDelete.Enqueue(file)
195 Записывает в NameToSubDirectory значение newNameToSubDirectory
198 Если NameToFile.Count != newNameToFile.Count
200   Цикл — for (WorkspaceDirectoryInfo? directory = this; directory != null && directory.StreamDirectoryDigest != IoHash.Zero; directory = directory.ParentDirectory)
202     Записывает в directory.StreamDirectoryDigest значение IoHash.Zero
207 Записывает в NameToFile значение newNameToFile
```

<a id="sym-15328"></a>

## FindDifferencesAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 214 · method

```
FindDifferencesAsync(int numWorkers)
```

AST · строки 214–221

```
216 Объявляет — ConcurrentQueue<string> paths = new();
217 Объявляет — using AsyncThreadPoolWorkQueue queue = new(numWorkers);
218 Операция — await queue.EnqueueAsync(_ => FindDifferencesAsync(new DirectoryInfo(GetFullName()), "/", paths, queue))
219 Операция — await queue.ExecuteAsync()
220 Возвращает [.. paths.OrderBy(x => x)]
```

<a id="sym-15329"></a>

## FindDifferencesAsync

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 230 · method

```
FindDifferencesAsync(DirectoryInfo directory, string path, ConcurrentQueue<string> paths, AsyncThreadPoolWorkQueue queue)
```

AST · строки 230–273

```
233 Объявляет — HashSet<Utf8String> remainingSubDirectoryNames = [.. NameToSubDirectory.Keys];
234 Перебор — foreach (DirectoryInfo subDirectory in directory.EnumerateDirectories())
236   Объявляет — WorkspaceDirectoryInfo? stagedSubDirectory;
237   Если NameToSubDirectory.TryGetValue(new Utf8String(subDirectory.Name), out stagedSubDirectory)
239     Вызывает remainingSubDirectoryNames.Remove(new Utf8String(subDirectory.Name))
240     Операция — await queue.EnqueueAsync(_ => stagedSubDirectory.FindDifferencesAsync(subDirectory, String.Format("{0}{1}/", path, subDirectory.Name), paths, queue))
241     Переходит к следующей итерации — continue;
243   Вызывает paths.Enqueue(String.Format("+{0}{1}/...", path, subDirectory.Name))
245 Перебор — foreach (Utf8String remainingSubDirectoryName in remainingSubDirectoryNames)
247   Вызывает paths.Enqueue(String.Format("-{0}{1}/...", path, remainingSubDirectoryName))
251 Объявляет — HashSet<Utf8String> remainingFileNames = [.. NameToFile.Keys];
252 Перебор — foreach (FileInfo file in directory.EnumerateFiles())
254   Объявляет — WorkspaceFileInfo? stagedFile;
255   Если !NameToFile.TryGetValue(new Utf8String(file.Name), out stagedFile)
257     Вызывает paths.Enqueue(String.Format("+{0}{1}", path, file.Name))
259   Иначе
259     Если !stagedFile.MatchesAttributes(file)
261       Вызывает paths.Enqueue(String.Format("!{0}{1}", path, file.Name))
262       Вызывает remainingFileNames.Remove(new Utf8String(file.Name))
265     Иначе
266       Вызывает remainingFileNames.Remove(new Utf8String(file.Name))
269 Перебор — foreach (Utf8String remainingFileName in remainingFileNames)
271   Вызывает paths.Enqueue(String.Format("-{0}{1}", path, remainingFileName))
```

<a id="sym-15330"></a>

## GetFullName

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 279 · method

```
GetFullName()
```

AST · строки 279–284

```
281 Объявляет — StringBuilder builder = new();
282 Вызывает AppendFullPath(builder)
283 Возвращает builder.ToString()
```

<a id="sym-15331"></a>

## GetLocation

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 290 · method

```
GetLocation()
```

AST · строки 290–293

```
292 Возвращает new DirectoryReference(GetFullName())
```

<a id="sym-15332"></a>

## AppendClientPath

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 299 · method

```
AppendClientPath(StringBuilder builder)
```

AST · строки 299–307

```
301 Если ParentDirectory != null
303   Вызывает ParentDirectory.AppendClientPath(builder)
304   Вызывает builder.Append(Name)
305   Вызывает builder.Append(Path.DirectorySeparatorChar)
```

<a id="sym-15333"></a>

## AppendFullPath

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 313 · method

```
AppendFullPath(StringBuilder builder)
```

AST · строки 313–321

```
315 Если ParentDirectory != null
317   Вызывает ParentDirectory.AppendFullPath(builder)
318   Вызывает builder.Append(Path.DirectorySeparatorChar)
320 Вызывает builder.Append(Name)
```

<a id="sym-15334"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 324 · method

```
ToString()
```

AST · строки 324–327

```
326 Возвращает GetFullName()
```

<a id="sym-15335"></a>

## ReadWorkspaceDirectoryInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 335 · method

```
ReadWorkspaceDirectoryInfo(this MemoryReader reader, WorkspaceDirectoryInfo directoryInfo, ManagedWorkspaceVersion version)
```

AST · строки 335–367

```
337 Если version < ManagedWorkspaceVersion.AddDigest
339   Записывает в directoryInfo.StreamDirectoryDigest значение IoHash.Zero
341 Иначе
341   Если version < ManagedWorkspaceVersion.AddDigestIoHash
343     Вызывает reader.ReadFixedLengthBytes(Sha1.Length)
344     Записывает в directoryInfo.StreamDirectoryDigest значение IoHash.Zero
347   Иначе
348     Записывает в directoryInfo.StreamDirectoryDigest значение reader.ReadIoHash()
351 Объявляет — int numFiles = reader.ReadInt32();
352 Цикл — for (int idx = 0; idx < numFiles; idx++)
354   Объявляет — WorkspaceFileInfo fileInfo = reader.ReadWorkspaceFileInfo(directoryInfo);
355   Вызывает directoryInfo.NameToFile.Add(fileInfo.Name, fileInfo)
358 Объявляет — int numSubDirectories = reader.ReadInt32();
359 Цикл — for (int idx = 0; idx < numSubDirectories; idx++)
361   Объявляет — Utf8String name = reader.ReadNullTerminatedUtf8String();
363   Объявляет — WorkspaceDirectoryInfo subDirectory = new(directoryInfo, name, null);
364   Вызывает reader.ReadWorkspaceDirectoryInfo(subDirectory, version)
365   Записывает в directoryInfo.NameToSubDirectory[subDirectory.Name] значение subDirectory
```

<a id="sym-15336"></a>

## WriteWorkspaceDirectoryInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 369 · method

```
WriteWorkspaceDirectoryInfo(this MemoryWriter writer, WorkspaceDirectoryInfo directoryInfo)
```

AST · строки 369–385

```
371 Вызывает writer.WriteIoHash(directoryInfo.StreamDirectoryDigest)
373 Вызывает writer.WriteInt32(directoryInfo.NameToFile.Count)
374 Перебор — foreach (WorkspaceFileInfo file in directoryInfo.NameToFile.Values)
376   Вызывает writer.WriteWorkspaceFileInfo(file)
379 Вызывает writer.WriteInt32(directoryInfo.NameToSubDirectory.Count)
380 Перебор — foreach (WorkspaceDirectoryInfo subDirectory in directoryInfo.NameToSubDirectory.Values)
382   Вызывает writer.WriteNullTerminatedUtf8String(subDirectory.Name)
383   Вызывает writer.WriteWorkspaceDirectoryInfo(subDirectory)
```

<a id="sym-15337"></a>

## GetSerializedSize

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceDirectoryInfo.cs, строка 387 · method

```
GetSerializedSize(this WorkspaceDirectoryInfo directoryInfo)
```

AST · строки 387–390

```
389 Возвращает Digest<Sha1>.Length + sizeof(int) + directoryInfo.NameToFile.Values.Sum(x => x.GetSerializedSize()) + sizeof(int) + directoryInfo.NameToSubDirectory.Values.Sum(x => x.Name.GetNullTerminatedSize() + x.GetSerializedSize())
```

<a id="sym-15338"></a>

## WorkspaceFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 21 · method

```
WorkspaceFileInfo(WorkspaceDirectoryInfo directory, Utf8String name, FileContentId contentId)
```

Границы Ctags · строки 21–26

```
23 Записывает в Directory значение directory
24 Записывает в Name значение name
25 Записывает в ContentId значение contentId
```

<a id="sym-15339"></a>

## WorkspaceFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 28 · method

```
WorkspaceFileInfo(WorkspaceDirectoryInfo directory, Utf8String name, FileInfo info, FileContentId contentId)
```

Границы Ctags · строки 28–31

```
30 Пустое тело функции.
```

<a id="sym-15340"></a>

## WorkspaceFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 33 · method

```
WorkspaceFileInfo(WorkspaceDirectoryInfo directory, Utf8String name, long length, long lastModifiedTicks, bool readOnly, FileContentId contentId)
```

Границы Ctags · строки 33–41

```
35 Записывает в Directory значение directory
36 Записывает в Name значение name
37 Записывает в _length значение length
38 Записывает в _lastModifiedTicks значение lastModifiedTicks
39 Записывает в _readOnly значение readOnly
40 Записывает в ContentId значение contentId
```

<a id="sym-15341"></a>

## SetMetadata

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 43 · method

```
SetMetadata(long length, long lastModifiedTicks, bool readOnly)
```

AST · строки 43–48

```
45 Записывает в _length значение length
46 Записывает в _lastModifiedTicks значение lastModifiedTicks
47 Записывает в _readOnly значение readOnly
```

<a id="sym-15342"></a>

## UpdateMetadata

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 50 · method

```
UpdateMetadata()
```

AST · строки 50–59

```
52 Объявляет — FileInfo info = new(GetFullName());
53 Если info.Exists
55   Записывает в _length значение info.Length
56   Записывает в _lastModifiedTicks значение info.LastWriteTimeUtc.Ticks
57   Записывает в _readOnly значение info.Attributes.HasFlag(FileAttributes.ReadOnly)
```

<a id="sym-15343"></a>

## MatchesAttributes

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 61 · method

```
MatchesAttributes(FileInfo info)
```

AST · строки 61–64

```
63 Возвращает _length == info.Length && _lastModifiedTicks == info.LastWriteTimeUtc.Ticks && (info.Attributes.HasFlag(FileAttributes.ReadOnly) == _readOnly)
```

<a id="sym-15344"></a>

## GetClientPath

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 66 · method

```
GetClientPath()
```

AST · строки 66–72

```
68 Объявляет — StringBuilder builder = new();
69 Вызывает Directory.AppendClientPath(builder)
70 Вызывает builder.Append(Name)
71 Возвращает builder.ToString()
```

<a id="sym-15345"></a>

## GetFullName

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 74 · method

```
GetFullName()
```

AST · строки 74–81

```
76 Объявляет — StringBuilder builder = new();
77 Вызывает Directory.AppendFullPath(builder)
78 Вызывает builder.Append(Path.DirectorySeparatorChar)
79 Вызывает builder.Append(Name)
80 Возвращает builder.ToString()
```

<a id="sym-15346"></a>

## GetLocation

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 83 · method

```
GetLocation()
```

AST · строки 83–86

```
85 Возвращает new FileReference(GetFullName())
```

<a id="sym-15347"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 88 · method

```
ToString()
```

AST · строки 88–91

```
90 Возвращает GetFullName()
```

<a id="sym-15348"></a>

## ReadWorkspaceFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 96 · method

```
ReadWorkspaceFileInfo(this MemoryReader reader, WorkspaceDirectoryInfo directory)
```

AST · строки 96–104

```
98 Объявляет — Utf8String name = reader.ReadNullTerminatedUtf8String();
99 Объявляет — long length = reader.ReadInt64();
100 Объявляет — long lastModifiedTicks = reader.ReadInt64();
101 Объявляет — bool readOnly = reader.ReadBoolean();
102 Объявляет — FileContentId contentId = reader.ReadFileContentId();
103 Возвращает new WorkspaceFileInfo(directory, name, length, lastModifiedTicks, readOnly, contentId)
```

<a id="sym-15349"></a>

## WriteWorkspaceFileInfo

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 106 · method

```
WriteWorkspaceFileInfo(this MemoryWriter writer, WorkspaceFileInfo fileInfo)
```

AST · строки 106–113

```
108 Вызывает writer.WriteNullTerminatedUtf8String(fileInfo.Name)
109 Вызывает writer.WriteInt64(fileInfo._length)
110 Вызывает writer.WriteInt64(fileInfo._lastModifiedTicks)
111 Вызывает writer.WriteBoolean(fileInfo._readOnly)
112 Вызывает writer.WriteFileContentId(fileInfo.ContentId)
```

<a id="sym-15350"></a>

## GetSerializedSize

Source/Programs/Shared/EpicGames.Perforce.Managed/WorkspaceFileInfo.cs, строка 115 · method

```
GetSerializedSize(this WorkspaceFileInfo fileInfo)
```

AST · строки 115–118

```
117 Возвращает fileInfo.Name.GetNullTerminatedSize() + sizeof(long) + sizeof(long) + sizeof(byte) + fileInfo.ContentId.GetSerializedSize()
```

<a id="sym-15351"></a>

## DotNetPerforceLib

Source/Programs/Shared/EpicGames.Perforce.Native/DotNetPerforceLib.Build.cs, строка 8 · method

```
DotNetPerforceLib(ReadOnlyTargetRules target)
```

Границы Ctags · строки 8–53

```
10 Если target.Platform == UnrealTargetPlatform.Win64
12   Вызывает PrivateDefinitions.Add("OS_NT")
13   Вызывает PrivateDefinitions.Add("_CRT_NONSTDC_NO_DEPRECATE")
16 Вызывает PublicIncludePathModuleNames.Add("Core")
18 Вызывает PrivateDependencyModuleNames.Add("OpenSSL")
20 Объявляет — string apiPath = Target.UEThirdPartySourceDirectory + "Perforce/p4api-2023.2/";
21 Если target.Platform == UnrealTargetPlatform.Linux
23   Вызывает PublicSystemIncludePaths.Add(apiPath + "Linux/include")
24   Вызывает PublicAdditionalLibraries.Add(apiPath + "Linux/lib/libclient.a")
25   Вызывает PublicAdditionalLibraries.Add(apiPath + "Linux/lib/librpc.a")
26   Вызывает PublicAdditionalLibraries.Add(apiPath + "Linux/lib/libsupp.a")
27   Вызывает PublicAdditionalLibraries.Add(apiPath + "Linux/lib/libp4script_cstub.a")
29   Вызывает PublicSystemLibraries.Add("dl")
31 Иначе
31   Если target.Platform == UnrealTargetPlatform.Mac
33     Вызывает PublicIncludePaths.Add(apiPath + "Mac/include")
34     Вызывает PublicAdditionalLibraries.Add(apiPath + "Mac/lib/libclient.a")
35     Вызывает PublicAdditionalLibraries.Add(apiPath + "Mac/lib/librpc.a")
36     Вызывает PublicAdditionalLibraries.Add(apiPath + "Mac/lib/libsupp.a")
37     Вызывает PublicAdditionalLibraries.Add(apiPath + "Mac/lib/libp4script_cstub.a")
39     Вызывает PublicFrameworks.Add("Foundation")
40     Вызывает PublicFrameworks.Add("CoreFoundation")
41     Вызывает PublicFrameworks.Add("CoreGraphics")
42     Вызывает PublicFrameworks.Add("CoreServices")
43     Вызывает PublicFrameworks.Add("Security")
45   Иначе
45     Если target.Platform == UnrealTargetPlatform.Win64
47       Вызывает PublicIncludePaths.Add(apiPath + "Win64/include")
48       Вызывает PublicAdditionalLibraries.Add(apiPath + "Win64/lib/libclient.lib")
49       Вызывает PublicAdditionalLibraries.Add(apiPath + "Win64/lib/librpc.lib")
50       Вызывает PublicAdditionalLibraries.Add(apiPath + "Win64/lib/libsupp.lib")
51       Вызывает PublicAdditionalLibraries.Add(apiPath + "Win64/lib/libp4script_cstub.lib")
```

<a id="sym-15352"></a>

## DotNetPerforceLibTarget

Source/Programs/Shared/EpicGames.Perforce.Native/DotNetPerforceLib.Target.cs, строка 9 · method

```
DotNetPerforceLibTarget(TargetInfo target)
```

Границы Ctags · строки 9–37

```
11 Записывает в Type значение TargetType.Program
12 Записывает в IncludeOrderVersion значение EngineIncludeOrderVersion.Latest
13 Записывает в LinkType значение TargetLinkType.Monolithic
14 Записывает в LaunchModuleName значение "DotNetPerforceLib"
16 Записывает в bShouldCompileAsDLL значение true
18 Записывает в bBuildDeveloperTools значение false
19 Записывает в bCompileICU значение false
20 Записывает в bBuildWithEditorOnlyData значение false
21 Записывает в bCompileAgainstEngine значение false
22 Записывает в bCompileAgainstCoreUObject значение false
24 Объявляет — string configFolder = (target.Configuration == UnrealTargetConfiguration.Shipping) ? "Release" : "Debug";
25 Если target.Platform == UnrealTargetPlatform.Win64
27   Записывает в OutputFile значение $"Binaries/DotNET/EpicGames.Perforce.Native/win-x64/{configFolder}/EpicGames.Perforce.Native.dll"
29 Иначе
29   Если target.Platform == UnrealTargetPlatform.Mac
31     Записывает в OutputFile значение $"Binaries/DotNET/EpicGames.Perforce.Native/mac-x64/{configFolder}/EpicGames.Perforce.Native.dylib"
33   Иначе
33     Если target.Platform == UnrealTargetPlatform.Linux
35       Записывает в OutputFile значение $"Binaries/DotNET/EpicGames.Perforce.Native/linux-x64/{configFolder}/EpicGames.Perforce.Native.so"
```

<a id="sym-15353"></a>

## TestImportAtChange

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceChangeViewTest.cs, строка 11 · method

```
TestImportAtChange()
```

AST · строки 11–51

```
13 Объявляет — string[] viewLines = [ "//UE5/Main/Testing/...@123", "//UE5/Main/Testing/Foo/...@456", "//UE5/Main/Testing/Foo/Bar/...@100", ];
20 Объявляет — PerforceChangeView changeView = PerforceChangeView.Parse(viewLines, true);
22 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/File.txt", 1))
23 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Other/File.txt", 1))
24 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/File.txt", 1))
25 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/File.txt", 1))
26 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/Bar/File.txt", 1))
28 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/File.txt", 100))
29 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Other/File.txt", 100))
30 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/File.txt", 100))
31 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/File.txt", 100))
32 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/Bar/File.txt", 100))
34 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/File.txt", 101))
35 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Other/File.txt", 101))
36 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/File.txt", 101))
37 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/File.txt", 101))
38 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/Foo/Bar/File.txt", 101))
40 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/File.txt", 124))
41 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Other/File.txt", 124))
42 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/File.txt", 124))
43 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Testing/Foo/File.txt", 124))
44 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/Foo/Bar/File.txt", 124))
46 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/File.txt", 457))
47 Вызывает Assert.IsTrue(changeView.IsVisible("//UE5/Main/Other/File.txt", 457))
48 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/File.txt", 457))
49 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/Foo/File.txt", 457))
50 Вызывает Assert.IsFalse(changeView.IsVisible("//UE5/Main/Testing/Foo/Bar/File.txt", 457))
```

<a id="sym-15354"></a>

## FileWildcard

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 12 · method

```
FileWildcard()
```

AST · строки 12–23

```
14 Вызывает AssertInclude(true, "main.h", "*")
15 Вызывает AssertInclude(true, "/main.h", "*")
16 Вызывает AssertInclude(false, "/Engine/main.h", "*")
17 Вызывает AssertInclude(true, "/Engine/main.h", "-*")
18 Вызывает AssertInclude(false, "/Engine/Foo/main.h", "*")
19 Вызывает AssertInclude(true, "/Engine/main.h", "-*")
20 Вызывает AssertInclude(true, "/setup.bat", "-/...", "/*")
21 Вызывает AssertInclude(true, "/setup.bat", "-/...", "*")
22 Вызывает AssertInclude(false, "/Engine/main.cpp", "-/...", "*")
```

<a id="sym-15355"></a>

## DirectoryWildcard

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 26 · method

```
DirectoryWildcard()
```

AST · строки 26–49

```
28 Вызывает AssertInclude(true, "/Engine/main.h", "/Engine/...")
29 Вызывает AssertInclude(true, "/Engine/Foo/foo.h", "/Engine/...")
30 Вызывает AssertInclude(true, "/foo.h", "/...")
31 Вызывает AssertInclude(true, "/foo.h", "...")
32 Вызывает AssertInclude(true, "foo.h", "...h")
33 Вызывает AssertInclude(true, "/Engine/foo.h", "/...")
34 Вызывает AssertInclude(true, "/Engine/main.cpp", "-/...", "/Engine/...")
35 Вызывает AssertInclude(false, "/Engine/readme.txt", "-...", "/Docs/...")
36 Вызывает AssertInclude(false, "/Engine/readme.txt", "/Docs/...", "-...")
37 Вызывает AssertInclude(false, "/Docs/readme.txt", "-/...", "/Engine/...")
38 Вызывает AssertInclude(false, "/Docs/readme.txt", "-...", "/Engine/...")
39 Вызывает AssertInclude(false, "/Engine/main.cpp", "/...", "-/Engine/...")
41 Вызывает AssertInclude(false, "/Engine/main.cpp", "-...")
42 Вызывает AssertInclude(false, "Engine/main.cpp", "-...")
43 Вызывает AssertInclude(true, "/main.cpp", "-...", "*")
44 Вызывает AssertInclude(true, "main.cpp", "-...", "*")
45 Вызывает AssertInclude(true, "Engine/main.cpp", "-...", "Engine/...")
46 Вызывает AssertInclude(true, "/Engine/main.cpp", "-...", "/Engine/...")
47 Вызывает AssertInclude(true, "/Engine/main.cpp", "-...", "Engine/...")
48 Вызывает AssertInclude(true, "Engine/main.cpp", "-...", "/Engine/...")
```

<a id="sym-15356"></a>

## DirectoryWildcardFileTypes

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 52 · method

```
DirectoryWildcardFileTypes()
```

AST · строки 52–63

```
54 Вызывает AssertInclude(true, "/Engine/main.h", "/Engine/...h")
55 Вызывает AssertInclude(true, "/Engine/Foo/foo.h", "/Engine/...h")
56 Вызывает AssertInclude(true, "/foo.h", "/...h")
57 Вызывает AssertInclude(true, "/foo.h", "...h")
58 Вызывает AssertInclude(true, "foo.h", "...h")
59 Вызывает AssertInclude(true, "/Engine/foo.h", "/...h")
60 Вызывает AssertInclude(false, "/Engine/foo.h", "/...c")
61 Вызывает AssertInclude(true, "/Engine/readme.txt", "-...h", "-...cpp")
62 Вызывает AssertInclude(false, "/Engine/readme.txt", "/Docs/...", "-...h", "-...cpp")
```

<a id="sym-15357"></a>

## Exact

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 66 · method

```
Exact()
```

AST · строки 66–78

```
69 Вызывает AssertInclude(true, "/main.cpp", "/main.cpp")
70 Вызывает AssertInclude(true, "/main.cpp", "main.cpp")
71 Вызывает AssertInclude(true, "main.cpp", "main.cpp")
72 Вызывает AssertInclude(true, "main.cpp", "/main.cpp")
74 Вызывает AssertInclude(true, "/Engine/main.cpp", "/Engine/main.cpp")
75 Вызывает AssertInclude(false, "/Engine/main.cpp", "/Engine/main.c")
76 Вызывает AssertInclude(false, "/Engine/main.cpp", "-/Engine/main.cpp")
77 Вызывает AssertInclude(true, "/Engine/main.cpp", "-/Engine/main.c", "/Engine/main.cpp")
```

<a id="sym-15358"></a>

## EntryParse

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 81 · method

```
EntryParse()
```

AST · строки 81–90

```
83 Вызывает AssertEntry("/Engine/...", true, "...", "/Engine/", "")
84 Вызывает AssertEntry("/Engine/....cpp", true, "...", "/Engine/", ".cpp")
85 Вызывает AssertEntry("/Engine/*", true, "*", "/Engine/", "")
86 Вызывает AssertEntry("/Engine/*.h", true, "*", "/Engine/", ".h")
87 Вызывает AssertEntry("/Engine/main.cpp", true, "", "/Engine/main.cpp", "")
88 Вызывает AssertEntry("-/Engine/...", false, "...", "/Engine/", "")
89 Вызывает AssertEntry("-/*", false, "*", "/", "")
```

<a id="sym-15359"></a>

## AssertInclude

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 92 · method

```
AssertInclude(bool expectIncluded, string path, params string[] filters)
```

AST · строки 92–95

```
94 Вызывает Assert.AreEqual(expectIncluded, PerforceViewFilter.Parse(filters).IncludeFile(path, StringComparison.OrdinalIgnoreCase))
```

<a id="sym-15360"></a>

## AssertEntry

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewFilterTest.cs, строка 97 · method

```
AssertEntry(string text, bool include, string wildcard, string prefix, string suffix)
```

AST · строки 97–104

```
99 Объявляет — PerforceViewFilterEntry e = PerforceViewFilterEntry.Parse(text);
100 Вызывает Assert.AreEqual(include, e.Include)
101 Вызывает Assert.AreEqual(wildcard, e.Wildcard)
102 Вызывает Assert.AreEqual(prefix, e.Prefix)
103 Вызывает Assert.AreEqual(suffix, e.Suffix)
```

<a id="sym-15361"></a>

## Mappings

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewMapTests.cs, строка 12 · method

```
Mappings()
```

AST · строки 12–44

```
15 Вызывает AssertMapSpec("//UE5/Main/Engine/Plugins/....xml Engine/Plugins/....xml") .Maps("//UE5/Main/Engine/Plugins/SomeFile.xml", "Engine/Plugins/SomeFile.xml") .Maps("//UE5/Main/Engine/Plugins/Sub/Dir/SomeFile.xml", "Engine/Plugins/Sub/Dir/SomeFile.xml") .NoMap("//UE5/Main/Engine/Plugins/SomeFile.cpp")
21 Вызывает AssertMapSpec("//UE5/Engine/... Engine/...") .Maps("//UE5/Engine/SomeFile.xml", "Engine/SomeFile.xml") .Maps("//UE5/Engine/Some/Dir/SomeFile.xml", "Engine/Some/Dir/SomeFile.xml")
26 Вызывает AssertMapSpec("//UE5/Engine/... NewDir/...") .Maps("//UE5/Engine/SomeFile.xml", "NewDir/SomeFile.xml") .Maps("//UE5/Engine/Some/Dir/SomeFile.xml", "NewDir/Some/Dir/SomeFile.xml")
31 Вызывает AssertMapSpec("//UE5/Engine/* Engine/*") .Maps("//UE5/Engine/SomeFile.xml", "Engine/SomeFile.xml") .NoMap("//UE5/Engine/Some/Dir/SomeFile.xml")
36 Вызывает AssertMapSpec("//UE5/Engine/*.cpp Engine/*.cpp") .Maps("//UE5/Engine/SomeFile.cpp", "Engine/SomeFile.cpp") .NoMap("//UE5/Engine/MyHeader.h") .NoMap("//UE5/Engine/Some/Dir/SomeFile.cpp")
42 Вызывает AssertMapSpec("//UE5/Engine/%%1 %%1") .Maps("//UE5/Engine/SomeFile.cpp", "SomeFile.cpp")
```

<a id="sym-15362"></a>

## MapAssertion

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewMapTests.cs, строка 46 · method

```
MapAssertion(PerforceViewMap map)
```

Границы Ctags · строки 46–60

```
48 Вложенное определение — public MapAssertion Maps(string depotPath, string mappedPath)
55 Вложенное определение — public MapAssertion NoMap(string depotPath)
```

<a id="sym-15363"></a>

## AssertMapSpec

Source/Programs/Shared/EpicGames.Perforce.Tests/PerforceViewMapTests.cs, строка 62 · method

```
AssertMapSpec(string mapping)
```

AST · строки 62–62

```
62 Результат выражения — new(PerforceViewMap.Parse([mapping]))
```

<a id="sym-15364"></a>

## FileSpecList

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 33 · method

```
FileSpecList(IReadOnlyList<string> fileSpecList)
```

Границы Ctags · строки 33–36

```
35 Записывает в List значение fileSpecList
```

<a id="sym-15365"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 42 · method

```
GetHashCode()
```

AST · строки 42–50

```
44 Объявляет — HashCode code = new();
45 Перебор — foreach (string item in List)
47   Вызывает code.Add(item)
49 Возвращает code.ToHashCode()
```

<a id="sym-15366"></a>

## operator ==

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 58 · method

```
operator ==(FileSpecList a, FileSpecList b)
```

Комментарий исходника

```
<summary>
Test two filespecs for equality
</summary>
```

<a id="sym-15367"></a>

## operator !=

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 63 · method

```
operator !=(FileSpecList a, FileSpecList b)
```

Комментарий исходника

```
<summary>
Test two filespecs for inequality
</summary>
```

<a id="sym-15368"></a>

## operator FileSpecList

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 69 · method

```
operator FileSpecList(List<string> list)
```

Границы Ctags · строки 69–72

```
71 Возвращает new FileSpecList(list)
```

<a id="sym-15369"></a>

## operator FileSpecList

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 78 · method

```
operator FileSpecList(string[] array)
```

Границы Ctags · строки 78–81

```
80 Возвращает new FileSpecList(array)
```

<a id="sym-15370"></a>

## operator FileSpecList

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 87 · method

```
operator FileSpecList(string fileSpec)
```

Границы Ctags · строки 87–90

```
89 Возвращает new FileSpecList([fileSpec])
```

<a id="sym-15371"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/FileSpecList.cs, строка 93 · method

```
ToString()
```

AST · строки 93–103

```
95 Если List.Count == 0
97   Возвращает "(none)"
100 Иначе
101   Возвращает String.Join(", ", List)
```

<a id="sym-15372"></a>

## Scope

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 24 · method

```
Scope(HangMonitor hangMonitor, string activity)
```

Границы Ctags · строки 24–28

```
26 Записывает в _hangMonitor значение hangMonitor
27 Записывает в _activity значение activity
```

<a id="sym-15373"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 30 · method

```
Dispose()
```

AST · строки 30–33

```
32 Вызывает Interlocked.CompareExchange(ref _hangMonitor._scope, null, this)
```

<a id="sym-15374"></a>

## HangMonitor

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 50 · method

```
HangMonitor(TimeSpan interval, string context, ILogger logger)
```

Границы Ctags · строки 50–55

```
52 Записывает в _interval значение interval
53 Записывает в _context значение context
54 Записывает в _logger значение logger
```

<a id="sym-15375"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 58 · method

```
Dispose()
```

AST · строки 58–65

```
60 Если _hangTask != null
62   Вызывает Task.Run(async () => await _hangTask.DisposeAsync()).Wait()
63   Записывает в _hangTask значение null
```

<a id="sym-15376"></a>

## Start

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 71 · method

```
Start(string activity)
```

AST · строки 71–84

```
73 Объявляет — Scope scope = new(this, activity);
74 Если Interlocked.CompareExchange(ref _scope, scope, null) != null
76   Выбрасывает исключение — throw new InvalidOperationException();
79 Записывает в _lastUpdateTicks значение Stopwatch.GetTimestamp()
80 Обновляет _hangTask операцией ??= с BackgroundTask.StartNew(CheckStatusAsync)
81 Вызывает _activeEvent.Pulse()
83 Возвращает scope
```

<a id="sym-15377"></a>

## Tick

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 89 · method

```
Tick()
```

AST · строки 89–92

```
91 Вызывает Interlocked.Exchange(ref _lastUpdateTicks, Stopwatch.GetTimestamp())
```

<a id="sym-15378"></a>

## CheckStatusAsync

Source/Programs/Shared/EpicGames.Perforce/HangMonitor.cs, строка 94 · method

```
CheckStatusAsync(CancellationToken cancellationToken)
```

AST · строки 94–126

```
96 Объявляет — TimeSpan nextInterval = TimeSpan.Zero;
97 Цикл — for (; ; )
99   Операция — await Task.Delay(nextInterval, cancellationToken)
100   Записывает в nextInterval значение _interval
102   Объявляет — Task activeTask = _activeEvent.Task;
104   Объявляет — Scope? scope = Interlocked.CompareExchange(ref _scope, null, null);
105   Если scope == null
107     Операция — await activeTask.WaitAsync(cancellationToken)
108     Переходит к следующей итерации — continue;
111   Объявляет — long currentTicks = Stopwatch.GetTimestamp();
112   Объявляет — long lastUpdateTicks = Interlocked.CompareExchange(ref _lastUpdateTicks, 0, 0);
113   Если currentTicks > lastUpdateTicks
115     Объявляет — TimeSpan time = TimeSpan.FromSeconds((double)(currentTicks - lastUpdateTicks) / Stopwatch.Frequency);
116     Если time >= _interval
118       Вызывает _logger.LogWarning("Hang detected ({Context}): {Activity} ({Time}s)", _context, scope.Activity, (int)time.TotalSeconds)
121     Иначе
122       Записывает в nextInterval значение _interval - time
```

<a id="sym-15379"></a>

## Command

Source/Programs/Shared/EpicGames.Perforce/IPerforceConnection.cs, строка 40 · method

```
Command(string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, string? promptResponse, bool interceptIo)
```

Комментарий исходника

```
<summary>
Queues a Perforce command to be executed
</summary>
<param name="command">The command name</param>
<param name="arguments">Arguments for the command</param>
<param name="fileArguments">File arguments (may be put into a response file)</param>
<param name="inputData">Input data to be passed to the command</param>
<param name="promptResponse">Response for login prompts</param>
<param name="interceptIo">Whether to intercept file I/O and return it in the reponse stream. Only supported by the native client.</param>
<returns>Response object</returns>
```

<a id="sym-15380"></a>

## CreateRecord

Source/Programs/Shared/EpicGames.Perforce/IPerforceConnection.cs, строка 47 · method

```
CreateRecord(List<KeyValuePair<string, object>> fields)
```

Комментарий исходника

```
<summary>
Creates a record from a set of input fields
</summary>
<param name="fields">Fields for the record</param>
<returns>Serialized record data</returns>
```

<a id="sym-15381"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 31 · method

```
ReadAsync(CancellationToken token)
```

Комментарий исходника

```
<summary>
Waits until more data has been read into the buffer.
</summary>
<returns>True if more data was read, false otherwise</returns>
```

<a id="sym-15382"></a>

## Discard

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 37 · method

```
Discard(int numBytes)
```

Комментарий исходника

```
<summary>
Discard bytes from the start of the result buffer
</summary>
<param name="numBytes">Number of bytes to discard</param>
```

<a id="sym-15383"></a>

## BufferedPerforceOutput

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 68 · method

```
BufferedPerforceOutput(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 68–71

```
70 Записывает в Data значение data
```

<a id="sym-15384"></a>

## Discard

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 74 · method

```
Discard(int numBytes)
```

AST · строки 74–74

```
74 Результат выражения — Data = Data.Slice(numBytes)
```

<a id="sym-15385"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 75 · method

```
DisposeAsync()
```

AST · строки 75–75

```
75 Результат выражения — new()
```

<a id="sym-15386"></a>

## FromResponses

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 97 · method

```
FromResponses(IEnumerable<PerforceResponse> responses)
```

AST · строки 97–114

```
99 Объявляет — using ChunkedMemoryWriter writer = new();
100 Перебор — foreach (PerforceResponse response in responses)
102   Вызывает writer.WriteFixedLengthBytes(s_recordPrefix)
104   Объявляет — Utf8String code = ReadOnlyUtf8StringConstants.Stat;
106   Объявляет — Span<byte> span = writer.GetSpanAndAdvance(code.Length + 4);
107   Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(0, 4), code.Length)
108   Вызывает code.Span.CopyTo(span.Slice(4))
110   Вызывает PerforceReflection.Serialize(response.Data, writer)
111   Вызывает writer.WriteUInt8((byte)'0')
113 Возвращает FromData(writer.ToByteArray())
```

<a id="sym-15387"></a>

## FormatDataAsString

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 121 · method

```
FormatDataAsString(ReadOnlySpan<byte> data)
```

AST · строки 121–163

```
123 Объявляет — StringBuilder result = new();
124 Если data.Length > 0
126   Цикл — for (int idx = 0; idx < data.Length && idx < 1024;)
128     Вызывает result.Append("\n   ")
131     Цикл — for (; idx < data.Length && idx < 1024 && data[idx] != '\r' && data[idx] != '\n'; idx++)
133       Если data[idx] == '\t'
135         Вызывает result.Append('\t')
137       Иначе
137         Если data[idx] == '\\'
139           Вызывает result.Append('\\')
141         Иначе
141           Если data[idx] >= 0x20 && data[idx] <= 0x7f
143             Вызывает result.Append((char)data[idx])
146           Иначе
147             Вызывает result.AppendFormat("\\x{0:x2}", data[idx])
152     Если idx < data.Length && data[idx] == '\r'
154       Операция — idx++
156     Если idx < data.Length && data[idx] == '\n'
158       Операция — idx++
162 Возвращает result.ToString()
```

<a id="sym-15388"></a>

## FormatDataAsHexDump

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 171 · method

```
FormatDataAsHexDump(ReadOnlySpan<byte> data, int maxLength = 1024)
```

AST · строки 171–211

```
174 Объявляет — StringBuilder result = new();
176 Объявляет — const int RowLength = 16;
177 Цикл — for (int baseIdx = 0; baseIdx < data.Length && baseIdx < maxLength; baseIdx += RowLength)
179   Вызывает result.Append("\n    ")
180   Цикл — for (int offset = 0; offset < RowLength; offset++)
182     Объявляет — int idx = baseIdx + offset;
183     Если idx >= data.Length
185       Вызывает result.Append("   ")
188     Иначе
189       Вызывает result.AppendFormat("{0:x2} ", data[idx])
192   Вызывает result.Append("   ")
193   Цикл — for (int offset = 0; offset < RowLength; offset++)
195     Объявляет — int idx = baseIdx + offset;
196     Если idx >= data.Length
198       Выходит из ближайшего цикла или switch — break;
200     Иначе
200       Если data[idx] < 0x20 || data[idx] >= 0x7f
202         Вызывает result.Append('.')
205       Иначе
206         Вызывает result.Append((char)data[idx])
210 Возвращает result.ToString()
```

<a id="sym-15389"></a>

## ReadStreamingResponsesAsync

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 222 · method

```
ReadStreamingResponsesAsync(this IPerforceOutput perforce, Type? statRecordType, [EnumeratorCancellation] CancellationToken cancellationToken)
```

AST · строки 222–276

```
224 Объявляет — CachedRecordInfo? statRecordInfo = (statRecordType == null) ? null : PerforceReflection.GetCachedRecordInfo(statRecordType);
226 Объявляет — List<PerforceResponse> responses = [];
229 Объявляет — long parsedLen = 0;
230 Объявляет — long maxParsedLen = 0;
231 Цикл с условием — while (await perforce.ReadAsync(cancellationToken))
234   Объявляет — ReadOnlyMemory<byte> data = perforce.Data;
235   Если data.Length > 0 && responses.Count == 0 && data.Span[0] != '{'
237     Если data.Span.StartsWith(s_connectionErrorPrefix)
239       Выбрасывает исключение — throw new PerforceException("Unable to connect to Perforce server:{0}", FormatDataAsString(data.Span.Slice(s_connectionErrorPrefix.Length)).TrimStart('\n', '\r'));
242     Иначе
243       Выбрасывает исключение — throw new PerforceException("Unexpected response from server (expected '{{'):{0}", FormatDataAsString(data.Span));
248   Объявляет — int bufferPos = 0;
249   Цикл — for (; ; )
251     Объявляет — int newBufferPos = bufferPos;
252     Если !TryReadResponse(data, ref newBufferPos, statRecordInfo, out PerforceResponse? response)
254       Записывает в maxParsedLen значение parsedLen + newBufferPos
255       Выходит из ближайшего цикла или switch — break;
258     Передаёт управление итератору — yield return response;
259     Записывает в bufferPos значение newBufferPos
263   Вызывает perforce.Discard(bufferPos)
264   Обновляет parsedLen операцией += с bufferPos
268 Если perforce.Data.Length > 0
270   Объявляет — long dumpOffset = Math.Max(maxParsedLen - 32, parsedLen);
271   Объявляет — int sliceOffset = (int)(dumpOffset - parsedLen);
272   Объявляет — string strDump = FormatDataAsString(perforce.Data.Span.Slice(sliceOffset));
273   Объявляет — string hexDump = FormatDataAsHexDump(perforce.Data.Span.Slice(sliceOffset, Math.Min(1024, perforce.Data.Length - sliceOffset)));
274   Выбрасывает исключение — throw new PerforceException("Unparsable data at offset {0}+{1}/{2}.\nString data from offset {3}:{4}\nHex data from offset {3}:{5}", parsedLen, maxParsedLen - parsedLen, parsedLen + perforce.Data.Length, dumpOffset, strDump, hexDump);
```

<a id="sym-15390"></a>

## ReadResponsesAsync

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 285 · method

```
ReadResponsesAsync(this IPerforceOutput perforce, Type? statRecordType, CancellationToken cancellationToken)
```

AST · строки 285–338

```
287 Объявляет — CachedRecordInfo? statRecordInfo = (statRecordType == null) ? null : PerforceReflection.GetCachedRecordInfo(statRecordType);
289 Объявляет — List<PerforceResponse> responses = [];
292 Объявляет — long maxParsedLen;
293 Цикл — for (; ; )
296   Объявляет — ReadOnlyMemory<byte> data = perforce.Data;
297   Если data.Length > 0 && responses.Count == 0 && data.Span[0] != '{'
299     Выбрасывает исключение — throw new PerforceException("Unexpected response from server (expected '{{'):{0}", FormatDataAsString(data.Span));
303   Объявляет — int bufferPos = 0;
304   Цикл — for (; ; )
306     Объявляет — int newBufferPos = bufferPos;
307     Если !TryReadResponse(data, ref newBufferPos, statRecordInfo, out PerforceResponse? response)
309       Записывает в maxParsedLen значение newBufferPos
310       Выходит из ближайшего цикла или switch — break;
313     Вызывает responses.Add(response)
314     Записывает в bufferPos значение newBufferPos
318   Вызывает perforce.Discard(bufferPos)
319   Обновляет maxParsedLen операцией -= с bufferPos
322   Если !await perforce.ReadAsync(cancellationToken)
324     Выходит из ближайшего цикла или switch — break;
329 Если perforce.Data.Length > 0
331   Объявляет — int sliceOffset = (int)Math.Max(maxParsedLen - 32, 0);
332   Объявляет — string strDump = FormatDataAsString(perforce.Data.Span.Slice(sliceOffset));
333   Объявляет — string hexDump = FormatDataAsHexDump(perforce.Data.Span.Slice(sliceOffset, Math.Min(1024, perforce.Data.Length - sliceOffset)));
334   Выбрасывает исключение — throw new PerforceException("Unparsable data at offset {0}.\nString data from offset {1}:{2}\nHex data from offset {1}:{3}", maxParsedLen, sliceOffset, strDump, hexDump);
337 Возвращает responses
```

<a id="sym-15391"></a>

## ReadRecordsAsync

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 347 · method

```
ReadRecordsAsync(this IPerforceOutput perforce, Action<PerforceRecord> handleRecord, CancellationToken cancellationToken)
```

AST · строки 347–375

```
349 Объявляет — PerforceRecord record = new();
350 Цикл с условием — while (await perforce.ReadAsync(cancellationToken))
353   Объявляет — ReadOnlyMemory<byte> data = perforce.Data;
356   Объявляет — int bufferPos = 0;
357   Цикл — for (; ; )
359     Объявляет — int initialBufferPos = bufferPos;
360     Если !ParseRecord(data, ref bufferPos, record.Rows)
362       Записывает в bufferPos значение initialBufferPos
363       Выходит из ближайшего цикла или switch — break;
365     Вызывает handleRecord(record)
367   Вызывает perforce.Discard(bufferPos)
371 Если perforce.Data.Length > 0
373   Выбрасывает исключение — throw new PerforceException("Unexpected trailing response data from server:{0}", FormatDataAsString(perforce.Data.Span));
```

<a id="sym-15392"></a>

## ParseRecord

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 385 · method

```
ParseRecord(ReadOnlyMemory<byte> buffer, ref int bufferPos, List<KeyValuePair<Utf8String, PerforceValue>> rows)
```

AST · строки 385–465

```
387 Вызывает rows.Clear()
388 Объявляет — ReadOnlySpan<byte> bufferSpan = buffer.Span;
391 Если bufferPos >= buffer.Length
393   Возвращает false
395 Если bufferSpan[bufferPos] != '{'
397   Выбрасывает исключение — throw new PerforceException("Invalid record start");
399 Операция — bufferPos++
402 Цикл — for (; ; )
405   Если bufferPos >= buffer.Length
407     Возвращает false
411   Объявляет — byte keyType = buffer.Span[bufferPos++];
412   Если keyType == '0'
414     Выходит из ближайшего цикла или switch — break;
416   Иначе
416     Если keyType != 's'
418       Выбрасывает исключение — throw new PerforceException("Unexpected key field type while parsing marshalled output ({0}) - expected 's', got: {1}", (int)keyType, FormatDataAsHexDump(buffer.Slice(bufferPos - 1).Span));
422   Объявляет — Utf8String key;
423   Если !TryReadString(buffer, ref bufferPos, out key)
425     Возвращает false
429   Объявляет — int valueOffset = bufferPos;
432   Объявляет — byte valueType;
433   Если !TryReadByte(bufferSpan, ref bufferPos, out valueType)
435     Возвращает false
439   Объявляет — PerforceValue value;
440   Если valueType == 's'
442     Если !TryReadString(buffer, ref bufferPos, out _)
444       Возвращает false
446     Записывает в value значение new PerforceValue(buffer.Slice(valueOffset, bufferPos - valueOffset).ToArray())
448   Иначе
448     Если valueType == 'i'
450       Если !TryReadInt(bufferSpan, ref bufferPos, out _)
452         Возвращает false
454       Записывает в value значение new PerforceValue(buffer.Slice(valueOffset, bufferPos - valueOffset).ToArray())
457     Иначе
458       Выбрасывает исключение — throw new PerforceException("Unrecognized value type {0}", valueType);
462   Вызывает rows.Add(KeyValuePair.Create(key.Clone(), value))
464 Возвращает true
```

<a id="sym-15393"></a>

## TryReadResponse

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 475 · method

```
TryReadResponse(ReadOnlyMemory<byte> buffer, ref int bufferPos, CachedRecordInfo? statRecordInfo, [NotNullWhen(true)] out PerforceResponse? response)
```

AST · строки 475–546

```
477 Если bufferPos + s_recordPrefix.Length + 4 > buffer.Length
479   Записывает в response значение null
480   Возвращает false
483 Объявляет — ReadOnlyMemory<byte> prefix = buffer.Slice(bufferPos, s_recordPrefix.Length);
484 Если !prefix.Span.SequenceEqual(s_recordPrefix)
486   Выбрасывает исключение — throw new PerforceException("Expected 'code' field at the start of record");
488 Обновляет bufferPos операцией += с prefix.Length
490 Объявляет — Utf8String code;
491 Если !TryReadString(buffer, ref bufferPos, out code)
493   Записывает в response значение null
494   Возвращает false
498 Объявляет — object? record;
499 Если code == ReadOnlyUtf8StringConstants.Stat && statRecordInfo != null
501   Если !TryReadTypedRecord(buffer, ref bufferPos, statRecordInfo, out record)
503     Записывает в response значение null
504     Возвращает false
507 Иначе
507   Если code == ReadOnlyUtf8StringConstants.Info
509     Если !TryReadTypedRecord(buffer, ref bufferPos, PerforceReflection.InfoRecordInfo, out record)
511       Записывает в response значение null
512       Возвращает false
515   Иначе
515     Если code == ReadOnlyUtf8StringConstants.Error
517       Если !TryReadTypedRecord(buffer, ref bufferPos, PerforceReflection.ErrorRecordInfo, out record)
519         Записывает в response значение null
520         Возвращает false
523     Иначе
523       Если code == ReadOnlyUtf8StringConstants.Io
525         Если !TryReadTypedRecord(buffer, ref bufferPos, PerforceReflection.IoRecordInfo, out record)
527           Записывает в response значение null
528           Возвращает false
532       Иначе
533         Выбрасывает исключение — throw new PerforceException("Unknown return code for record: {0}", code);
537 Если bufferPos >= buffer.Length || buffer.Span[bufferPos] != '0'
539   Выбрасывает исключение — throw new PerforceException("Unexpected record terminator");
541 Операция — bufferPos++
544 Записывает в response значение new PerforceResponse(record)
545 Возвращает true
```

<a id="sym-15394"></a>

## TryReadTypedRecord

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 556 · method

```
TryReadTypedRecord(ReadOnlyMemory<byte> buffer, ref int bufferPos, CachedRecordInfo recordInfo, [NotNullWhen(true)] out object? record)
```

AST · строки 556–663

```
559 Объявляет — ulong requiredTagsBitMask = 0;
562 Объявляет — object? newRecord = recordInfo.CreateInstance();
563 Если newRecord == null
565   Выбрасывает исключение — throw new InvalidDataException($"Unable to construct record of type {recordInfo.Type}");
569 Объявляет — ReadOnlySpan<byte> bufferSpan = buffer.Span;
570 Цикл — for (; ; )
573   Если bufferPos >= buffer.Length
575     Записывает в record значение null
576     Возвращает false
580   Объявляет — byte keyType = bufferSpan[bufferPos];
581   Если keyType == '0'
583     Выходит из ближайшего цикла или switch — break;
585   Иначе
585     Если keyType != 's'
587       Выбрасывает исключение — throw new PerforceException("Unexpected key field type while parsing marshalled output ({0}) - expected 's', got: {1}", (int)keyType, FormatDataAsHexDump(buffer.Slice(bufferPos).Span));
591   Объявляет — int startBufferPos = bufferPos;
592   Операция — bufferPos++
595   Объявляет — Utf8String tag;
596   Если !TryReadString(buffer, ref bufferPos, out tag)
598     Записывает в record значение null
599     Возвращает false
603   Объявляет — int suffixIdx = tag.Length;
604   Цикл с условием — while (suffixIdx > 0 && (tag[suffixIdx - 1] == (byte)',' || (tag[suffixIdx - 1] >= '0' && tag[suffixIdx - 1] <= '9')))
606     Операция — suffixIdx--
610   Объявляет — Utf8String suffix = tag.Slice(suffixIdx);
611   Записывает в tag значение tag.Slice(0, suffixIdx)
614   Объявляет — int rank = 0;
615   Если suffix.Length > 0
617     Операция — rank++
618     Цикл — for (int idx = 0; idx < suffix.Length; idx++)
620       Если suffix[idx] == (byte)','
622         Операция — rank++
628   Объявляет — TaggedPropertyInfo? tagInfo = null;
629   Цикл — for (; rank >= 0; rank--)
631     Если recordInfo.NameAndRankToInfo.TryGetValue(new TaggedPropertyNameAndRank(tag, rank), out tagInfo)
633       Обновляет requiredTagsBitMask операцией |= с tagInfo.RequiredTagBitMask
634       Выходит из ближайшего цикла или switch — break;
639   Объявляет — object? targetRecord = null;
640   Если tagInfo != null
642     Записывает в targetRecord значение GetNestedRecord(newRecord, suffix, tagInfo.ParentRecords)
646   Если !TryReadValue(buffer, ref bufferPos, targetRecord, tagInfo)
648     Записывает в record значение null
649     Возвращает false
654 Если requiredTagsBitMask != recordInfo.RequiredTagsBitMask
656   Объявляет — string missingTagNames = String.Join(", ", recordInfo.NameAndRankToInfo.Where(x => (requiredTagsBitMask | x.Value.RequiredTagBitMask) != requiredTagsBitMask).Select(x => x.Key.Tag));
657   Выбрасывает исключение — throw new PerforceException("Missing '{0}' tag when parsing '{1}'", missingTagNames, recordInfo.Type.Name);
661 Записывает в record значение newRecord
662 Возвращает true
```

<a id="sym-15395"></a>

## TryReadValue

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 717 · method

```
TryReadValue(ReadOnlyMemory<byte> buffer, ref int bufferPos, object? newRecord, TaggedPropertyInfo? tagInfo)
```

AST · строки 717–759

```
719 Объявляет — ReadOnlySpan<byte> bufferSpan = buffer.Span;
722 Объявляет — byte valueType;
723 Если !TryReadByte(bufferSpan, ref bufferPos, out valueType)
725   Возвращает false
729 Если valueType == 's'
731   Объявляет — Utf8String stringValue;
732   Если !TryReadString(buffer, ref bufferPos, out stringValue)
734     Возвращает false
736   Если newRecord != null
738     Вызывает tagInfo?.ReadFromString(newRecord, stringValue)
741 Иначе
741   Если valueType == 'i'
743     Объявляет — int integerValue;
744     Если !TryReadInt(bufferSpan, ref bufferPos, out integerValue)
746       Возвращает false
748     Если newRecord != null
750       Вызывает tagInfo?.ReadFromInteger(newRecord, integerValue)
754   Иначе
755     Выбрасывает исключение — throw new PerforceException("Unrecognized value type {0}", valueType);
758 Возвращает true
```

<a id="sym-15396"></a>

## TryReadByte

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 768 · method

```
TryReadByte(ReadOnlySpan<byte> buffer, ref int bufferPos, out byte value)
```

AST · строки 768–779

```
770 Если bufferPos >= buffer.Length
772   Записывает в value значение 0
773   Возвращает false
776 Записывает в value значение buffer[bufferPos]
777 Операция — bufferPos++
778 Возвращает true
```

<a id="sym-15397"></a>

## TryReadInt

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 788 · method

```
TryReadInt(ReadOnlySpan<byte> buffer, ref int bufferPos, out int value)
```

AST · строки 788–799

```
790 Если bufferPos + 4 > buffer.Length
792   Записывает в value значение 0
793   Возвращает false
796 Записывает в value значение buffer[bufferPos + 0] | (buffer[bufferPos + 1] << 8) | (buffer[bufferPos + 2] << 16) | (buffer[bufferPos + 3] << 24)
797 Обновляет bufferPos операцией += с 4
798 Возвращает true
```

<a id="sym-15398"></a>

## TryReadString

Source/Programs/Shared/EpicGames.Perforce/IPerforceOutput.cs, строка 808 · method

```
TryReadString(ReadOnlyMemory<byte> buffer, ref int bufferPos, out Utf8String result)
```

AST · строки 808–826

```
810 Объявляет — int length;
811 Если !TryReadInt(buffer.Span, ref bufferPos, out length)
813   Записывает в result значение Utf8String.Empty
814   Возвращает false
817 Если bufferPos + length > buffer.Length
819   Записывает в result значение Utf8String.Empty
820   Возвращает false
823 Записывает в result значение new Utf8String(buffer.Slice(bufferPos, length))
824 Обновляет bufferPos операцией += с length
825 Возвращает true
```

<a id="sym-15399"></a>

## OnBufferReadyFn

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 73 · method

```
OnBufferReadyFn(NativeReadBuffer readBuffer, [In, Out] NativeWriteBuffer writeBuffer)
```

Явное объявление · строки 73–73

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-15400"></a>

## Client_Command

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 79 · method

```
Client_Command(IntPtr client, [MarshalAs(UnmanagedType.LPStr)] string command, int numArgs, IntPtr[] args, byte[]? inputData, int inputLength, byte[]? promptResponse, bool interceptIo)
```

Явное объявление · строки 79–79

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15401"></a>

## Client_CancelCommand

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 82 · method

```
Client_CancelCommand(IntPtr client)
```

Явное объявление · строки 82–82

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15402"></a>

## Client_Destroy

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 85 · method

```
Client_Destroy(IntPtr client)
```

Явное объявление · строки 85–85

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-15403"></a>

## PinnedBuffer

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 100 · method

```
PinnedBuffer(int maxLength)
```

Границы Ctags · строки 100–104

```
102 Записывает в AllocatedData значение null!
103 Вызывает AllocateBuffer(maxLength)
```

<a id="sym-15404"></a>

## AllocateBuffer

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 106 · method

```
AllocateBuffer(int maxLength)
```

AST · строки 106–115

```
108 Записывает в AllocatedData значение new byte[maxLength + (s_guardBytes.Length * 2)]
109 Записывает в Data значение AllocatedData.AsMemory(s_guardBytes.Length, maxLength)
110 Записывает в Handle значение GCHandle.Alloc(AllocatedData, GCHandleType.Pinned)
111 Записывает в BasePtr значение Handle.AddrOfPinnedObject() + s_guardBytes.Length
113 Вызывает s_guardBytes.AsSpan().CopyTo(AllocatedData)
114 Вызывает s_guardBytes.AsSpan().CopyTo(AllocatedData.AsSpan(AllocatedData.Length - s_guardBytes.Length))
```

<a id="sym-15405"></a>

## CheckGuardBytes

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 117 · method

```
CheckGuardBytes()
```

AST · строки 117–127

```
119 Если !AllocatedData.AsSpan(0, s_guardBytes.Length).SequenceEqual(s_guardBytes)
121   Выбрасывает исключение — throw new InvalidOperationException("Guard bytes corrupted at start of memory region");
123 Если !AllocatedData.AsSpan(AllocatedData.Length - s_guardBytes.Length).SequenceEqual(s_guardBytes)
125   Выбрасывает исключение — throw new InvalidOperationException("Guard bytes corrupted at end of memory region");
```

<a id="sym-15406"></a>

## Resize

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 129 · method

```
Resize(int maxLength)
```

AST · строки 129–137

```
131 Объявляет — byte[] oldData = AllocatedData;
132 Вызывает Handle.Free()
134 Вызывает AllocateBuffer(maxLength)
136 Вызывает oldData.CopyTo(AllocatedData, 0)
```

<a id="sym-15407"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 139 · method

```
Dispose()
```

AST · строки 139–142

```
141 Вызывает Handle.Free()
```

<a id="sym-15408"></a>

## Response

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 167 · method

```
Response(NativePerforceConnection outer)
```

Границы Ctags · строки 167–170

```
169 Записывает в _outer значение outer
```

<a id="sym-15409"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 172 · method

```
DisposeAsync()
```

AST · строки 172–195

```
174 Вызывает _cancelRegistration.Dispose()
176 Если _buffer != null
178   Вызывает _outer._writeBuffers.Add(_buffer)
180 Если _nextBuffer != null
182   Вызывает _outer._writeBuffers.Add(_nextBuffer)
185 Цикл с условием — while (await _readBuffers.Reader.WaitToReadAsync())
187   Объявляет — (PinnedBuffer, int) buffer;
188   Если _readBuffers.Reader.TryRead(out buffer)
190     Вызывает _outer._writeBuffers.Add(buffer.Item1)
194 Вызывает _outer._responseCompleteEvent.Set()
```

<a id="sym-15410"></a>

## GetNextReadBufferAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 197 · method

```
GetNextReadBufferAsync(CancellationToken token = default)
```

AST · строки 197–212

```
199 Цикл — for (; ; )
201   Если !await _readBuffers.Reader.WaitToReadAsync(token)
203     Возвращает (null, 0)
206   Объявляет — (PinnedBuffer, int) pair;
207   Если _readBuffers.Reader.TryRead(out pair)
209     Возвращает pair
```

<a id="sym-15411"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 214 · method

```
ReadAsync(CancellationToken token)
```

AST · строки 214–292

```
216 Если !_cancelRegistered && token.CanBeCanceled
218   Записывает в _cancelRegistered значение true
219   Объявляет — IntPtr clientPtr = _outer._client;
220   Записывает в _cancelRegistration значение token.Register(() => Client_CancelCommand(clientPtr))
224 Если _buffer == null
226   Записывает в (_buffer, _bufferLen) значение await GetNextReadBufferAsync(token)
227   Возвращает _buffer != null
231 Объявляет — int originalBufferLen = _bufferLen - _nextBufferPos;
232 Если _bufferPos >= originalBufferLen
234   Вызывает _outer._writeBuffers.TryAdd(_buffer!)
236   Записывает в _buffer значение _nextBuffer
237   Обновляет _bufferPos операцией -= с originalBufferLen
238   Записывает в _bufferLen значение _nextBufferLen
240   Записывает в _nextBuffer значение null
241   Записывает в _nextBufferPos значение 0
242   Записывает в _nextBufferLen значение 0
244   Возвращает true
249 Объявляет — int maxAppend = _buffer.MaxLength - _bufferLen;
250 Если maxAppend == 0
252   Если _bufferPos > 0
254     Вызывает _buffer.Data.Slice(_bufferPos, _bufferLen - _bufferPos).CopyTo(_buffer.Data)
255     Обновляет _bufferLen операцией -= с _bufferPos
256     Записывает в _bufferPos значение 0
259   Иначе
260     Вызывает _buffer.Resize(_buffer.MaxLength + 16384)
262   Записывает в maxAppend значение _buffer.MaxLength - _bufferLen
266 Если _nextBuffer == null
268   Записывает в (_nextBuffer, _nextBufferLen) значение await GetNextReadBufferAsync(token)
269   Если _nextBuffer == null
271     Возвращает false
276 Объявляет — int copyLen = Math.Min(_nextBufferLen - _nextBufferPos, Math.Min(maxAppend, 16384));
277 Вызывает _nextBuffer.Data.Slice(_nextBufferPos, copyLen).CopyTo(_buffer.Data.Slice(_bufferLen))
278 Обновляет _bufferLen операцией += с copyLen
279 Обновляет _nextBufferPos операцией += с copyLen
282 Если _nextBufferPos == _nextBufferLen
284   Вызывает _outer._writeBuffers.Add(_nextBuffer, token)
286   Записывает в _nextBuffer значение null
287   Записывает в _nextBufferPos значение 0
288   Записывает в _nextBufferLen значение 0
291 Возвращает true
```

<a id="sym-15412"></a>

## Discard

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 294 · method

```
Discard(int numBytes)
```

AST · строки 294–299

```
297 Обновляет _bufferPos операцией += с numBytes
298 Вызывает Debug.Assert(_bufferPos <= _bufferLen)
```

<a id="sym-15413"></a>

## NativePerforceConnection

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 333 · method

```
NativePerforceConnection(IPerforceSettings settings, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 333–336

```
335 Пустое тело функции.
```

<a id="sym-15414"></a>

## NativePerforceConnection

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 346 · method

```
NativePerforceConnection(IPerforceSettings settings, int bufferCount, int bufferSize, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 346–374

```
348 Записывает в Settings значение settings
349 Записывает в Logger значение logger
350 Записывает в Tracer значение tracer ?? PerforceConnection.DefaultTracer
352 Записывает в _uniqueId значение Interlocked.Increment(ref s_nextUniqueId)
354 Объявляет — ILogger hangLogger = settings.EnableHangMonitor ? logger : NullLogger.Instance;
355 Записывает в _hangMonitor значение new HangMonitor(TimeSpan.FromMinutes(1.0), $"Perforce connection ({_uniqueId})", hangLogger)
357 Записывает в _buffers значение new PinnedBuffer[bufferCount]
358 Цикл — for (int idx = 0; idx < bufferCount; idx++)
360   Записывает в _buffers[idx] значение new PinnedBuffer(bufferSize)
361   Вызывает _writeBuffers.TryAdd(_buffers[idx])
364 Записывает в _onBufferReadyInst значение new OnBufferReadyFn(OnBufferReady)
365 Записывает в _onBufferReadyFnPtr значение Marshal.GetFunctionPointerForDelegate(_onBufferReadyInst)
367 Записывает в _responseCompleteEvent значение new ManualResetEvent(false)
369 Записывает в _backgroundThread значение new Thread(BackgroundThreadProc)
370 Записывает в _backgroundThread.IsBackground значение true
371 Вызывает _backgroundThread.Start()
373 Вызывает logger.LogTrace("Created Perforce connection {ConnectionId} (server: {ServerAndPort}, user: {UserName}, client: {ClientName})", _uniqueId, settings.ServerAndPort, settings.UserName, settings.ClientName)
```

<a id="sym-15415"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 379 · method

```
CreateAsync(IPerforceSettings settings, ILogger logger, Tracer? tracer = null)
```

AST · строки 379–393

```
381 Объявляет — NativePerforceConnection? connection = null;
382 Защищённый блок — try
384   Записывает в connection значение new NativePerforceConnection(settings, logger, tracer)
385   Операция — await connection.ConnectAsync()
386   Возвращает connection
388   Обработчик исключения — catch
390     Вызывает connection?.Dispose()
391     Выбрасывает исключение — throw;
```

<a id="sym-15416"></a>

## IsSupported

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 399 · method

```
IsSupported()
```

AST · строки 399–414

```
401 Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
403   Возвращает RuntimeInformation.OSArchitecture != Architecture.Arm64
405 Иначе
405   Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
407     Возвращает RuntimeInformation.OSArchitecture != Architecture.Arm64
409   Иначе
409     Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
411       Возвращает RuntimeInformation.OSArchitecture != Architecture.Arm64
413 Возвращает false
```

<a id="sym-15417"></a>

## GetNextWriteBuffer

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 416 · method

```
GetNextWriteBuffer(NativeWriteBuffer nativeWriteBuffer, int minSize)
```

AST · строки 416–433

```
418 Вызывает _stallTimer.Start()
419 Вызывает _hangMonitor.Tick()
421 Объявляет — PinnedBuffer buffer = _writeBuffers.Take();
422 Если buffer.MaxLength < minSize
424   Вызывает buffer.Resize(minSize)
427 Записывает в nativeWriteBuffer._data значение buffer.BasePtr
428 Записывает в nativeWriteBuffer._maxLength значение buffer.Data.Length
429 Записывает в nativeWriteBuffer._maxCount значение Int32.MaxValue
431 Вызывает _hangMonitor.Tick()
432 Вызывает _stallTimer.Stop()
```

<a id="sym-15418"></a>

## ~NativePerforceConnection

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 438 · method

```
~NativePerforceConnection()
```

Границы Ctags · строки 438–441

```
440 Вызывает Dispose(false)
```

<a id="sym-15419"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 444 · method

```
Dispose()
```

AST · строки 444–448

```
446 Вызывает Dispose(true)
447 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-15420"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 451 · method

```
Dispose(bool disposing)
```

AST · строки 451–493

```
453 Если disposing && !_disposed
455   Объявляет — using IDisposable scope = _hangMonitor.Start("Disposing");
457   Вызывает Logger.LogTrace("Disposing Perforce connection {ConnectionId}", _uniqueId)
459   Если _backgroundThread != null
461     Вызывает _requests.Add(null)
462     Вызывает _requests.CompleteAdding()
464     Вызывает _backgroundThread.Join()
465     Записывает в _backgroundThread значение null!
468   Вызывает _requests.Dispose()
471 Если _client != IntPtr.Zero
473   Вызывает Client_Destroy(_client)
474   Записывает в _client значение IntPtr.Zero
477 Если disposing && !_disposed
479   Объявляет — using IDisposable scope = _hangMonitor.Start("Disposing");
481   Вызывает _writeBuffers.Dispose()
483   Вызывает _responseCompleteEvent.Dispose()
485   Перебор — foreach (PinnedBuffer pinnedBuffer in _buffers)
487     Вызывает pinnedBuffer.Dispose()
490   Вызывает _hangMonitor.Dispose()
491   Записывает в _disposed значение true
```

<a id="sym-15421"></a>

## ConnectAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 503 · method

```
ConnectAsync()
```

AST · строки 503–510

```
505 Объявляет — PerforceError? error = await TryConnectAsync();
506 Если error != null
508   Выбрасывает исключение — throw new PerforceException(error);
```

<a id="sym-15422"></a>

## TryConnectAsync

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 516 · method

```
TryConnectAsync()
```

AST · строки 516–556

```
518 Объявляет — await using Response response = new(this);
520 Объявляет — NativeSettings? nativeSettings = null;
521 Если Settings != null
523   Записывает в nativeSettings значение new NativeSettings()
524   Записывает в nativeSettings._serverAndPort значение Settings.ServerAndPort
525   Записывает в nativeSettings._userName значение Settings.UserName
526   Записывает в nativeSettings._password значение Settings.Password
527   Записывает в nativeSettings._hostName значение Settings.HostName
528   Записывает в nativeSettings._clientName значение Settings.ClientName
529   Записывает в nativeSettings._appName значение Settings.AppName
530   Записывает в nativeSettings._appVersion значение Settings.AppVersion
533 Вызывает _requests.Add((() => { NativeWriteBuffer writeBuffer = new(); GetNextWriteBuffer(writeBuffer, 1); _client = Client_Create(nativeSettings, writeBuffer, _onBufferReadyFnPtr); }, response))
540 Объявляет — List<PerforceResponse> records = await ((IPerforceOutput)response).ReadResponsesAsync(null, default);
541 Если records.Count != 1
543   Выбрасывает исключение — throw new PerforceException("Expected at least one record to be returned from Init() call.");
546 Объявляет — PerforceError? error = records[0].Error;
547 Если error == null
549   Выбрасывает исключение — throw new PerforceException("Unexpected response from init call");
551 Если error.Severity != PerforceSeverityCode.Empty
553   Возвращает error
555 Возвращает null
```

<a id="sym-15423"></a>

## BackgroundThreadProc

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 563 · method

```
BackgroundThreadProc()
```

AST · строки 563–592

```
565 Цикл — for (; ; )
567   Защищённый блок — try
569     Объявляет — (Action Action, Response Response)? request = _requests.Take();
570     Если request == null
572       Выходит из ближайшего цикла или switch — break;
575     Записывает в _currentResponse значение request.Value.Response
576     Вызывает _responseCompleteEvent.Reset()
578     Вызывает _stallTimer.Reset()
579     Вызывает request.Value.Action()
581     Вызывает _currentResponse._readBuffers.Writer.TryComplete()
582     Вызывает _responseCompleteEvent.WaitOne()
584     Записывает в _currentResponse значение null
586     Обработчик исключения — catch (Exception ex)
588       Вызывает Logger.LogError(ex, "Exception while processing Perforce commands: {Message}", ex.Message)
589       Выбрасывает исключение — throw;
```

<a id="sym-15424"></a>

## OnBufferReady

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 599 · method

```
OnBufferReady(NativeReadBuffer readBuffer, [In, Out] NativeWriteBuffer writeBuffer)
```

AST · строки 599–613

```
601 Объявляет — PinnedBuffer buffer = _buffers.First(x => x.BasePtr == readBuffer._data);
602 Вызывает buffer.CheckGuardBytes()
604 Вызывает _currentResponse!._readBuffers.Writer.TryWrite((buffer, readBuffer._length))
606 Объявляет — int nextWriteSize = 0;
607 Если readBuffer._length == 0
609   Записывает в nextWriteSize значение readBuffer._maxLength * 2
612 Вызывает GetNextWriteBuffer(writeBuffer, nextWriteSize)
```

<a id="sym-15425"></a>

## Command

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 616 · method

```
Command(string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, string? promptResponse, bool interceptIo)
```

AST · строки 616–633

```
618 Объявляет — byte[]? specData = null;
619 Если inputData != null
621   Записывает в specData значение Encoding.UTF8.GetBytes(FormatSpec(inputData))
624 Объявляет — List<string> allArguments = [.. arguments];
625 Если fileArguments != null
627   Вызывает allArguments.AddRange(fileArguments)
630 Объявляет — Response response = new(this);
631 Вызывает _requests.Add((() => ExecCommand(command, allArguments, specData, promptResponse, interceptIo), response))
632 Возвращает response
```

<a id="sym-15426"></a>

## ExecCommand

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 635 · method

```
ExecCommand(string command, List<string> args, byte[]? inputData, string? promptResponse, bool interceptIo)
```

AST · строки 635–700

```
637 Объявляет — StringBuilder argList = new();
638 Цикл — for (int idx = 0; idx < args.Count; idx++)
640   Вызывает CommandLineArguments.Append(argList, args[idx])
641   Если argList.Length > 512
643     Вызывает argList.Append($" {{+{args.Count - idx - 1} more}}")
644     Выходит из ближайшего цикла или switch — break;
648 Объявляет — Stopwatch timer = Stopwatch.StartNew();
649 Вызывает Logger.LogTrace("Conn {ConnectionId}: {Command} {Args}", _uniqueId, command, argList.ToString())
651 Объявляет — using IDisposable scope = _hangMonitor.Start($"{command} {argList}");
652 Объявляет — long initialAllocatedSize = GetAllocatedSize();
654 Объявляет — List<IntPtr> nativeArgs = [];
655 Защищённый блок — try
657   Перебор — foreach (string arg in args)
659     Объявляет — byte[] data = Encoding.UTF8.GetBytes(arg);
660     Вызывает Array.Resize(ref data, data.Length + 1)
661     Объявляет — IntPtr nativeArg = Marshal.AllocHGlobal(data.Length);
662     Вызывает Marshal.Copy(data, 0, nativeArg, data.Length)
663     Вызывает nativeArgs.Add(nativeArg)
666   Объявляет — byte[]? promptResponseBytes = null;
667   Если promptResponse != null
669     Записывает в promptResponseBytes значение new byte[Encoding.UTF8.GetByteCount(promptResponse) + 1]
670     Вызывает Encoding.UTF8.GetBytes(promptResponse, promptResponseBytes)
673   Защищённый блок — try
675     Вызывает Client_Command(_client, command, nativeArgs.Count, [.. nativeArgs], inputData, inputData?.Length ?? 0, promptResponseBytes, interceptIo)
677     Обработчик исключения — catch (Exception ex)
679       Вызывает Logger.LogError(ex, "Exception while executing command {Command} {Args}: {Message}", command, argList.ToString(), ex.Message)
680       Выбрасывает исключение — throw;
683 finally
685   Цикл — for (int idx = 0; idx < nativeArgs.Count; idx++)
687     Вызывает Marshal.FreeHGlobal(nativeArgs[idx])
691 Объявляет — const long WarnSize = 16 * 1024 * 1024;
693 Объявляет — long allocatedSize = GetAllocatedSize();
694 Если allocatedSize > initialAllocatedSize && allocatedSize > WarnSize
696   Вызывает Logger.LogTrace("Native P4 connection allocation increased {InitialAllocatedSize} -> {AllocatedSize} ({Command} {Args})", initialAllocatedSize, allocatedSize, command, argList.ToString())
699 Вызывает Logger.LogTrace("Conn {ConnectionId}: Request completed in {Time}ms", _uniqueId, timer.ElapsedMilliseconds)
```

<a id="sym-15427"></a>

## GetAllocatedSize

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 702 · method

```
GetAllocatedSize()
```

AST · строки 702–710

```
704 Объявляет — long allocatedSize = 0;
705 Перебор — foreach (PinnedBuffer buffer in _buffers)
707   Обновляет allocatedSize операцией += с buffer.MaxLength
709 Возвращает allocatedSize
```

<a id="sym-15428"></a>

## FormatSpec

Source/Programs/Shared/EpicGames.Perforce/NativePerforceConnection.cs, строка 715 · method

```
FormatSpec(byte[] inputData)
```

AST · строки 715–749

```
717 Объявляет — int pos = 0;
719 Объявляет — List<KeyValuePair<Utf8String, PerforceValue>> rows = [];
720 Если !PerforceOutput.ParseRecord(inputData, ref pos, rows)
722   Выбрасывает исключение — throw new PerforceException("Unable to parse input data as record");
724 Если pos != inputData.Length
726   Выбрасывает исключение — throw new PerforceException("Garbage after end of spec data");
729 Объявляет — StringBuilder result = new();
730 Перебор — foreach ((Utf8String key, PerforceValue value) in rows)
732   Объявляет — string[] valueLines = value.ToString().Split('\n');
733   Если valueLines.Length == 1
735     Вызывает result.AppendLine($"{key}: {valueLines[0]}")
738   Иначе
739     Вызывает result.AppendLine($"{key}:")
740     Перебор — foreach (string valueLine in valueLines)
742       Вызывает result.AppendLine($"\t{valueLine}")
745   Вызывает result.AppendLine()
748 Возвращает result.ToString()
```

<a id="sym-15429"></a>

## PerforceTagAttribute

Source/Programs/Shared/EpicGames.Perforce/PerforceAttributes.cs, строка 27 · method

```
PerforceTagAttribute(string name)
```

Границы Ctags · строки 27–30

```
29 Записывает в Name значение name
```

<a id="sym-15430"></a>

## PerforceEnumAttribute

Source/Programs/Shared/EpicGames.Perforce/PerforceAttributes.cs, строка 48 · method

```
PerforceEnumAttribute(string name)
```

Границы Ctags · строки 48–51

```
50 Записывает в Name значение name
```

<a id="sym-15431"></a>

## IsVisible

Source/Programs/Shared/EpicGames.Perforce/PerforceChangeView.cs, строка 25 · method

```
IsVisible(string depotFile, int change)
```

AST · строки 25–36

```
27 Объявляет — bool visible = true;
28 Перебор — foreach (PerforceChangeViewEntry entry in Entries)
30   Если entry.Matches(depotFile)
32     Записывает в visible значение change <= entry.Change
35 Возвращает visible
```

<a id="sym-15432"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/PerforceChangeView.cs, строка 43 · method

```
Parse(IEnumerable<string> lines, bool ignoreCase)
```

AST · строки 43–62

```
45 Объявляет — PerforceChangeView changeView = new();
46 Перебор — foreach (string line in lines)
48   Если !String.IsNullOrWhiteSpace(line)
51     Защищённый блок — try
53       Вызывает changeView.Entries.Add(new PerforceChangeViewEntry(line, ignoreCase))
55       Обработчик исключения — catch (FormatException)
61 Возвращает changeView
```

<a id="sym-15433"></a>

## PerforceChangeViewEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceChangeView.cs, строка 85 · method

```
PerforceChangeViewEntry(string pattern, bool ignoreCase)
```

Границы Ctags · строки 85–96

```
87 Объявляет — int atIdx = pattern.LastIndexOf('@');
88 Записывает в Path значение pattern.Substring(0, atIdx)
89 Записывает в Change значение Int64.Parse(pattern.AsSpan(atIdx + 1), NumberStyles.None)
91 Объявляет — string regexPattern = Regex.Escape(Path);
92 Записывает в regexPattern значение regexPattern.Replace(@"\?", ".", StringComparison.Ordinal)
93 Записывает в regexPattern значение regexPattern.Replace(@"\.\.\.", ".*", StringComparison.Ordinal)
95 Записывает в _pathRegex значение new Regex($"^{regexPattern}$", ignoreCase ? RegexOptions.IgnoreCase : RegexOptions.None)
```

<a id="sym-15434"></a>

## Matches

Source/Programs/Shared/EpicGames.Perforce/PerforceChangeView.cs, строка 103 · method

```
Matches(string depotPath)
```

AST · строки 103–103

```
103 Результат выражения — _pathRegex.IsMatch(depotPath)
```

<a id="sym-15435"></a>

## PerforceChildProcess

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 62 · method

```
PerforceChildProcess(string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, IReadOnlyList<string> globalOptions, ILogger logger)
```

Границы Ctags · строки 62–86

```
64 Объявляет — string perforceFileName = GetExecutable();
66 Объявляет — List<string> fullArguments = ["-G", .. globalOptions];
67 Если fileArguments != null
69   Записывает в _tempFileName значение Path.GetTempFileName()
70   Вызывает File.WriteAllLines(_tempFileName, fileArguments)
71   Вызывает fullArguments.Add($"-x{_tempFileName}")
73 Вызывает fullArguments.Add(command)
74 Вызывает fullArguments.AddRange(arguments)
76 Объявляет — string fullArgumentList = CommandLineArguments.Join(fullArguments);
77 Вызывает logger.LogDebug("Running {Executable} {Arguments}", perforceFileName, fullArgumentList)
79 Записывает в _scope значение TraceSpan.Create(command, service: "perforce")
80 Вызывает _scope.AddMetadata("arguments", fullArgumentList)
82 Записывает в _childProcessGroup значение new ManagedProcessGroup()
83 Записывает в _childProcess значение new ManagedProcess(_childProcessGroup, perforceFileName, fullArgumentList, null, null, inputData, ProcessPriorityClass.Normal)
85 Записывает в _buffer значение new byte[64 * 1024]
```

<a id="sym-15436"></a>

## GetExecutable

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 92 · method

```
GetExecutable()
```

AST · строки 92–116

```
94 Объявляет — string perforceFileName = "p4.exe";
95 Если !OperatingSystem.IsWindows()
97   Объявляет — string[] p4Paths = [ "/usr/bin/p4", // Default path "/opt/homebrew/bin/p4", // Apple Silicon Homebrew Path "/usr/local/bin/p4", // Apple Intel Homebrew Path "/home/linuxbrew/.linuxbrew/bin/p4" ];
102   Перебор — foreach (string path in p4Paths)
104     Если File.Exists(path)
106       Записывает в perforceFileName значение path
107       Выходит из ближайшего цикла или switch — break;
110   Если perforceFileName == "p4.exe"
112     Записывает в perforceFileName значение "p4"
115 Возвращает perforceFileName
```

<a id="sym-15437"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 119 · method

```
DisposeAsync()
```

AST · строки 119–123

```
121 Вызывает Dispose()
122 Возвращает new ValueTask(Task.CompletedTask)
```

<a id="sym-15438"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 126 · method

```
Dispose()
```

AST · строки 126–152

```
128 Если _childProcess != null
130   Вызывает _childProcess.Dispose()
131   Записывает в _childProcess значение null!
133 Если _childProcessGroup != null
135   Вызывает _childProcessGroup.Dispose()
136   Записывает в _childProcessGroup значение null!
138 Если _scope != null
140   Вызывает _scope.Dispose()
141   Записывает в _scope значение null!
143 Если _tempFileName != null
145   Защищённый блок — try
147     Вызывает File.Delete(_tempFileName)
149     Обработчик исключения — catch
150   Записывает в _tempFileName значение null
```

<a id="sym-15439"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 155 · method

```
ReadAsync(CancellationToken cancellationToken)
```

AST · строки 155–175

```
158 Если _bufferEnd == _buffer.Length
160   Вызывает Array.Resize(ref _buffer, Math.Min(_buffer.Length + (32 * 1024 * 1024), _buffer.Length * 2))
164 Объявляет — int prevBufferEnd = _bufferEnd;
165 Цикл с условием — while (_bufferEnd < _buffer.Length)
167   Объявляет — int count = await _childProcess!.ReadAsync(_buffer, _bufferEnd, _buffer.Length - _bufferEnd, cancellationToken);
168   Если count == 0
170     Выходит из ближайшего цикла или switch — break;
172   Обновляет _bufferEnd операцией += с count
174 Возвращает _bufferEnd > prevBufferEnd
```

<a id="sym-15440"></a>

## Discard

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 178 · method

```
Discard(int numBytes)
```

AST · строки 178–185

```
180 Если numBytes > 0
182   Вызывает Array.Copy(_buffer, numBytes, _buffer, 0, _bufferEnd - numBytes)
183   Обновляет _bufferEnd операцией -= с numBytes
```

<a id="sym-15441"></a>

## TryReadToEndAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceChildProcess.cs, строка 192 · method

```
TryReadToEndAsync(CancellationToken cancellationToken)
```

AST · строки 192–205

```
194 Объявляет — using MemoryStream stream = new();
196 Цикл с условием — while (await ReadAsync(cancellationToken))
198   Объявляет — ReadOnlyMemory<byte> dataCopy = Data;
199   Вызывает stream.Write(dataCopy.Span)
200   Вызывает Discard(dataCopy.Length)
203 Объявляет — string @string = Encoding.Default.GetString(stream.ToArray());
204 Возвращает Tuple.Create(_childProcess.ExitCode == 0, @string)
```

<a id="sym-15442"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 33 · method

```
CreateAsync(ILogger logger, Tracer? tracer = null)
```

AST · строки 33–36

```
35 Возвращает CreateAsync(PerforceSettings.Default, logger, tracer)
```

<a id="sym-15443"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 45 · method

```
CreateAsync(string? serverAndPort, string? userName, ILogger logger, Tracer? tracer = null)
```

AST · строки 45–48

```
47 Возвращает CreateAsync(CombineSettings(serverAndPort, userName), logger, tracer)
```

<a id="sym-15444"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 58 · method

```
CreateAsync(string? serverAndPort, string? userName, string? clientName, ILogger logger, Tracer? tracer = null)
```

AST · строки 58–61

```
60 Возвращает CreateAsync(CombineSettings(serverAndPort, userName, clientName), logger, tracer)
```

<a id="sym-15445"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 73 · method

```
CreateAsync(string? serverAndPort, string? userName, string? clientName, string? appName, string? appVersion, ILogger logger, Tracer? tracer = null)
```

AST · строки 73–76

```
75 Возвращает CreateAsync(CombineSettings(serverAndPort, userName, clientName, appName, appVersion), logger, tracer)
```

<a id="sym-15446"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 84 · method

```
CreateAsync(IPerforceSettings settings, ILogger logger, Tracer? tracer = null)
```

AST · строки 84–94

```
86 Если settings.PreferNativeClient && NativePerforceConnection.IsSupported()
88   Возвращает await NativePerforceConnection.CreateAsync(settings, logger, tracer)
91 Иначе
92   Возвращает new PerforceConnection(settings, logger, tracer)
```

<a id="sym-15447"></a>

## CombineSettings

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 96 · method

```
CombineSettings(string? serverAndPort, string? userName, string? clientName = null, string? appName = null, string? appVersion = null)
```

AST · строки 96–120

```
98 Объявляет — PerforceSettings settings = new(PerforceSettings.Default);
99 Если serverAndPort != null
101   Записывает в settings.ServerAndPort значение serverAndPort
103 Если userName != null
105   Записывает в settings.UserName значение userName
107 Если clientName != null
109   Записывает в settings.ClientName значение clientName
111 Если appName != null
113   Записывает в settings.AppName значение appName
115 Если appVersion != null
117   Записывает в settings.AppVersion значение appVersion
119 Возвращает settings
```

<a id="sym-15448"></a>

## PerforceConnection

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 226 · method

```
PerforceConnection(string? serverAndPort, string? userName, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 226–229

```
228 Пустое тело функции.
```

<a id="sym-15449"></a>

## PerforceConnection

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 239 · method

```
PerforceConnection(string? serverAndPort, string? userName, string? clientName, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 239–248

```
242 Объявляет — AssemblyName entryAssemblyName = Assembly.GetEntryAssembly()!.GetName();
243 Если entryAssemblyName.Name != null
245   Записывает в AppName значение entryAssemblyName.Name
246   Записывает в AppVersion значение entryAssemblyName.Version?.ToString() ?? String.Empty
```

<a id="sym-15450"></a>

## PerforceConnection

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 260 · method

```
PerforceConnection(string? serverAndPort, string? userName, string? clientName, string? appName, string? appVersion, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 260–269

```
262 Записывает в ServerAndPort значение String.IsNullOrWhiteSpace(serverAndPort) ? null : serverAndPort
263 Записывает в UserName значение String.IsNullOrWhiteSpace(userName) ? null : userName
264 Записывает в ClientName значение String.IsNullOrWhiteSpace(clientName) ? null : clientName
265 Записывает в AppName значение String.IsNullOrWhiteSpace(appName) ? null : appName
266 Записывает в AppVersion значение String.IsNullOrWhiteSpace(appVersion) ? null : appVersion
267 Записывает в Logger значение logger
268 Записывает в Tracer значение tracer ?? DefaultTracer
```

<a id="sym-15451"></a>

## PerforceConnection

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 274 · method

```
PerforceConnection(IPerforceSettings settings, ILogger logger, Tracer? tracer = null)
```

Границы Ctags · строки 274–278

```
277 Записывает в HostName значение settings.HostName
```

<a id="sym-15452"></a>

## PerforceConnection

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 284 · method

```
PerforceConnection(PerforceConnection other)
```

Границы Ctags · строки 284–288

```
287 Вызывает GlobalOptions.AddRange(other.GlobalOptions)
```

<a id="sym-15453"></a>

## Dispose

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 291 · method

```
Dispose()
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-15454"></a>

## GetGlobalArguments

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 295 · method

```
GetGlobalArguments()
```

AST · строки 295–324

```
297 Объявляет — List<string> arguments = [];
298 Если ServerAndPort != null
300   Вызывает arguments.Add($"-p{ServerAndPort}")
302 Если UserName != null
304   Вызывает arguments.Add($"-u{UserName}")
306 Если HostName != null
308   Вызывает arguments.Add($"-H{HostName}")
310 Если ClientName != null
312   Вызывает arguments.Add($"-c{ClientName}")
314 Если AppName != null
316   Вызывает arguments.Add($"-zprog={AppName}")
318 Если AppVersion != null
320   Вызывает arguments.Add($"-zversion={AppVersion}")
322 Вызывает arguments.AddRange(GlobalOptions)
323 Возвращает arguments
```

<a id="sym-15455"></a>

## Command

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 327 · method

```
Command(string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, string? promptResponse, bool interceptIo)
```

AST · строки 327–338

```
329 Если promptResponse != null
331   Записывает в inputData значение Encoding.UTF8.GetBytes(promptResponse)
333 Если interceptIo
335   Выбрасывает исключение — throw new NotSupportedException($"{nameof(interceptIo)} option is not supported through legacy Perforce client");
337 Возвращает new PerforceChildProcess(command, arguments, fileArguments, inputData, GetGlobalArguments(), Logger)
```

<a id="sym-15456"></a>

## SetAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 347 · method

```
SetAsync(string name, string value, CancellationToken cancellationToken = default)
```

AST · строки 347–354

```
349 Объявляет — Tuple<bool, string> result = await TrySetAsync(name, value, cancellationToken);
350 Если !result.Item1
352   Выбрасывает исключение — throw new PerforceException(result.Item2);
```

<a id="sym-15457"></a>

## TrySetAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 363 · method

```
TrySetAsync(string name, string value, CancellationToken cancellationToken = default)
```

AST · строки 363–371

```
365 Объявляет — List<string> arguments = [$"{name}={value}"];
367 Область использования — using (PerforceChildProcess childProcess = new("set", arguments, null, null, GetGlobalArguments(), Logger))
369   Возвращает await childProcess.TryReadToEndAsync(cancellationToken)
```

<a id="sym-15458"></a>

## WithClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 390 · method

```
WithClientAsync(this IPerforceConnection perforce, string? clientName)
```

AST · строки 390–394

```
392 Объявляет — PerforceSettings settings = new(perforce.Settings) { ClientName = clientName };
393 Возвращает PerforceConnection.CreateAsync(settings, perforce.Logger, perforce.Tracer)
```

<a id="sym-15459"></a>

## WithoutClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 401 · method

```
WithoutClientAsync(this IPerforceConnection perforce)
```

AST · строки 401–404

```
403 Возвращает WithClientAsync(perforce, null)
```

<a id="sym-15460"></a>

## AddAttributes

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 408 · method

```
AddAttributes(IPerforceConnection perforce, TelemetrySpan span, string commandType, string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments)
```

AST · строки 408–424

```
410 Вызывает span.SetAttribute("epic.perforce.command_type", commandType) .SetAttribute("epic.perforce.args", arguments.ToArray()) .SetAttribute("epic.perforce.file_args", fileArguments?.ToArray()) .SetAttribute("epic.perforce.native", perforce.Settings.PreferNativeClient) .SetAttribute("epic.perforce.client", perforce.Settings.ClientName) .SetAttribute("epic.perforce.username", perforce.Settings.UserName) .SetAttribute("epic.perforce.server_port", perforce.Settings.ServerAndPort) .SetAttribute("epic.perforce.hostname", perforce.Settings.HostName)
420 Вызывает span.SetAttribute("type", "db") .SetAttribute("db.query", command + " " + String.Join(' ', arguments)) .SetAttribute("operation.name", command) .SetAttribute("service.name", "Perforce")
```

<a id="sym-15461"></a>

## CommandAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 436 · method

```
CommandAsync(this IPerforceConnection perforce, string command, IReadOnlyList<string> arguments, byte[]? inputData, Type? statRecordType, CancellationToken cancellationToken = default)
```

AST · строки 436–439

```
438 Возвращает CommandAsync(perforce, command, arguments, null, inputData, statRecordType, cancellationToken)
```

<a id="sym-15462"></a>

## CommandAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 452 · method

```
CommandAsync(this IPerforceConnection perforce, string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, Type? statRecordType, CancellationToken cancellationToken = default)
```

AST · строки 452–462

```
454 Объявляет — using TelemetrySpan span = perforce.Tracer.StartActiveSpan(command);
455 Вызывает AddAttributes(perforce, span, "normal", command, arguments, fileArguments)
457 Объявляет — await using IPerforceOutput response = perforce.Command(command, arguments, fileArguments, inputData, null, false);
458 Объявляет — List<PerforceResponse> responses = await response.ReadResponsesAsync(statRecordType, cancellationToken);
460 Вызывает span.SetAttribute("epic.perforce.res.count", responses.Count)
461 Возвращает responses
```

<a id="sym-15463"></a>

## StreamCommandAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 476 · method

```
StreamCommandAsync(this IPerforceConnection perforce, string command, IReadOnlyList<string> arguments, IReadOnlyList<string>? fileArguments, byte[]? inputData, Type? statRecordType, bool interceptIo, [EnumeratorCancellation] CancellationToken cancellationToken)
```

AST · строки 476–492

```
478 Объявляет — using TelemetrySpan span = perforce.Tracer.StartActiveSpan(command);
479 Вызывает AddAttributes(perforce, span, "stream", command, arguments, fileArguments)
480 Объявляет — int c = 0;
481 Операция — #pragma warning disable CA1849 // Call async methods when in an async method
482 Область использования — await using (IPerforceOutput output = perforce.Command(command, arguments, fileArguments, inputData, null, interceptIo))
484   Перебор — await foreach (PerforceResponse response in output.ReadStreamingResponsesAsync(statRecordType, cancellationToken))
486     Операция — c++
487     Передаёт управление итератору — yield return response;
490 Операция — #pragma warning restore CA1849 // Call async methods when in an async method
491 Вызывает span.SetAttribute("epic.perforce.res.count", c)
```

<a id="sym-15464"></a>

## AddAttributes

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 507 · method

```
AddAttributes(perforce, span, "stream", command, arguments, fileArguments)
```

Вхождение вызова · строки 507–507

```
507 В содержащем коде вызывается AddAttributes(perforce, span, "stream", command, arguments, fileArguments). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-15465"></a>

## RecordCommandAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 533 · method

```
RecordCommandAsync(this IPerforceConnection perforce, string command, IReadOnlyList<string> arguments, byte[]? inputData, Action<PerforceRecord> handleRecord, CancellationToken cancellationToken = default)
```

AST · строки 533–541

```
535 Объявляет — using TelemetrySpan span = perforce.Tracer.StartActiveSpan(command);
536 Вызывает AddAttributes(perforce, span, "record", command, arguments, null)
537 Операция — #pragma warning disable CA1849 // Call async methods when in an async method
538 Объявляет — await using IPerforceOutput response = perforce.Command(command, arguments, null, inputData, null, false);
539 Операция — await response.ReadRecordsAsync(handleRecord, cancellationToken)
540 Операция — #pragma warning restore CA1849 // Call async methods when in an async method
```

<a id="sym-15466"></a>

## SingleResponseCommandAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 618 · method

```
SingleResponseCommandAsync(IPerforceConnection connection, string command, IReadOnlyList<string> arguments, byte[]? inputData, Type? statRecordType, CancellationToken cancellationToken = default)
```

AST · строки 618–630

```
620 Объявляет — List<PerforceResponse> responses = await connection.CommandAsync(command, arguments, inputData, statRecordType, cancellationToken);
621 Если responses.Count != 1
623   Цикл — for (int idx = 0; idx < responses.Count; idx++)
625     Вызывает connection.Logger.LogInformation("Unexpected response {Idx}: {Text}", idx, responses[idx].ToString())
627   Выбрасывает исключение — throw new PerforceException("Expected one result from 'p4 {0}', got {1}", command, responses.Count);
629 Возвращает responses[0]
```

<a id="sym-15467"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 659 · method

```
AddAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecList, CancellationToken cancellationToken = default)
```

AST · строки 659–662

```
661 Возвращает (await TryAddAsync(connection, changeNumber, null, AddOptions.None, fileSpecList, cancellationToken)).Data
```

<a id="sym-15468"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 674 · method

```
AddAsync(this IPerforceConnection connection, int changeNumber, string? fileType, AddOptions options, FileSpecList fileSpecList, CancellationToken cancellationToken = default)
```

AST · строки 674–677

```
676 Возвращает (await TryAddAsync(connection, changeNumber, fileType, options, fileSpecList, cancellationToken)).Data
```

<a id="sym-15469"></a>

## TryAddAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 687 · method

```
TryAddAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecList, CancellationToken cancellationToken = default)
```

AST · строки 687–690

```
689 Возвращает TryAddAsync(connection, changeNumber, null, AddOptions.None, fileSpecList, cancellationToken)
```

<a id="sym-15470"></a>

## TryAddAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 702 · method

```
TryAddAsync(this IPerforceConnection connection, int changeNumber, string? fileType, AddOptions options, FileSpecList fileNames, CancellationToken cancellationToken = default)
```

AST · строки 702–731

```
704 Объявляет — List<string> arguments = [];
705 Если changeNumber != -1
707   Вызывает arguments.Add($"-c{changeNumber}")
709 Если (options & AddOptions.DowngradeToAdd) != 0
711   Вызывает arguments.Add("-d")
713 Если (options & AddOptions.IncludeWildcards) != 0
715   Вызывает arguments.Add("-f")
717 Если (options & AddOptions.NoIgnore) != 0
719   Вызывает arguments.Add("-I")
721 Если (options & AddOptions.PreviewOnly) != 0
723   Вызывает arguments.Add("-n")
725 Если fileType != null
727   Вызывает arguments.Add($"-t{fileType}")
730 Возвращает BatchedCommandAsync<AddRecord>(connection, "add", arguments, fileNames.List, cancellationToken)
```

<a id="sym-15471"></a>

## CreateChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 744 · method

```
CreateChangeAsync(this IPerforceConnection connection, ChangeRecord record, CancellationToken cancellationToken = default)
```

AST · строки 744–747

```
746 Возвращает (await TryCreateChangeAsync(connection, record, cancellationToken)).Data
```

<a id="sym-15472"></a>

## TryCreateChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 756 · method

```
TryCreateChangeAsync(this IPerforceConnection connection, ChangeRecord record, CancellationToken cancellationToken = default)
```

AST · строки 756–785

```
758 Если record.Number != -1
760   Выбрасывает исключение — throw new PerforceException("'Number' field should be set to -1 to create a new changelist.");
763 Объявляет — PerforceResponse response = await SingleResponseCommandAsync(connection, "change", ["-i"], SerializeRecord(connection, record), null, cancellationToken);
765 Объявляет — PerforceError? error = response.Error;
766 Если error != null
768   Возвращает new PerforceResponse<ChangeRecord>(error)
771 Объявляет — PerforceInfo? info = response.Info;
772 Если info == null
774   Выбрасывает исключение — throw new PerforceException("Unexpected info response from change command: {0}", response);
777 Объявляет — Match match = Regex.Match(info.Data, @"^Change (\d+) created");
778 Если !match.Success
780   Выбрасывает исключение — throw new PerforceException("Unexpected info response from change command: {0}", response);
783 Записывает в record.Number значение Int32.Parse(match.Groups[1].Value)
784 Возвращает new PerforceResponse<ChangeRecord>(record)
```

<a id="sym-15473"></a>

## UpdateChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 795 · method

```
UpdateChangeAsync(this IPerforceConnection connection, UpdateChangeOptions options, ChangeRecord record, CancellationToken cancellationToken = default)
```

AST · строки 795–798

```
797 Вызывает (await TryUpdateChangeAsync(connection, options, record, cancellationToken)).EnsureSuccess()
```

<a id="sym-15474"></a>

## TryUpdateChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 808 · method

```
TryUpdateChangeAsync(this IPerforceConnection connection, UpdateChangeOptions options, ChangeRecord record, CancellationToken cancellationToken = default)
```

AST · строки 808–826

```
810 Если record.Number == -1
812   Выбрасывает исключение — throw new PerforceException("'Number' field must be set to update a changelist.");
815 Объявляет — List<string> arguments = ["-i"];
816 Если (options & UpdateChangeOptions.Force) != 0
818   Вызывает arguments.Add("-f")
820 Если (options & UpdateChangeOptions.Submitted) != 0
822   Вызывает arguments.Add("-u")
825 Возвращает SingleResponseCommandAsync(connection, "change", arguments, connection.SerializeRecord(record), null, cancellationToken)
```

<a id="sym-15475"></a>

## DeleteChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 836 · method

```
DeleteChangeAsync(this IPerforceConnection connection, DeleteChangeOptions options, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 836–839

```
838 Вызывает (await TryDeleteChangeAsync(connection, options, changeNumber, cancellationToken)).EnsureSuccess()
```

<a id="sym-15476"></a>

## TryDeleteChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 849 · method

```
TryDeleteChangeAsync(this IPerforceConnection connection, DeleteChangeOptions options, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 849–863

```
851 Объявляет — List<string> arguments = ["-d"];
852 Если (options & DeleteChangeOptions.Submitted) != 0
854   Вызывает arguments.Add("-f")
856 Если (options & DeleteChangeOptions.BeforeRenumber) != 0
858   Вызывает arguments.Add("-O")
860 Вызывает arguments.Add($"{changeNumber}")
862 Возвращает SingleResponseCommandAsync(connection, "change", arguments, null, null, cancellationToken)
```

<a id="sym-15477"></a>

## GetChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 873 · method

```
GetChangeAsync(this IPerforceConnection connection, GetChangeOptions options, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 873–876

```
875 Возвращает (await TryGetChange(connection, options, changeNumber, cancellationToken)).Data
```

<a id="sym-15478"></a>

## TryGetChange

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 886 · method

```
TryGetChange(this IPerforceConnection connection, GetChangeOptions options, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 886–899

```
888 Объявляет — List<string> arguments = ["-o"];
889 Если (options & GetChangeOptions.BeforeRenumber) != 0
891   Вызывает arguments.Add("-O")
893 Если changeNumber != -1
895   Вызывает arguments.Add($"{changeNumber}")
898 Возвращает SingleResponseCommandAsync<ChangeRecord>(connection, "change", arguments, null, cancellationToken)
```

<a id="sym-15479"></a>

## SerializeRecord

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 907 · method

```
SerializeRecord(this IPerforceConnection connection, ChangeRecord input)
```

AST · строки 907–938

```
909 Объявляет — List<KeyValuePair<string, object>> nameToValue = [ input.Number == -1 ? new KeyValuePair<string, object>("Change", "new") : new KeyValuePair<string, object>("Change", input.Number.ToString()), ];
913 Если input.Type != ChangeType.Unspecified
915   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Type", input.Type.ToString()))
917 Если input.User != null
919   Вызывает nameToValue.Add(new KeyValuePair<string, object>("User", input.User))
921 Если input.Client != null
923   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Client", input.Client))
925 Если input.Description != null
927   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Description", input.Description))
929 Если input.Status != ChangeStatus.All
931   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Status", PerforceReflection.GetEnumText(typeof(ChangeStatus), input.Status)))
933 Если input.Files.Count > 0
935   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Files", input.Files))
937 Возвращает connection.CreateRecord(nameToValue).Serialize()
```

<a id="sym-15480"></a>

## GetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 954 · method

```
GetChangesAsync(this IPerforceConnection connection, ChangesOptions options, int maxChanges, ChangeStatus status, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 954–957

```
956 Возвращает (await TryGetChangesAsync(connection, options, maxChanges, status, fileSpecs, cancellationToken)).Data
```

<a id="sym-15481"></a>

## GetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 971 · method

```
GetChangesAsync(this IPerforceConnection connection, ChangesOptions options, string? clientName, int maxChanges, ChangeStatus status, string? userName, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 971–974

```
973 Возвращает (await TryGetChangesAsync(connection, options, clientName, maxChanges, status, userName, fileSpecs, cancellationToken)).Data
```

<a id="sym-15482"></a>

## GetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 989 · method

```
GetChangesAsync(this IPerforceConnection connection, ChangesOptions options, string? clientName, int minChangeNumber, int maxChanges, ChangeStatus status, string? userName, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 989–992

```
991 Возвращает (await TryGetChangesAsync(connection, options, clientName, minChangeNumber, maxChanges, status, userName, fileSpecs, cancellationToken)).Data
```

<a id="sym-15483"></a>

## TryGetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1004 · method

```
TryGetChangesAsync(this IPerforceConnection connection, ChangesOptions options, int maxChanges, ChangeStatus status, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1004–1007

```
1006 Возвращает TryGetChangesAsync(connection, options, null, maxChanges, status, null, fileSpecs, cancellationToken)
```

<a id="sym-15484"></a>

## TryGetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1021 · method

```
TryGetChangesAsync(this IPerforceConnection connection, ChangesOptions options, string? clientName, int maxChanges, ChangeStatus status, string? userName, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1021–1024

```
1023 Возвращает TryGetChangesAsync(connection, options, clientName, -1, maxChanges, status, userName, fileSpecs, cancellationToken)
```

<a id="sym-15485"></a>

## TryGetChangesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1039 · method

```
TryGetChangesAsync(this IPerforceConnection connection, ChangesOptions options, string? clientName, int minChangeNumber, int maxChanges, ChangeStatus status, string? userName, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1039–1092

```
1041 Объявляет — List<string> arguments = [];
1042 Если (options & ChangesOptions.IncludeIntegrations) != 0
1044   Вызывает arguments.Add("-i")
1046 Если (options & ChangesOptions.IncludeTimes) != 0
1048   Вызывает arguments.Add("-t")
1050 Если (options & ChangesOptions.LongOutput) != 0
1052   Вызывает arguments.Add("-l")
1054 Если (options & ChangesOptions.Reverse) != 0
1056   Вызывает arguments.Add("-r")
1058 Если (options & ChangesOptions.TruncatedLongOutput) != 0
1060   Вызывает arguments.Add("-L")
1062 Если (options & ChangesOptions.IncludeRestricted) != 0
1064   Вызывает arguments.Add("-f")
1066 Если clientName != null
1068   Вызывает arguments.Add($"-c{clientName}")
1070 Если minChangeNumber != -1
1072   Вызывает arguments.Add($"-e{minChangeNumber}")
1074 Если maxChanges != -1
1076   Вызывает arguments.Add($"-m{maxChanges}")
1078 Если status != ChangeStatus.All
1080   Вызывает arguments.Add($"-s{PerforceReflection.GetEnumText(typeof(ChangeStatus), status)}")
1082 Если userName != null
1084   Вызывает arguments.Add($"-u{userName}")
1086 Если fileSpecs != FileSpecList.Any
1088   Вызывает arguments.AddRange(fileSpecs.List)
1091 Возвращает CommandAsync<ChangesRecord>(connection, "changes", arguments, null, cancellationToken)
```

<a id="sym-15486"></a>

## CleanAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1106 · method

```
CleanAsync(this IPerforceConnection connection, CleanOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1106–1109

```
1108 Возвращает (await TryCleanAsync(connection, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15487"></a>

## TryCleanAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1119 · method

```
TryCleanAsync(this IPerforceConnection connection, CleanOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1119–1155

```
1121 Объявляет — List<string> arguments = [];
1122 Если (options & CleanOptions.Edited) != 0
1124   Вызывает arguments.Add("-e")
1126 Если (options & CleanOptions.Added) != 0
1128   Вызывает arguments.Add("-a")
1130 Если (options & CleanOptions.Deleted) != 0
1132   Вызывает arguments.Add("-d")
1134 Если (options & CleanOptions.Preview) != 0
1136   Вызывает arguments.Add("-n")
1138 Если (options & CleanOptions.NoIgnoreChecking) != 0
1140   Вызывает arguments.Add("-I")
1142 Если (options & CleanOptions.LocalSyntax) != 0
1144   Вызывает arguments.Add("-l")
1146 Если (options & CleanOptions.ModifiedTimes) != 0
1148   Вызывает arguments.Add("-m")
1150 Вызывает arguments.AddRange(fileSpecs.List)
1152 Объявляет — PerforceResponseList<CleanRecord> records = await CommandAsync<CleanRecord>(connection, "clean", arguments, null, cancellationToken);
1153 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
1154 Возвращает records
```

<a id="sym-15488"></a>

## CreateClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1168 · method

```
CreateClientAsync(this IPerforceConnection connection, ClientRecord record, CancellationToken cancellationToken = default)
```

AST · строки 1168–1171

```
1170 Вызывает (await TryCreateClientAsync(connection, record, cancellationToken)).EnsureSuccess()
```

<a id="sym-15489"></a>

## TryCreateClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1180 · method

```
TryCreateClientAsync(this IPerforceConnection connection, ClientRecord record, CancellationToken cancellationToken = default)
```

AST · строки 1180–1183

```
1182 Возвращает TryUpdateClientAsync(connection, record, cancellationToken)
```

<a id="sym-15490"></a>

## UpdateClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1192 · method

```
UpdateClientAsync(this IPerforceConnection connection, ClientRecord record, CancellationToken cancellationToken = default)
```

AST · строки 1192–1195

```
1194 Вызывает (await TryUpdateClientAsync(connection, record, cancellationToken)).EnsureSuccess()
```

<a id="sym-15491"></a>

## TryUpdateClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1204 · method

```
TryUpdateClientAsync(this IPerforceConnection connection, ClientRecord record, CancellationToken cancellationToken = default)
```

AST · строки 1204–1207

```
1206 Возвращает SingleResponseCommandAsync(connection, "client", ["-i"], connection.SerializeRecord(record), null, cancellationToken)
```

<a id="sym-15492"></a>

## DeleteClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1217 · method

```
DeleteClientAsync(this IPerforceConnection connection, DeleteClientOptions options, string clientName, CancellationToken cancellationToken = default)
```

AST · строки 1217–1220

```
1219 Вызывает (await TryDeleteClientAsync(connection, options, clientName, cancellationToken)).EnsureSuccess()
```

<a id="sym-15493"></a>

## TryDeleteClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1230 · method

```
TryDeleteClientAsync(this IPerforceConnection connection, DeleteClientOptions options, string clientName, CancellationToken cancellationToken = default)
```

AST · строки 1230–1244

```
1232 Объявляет — List<string> arguments = ["-d"];
1233 Если (options & DeleteClientOptions.Force) != 0
1235   Вызывает arguments.Add("-f")
1237 Если (options & DeleteClientOptions.DeleteShelved) != 0
1239   Вызывает arguments.Add("-Fs")
1241 Вызывает arguments.Add(clientName)
1243 Возвращает SingleResponseCommandAsync(connection, "client", arguments, null, null, cancellationToken)
```

<a id="sym-15494"></a>

## SwitchClientToStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1254 · method

```
SwitchClientToStreamAsync(this IPerforceConnection connection, string streamName, SwitchClientOptions options, CancellationToken cancellationToken = default)
```

AST · строки 1254–1257

```
1256 Вызывает (await TrySwitchClientToStreamAsync(connection, streamName, options, cancellationToken)).EnsureSuccess()
```

<a id="sym-15495"></a>

## TrySwitchClientToStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1267 · method

```
TrySwitchClientToStreamAsync(this IPerforceConnection connection, string streamName, SwitchClientOptions options, CancellationToken cancellationToken = default)
```

AST · строки 1267–1277

```
1269 Объявляет — List<string> arguments = ["-s"];
1270 Если (options & SwitchClientOptions.IgnoreOpenFiles) != 0
1272   Вызывает arguments.Add("-f")
1274 Вызывает arguments.Add($"-S{streamName}")
1276 Возвращает SingleResponseCommandAsync(connection, "client", arguments, null, null, cancellationToken)
```

<a id="sym-15496"></a>

## SwitchClientToTemplateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1286 · method

```
SwitchClientToTemplateAsync(this IPerforceConnection connection, string templateName, CancellationToken cancellationToken = default)
```

AST · строки 1286–1289

```
1288 Вызывает (await TrySwitchClientToTemplateAsync(connection, templateName, cancellationToken)).EnsureSuccess()
```

<a id="sym-15497"></a>

## TrySwitchClientToTemplateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1298 · method

```
TrySwitchClientToTemplateAsync(this IPerforceConnection connection, string templateName, CancellationToken cancellationToken = default)
```

AST · строки 1298–1303

```
1300 Объявляет — List<string> arguments = ["-s", $"-t{templateName}"];
1302 Возвращает SingleResponseCommandAsync(connection, "client", arguments, null, null, cancellationToken)
```

<a id="sym-15498"></a>

## GetClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1312 · method

```
GetClientAsync(this IPerforceConnection connection, string? clientName, CancellationToken cancellationToken = default)
```

AST · строки 1312–1315

```
1314 Возвращает (await TryGetClientAsync(connection, clientName, cancellationToken)).Data
```

<a id="sym-15499"></a>

## TryGetClientAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1324 · method

```
TryGetClientAsync(this IPerforceConnection connection, string? clientName, CancellationToken cancellationToken = default)
```

AST · строки 1324–1332

```
1326 Объявляет — List<string> arguments = ["-o"];
1327 Если clientName != null
1329   Вызывает arguments.Add(clientName)
1331 Возвращает SingleResponseCommandAsync<ClientRecord>(connection, "client", arguments, null, cancellationToken)
```

<a id="sym-15500"></a>

## GetStreamViewAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1342 · method

```
GetStreamViewAsync(this IPerforceConnection connection, string streamName, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1342–1345

```
1344 Возвращает (await TryGetStreamViewAsync(connection, streamName, changeNumber, cancellationToken)).Data
```

<a id="sym-15501"></a>

## GetStreamViewAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1356 · method

```
GetStreamViewAsync(this IPerforceConnection connection, string? clientName, string streamName, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1356–1359

```
1358 Возвращает (await TryGetStreamViewAsync(connection, clientName, streamName, changeNumber, cancellationToken)).Data
```

<a id="sym-15502"></a>

## TryGetStreamViewAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1369 · method

```
TryGetStreamViewAsync(this IPerforceConnection connection, string streamName, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1369–1372

```
1371 Возвращает TryGetStreamViewAsync(connection, null, streamName, changeNumber, cancellationToken)
```

<a id="sym-15503"></a>

## TryGetStreamViewAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1383 · method

```
TryGetStreamViewAsync(this IPerforceConnection connection, string? clientName, string streamName, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1383–1397

```
1385 Объявляет — List<string> arguments = ["-o", $"-S{streamName}"];
1386 Если changeNumber != -1
1388   Вызывает arguments.Add($"-c{changeNumber}")
1391 Если !String.IsNullOrEmpty(clientName)
1393   Вызывает arguments.Add(clientName)
1396 Возвращает SingleResponseCommandAsync<ClientRecord>(connection, "client", arguments, null, cancellationToken)
```

<a id="sym-15504"></a>

## SerializeRecord

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1405 · method

```
SerializeRecord(this IPerforceConnection connection, ClientRecord input)
```

AST · строки 1405–1453

```
1407 Объявляет — List<KeyValuePair<string, object>> nameToValue = [];
1408 Если input.Name != null
1410   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Client", input.Name))
1412 Если input.Owner != null
1414   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Owner", input.Owner))
1416 Если input.Host != null
1418   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Host", input.Host))
1420 Если input.Description != null
1422   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Description", input.Description))
1424 Если input.Root != null
1426   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Root", input.Root))
1428 Если input.Options != ClientOptions.None
1430   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Options", PerforceReflection.GetEnumText(typeof(ClientOptions), input.Options)))
1432 Если input.SubmitOptions != ClientSubmitOptions.Unspecified
1434   Вызывает nameToValue.Add(new KeyValuePair<string, object>("SubmitOptions", PerforceReflection.GetEnumText(typeof(ClientSubmitOptions), input.SubmitOptions)))
1436 Если input.LineEnd != ClientLineEndings.Unspecified
1438   Вызывает nameToValue.Add(new KeyValuePair<string, object>("LineEnd", PerforceReflection.GetEnumText(typeof(ClientLineEndings), input.LineEnd)))
1440 Если input.Type != null
1442   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Type", input.Type))
1444 Если input.Stream != null
1446   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Stream", input.Stream))
1448 Если input.View.Count > 0
1450   Вызывает nameToValue.Add(new KeyValuePair<string, object>("View", input.View))
1452 Возвращает connection.CreateRecord(nameToValue).Serialize()
```

<a id="sym-15505"></a>

## GetClientsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1467 · method

```
GetClientsAsync(this IPerforceConnection connection, ClientsOptions options, string? userName, CancellationToken cancellationToken = default)
```

AST · строки 1467–1470

```
1469 Возвращает (await TryGetClientsAsync(connection, options, userName, cancellationToken)).Data
```

<a id="sym-15506"></a>

## TryGetClientsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1480 · method

```
TryGetClientsAsync(this IPerforceConnection connection, ClientsOptions options, string? userName, CancellationToken cancellationToken = default)
```

AST · строки 1480–1483

```
1482 Возвращает TryGetClientsAsync(connection, options, null, -1, null, userName, cancellationToken)
```

<a id="sym-15507"></a>

## GetClientsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1496 · method

```
GetClientsAsync(this IPerforceConnection connection, ClientsOptions options, string? filter, int maxResults, string? stream, string? userName, CancellationToken cancellationToken = default)
```

AST · строки 1496–1499

```
1498 Возвращает (await TryGetClientsAsync(connection, options, filter, maxResults, stream, userName, cancellationToken)).Data
```

<a id="sym-15508"></a>

## TryGetClientsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1512 · method

```
TryGetClientsAsync(this IPerforceConnection connection, ClientsOptions options, string? filter, int maxResults, string? stream, string? userName, CancellationToken cancellationToken = default)
```

AST · строки 1512–1554

```
1514 Объявляет — List<string> arguments = [];
1515 Если (options & ClientsOptions.All) != 0
1517   Вызывает arguments.Add("-a")
1519 Если filter != null
1521   Если (options & ClientsOptions.CaseSensitiveFilter) != 0
1523     Вызывает arguments.Add("-e")
1524     Вызывает arguments.Add(filter)
1527   Иначе
1528     Вызывает arguments.Add("-E")
1529     Вызывает arguments.Add(filter)
1532 Если maxResults != -1
1534   Вызывает arguments.Add($"-m{maxResults}")
1536 Если stream != null
1538   Вызывает arguments.Add($"-S{stream}")
1540 Если (options & ClientsOptions.WithTimes) != 0
1542   Вызывает arguments.Add("-t")
1544 Если userName != null
1546   Вызывает arguments.Add("-u")
1547   Вызывает arguments.Add(userName)
1549 Если (options & ClientsOptions.Unloaded) != 0
1551   Вызывает arguments.Add("-U")
1553 Возвращает CommandAsync<ClientsRecord>(connection, "clients", arguments, null, cancellationToken)
```

<a id="sym-15509"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1569 · method

```
DeleteAsync(this IPerforceConnection connection, int changeNumber, DeleteOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1569–1572

```
1571 Возвращает (await TryDeleteAsync(connection, changeNumber, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15510"></a>

## TryDeleteAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1583 · method

```
TryDeleteAsync(this IPerforceConnection connection, int changeNumber, DeleteOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1583–1606

```
1585 Объявляет — List<string> arguments = [];
1586 Если changeNumber != -1
1588   Вызывает arguments.Add($"-c{changeNumber}")
1590 Если (options & DeleteOptions.PreviewOnly) != 0
1592   Вызывает arguments.Add("-n")
1594 Если (options & DeleteOptions.KeepWorkspaceFiles) != 0
1596   Вызывает arguments.Add("-k")
1598 Если (options & DeleteOptions.WithoutSyncing) != 0
1600   Вызывает arguments.Add("-v")
1603 Объявляет — PerforceResponseList<DeleteRecord> records = await BatchedCommandAsync<DeleteRecord>(connection, "delete", arguments, fileSpecs.List, cancellationToken);
1604 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
1605 Возвращает records
```

<a id="sym-15511"></a>

## GetDepotAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1619 · method

```
GetDepotAsync(this IPerforceConnection connection, string depotName, CancellationToken cancellationToken = default)
```

AST · строки 1619–1622

```
1621 Возвращает TryGetDepotAsync(connection, depotName, cancellationToken).UnwrapAsync()
```

<a id="sym-15512"></a>

## TryGetDepotAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1631 · method

```
TryGetDepotAsync(this IPerforceConnection connection, string depotName, CancellationToken cancellationToken = default)
```

AST · строки 1631–1635

```
1633 Объявляет — List<string> arguments = ["-o", depotName];
1634 Возвращает SingleResponseCommandAsync<DepotRecord>(connection, "depot", arguments, null, cancellationToken)
```

<a id="sym-15513"></a>

## DescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1648 · method

```
DescribeAsync(this IPerforceConnection connection, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1648–1651

```
1650 Возвращает (await TryDescribeAsync(connection, changeNumber, cancellationToken)).Data
```

<a id="sym-15514"></a>

## TryDescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1660 · method

```
TryDescribeAsync(this IPerforceConnection connection, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1660–1668

```
1662 Объявляет — PerforceResponseList<DescribeRecord> records = await TryDescribeAsync(connection, [changeNumber], cancellationToken);
1663 Если records.Count != 1
1665   Выбрасывает исключение — throw new PerforceException("Expected only one record returned from p4 describe command, got {0}", records.Count);
1667 Возвращает records[0]
```

<a id="sym-15515"></a>

## DescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1679 · method

```
DescribeAsync(this IPerforceConnection connection, DescribeOptions options, int maxNumFiles, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1679–1683

```
1681 Объявляет — PerforceResponse<DescribeRecord> response = await TryDescribeAsync(connection, options, maxNumFiles, changeNumber, cancellationToken);
1682 Возвращает response.Data
```

<a id="sym-15516"></a>

## TryDescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1694 · method

```
TryDescribeAsync(this IPerforceConnection connection, DescribeOptions options, int maxNumFiles, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 1694–1702

```
1696 Объявляет — PerforceResponseList<DescribeRecord> records = await TryDescribeAsync(connection, options, maxNumFiles, [changeNumber], cancellationToken);
1697 Если records.Count != 1
1699   Выбрасывает исключение — throw new PerforceException("Expected only one record returned from p4 describe command, got {0}", records.Count);
1701 Возвращает records[0]
```

<a id="sym-15517"></a>

## DescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1711 · method

```
DescribeAsync(this IPerforceConnection connection, int[] changeNumbers, CancellationToken cancellationToken = default)
```

AST · строки 1711–1714

```
1713 Возвращает (await TryDescribeAsync(connection, changeNumbers, cancellationToken)).Data
```

<a id="sym-15518"></a>

## TryDescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1723 · method

```
TryDescribeAsync(this IPerforceConnection connection, int[] changeNumbers, CancellationToken cancellationToken = default)
```

AST · строки 1723–1731

```
1725 Объявляет — List<string> arguments = ["-s"];
1726 Перебор — foreach (int changeNumber in changeNumbers)
1728   Вызывает arguments.Add($"{changeNumber}")
1730 Возвращает CommandAsync<DescribeRecord>(connection, "describe", arguments, null, cancellationToken)
```

<a id="sym-15519"></a>

## DescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1742 · method

```
DescribeAsync(this IPerforceConnection connection, DescribeOptions options, int maxNumFiles, int[] changeNumbers, CancellationToken cancellationToken = default)
```

AST · строки 1742–1745

```
1744 Возвращает (await TryDescribeAsync(connection, options, maxNumFiles, changeNumbers, cancellationToken)).Data
```

<a id="sym-15520"></a>

## TryDescribeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1756 · method

```
TryDescribeAsync(this IPerforceConnection connection, DescribeOptions options, int maxNumFiles, int[] changeNumbers, CancellationToken cancellationToken = default)
```

AST · строки 1756–1784

```
1758 Объявляет — List<string> arguments = ["-s"];
1759 Если (options & DescribeOptions.ShowDescriptionForRestrictedChanges) != 0
1761   Вызывает arguments.Add("-f")
1763 Если (options & DescribeOptions.Identity) != 0
1765   Вызывает arguments.Add("-I")
1767 Если maxNumFiles != -1
1769   Вызывает arguments.Add($"-m{maxNumFiles}")
1771 Если (options & DescribeOptions.OriginalChangeNumber) != 0
1773   Вызывает arguments.Add("-O")
1775 Если (options & DescribeOptions.Shelved) != 0
1777   Вызывает arguments.Add("-S")
1779 Перебор — foreach (int changeNumber in changeNumbers)
1781   Вызывает arguments.Add($"{changeNumber}")
1783 Возвращает CommandAsync<DescribeRecord>(connection, "describe", arguments, null, cancellationToken)
```

<a id="sym-15521"></a>

## GetDirsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1799 · method

```
GetDirsAsync(this IPerforceConnection connection, DirsOptions options, string? stream, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1799–1802

```
1801 Возвращает (await TryGetDirsAsync(connection, options, stream, fileSpecs, cancellationToken)).Data
```

<a id="sym-15522"></a>

## TryGetDirsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1813 · method

```
TryGetDirsAsync(this IPerforceConnection connection, DirsOptions options, string? stream, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1813–1839

```
1815 Объявляет — List<string> arguments = [];
1816 Если (options & DirsOptions.OnlyMapped) != 0
1818   Вызывает arguments.Add("-C")
1820 Если (options & DirsOptions.IncludeDeleted) != 0
1822   Вызывает arguments.Add("-D")
1824 Если (options & DirsOptions.OnlyHave) != 0
1826   Вызывает arguments.Add("-H")
1828 Если stream != null
1830   Вызывает arguments.Add("-S")
1831   Вызывает arguments.Add(stream)
1833 Если (options & DirsOptions.IgnoreCase) != 0
1835   Вызывает arguments.Add("-i")
1838 Возвращает CommandAsync<DirsRecord>(connection, "dirs", arguments, fileSpecs.List, null, cancellationToken)
```

<a id="sym-15523"></a>

## EditAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1853 · method

```
EditAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1853–1856

```
1855 Возвращает (await TryEditAsync(connection, changeNumber, fileSpecs, cancellationToken)).Data
```

<a id="sym-15524"></a>

## TryEditAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1866 · method

```
TryEditAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1866–1869

```
1868 Возвращает TryEditAsync(connection, changeNumber, null, EditOptions.None, fileSpecs, cancellationToken)
```

<a id="sym-15525"></a>

## EditAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1881 · method

```
EditAsync(this IPerforceConnection connection, int changeNumber, string? fileType, EditOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1881–1884

```
1883 Возвращает (await TryEditAsync(connection, changeNumber, fileType, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15526"></a>

## TryEditAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1896 · method

```
TryEditAsync(this IPerforceConnection connection, int changeNumber, string? fileType, EditOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1896–1917

```
1898 Объявляет — List<string> arguments = [];
1899 Если changeNumber != -1
1901   Вызывает arguments.Add($"-c{changeNumber}")
1903 Если (options & EditOptions.KeepWorkspaceFiles) != 0
1905   Вызывает arguments.Add("-k")
1907 Если (options & EditOptions.PreviewOnly) != 0
1909   Вызывает arguments.Add("-n")
1911 Если fileType != null
1913   Вызывает arguments.Add($"-t{fileType}")
1916 Возвращает BatchedCommandAsync<EditRecord>(connection, "edit", arguments, fileSpecs.List, cancellationToken)
```

<a id="sym-15527"></a>

## FileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1931 · method

```
FileLogAsync(this IPerforceConnection connection, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1931–1934

```
1933 Возвращает (await TryFileLogAsync(connection, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15528"></a>

## TryFileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1944 · method

```
TryFileLogAsync(this IPerforceConnection connection, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1944–1947

```
1946 Возвращает TryFileLogAsync(connection, -1, -1, options, fileSpecs, cancellationToken)
```

<a id="sym-15529"></a>

## FileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1958 · method

```
FileLogAsync(this IPerforceConnection connection, int maxChanges, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1958–1961

```
1960 Возвращает (await TryFileLogAsync(connection, maxChanges, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15530"></a>

## TryFileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1972 · method

```
TryFileLogAsync(this IPerforceConnection connection, int maxChanges, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1972–1975

```
1974 Возвращает TryFileLogAsync(connection, -1, maxChanges, options, fileSpecs, cancellationToken)
```

<a id="sym-15531"></a>

## FileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 1987 · method

```
FileLogAsync(this IPerforceConnection connection, int changeNumber, int maxChanges, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 1987–1990

```
1989 Возвращает (await TryFileLogAsync(connection, changeNumber, maxChanges, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15532"></a>

## TryFileLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2002 · method

```
TryFileLogAsync(this IPerforceConnection connection, int changeNumber, int maxChanges, FileLogOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2002–2046

```
2005 Объявляет — List<string> arguments = [];
2006 Если changeNumber > 0
2008   Вызывает arguments.Add($"-c{changeNumber}")
2010 Если (options & FileLogOptions.ContentHistory) != 0
2012   Вызывает arguments.Add("-h")
2014 Если (options & FileLogOptions.FollowAcrossBranches) != 0
2016   Вызывает arguments.Add("-i")
2018 Если (options & FileLogOptions.FullDescriptions) != 0
2020   Вызывает arguments.Add("-l")
2022 Если (options & FileLogOptions.LongDescriptions) != 0
2024   Вызывает arguments.Add("-L")
2026 Если maxChanges > 0
2028   Вызывает arguments.Add($"-m{maxChanges}")
2030 Если (options & FileLogOptions.DoNotFollowPromotedTaskStreams) != 0
2032   Вызывает arguments.Add("-p")
2034 Если (options & FileLogOptions.IgnoreNonContributoryIntegrations) != 0
2036   Вызывает arguments.Add("-s")
2040 Вызывает arguments.Add("-t")
2043 Объявляет — PerforceResponseList<FileLogRecord> records = await BatchedCommandAsync<FileLogRecord>(connection, "filelog", arguments, fileSpecs.List, cancellationToken);
2044 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
2045 Возвращает records
```

<a id="sym-15533"></a>

## FilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2060 · method

```
FilesAsync(this IPerforceConnection connection, FilesOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2060–2063

```
2062 Возвращает (await TryFilesAsync(connection, options, -1, fileSpecs, cancellationToken)).Data
```

<a id="sym-15534"></a>

## TryFilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2073 · method

```
TryFilesAsync(this IPerforceConnection connection, FilesOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2073–2076

```
2075 Возвращает TryFilesAsync(connection, options, -1, fileSpecs, cancellationToken)
```

<a id="sym-15535"></a>

## FilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2087 · method

```
FilesAsync(this IPerforceConnection connection, FilesOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2087–2090

```
2089 Возвращает (await TryFilesAsync(connection, options, maxFiles, fileSpecs, cancellationToken)).Data
```

<a id="sym-15536"></a>

## TryFilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2101 · method

```
TryFilesAsync(this IPerforceConnection connection, FilesOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2101–2128

```
2103 Объявляет — List<string> arguments = [];
2104 Если (options & FilesOptions.AllRevisions) != 0
2106   Вызывает arguments.Add("-a")
2108 Если (options & FilesOptions.LimitToArchiveDepots) != 0
2110   Вызывает arguments.Add("-A")
2112 Если (options & FilesOptions.ExcludeDeleted) != 0
2114   Вызывает arguments.Add("-e")
2116 Если (options & FilesOptions.IgnoreCase) != 0
2118   Вызывает arguments.Add("-i")
2120 Если maxFiles > 0
2122   Вызывает arguments.Add($"-m{maxFiles}")
2125 Объявляет — PerforceResponseList<FilesRecord> records = await BatchedCommandAsync<FilesRecord>(connection, "files", arguments, fileSpecs.List, cancellationToken);
2126 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
2127 Возвращает records
```

<a id="sym-15537"></a>

## FStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2141 · method

```
FStatAsync(this IPerforceConnection connection, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2141–2144

```
2143 Возвращает TryFStatAsync(connection, FStatOptions.None, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15538"></a>

## FStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2154 · method

```
FStatAsync(this IPerforceConnection connection, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2154–2157

```
2156 Возвращает TryFStatAsync(connection, options, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15539"></a>

## TryFStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2167 · method

```
TryFStatAsync(this IPerforceConnection connection, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2167–2170

```
2169 Возвращает TryFStatAsync(connection, -1, options, fileSpecs, cancellationToken)
```

<a id="sym-15540"></a>

## FStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2181 · method

```
FStatAsync(this IPerforceConnection connection, int maxFiles, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2181–2184

```
2183 Возвращает TryFStatAsync(connection, maxFiles, options, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15541"></a>

## TryFStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2195 · method

```
TryFStatAsync(this IPerforceConnection connection, int maxFiles, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2195–2198

```
2197 Возвращает TryFStatAsync(connection, -1, -1, null, null, maxFiles, options, fileSpecs, cancellationToken)
```

<a id="sym-15542"></a>

## FStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2213 · method

```
FStatAsync(this IPerforceConnection connection, int afterChangeNumber, int onlyChangeNumber, string? filter, string? fields, int maxFiles, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2213–2216

```
2215 Возвращает TryFStatAsync(connection, afterChangeNumber, onlyChangeNumber, filter, fields, maxFiles, options, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15543"></a>

## TryFStatAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2231 · method

```
TryFStatAsync(this IPerforceConnection connection, int afterChangeNumber, int onlyChangeNumber, string? filter, string? fields, int maxFiles, FStatOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2231–2347

```
2234 Объявляет — List<string> arguments = [];
2235 Если afterChangeNumber != -1
2237   Вызывает arguments.Add($"-c{afterChangeNumber}")
2239 Если onlyChangeNumber != -1
2241   Вызывает arguments.Add($"-e{onlyChangeNumber}")
2243 Если filter != null
2245   Вызывает arguments.Add("-F")
2246   Вызывает arguments.Add(filter)
2248 Если fields != null
2250   Вызывает arguments.Add("-T")
2251   Вызывает arguments.Add(fields)
2253 Если (options & FStatOptions.ReportDepotSyntax) != 0
2255   Вызывает arguments.Add("-L")
2257 Если (options & FStatOptions.AllRevisions) != 0
2259   Вызывает arguments.Add("-Of")
2261 Если (options & FStatOptions.IncludeFileSizes) != 0
2263   Вызывает arguments.Add("-Ol")
2265 Если (options & FStatOptions.ClientFileInPerforceSyntax) != 0
2267   Вызывает arguments.Add("-Op")
2269 Если (options & FStatOptions.ShowPendingIntegrations) != 0
2271   Вызывает arguments.Add("-Or")
2273 Если (options & FStatOptions.ShortenOutput) != 0
2275   Вызывает arguments.Add("-Os")
2277 Если (options & FStatOptions.ReverseOrder) != 0
2279   Вызывает arguments.Add("-r")
2281 Если (options & FStatOptions.OnlyMapped) != 0
2283   Вызывает arguments.Add("-Rc")
2285 Если (options & FStatOptions.OnlyHave) != 0
2287   Вызывает arguments.Add("-Rh")
2289 Если (options & FStatOptions.OnlyOpenedBeforeHead) != 0
2291   Вызывает arguments.Add("-Rn")
2293 Если (options & FStatOptions.OnlyOpenInWorkspace) != 0
2295   Вызывает arguments.Add("-Ro")
2297 Если (options & FStatOptions.OnlyOpenAndResolved) != 0
2299   Вызывает arguments.Add("-Rr")
2301 Если (options & FStatOptions.OnlyShelved) != 0
2303   Вызывает arguments.Add("-Rs")
2305 Если (options & FStatOptions.OnlyUnresolved) != 0
2307   Вызывает arguments.Add("-Ru")
2309 Если (options & FStatOptions.SortByDate) != 0
2311   Вызывает arguments.Add("-Sd")
2313 Если (options & FStatOptions.SortByHaveRevision) != 0
2315   Вызывает arguments.Add("-Sh")
2317 Если (options & FStatOptions.SortByHeadRevision) != 0
2319   Вызывает arguments.Add("-Sr")
2321 Если (options & FStatOptions.SortByFileSize) != 0
2323   Вызывает arguments.Add("-Ss")
2325 Если (options & FStatOptions.SortByFileType) != 0
2327   Вызывает arguments.Add("-St")
2329 Если (options & FStatOptions.IncludeFilesInUnloadDepot) != 0
2331   Вызывает arguments.Add("-U")
2333 Если maxFiles > 0
2335   Вызывает arguments.Add($"-m{maxFiles}")
2339 Объявляет — IAsyncEnumerable<PerforceResponse<FStatRecord>> records = StreamCommandAsync<FStatRecord>(connection, "fstat", arguments, fileSpecs.List, null, cancellationToken);
2340 Записывает в records значение records.Where(x => x.Error == null || x.Error.Generic != PerforceGenericCode.Empty)
2342 Если onlyChangeNumber != -1
2344   Записывает в records значение records.Where(x => !x.Succeeded || x.Data.Description == null)
2346 Возвращает records
```

<a id="sym-15544"></a>

## HaveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2360 · method

```
HaveAsync(this IPerforceConnection connection, FileSpecList fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2360–2363

```
2362 Возвращает TryHaveAsync(connection, fileSpec, cancellationToken).Select(x => x.Data)
```

<a id="sym-15545"></a>

## TryHaveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2372 · method

```
TryHaveAsync(this IPerforceConnection connection, FileSpecList fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2372–2377

```
2374 Объявляет — IAsyncEnumerable<PerforceResponse<HaveRecord>> records = StreamCommandAsync<HaveRecord>(connection, "have", [], fileSpec.List, null, cancellationToken);
2375 Записывает в records значение records.Where(x => x.Error == null || x.Error.Generic != PerforceGenericCode.Empty)
2376 Возвращает records
```

<a id="sym-15546"></a>

## GetInfoAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2390 · method

```
GetInfoAsync(this IPerforceConnection connection, InfoOptions options, CancellationToken cancellationToken = default)
```

AST · строки 2390–2393

```
2392 Возвращает (await TryGetInfoAsync(connection, options, cancellationToken)).Data
```

<a id="sym-15547"></a>

## TryGetInfoAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2402 · method

```
TryGetInfoAsync(this IPerforceConnection connection, InfoOptions options, CancellationToken cancellationToken = default)
```

AST · строки 2402–2411

```
2405 Объявляет — List<string> arguments = [];
2406 Если (options & InfoOptions.ShortOutput) != 0
2408   Вызывает arguments.Add("-s")
2410 Возвращает SingleResponseCommandAsync<InfoRecord>(connection, "info", arguments, null, cancellationToken)
```

<a id="sym-15548"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2424 · method

```
LoginAsync(this IPerforceConnection connection, string password, CancellationToken cancellationToken = default)
```

AST · строки 2424–2427

```
2426 Возвращает (await TryLoginAsync(connection, password, cancellationToken)).Data
```

<a id="sym-15549"></a>

## TryLoginAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2436 · method

```
TryLoginAsync(this IPerforceConnection connection, string? password, CancellationToken cancellationToken = default)
```

AST · строки 2436–2439

```
2438 Возвращает TryLoginAsync(connection, LoginOptions.None, null, password, null, cancellationToken)
```

<a id="sym-15550"></a>

## TryLoginAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2451 · method

```
TryLoginAsync(this IPerforceConnection connection, LoginOptions options, string? user, string? password, string? host, CancellationToken cancellationToken = default)
```

AST · строки 2451–2535

```
2453 Объявляет — List<string> arguments = [];
2454 Если (options & LoginOptions.AllHosts) != 0
2456   Вызывает arguments.Add("-a")
2458 Если (options & LoginOptions.PrintTicket) != 0
2460   Вызывает arguments.Add("-p")
2462 Если (options & LoginOptions.Status) != 0
2464   Вызывает arguments.Add("-s")
2466 Если host != null
2468   Вызывает arguments.Add($"-h{host}")
2470 Если user != null
2472   Вызывает arguments.Add(user)
2475 Объявляет — List<PerforceResponse> parsedResponses;
2476 Операция — #pragma warning disable CA1849 // Call async methods when in an async method
2477 Область использования — await using (IPerforceOutput response = connection.Command("login", arguments, null, null, password, false))
2479   Цикл — for (; ; )
2481     Если !await response.ReadAsync(cancellationToken)
2483       Выходит из ближайшего цикла или switch — break;
2487   Вызывает DiscardPasswordPrompt(response)
2489   Записывает в parsedResponses значение await response.ReadResponsesAsync(typeof(LoginRecord), cancellationToken)
2495 Операция — #pragma warning restore CA1849 // Call async methods when in an async method
2497 Объявляет — PerforceResponse? error = parsedResponses.FirstOrDefault(x => !x.Succeeded);
2498 Если error != null
2500   Возвращает new PerforceResponse<LoginRecord>(error)
2503 Объявляет — string? ticket = null;
2504 Если (options & LoginOptions.PrintTicket) != 0
2506   Если parsedResponses.Count != 2
2508     Выбрасывает исключение — throw new PerforceException("Unable to parse login response; expected two records, one with ticket id");
2511   Объявляет — PerforceInfo? info = parsedResponses[0].Info;
2512   Если info == null
2514     Выбрасывает исключение — throw new PerforceException("Unable to parse login response; expected two records, one with ticket id");
2517   Записывает в ticket значение info.Data
2518   Вызывает parsedResponses.RemoveAt(0)
2521 Объявляет — LoginRecord? loginRecord = parsedResponses.First().Data as LoginRecord;
2522 Если loginRecord == null
2525   Объявляет — PerforceResponse<LoginRecord> legacyResponse = await TryGetLoginStateAsync(connection, cancellationToken);
2526   Если !legacyResponse.Succeeded
2528     Возвращает legacyResponse
2530   Записывает в loginRecord значение legacyResponse.Data
2533 Записывает в loginRecord.Ticket значение ticket
2534 Возвращает new PerforceResponse<LoginRecord>(loginRecord)
```

<a id="sym-15551"></a>

## DiscardPasswordPrompt

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2537 · method

```
DiscardPasswordPrompt(IPerforceOutput output)
```

AST · строки 2537–2548

```
2539 Объявляет — ReadOnlySpan<byte> data = output.Data.Span;
2540 Цикл — for (int idx = 0; idx < data.Length; idx++)
2542   Если data[idx] == '{'
2544     Вызывает output.Discard(idx)
2545     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-15552"></a>

## GetLoginStateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2556 · method

```
GetLoginStateAsync(this IPerforceConnection connection, CancellationToken cancellationToken = default)
```

AST · строки 2556–2559

```
2558 Возвращает (await TryGetLoginStateAsync(connection, cancellationToken)).Data
```

<a id="sym-15553"></a>

## TryGetLoginStateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2567 · method

```
TryGetLoginStateAsync(this IPerforceConnection connection, CancellationToken cancellationToken = default)
```

AST · строки 2567–2570

```
2569 Возвращает await SingleResponseCommandAsync<LoginRecord>(connection, "login", ["-s"], null, cancellationToken)
```

<a id="sym-15554"></a>

## MergeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2587 · method

```
MergeAsync(this IPerforceConnection connection, MergeOptions options, int change, int maxFiles, string sourceFileSpec, string targetFileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2587–2635

```
2589 Объявляет — List<string> arguments = [];
2590 Если (options & MergeOptions.Preview) != 0
2592   Вызывает arguments.Add($"-n")
2594 Если change != -1
2596   Вызывает arguments.Add($"-c{change}")
2598 Если maxFiles != -1
2600   Вызывает arguments.Add($"-m{maxFiles}")
2602 Если (options & MergeOptions.Force) != 0
2604   Вызывает arguments.Add("-F")
2606 Если (options & MergeOptions.ReverseMapping) != 0
2608   Вызывает arguments.Add("-r")
2610 Если (options & MergeOptions.AsStreamSpec) != 0
2612   Вызывает arguments.Add("-As")
2614 Если (options & MergeOptions.AsFiles) != 0
2616   Вызывает arguments.Add("-Af")
2618 Если (options & MergeOptions.Stream) != 0
2620   Вызывает arguments.Add("-S")
2623 Вызывает arguments.Add(sourceFileSpec)
2625 Если (options & MergeOptions.Source) != 0
2627   Вызывает arguments.Add("-s")
2630 Вызывает arguments.Add(targetFileSpec)
2632 Объявляет — PerforceResponseList<MergeRecord> records = await CommandAsync<MergeRecord>(connection, "merge", arguments, null, cancellationToken);
2633 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
2634 Возвращает records
```

<a id="sym-15555"></a>

## MoveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2652 · method

```
MoveAsync(this IPerforceConnection connection, int changeNumber, string? fileType, MoveOptions options, string sourceFileSpec, string targetFileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2652–2655

```
2654 Возвращает (await TryMoveAsync(connection, changeNumber, fileType, options, sourceFileSpec, targetFileSpec, cancellationToken)).Data
```

<a id="sym-15556"></a>

## TryMoveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2668 · method

```
TryMoveAsync(this IPerforceConnection connection, int changeNumber, string? fileType, MoveOptions options, string sourceFileSpec, string targetFileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2668–2697

```
2670 Объявляет — List<string> arguments = [];
2671 Если changeNumber != -1
2673   Вызывает arguments.Add($"-c{changeNumber}")
2675 Если (options & MoveOptions.KeepWorkspaceFiles) != 0
2677   Вызывает arguments.Add("-k")
2679 Если (options & MoveOptions.RenameOnly) != 0
2681   Вызывает arguments.Add("-r")
2683 Если (options & MoveOptions.PreviewOnly) != 0
2685   Вызывает arguments.Add("-n")
2687 Если fileType != null
2689   Вызывает arguments.Add($"-t{fileType}")
2691 Вызывает arguments.Add(sourceFileSpec)
2692 Вызывает arguments.Add(targetFileSpec)
2694 Объявляет — PerforceResponseList<MoveRecord> records = await CommandAsync<MoveRecord>(connection, "move", arguments, null, cancellationToken);
2695 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
2696 Возвращает records
```

<a id="sym-15557"></a>

## OpenedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2711 · method

```
OpenedAsync(this IPerforceConnection connection, OpenedOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2711–2714

```
2713 Возвращает TryOpenedAsync(connection, options, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15558"></a>

## TryOpenedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2724 · method

```
TryOpenedAsync(this IPerforceConnection connection, OpenedOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2724–2727

```
2726 Возвращает TryOpenedAsync(connection, options, -1, null, null, -1, fileSpecs, cancellationToken)
```

<a id="sym-15559"></a>

## OpenedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2741 · method

```
OpenedAsync(this IPerforceConnection connection, OpenedOptions options, int changeNumber, string? clientName, string? userName, int maxResults, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2741–2744

```
2743 Возвращает TryOpenedAsync(connection, options, changeNumber, clientName, userName, maxResults, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15560"></a>

## TryOpenedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2758 · method

```
TryOpenedAsync(this IPerforceConnection connection, OpenedOptions options, int changeNumber, string? clientName, string? userName, int maxResults, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2758–2797

```
2761 Объявляет — List<string> arguments = [];
2762 Если (options & OpenedOptions.AllWorkspaces) != 0
2764   Вызывает arguments.Add($"-a")
2766 Если (options & OpenedOptions.Exclusive) != 0
2768   Вызывает arguments.Add($"-x")
2770 Если changeNumber == PerforceReflection.DefaultChange
2772   Вызывает arguments.Add($"-cdefault")
2774 Иначе
2774   Если changeNumber != -1
2776     Вызывает arguments.Add($"-c{changeNumber}")
2778 Если clientName != null
2780   Вызывает arguments.Add($"-C{clientName}")
2782 Если userName != null
2784   Вызывает arguments.Add($"-u{userName}")
2786 Если maxResults != -1
2788   Вызывает arguments.Add($"-m{maxResults}")
2790 Если (options & OpenedOptions.ShortOutput) != 0
2792   Вызывает arguments.Add($"-s")
2795 Объявляет — IAsyncEnumerable<PerforceResponse<OpenedRecord>> records = StreamCommandAsync<OpenedRecord>(connection, "opened", arguments, fileSpecs.List, null, cancellationToken);
2796 Возвращает records.Where(x => x.Error == null || x.Error.Generic != PerforceGenericCode.Empty)
```

<a id="sym-15561"></a>

## PrintAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2811 · method

```
PrintAsync(this IPerforceConnection connection, string outputFile, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2811–2814

```
2813 Возвращает (await TryPrintSingleInternalAsync<PrintRecord>(connection, outputFile, fileSpec, cancellationToken)).Data
```

<a id="sym-15562"></a>

## TryPrintAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2824 · method

```
TryPrintAsync(this IPerforceConnection connection, string outputFile, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2824–2827

```
2826 Возвращает TryPrintInternalAsync(connection, outputFile, fileSpec, cancellationToken)
```

<a id="sym-15563"></a>

## TryPrintDataAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2836 · method

```
TryPrintDataAsync(this IPerforceConnection connection, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2836–2859

```
2838 Объявляет — string tempFile = Path.GetTempFileName();
2839 Защищённый блок — try
2841   Объявляет — PerforceResponse<PrintRecord<byte[]>> record = await TryPrintSingleInternalAsync<PrintRecord<byte[]>>(connection, tempFile, fileSpec, cancellationToken);
2842   Если record.Succeeded
2844     Записывает в record.Data.Contents значение await File.ReadAllBytesAsync(tempFile, cancellationToken)
2846   Возвращает record
2848 finally
2850   Защищённый блок — try
2852     Вызывает File.SetAttributes(tempFile, FileAttributes.Normal)
2853     Вызывает File.Delete(tempFile)
2855     Обработчик исключения — catch
```

<a id="sym-15564"></a>

## TryPrintLinesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2868 · method

```
TryPrintLinesAsync(this IPerforceConnection connection, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2868–2891

```
2870 Объявляет — string tempFile = Path.GetTempFileName();
2871 Защищённый блок — try
2873   Объявляет — PerforceResponse<PrintRecord<string[]>> record = await TryPrintSingleInternalAsync<PrintRecord<string[]>>(connection, tempFile, fileSpec, cancellationToken);
2874   Если record.Succeeded
2876     Записывает в record.Data.Contents значение await File.ReadAllLinesAsync(tempFile, cancellationToken)
2878   Возвращает record
2880 finally
2882   Защищённый блок — try
2884     Вызывает File.SetAttributes(tempFile, FileAttributes.Normal)
2885     Вызывает File.Delete(tempFile)
2887     Обработчик исключения — catch
```

<a id="sym-15565"></a>

## TryPrintInternalAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2901 · method

```
TryPrintInternalAsync(this IPerforceConnection connection, string outputFile, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 2901–2909

```
2904 Объявляет — List<string> arguments = ["-o", outputFile, fileSpec];
2906 Объявляет — PerforceResponseList<PrintRecord> records = await CommandAsync<PrintRecord>(connection, "print", arguments, null, cancellationToken);
2907 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
2908 Возвращает records
```

<a id="sym-15566"></a>

## GetPropertyAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2939 · method

```
GetPropertyAsync(this IPerforceConnection connection, string propertyName, CancellationToken cancellationToken = default)
```

AST · строки 2939–2942

```
2941 Возвращает (await TryGetSinglePropertyAsync(connection, propertyName, cancellationToken)).Data.Value
```

<a id="sym-15567"></a>

## TryGetSinglePropertyAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2951 · method

```
TryGetSinglePropertyAsync(this IPerforceConnection connection, string propertyName, CancellationToken cancellationToken = default)
```

AST · строки 2951–2956

```
2953 Объявляет — List<string> arguments = ["-l", "-n", propertyName];
2955 Возвращает await SingleResponseCommandAsync<PropertyRecord>(connection, "property", arguments, null, cancellationToken)
```

<a id="sym-15568"></a>

## ReconcileAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2971 · method

```
ReconcileAsync(this IPerforceConnection connection, int changeNumber, ReconcileOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2971–2976

```
2973 Объявляет — PerforceResponseList<ReconcileRecord> records = await TryReconcileAsync(connection, changeNumber, options, fileSpecs, cancellationToken);
2974 Вызывает records.RemoveAll(x => x.Info != null)
2975 Возвращает records.Data
```

<a id="sym-15569"></a>

## TryReconcileAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 2987 · method

```
TryReconcileAsync(this IPerforceConnection connection, int changeNumber, ReconcileOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 2987–3031

```
2989 Объявляет — List<string> arguments = [];
2990 Если changeNumber != -1
2992   Вызывает arguments.Add($"-c{changeNumber}")
2994 Если (options & ReconcileOptions.Edit) != 0
2996   Вызывает arguments.Add("-e")
2998 Если (options & ReconcileOptions.Add) != 0
3000   Вызывает arguments.Add("-a")
3002 Если (options & ReconcileOptions.Delete) != 0
3004   Вызывает arguments.Add("-d")
3006 Если (options & ReconcileOptions.PreviewOnly) != 0
3008   Вызывает arguments.Add("-n")
3010 Если (options & ReconcileOptions.AllowWildcards) != 0
3012   Вызывает arguments.Add("-f")
3014 Если (options & ReconcileOptions.NoIgnore) != 0
3016   Вызывает arguments.Add("-I")
3018 Если (options & ReconcileOptions.LocalFileSyntax) != 0
3020   Вызывает arguments.Add("-l")
3022 Если (options & ReconcileOptions.UseFileModification) != 0
3024   Вызывает arguments.Add("-m")
3026 Вызывает arguments.AddRange(fileSpecs.List)
3028 Объявляет — PerforceResponseList<ReconcileRecord> records = await CommandAsync<ReconcileRecord>(connection, "reconcile", arguments, null, cancellationToken);
3029 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3030 Возвращает records
```

<a id="sym-15570"></a>

## ReopenAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3046 · method

```
ReopenAsync(this IPerforceConnection connection, int? changeNumber, string? fileType, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 3046–3049

```
3048 Возвращает (await TryReopenAsync(connection, changeNumber, fileType, fileSpec, cancellationToken)).Data
```

<a id="sym-15571"></a>

## TryReopenAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3060 · method

```
TryReopenAsync(this IPerforceConnection connection, int? changeNumber, string? fileType, string fileSpec, CancellationToken cancellationToken = default)
```

AST · строки 3060–3083

```
3062 Объявляет — List<string> arguments = [];
3063 Если changeNumber != null
3065   Если changeNumber == PerforceReflection.DefaultChange
3067     Вызывает arguments.Add("-cdefault")
3070   Иначе
3071     Вызывает arguments.Add($"-c{changeNumber}")
3074 Если fileType != null
3076   Вызывает arguments.Add($"-t{fileType}")
3078 Вызывает arguments.Add(fileSpec)
3080 Объявляет — PerforceResponseList<ReopenRecord> records = await CommandAsync<ReopenRecord>(connection, "reopen", arguments, null, cancellationToken);
3081 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3082 Возвращает records
```

<a id="sym-15572"></a>

## ReloadClient

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3097 · method

```
ReloadClient(this IPerforceConnection connection, string clientName, string sourceServerId, CancellationToken cancellationToken = default)
```

AST · строки 3097–3101

```
3099 Объявляет — List<string> arguments = [$"-c{clientName}", $"-p{sourceServerId}"];
3100 Возвращает connection.CommandAsync("reload", arguments, null, null, cancellationToken)
```

<a id="sym-15573"></a>

## ResolveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3116 · method

```
ResolveAsync(this IPerforceConnection connection, int changeNumber, ResolveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3116–3119

```
3118 Возвращает (await TryResolveAsync(connection, changeNumber, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15574"></a>

## TryResolveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3130 · method

```
TryResolveAsync(this IPerforceConnection connection, int changeNumber, ResolveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3130–3182

```
3132 Объявляет — List<string> arguments = [];
3133 Если (options & ResolveOptions.Automatic) != 0
3135   Вызывает arguments.Add("-am")
3137 Если (options & ResolveOptions.AcceptYours) != 0
3139   Вызывает arguments.Add("-ay")
3141 Если (options & ResolveOptions.AcceptTheirs) != 0
3143   Вызывает arguments.Add("-at")
3145 Если (options & ResolveOptions.SafeAccept) != 0
3147   Вызывает arguments.Add("-as")
3149 Если (options & ResolveOptions.ForceAccept) != 0
3151   Вызывает arguments.Add("-af")
3153 Если (options & ResolveOptions.IgnoreWhitespaceOnly) != 0
3155   Вызывает arguments.Add("-db")
3157 Если (options & ResolveOptions.IgnoreWhitespace) != 0
3159   Вызывает arguments.Add("-dw")
3161 Если (options & ResolveOptions.IgnoreLineEndings) != 0
3163   Вызывает arguments.Add("-dl")
3165 Если (options & ResolveOptions.ResolveAgain) != 0
3167   Вызывает arguments.Add("-f")
3169 Если (options & ResolveOptions.PreviewOnly) != 0
3171   Вызывает arguments.Add("-n")
3173 Если changeNumber != -1
3175   Вызывает arguments.Add($"-c{changeNumber}")
3177 Вызывает arguments.AddRange(fileSpecs.List)
3179 Объявляет — PerforceResponseList<ResolveRecord> records = await CommandAsync<ResolveRecord>(connection, "resolve", arguments, null, cancellationToken);
3180 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3181 Возвращает records
```

<a id="sym-15575"></a>

## RevertAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3198 · method

```
RevertAsync(this IPerforceConnection connection, int changeNumber, string? clientName, RevertOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3198–3201

```
3200 Возвращает (await TryRevertAsync(connection, changeNumber, clientName, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15576"></a>

## TryRevertAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3213 · method

```
TryRevertAsync(this IPerforceConnection connection, int changeNumber, string? clientName, RevertOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3213–3244

```
3215 Объявляет — List<string> arguments = [];
3216 Если (options & RevertOptions.Unchanged) != 0
3218   Вызывает arguments.Add("-a")
3220 Если (options & RevertOptions.PreviewOnly) != 0
3222   Вызывает arguments.Add("-n")
3224 Если (options & RevertOptions.KeepWorkspaceFiles) != 0
3226   Вызывает arguments.Add("-k")
3228 Если (options & RevertOptions.DeleteAddedFiles) != 0
3230   Вызывает arguments.Add("-w")
3232 Если changeNumber != -1
3234   Вызывает arguments.Add($"-c{changeNumber}")
3236 Если clientName != null
3238   Вызывает arguments.Add($"-C{clientName}")
3241 Объявляет — PerforceResponseList<RevertRecord> records = await BatchedCommandAsync<RevertRecord>(connection, "revert", arguments, fileSpecs.List, cancellationToken);
3242 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3243 Возвращает records
```

<a id="sym-15577"></a>

## GetServerAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3257 · method

```
GetServerAsync(this IPerforceConnection connection, string serverId, CancellationToken cancellationToken = default)
```

AST · строки 3257–3261

```
3259 Объявляет — PerforceResponse<ServerRecord> response = await TryGetServerAsync(connection, serverId, cancellationToken);
3260 Возвращает response.Data
```

<a id="sym-15578"></a>

## TryGetServerAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3270 · method

```
TryGetServerAsync(this IPerforceConnection connection, string serverId, CancellationToken cancellationToken = default)
```

AST · строки 3270–3274

```
3272 Объявляет — List<string> arguments = ["-o", serverId];
3273 Возвращает SingleResponseCommandAsync<ServerRecord>(connection, "server", arguments, null, cancellationToken)
```

<a id="sym-15579"></a>

## ShelveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3289 · method

```
ShelveAsync(this IPerforceConnection connection, int changeNumber, ShelveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3289–3292

```
3291 Возвращает (await TryShelveAsync(connection, changeNumber, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15580"></a>

## TryShelveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3303 · method

```
TryShelveAsync(this IPerforceConnection connection, int changeNumber, ShelveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3303–3319

```
3305 Объявляет — List<string> arguments = [$"-c{changeNumber}"];
3306 Если (options & ShelveOptions.OnlyChanged) != 0
3308   Вызывает arguments.Add("-aleaveunchanged")
3310 Если (options & ShelveOptions.Overwrite) != 0
3312   Вызывает arguments.Add("-f")
3314 Вызывает arguments.AddRange(fileSpecs.List)
3316 Объявляет — PerforceResponseList<ShelveRecord> records = await CommandAsync<ShelveRecord>(connection, "shelve", arguments, null, cancellationToken);
3317 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3318 Возвращает records
```

<a id="sym-15581"></a>

## DeleteShelvedFilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3329 · method

```
DeleteShelvedFilesAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3329–3338

```
3331 Объявляет — List<PerforceResponse> responses = await TryDeleteShelvedFilesAsync(connection, changeNumber, fileSpecs, cancellationToken);
3333 Объявляет — PerforceResponse? errorResponse = responses.FirstOrDefault(x => x.Error != null && x.Error.Generic != PerforceGenericCode.Empty);
3334 Если errorResponse != null
3336   Выбрасывает исключение — throw new PerforceException(errorResponse.Error!);
```

<a id="sym-15582"></a>

## TryDeleteShelvedFilesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3348 · method

```
TryDeleteShelvedFilesAsync(this IPerforceConnection connection, int changeNumber, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3348–3358

```
3350 Объявляет — List<string> arguments = ["-d"];
3351 Если changeNumber != -1
3353   Вызывает arguments.Add($"-c{changeNumber}")
3355 Вызывает arguments.AddRange(fileSpecs.List)
3357 Возвращает connection.CommandAsync("shelve", arguments, null, null, cancellationToken)
```

<a id="sym-15583"></a>

## SizesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3372 · method

```
SizesAsync(this IPerforceConnection connection, SizesOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3372–3375

```
3374 Возвращает (await TrySizesAsync(connection, options, -1, fileSpecs, cancellationToken)).Data
```

<a id="sym-15584"></a>

## TrySizesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3385 · method

```
TrySizesAsync(this IPerforceConnection connection, SizesOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3385–3388

```
3387 Возвращает TrySizesAsync(connection, options, -1, fileSpecs, cancellationToken)
```

<a id="sym-15585"></a>

## SizesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3399 · method

```
SizesAsync(this IPerforceConnection connection, SizesOptions options, int maxLines, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3399–3402

```
3401 Возвращает (await TrySizesAsync(connection, options, maxLines, fileSpecs, cancellationToken)).Data
```

<a id="sym-15586"></a>

## TrySizesAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3414 · method

```
TrySizesAsync(this IPerforceConnection connection, SizesOptions options, int maxLines, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3414–3452

```
3416 Объявляет — List<string> arguments = [];
3419 Если (options & SizesOptions.FileSizeAsExpectedInTheWorkspace) != 0
3421   Вызывает arguments.Add("-C")
3423 Если (options & SizesOptions.LimitToArchiveDepots) != 0
3425   Вызывает arguments.Add("-A")
3428 Если (options & SizesOptions.AllRevisions) != 0
3430   Вызывает arguments.Add("-a")
3432 Если (options & SizesOptions.CalculateSum) != 0
3434   Вызывает arguments.Add("-s")
3436 Если (options & SizesOptions.DisplayForShelvedFilesOnly) != 0
3438   Вызывает arguments.Add("-S")
3440 Если (options & SizesOptions.ExcludeLazyCopies) != 0
3442   Вызывает arguments.Add("-z")
3444 Если maxLines > 0
3446   Вызывает arguments.Add($"-m{maxLines}")
3449 Объявляет — PerforceResponseList<SizesRecord> records = await BatchedCommandAsync<SizesRecord>(connection, "sizes", arguments, fileSpecs.List, cancellationToken);
3450 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3451 Возвращает records
```

<a id="sym-15587"></a>

## GetStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3466 · method

```
GetStreamAsync(this IPerforceConnection connection, string streamName, bool includeView, CancellationToken cancellationToken = default)
```

AST · строки 3466–3469

```
3468 Возвращает (await TryGetStreamAsync(connection, streamName, includeView, cancellationToken)).Data
```

<a id="sym-15588"></a>

## TryGetStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3479 · method

```
TryGetStreamAsync(this IPerforceConnection connection, string streamName, bool includeView, CancellationToken cancellationToken = default)
```

AST · строки 3479–3489

```
3481 Объявляет — List<string> arguments = ["-o"];
3482 Если includeView
3484   Вызывает arguments.Add("-v")
3486 Вызывает arguments.Add(streamName)
3488 Возвращает SingleResponseCommandAsync<StreamRecord>(connection, "stream", arguments, null, cancellationToken)
```

<a id="sym-15589"></a>

## TryUpdateStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3498 · method

```
TryUpdateStreamAsync(this IPerforceConnection connection, StreamRecord record, CancellationToken cancellationToken = default)
```

AST · строки 3498–3502

```
3500 Объявляет — List<string> arguments = ["-i"];
3501 Возвращает SingleResponseCommandAsync(connection, "stream", arguments, connection.SerializeRecord(record), null, cancellationToken)
```

<a id="sym-15590"></a>

## SerializeRecord

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3510 · method

```
SerializeRecord(this IPerforceConnection connection, StreamRecord input)
```

AST · строки 3510–3551

```
3512 Объявляет — List<KeyValuePair<string, object>> nameToValue = [];
3514 Вложенное определение — void Add(string fieldName, string? value)
3522 Вызывает Add("Stream", input.Stream)
3523 Вызывает Add("Owner", input.Owner)
3524 Вызывает Add("Name", input.Name)
3525 Вызывает Add("Parent", input.Parent)
3526 Вызывает Add("Type", input.Type)
3527 Вызывает Add("Description", input.Description)
3528 Вызывает Add("ParentView", input.ParentView)
3530 Если input.Options != StreamOptions.None
3532   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Options", PerforceReflection.GetEnumText(typeof(StreamOptions), input.Options)))
3535 Если input.Paths.Count > 0
3537   Вызывает nameToValue.Add(new KeyValuePair<string, object>("Paths", input.Paths))
3540 Если input.View.Count > 0
3542   Вызывает nameToValue.Add(new KeyValuePair<string, object>("View", input.View))
3545 Если input.ChangeView.Count > 0
3547   Вызывает nameToValue.Add(new KeyValuePair<string, object>("ChangeView", input.ChangeView))
3550 Возвращает connection.CreateRecord(nameToValue).Serialize()
```

<a id="sym-15591"></a>

## GetStreamLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3566 · method

```
GetStreamLogAsync(this IPerforceConnection connection, StreamLogOptions options, int? changeNumber, int? maxChanges, string[] streams, CancellationToken cancellationToken = default)
```

AST · строки 3566–3569

```
3568 Возвращает (await TryGetStreamLogAsync(connection, options, changeNumber, maxChanges, streams, cancellationToken)).Data
```

<a id="sym-15592"></a>

## TryGetStreamLogAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3581 · method

```
TryGetStreamLogAsync(this IPerforceConnection connection, StreamLogOptions options, int? changeNumber, int? maxChanges, string[] streams, CancellationToken cancellationToken = default)
```

AST · строки 3581–3615

```
3583 Объявляет — List<string> arguments = [];
3585 Если (options & StreamLogOptions.IncludeHistory) != 0
3587   Вызывает arguments.Add("-i")
3589 Если (options & StreamLogOptions.DisplayStreamContent) != 0
3591   Вызывает arguments.Add("-h")
3593 Если (options & StreamLogOptions.IncludeTimes) != 0
3595   Вызывает arguments.Add("-t")
3597 Если (options & StreamLogOptions.LongOutput) != 0
3599   Вызывает arguments.Add("-l")
3601 Если (options & StreamLogOptions.TruncatedLongOutput) != 0
3603   Вызывает arguments.Add("-L")
3605 Если changeNumber != null
3607   Вызывает arguments.Add($"-c{changeNumber.Value}")
3609 Если maxChanges != null
3611   Вызывает arguments.Add($"-m{maxChanges.Value}")
3613 Вызывает arguments.AddRange(streams)
3614 Возвращает CommandAsync<StreamLogRecord>(connection, "streamlog", arguments, null, cancellationToken)
```

<a id="sym-15593"></a>

## GetStreamsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3627 · method

```
GetStreamsAsync(this IPerforceConnection connection, string? streamPath, CancellationToken cancellationToken = default)
```

AST · строки 3627–3630

```
3629 Возвращает (await TryGetStreamsAsync(connection, streamPath, cancellationToken)).Data
```

<a id="sym-15594"></a>

## TryGetStreamsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3639 · method

```
TryGetStreamsAsync(this IPerforceConnection connection, string? streamPath, CancellationToken cancellationToken = default)
```

AST · строки 3639–3642

```
3641 Возвращает TryGetStreamsAsync(connection, streamPath, -1, null, false, cancellationToken)
```

<a id="sym-15595"></a>

## GetStreamsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3654 · method

```
GetStreamsAsync(this IPerforceConnection connection, string? streamPath, int maxResults, string? filter, bool unloaded, CancellationToken cancellationToken = default)
```

AST · строки 3654–3657

```
3656 Возвращает (await TryGetStreamsAsync(connection, streamPath, maxResults, filter, unloaded, cancellationToken)).Data
```

<a id="sym-15596"></a>

## TryGetStreamsAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3669 · method

```
TryGetStreamsAsync(this IPerforceConnection connection, string? streamPath, int maxResults, string? filter, bool unloaded, CancellationToken cancellationToken = default)
```

AST · строки 3669–3695

```
3672 Объявляет — List<string> arguments = [];
3673 Если unloaded
3675   Вызывает arguments.Add("-U")
3677 Если filter != null
3679   Вызывает arguments.Add("-F")
3680   Вызывает arguments.Add(filter)
3682 Если maxResults > 0
3684   Вызывает arguments.Add($"-m{maxResults}")
3686 Если streamPath != null
3688   Вызывает arguments.Add(streamPath)
3692 Объявляет — PerforceResponseList<StreamsRecord> records = await CommandAsync<StreamsRecord>(connection, "streams", arguments, null, cancellationToken);
3693 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
3694 Возвращает records
```

<a id="sym-15597"></a>

## SubmitAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3709 · method

```
SubmitAsync(this IPerforceConnection connection, int changeNumber, SubmitOptions options, CancellationToken cancellationToken = default)
```

AST · строки 3709–3712

```
3711 Возвращает (await TrySubmitAsync(connection, changeNumber, options, cancellationToken)).Data
```

<a id="sym-15598"></a>

## TrySubmitAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3722 · method

```
TrySubmitAsync(this IPerforceConnection connection, int changeNumber, SubmitOptions options, CancellationToken cancellationToken = default)
```

AST · строки 3722–3749

```
3724 Объявляет — List<string> arguments = [];
3725 Если (options & SubmitOptions.ReopenAsEdit) != 0
3727   Вызывает arguments.Add("-r")
3729 Если (options & SubmitOptions.SubmitUnchanged) != 0
3731   Вызывает arguments.Add("-f")
3732   Вызывает arguments.Add("submitunchanged")
3734 Если (options & SubmitOptions.RevertUnchanged) != 0
3736   Вызывает arguments.Add("-f")
3737   Вызывает arguments.Add("revertunchanged")
3739 Если (options & SubmitOptions.LeaveUnchanged) != 0
3741   Вызывает arguments.Add("-f")
3742   Вызывает arguments.Add("leaveunchanged")
3745 Вызывает arguments.Add($"-c{changeNumber}")
3747 Объявляет — PerforceResponseList<SubmitRecord> responses = await CommandAsync<SubmitRecord>(connection, "submit", arguments, null, cancellationToken);
3748 Возвращает ParseSubmitResponses(responses, connection.Logger)
```

<a id="sym-15599"></a>

## SubmitShelvedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3758 · method

```
SubmitShelvedAsync(this IPerforceConnection connection, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 3758–3761

```
3760 Возвращает (await TrySubmitShelvedAsync(connection, changeNumber, cancellationToken)).Data
```

<a id="sym-15600"></a>

## TrySubmitShelvedAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3770 · method

```
TrySubmitShelvedAsync(this IPerforceConnection connection, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 3770–3776

```
3772 Объявляет — List<string> arguments = [$"-e{changeNumber}"];
3774 Объявляет — PerforceResponseList<SubmitRecord> responses = await CommandAsync<SubmitRecord>(connection, "submit", arguments, null, cancellationToken);
3775 Возвращает ParseSubmitResponses(responses, connection.Logger)
```

<a id="sym-15601"></a>

## ParseSubmitResponses

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3778 · method

```
ParseSubmitResponses(PerforceResponseList<SubmitRecord> responses, ILogger logger)
```

AST · строки 3778–3814

```
3780 Объявляет — SubmitRecord? success = null;
3781 Объявляет — PerforceResponse<SubmitRecord>? error = null;
3782 Перебор — foreach (PerforceResponse<SubmitRecord> response in responses)
3784   Если response.Error != null
3786     Обновляет error операцией ??= с response
3788   Иначе
3788     Если response.Info != null
3790       Вызывает logger.LogInformation("Submit: {Info}", response.Info.Data)
3792     Иначе
3792       Если success == null
3794         Записывает в success значение response.Data
3797       Иначе
3798         Вызывает success.Merge(response.Data)
3802 Если error != null
3804   Возвращает error
3806 Иначе
3806   Если success != null
3808     Возвращает new PerforceResponse<SubmitRecord>(success)
3811   Иначе
3812     Возвращает responses[0]
```

<a id="sym-15602"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3827 · method

```
SyncAsync(this IPerforceConnection connection, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3827–3830

```
3829 Возвращает TrySyncAsync(connection, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15603"></a>

## TrySyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3839 · method

```
TrySyncAsync(this IPerforceConnection connection, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3839–3842

```
3841 Возвращает TrySyncAsync(connection, SyncOptions.None, -1, fileSpecs, cancellationToken)
```

<a id="sym-15604"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3852 · method

```
SyncAsync(this IPerforceConnection connection, SyncOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3852–3855

```
3854 Возвращает TrySyncAsync(connection, options, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15605"></a>

## TrySyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3865 · method

```
TrySyncAsync(this IPerforceConnection connection, SyncOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3865–3868

```
3867 Возвращает TrySyncAsync(connection, options, -1, fileSpecs, cancellationToken)
```

<a id="sym-15606"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3879 · method

```
SyncAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3879–3882

```
3881 Возвращает TrySyncAsync(connection, options, maxFiles, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15607"></a>

## TrySyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3893 · method

```
TrySyncAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3893–3896

```
3895 Возвращает TrySyncAsync(connection, options, maxFiles, -1, -1, -1, -1, -1, fileSpecs, cancellationToken)
```

<a id="sym-15608"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3912 · method

```
SyncAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, int numThreads, int batch, int batchSize, int min, int minSize, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3912–3915

```
3914 Возвращает TrySyncAsync(connection, options, maxFiles, numThreads, batch, batchSize, min, minSize, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15609"></a>

## TrySyncAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3931 · method

```
TrySyncAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, int numThreads, int batch, int batchSize, int min, int minSize, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3931–3937

```
3934 Объявляет — IAsyncEnumerable<PerforceResponse<SyncRecord>> records = SyncInternalAsync<SyncRecord>(connection, options, maxFiles, numThreads, batch, batchSize, min, minSize, fileSpecs, false, cancellationToken);
3935 Записывает в records значение records.Where(x => x.Error == null || x.Error.Generic != PerforceGenericCode.Empty)
3936 Возвращает records
```

<a id="sym-15610"></a>

## SyncQuietAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3948 · method

```
SyncQuietAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3948–3953

```
3950 Объявляет — PerforceResponseList<SyncSummaryRecord> records = await TrySyncQuietAsync(connection, options, maxFiles, fileSpecs, cancellationToken);
3951 Вызывает records.RemoveAll(x => (x.Error != null && x.Error.Generic == PerforceGenericCode.Empty) || x.Info != null)
3952 Возвращает records.Data
```

<a id="sym-15611"></a>

## TrySyncQuietAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3964 · method

```
TrySyncQuietAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3964–3967

```
3966 Возвращает TrySyncQuietAsync(connection, options, maxFiles, -1, -1, -1, -1, -1, fileSpecs, cancellationToken)
```

<a id="sym-15612"></a>

## SyncQuietAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 3983 · method

```
SyncQuietAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, int numThreads, int batch, int batchSize, int min, int minSize, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 3983–3986

```
3985 Возвращает (await TrySyncQuietAsync(connection, options, maxFiles, numThreads, batch, batchSize, min, minSize, fileSpecs, cancellationToken)).Data
```

<a id="sym-15613"></a>

## TrySyncQuietAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4002 · method

```
TrySyncQuietAsync(this IPerforceConnection connection, SyncOptions options, int maxFiles, int numThreads, int batch, int batchSize, int min, int minSize, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 4002–4005

```
4004 Возвращает [.. await SyncInternalAsync<SyncSummaryRecord>(connection, options, maxFiles, numThreads, batch, batchSize, min, minSize, fileSpecs, true, cancellationToken).ToListAsync(cancellationToken)]
```

<a id="sym-15614"></a>

## UnshelveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4108 · method

```
UnshelveAsync(this IPerforceConnection connection, int changeNumber, int intoChangeNumber, string? usingBranchSpec, string? usingStream, string? forceParentStream, UnshelveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 4108–4111

```
4110 Возвращает (await TryUnshelveAsync(connection, changeNumber, intoChangeNumber, usingBranchSpec, usingStream, forceParentStream, options, fileSpecs, cancellationToken)).Data
```

<a id="sym-15615"></a>

## TryUnshelveAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4126 · method

```
TryUnshelveAsync(this IPerforceConnection connection, int changeNumber, int intoChangeNumber, string? usingBranchSpec, string? usingStream, string? forceParentStream, UnshelveOptions options, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 4126–4158

```
4128 Объявляет — List<string> arguments = [$"-s{changeNumber}"];
4129 Если (options & UnshelveOptions.ForceOverwrite) != 0
4131   Вызывает arguments.Add("-f")
4133 Если (options & UnshelveOptions.PreviewOnly) != 0
4135   Вызывает arguments.Add("-n")
4137 Если intoChangeNumber != -1
4139   Вызывает arguments.Add($"-c{intoChangeNumber}")
4141 Если usingBranchSpec != null
4143   Вызывает arguments.Add($"-b{usingBranchSpec}")
4145 Если usingStream != null
4147   Вызывает arguments.Add($"-S{usingStream}")
4149 Если forceParentStream != null
4151   Вызывает arguments.Add($"-P{forceParentStream}")
4153 Вызывает arguments.AddRange(fileSpecs.List)
4155 Объявляет — PerforceResponseList<UnshelveRecord> records = await CommandAsync<UnshelveRecord>(connection, "unshelve", arguments, null, cancellationToken);
4156 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
4157 Возвращает records
```

<a id="sym-15616"></a>

## GetUserAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4171 · method

```
GetUserAsync(this IPerforceConnection connection, string userName, CancellationToken cancellationToken = default)
```

AST · строки 4171–4174

```
4173 Возвращает (await TryGetUserAsync(connection, userName, cancellationToken))[0].Data
```

<a id="sym-15617"></a>

## TryGetUserAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4183 · method

```
TryGetUserAsync(this IPerforceConnection connection, string userName, CancellationToken cancellationToken = default)
```

AST · строки 4183–4187

```
4185 Объявляет — List<string> arguments = ["-o", userName];
4186 Возвращает CommandAsync<UserRecord>(connection, "user", arguments, null, cancellationToken)
```

<a id="sym-15618"></a>

## GetUsersAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4201 · method

```
GetUsersAsync(this IPerforceConnection connection, UsersOptions options, int maxResults, CancellationToken cancellationToken = default)
```

AST · строки 4201–4204

```
4203 Возвращает (await TryGetUsersAsync(connection, options, maxResults, cancellationToken)).Data
```

<a id="sym-15619"></a>

## TryGetUsersAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4214 · method

```
TryGetUsersAsync(this IPerforceConnection connection, UsersOptions options, int maxResults, CancellationToken cancellationToken = default)
```

AST · строки 4214–4241

```
4216 Объявляет — List<string> arguments = [];
4217 Если (options & UsersOptions.IncludeServiceUsers) != 0
4219   Вызывает arguments.Add("-a")
4221 Если (options & UsersOptions.OnlyMasterServer) != 0
4223   Вызывает arguments.Add("-c")
4225 Если (options & UsersOptions.IncludeLoginInfo) != 0
4227   Вызывает arguments.Add("-l")
4229 Если (options & UsersOptions.OnlyReplicaServer) != 0
4231   Вызывает arguments.Add("-r")
4233 Если maxResults > 0
4235   Вызывает arguments.Add($"-m{maxResults}")
4238 Объявляет — PerforceResponseList<UsersRecord> records = await CommandAsync<UsersRecord>(connection, "users", arguments, null, cancellationToken);
4239 Вызывает records.RemoveAll(x => x.Error != null && x.Error.Generic == PerforceGenericCode.Empty)
4240 Возвращает records
```

<a id="sym-15620"></a>

## WhereAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4254 · method

```
WhereAsync(this IPerforceConnection connection, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 4254–4257

```
4256 Возвращает TryWhereAsync(connection, fileSpecs, cancellationToken).Select(x => x.Data)
```

<a id="sym-15621"></a>

## TryWhereAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4266 · method

```
TryWhereAsync(this IPerforceConnection connection, FileSpecList fileSpecs, CancellationToken cancellationToken = default)
```

AST · строки 4266–4270

```
4268 Объявляет — IAsyncEnumerable<PerforceResponse<WhereRecord>> records = StreamCommandAsync<WhereRecord>(connection, "where", [], fileSpecs.List, null, cancellationToken);
4269 Возвращает records.Where(x => x.Error == null || x.Error.Generic != PerforceGenericCode.Empty)
```

<a id="sym-15622"></a>

## UndoChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4284 · method

```
UndoChangeAsync(this IPerforceConnection connection, int changeNumberToUndo, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 4284–4287

```
4286 Вызывает (await TryUndoChangeAsync(connection, changeNumberToUndo, changeNumber, cancellationToken))[0].EnsureSuccess()
```

<a id="sym-15623"></a>

## TryUndoChangeAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4297 · method

```
TryUndoChangeAsync(this IPerforceConnection connection, int changeNumberToUndo, int changeNumber, CancellationToken cancellationToken = default)
```

AST · строки 4297–4302

```
4299 Объявляет — List<string> arguments = [$"-c{changeNumber}", $"//...@{changeNumberToUndo}"];
4301 Возвращает await CommandAsync<UndoRecord>(connection, "undo", arguments, null, cancellationToken)
```

<a id="sym-15624"></a>

## AnnotateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4316 · method

```
AnnotateAsync(this IPerforceConnection connection, string fileSpec, AnnotateOptions options, CancellationToken cancellationToken = default)
```

AST · строки 4316–4319

```
4318 Возвращает (await TryAnnotateAsync(connection, fileSpec, options, cancellationToken)).Data
```

<a id="sym-15625"></a>

## TryAnnotateAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4329 · method

```
TryAnnotateAsync(this IPerforceConnection connection, string fileSpec, AnnotateOptions options, CancellationToken cancellationToken = default)
```

AST · строки 4329–4351

```
4331 Объявляет — List<string> arguments = [];
4332 Если (options & AnnotateOptions.IncludeDeletedFilesAndLines) != 0
4334   Вызывает arguments.Add("-a")
4336 Если (options & AnnotateOptions.IgnoreWhiteSpaceChanges) != 0
4338   Вызывает arguments.Add("-db")
4340 Если (options & AnnotateOptions.OutputUserAndDate) != 0
4342   Вызывает arguments.Add("-u")
4344 Если (options & AnnotateOptions.FollowIntegrations) != 0
4346   Вызывает arguments.Add("-I")
4348 Вызывает arguments.Add(fileSpec)
4350 Возвращает CommandAsync<AnnotateRecord>(connection, "annotate", arguments, null, cancellationToken)
```

<a id="sym-15626"></a>

## GetCurrentStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4363 · method

```
GetCurrentStreamAsync(this IPerforceConnection connection, CancellationToken cancellationToken = default)
```

AST · строки 4363–4366

```
4365 Возвращает await TryGetCurrentStreamAsync(connection, cancellationToken)
```

<a id="sym-15627"></a>

## TryGetCurrentStreamAsync

Source/Programs/Shared/EpicGames.Perforce/PerforceConnection.cs, строка 4374 · method

```
TryGetCurrentStreamAsync(this IPerforceConnection connection, CancellationToken cancellationToken = default)
```

AST · строки 4374–4385

```
4376 Объявляет — PerforceResponse<ClientRecord> response = await connection.TryGetClientAsync(null, cancellationToken);
4377 Если response.Succeeded
4379   Возвращает response.Data.Stream
4382 Иначе
4383   Возвращает null
```

<a id="sym-15628"></a>

## GetValue

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 25 · method

```
GetValue(string name)
```

Комментарий исходника

```
<summary>
Get the value of a particular variable
</summary>
<param name="name">Name of the variable to retrieve</param>
<returns>The variable value, or null if it's not set</returns>
```

<a id="sym-15629"></a>

## GlobalPerforceEnvironment

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 41 · method

```
GlobalPerforceEnvironment()
```

Границы Ctags · строки 41–54

```
43 Перебор — foreach (DictionaryEntry entry in Environment.GetEnvironmentVariables().OfType<DictionaryEntry>())
45   Записывает в (string? key, string? value) значение ((string?)entry.Key, (string?)entry.Value)
46   Если !String.IsNullOrEmpty(key) && !String.IsNullOrEmpty(value)
48     Если key.StartsWith("P4", StringComparison.OrdinalIgnoreCase)
50       Записывает в Variables[key] значение value
```

<a id="sym-15630"></a>

## GetValue

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 57 · method

```
GetValue(string name)
```

AST · строки 57–61

```
59 Вызывает Variables.TryGetValue(name, out string? value)
60 Возвращает String.IsNullOrEmpty(value) ? null : value
```

<a id="sym-15631"></a>

## WindowsGlobalPerforceEnvironment

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 69 · method

```
WindowsGlobalPerforceEnvironment()
```

Границы Ctags · строки 69–88

```
71 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
73   Область использования — using (RegistryKey? key = Registry.CurrentUser.OpenSubKey("SOFTWARE\\perforce\\environment", false))
75     Если key != null
77       Перебор — foreach (string valueName in key.GetValueNames())
79         Объявляет — string? value = key.GetValue(valueName) as string;
80         Если !String.IsNullOrEmpty(value) && !Variables.ContainsKey(valueName)
82           Записывает в Variables[valueName] значение value
```

<a id="sym-15632"></a>

## PerforceEnvironmentFile

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 114 · method

```
PerforceEnvironmentFile(IPerforceEnvironment parent, FileReference location)
```

Границы Ctags · строки 114–131

```
116 Записывает в Parent значение parent
117 Записывает в Location значение location
119 Объявляет — string[] lines = FileReference.ReadAllLines(location);
120 Перебор — foreach (string line in lines)
122   Объявляет — string trimLine = line.Trim();
123   Объявляет — int equalsIdx = trimLine.IndexOf('=', StringComparison.Ordinal);
124   Если equalsIdx != -1
126     Объявляет — string name = trimLine.Substring(0, equalsIdx).TrimEnd();
127     Объявляет — string value = trimLine.Substring(equalsIdx + 1).TrimStart();
128     Записывает в _variables[name] значение value
```

<a id="sym-15633"></a>

## GetValue

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 134 · method

```
GetValue(string name)
```

AST · строки 134–144

```
136 Если _variables.TryGetValue(name, out string? value)
138   Возвращает value
141 Иначе
142   Возвращает Parent.GetValue(name)
```

<a id="sym-15634"></a>

## CreateDefaultEnvironment

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 159 · method

```
CreateDefaultEnvironment()
```

AST · строки 159–191

```
161 Объявляет — IPerforceEnvironment environment;
162 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
164   Записывает в environment значение new WindowsGlobalPerforceEnvironment()
167 Иначе
168   Записывает в environment значение new GlobalPerforceEnvironment()
171 Объявляет — string? enviroValue = environment.GetValue("P4ENVIRO");
172 Если enviroValue == null && !RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
174   Объявляет — string? homeDir = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
175   Если homeDir != null
177     Записывает в enviroValue значение Path.Combine(homeDir, ".p4enviro")
181 Если enviroValue != null
183   Объявляет — FileReference location = new(enviroValue);
184   Если FileReference.Exists(location)
186     Записывает в environment значение new PerforceEnvironmentFile(environment, location)
190 Возвращает environment
```

<a id="sym-15635"></a>

## FromDirectory

Source/Programs/Shared/EpicGames.Perforce/PerforceEnvironment.cs, строка 198 · method

```
FromDirectory(DirectoryReference directory)
```

AST · строки 198–225

```
200 Объявляет — IPerforceEnvironment? environment;
201 Если !s_directoryToEnvironment.TryGetValue(directory, out environment)
203   Объявляет — DirectoryReference? parentDirectory = directory.ParentDirectory;
204   Если parentDirectory == null
206     Записывает в environment значение Default
209   Иначе
210     Записывает в environment значение FromDirectory(parentDirectory)
212     Объявляет — string? configFileName = environment.GetValue("P4CONFIG");
213     Если configFileName != null
215       Объявляет — FileReference location = FileReference.Combine(directory, configFileName);
216       Если FileReference.Exists(location)
218         Записывает в environment значение new PerforceEnvironmentFile(environment, location)
222   Записывает в s_directoryToEnvironment[directory] значение environment
224 Возвращает environment
```

<a id="sym-15636"></a>

## PerforceError

Source/Programs/Shared/EpicGames.Perforce/PerforceError.cs, строка 71 · method

```
PerforceError()
```

Границы Ctags · строки 71–74

```
73 Записывает в Data значение null!
```

<a id="sym-15637"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceError.cs, строка 80 · method

```
ToString()
```

AST · строки 80–83

```
82 Возвращает String.Format("{0}: {1} (Generic={2})", Severity, Data.TrimEnd(), Generic)
```

<a id="sym-15638"></a>

## PerforceException

Source/Programs/Shared/EpicGames.Perforce/PerforceException.cs, строка 21 · method

```
PerforceException(string message)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-15639"></a>

## PerforceException

Source/Programs/Shared/EpicGames.Perforce/PerforceException.cs, строка 31 · method

```
PerforceException(string format, params object[] args)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-15640"></a>

## PerforceException

Source/Programs/Shared/EpicGames.Perforce/PerforceException.cs, строка 40 · method

```
PerforceException(PerforceError error)
```

Границы Ctags · строки 40–44

```
43 Записывает в Error значение error
```

<a id="sym-15641"></a>

## PerforceException

Source/Programs/Shared/EpicGames.Perforce/PerforceException.cs, строка 49 · method

```
PerforceException(string message, PerforceException innerException)
```

Границы Ctags · строки 49–53

```
52 Записывает в Error значение innerException.Error
```

<a id="sym-15642"></a>

## PerforceInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceInfo.cs, строка 19 · method

```
PerforceInfo()
```

Границы Ctags · строки 19–22

```
21 Записывает в Data значение null!
```

<a id="sym-15643"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceInfo.cs, строка 28 · method

```
ToString()
```

AST · строки 28–31

```
30 Возвращает Data
```

<a id="sym-15644"></a>

## ClientView

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 24 · method

```
ClientView(DirectoryReference baseDir, PerforceViewMap viewMap, int change)
```

Границы Ctags · строки 24–29

```
26 Записывает в BaseDir значение baseDir
27 Записывает в ViewMap значение viewMap
28 Записывает в Change значение change
```

<a id="sym-15645"></a>

## PerforceMetadataLogger

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 44 · method

```
PerforceMetadataLogger(ILogger inner)
```

Границы Ctags · строки 44–47

```
46 Записывает в _inner значение inner
```

<a id="sym-15646"></a>

## AddClientView

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 55 · method

```
AddClientView(DirectoryReference baseDir, string depotPath, int change)
```

AST · строки 55–60

```
57 Объявляет — PerforceViewMap viewMap = new();
58 Вызывает viewMap.Entries.Add(new PerforceViewMapEntry(true, depotPath, "..."))
59 Вызывает AddClientView(baseDir, viewMap, change)
```

<a id="sym-15647"></a>

## AddClientView

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 65 · method

```
AddClientView(DirectoryReference baseDir, PerforceViewMap viewMap, int change)
```

AST · строки 65–68

```
67 Вызывает _clients.Add(new ClientView(baseDir, viewMap.Invert(), change))
```

<a id="sym-15648"></a>

## Log

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 71 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 71–83

```
73 Объявляет — JsonLogEvent logEvent = JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter);
74 Защищённый блок — try
76   Записывает в logEvent значение new JsonLogEvent(logLevel, eventId, logEvent.LineIndex, logEvent.LineCount, Annotate(logEvent.Data))
78   Обработчик исключения — catch (Exception ex)
80     Вызывает _inner.LogWarning(KnownLogEvents.Systemic_LogEventMatcher, ex, "Unable to annotate source files with Perforce metadata: {Message}", ex.Message)
82 Вызывает _inner.Log(logLevel, eventId, logEvent, null, JsonLogEvent.Format)
```

<a id="sym-15649"></a>

## ReadFirstLogProperty

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 91 · method

```
ReadFirstLogProperty(ref Utf8JsonReader reader)
```

AST · строки 91–121

```
94 Если !reader.Read() || reader.TokenType != JsonTokenType.StartObject
96   Возвращает false
100 Цикл — for (; ; )
102   Если !reader.Read() || reader.TokenType != JsonTokenType.PropertyName
104     Возвращает false
106   Если reader.ValueTextEquals(LogEventPropertyName.Properties)
108     Выходит из ближайшего цикла или switch — break;
110   Вызывает reader.Skip()
114 Если !reader.Read() || reader.TokenType != JsonTokenType.StartObject
116   Возвращает false
120 Возвращает ReadNextLogProperty(ref reader)
```

<a id="sym-15650"></a>

## ReadNextLogProperty

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 123 · method

```
ReadNextLogProperty(ref Utf8JsonReader reader)
```

AST · строки 123–148

```
125 Цикл — for (; ; )
128   Если !reader.Read() || reader.TokenType != JsonTokenType.PropertyName
130     Возвращает false
134   Если !reader.Read()
136     Возвращает false
140   Если reader.TokenType == JsonTokenType.StartObject
142     Возвращает true
146   Вызывает reader.Skip()
```

<a id="sym-15651"></a>

## Annotate

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 155 · method

```
Annotate(ReadOnlyMemory<byte> data)
```

AST · строки 155–214

```
157 Объявляет — ReadOnlyMemory<byte> output = data;
158 Объявляет — int shift = 0;
160 Объявляет — Utf8JsonReader reader = new(data.Span);
161 Цикл — for (bool valid = ReadFirstLogProperty(ref reader); valid; valid = ReadNextLogProperty(ref reader))
163   Объявляет — ReadOnlySpan<byte> type = [];
164   Объявляет — ReadOnlySpan<byte> text = [];
165   Объявляет — string? file = null;
168   Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
170     Если type.Length == 0 && reader.ValueTextEquals(LogEventPropertyName.Type)
172       Если reader.Read() && reader.TokenType == JsonTokenType.String
174         Записывает в type значение reader.GetUtf8String()
175         Переходит к следующей итерации — continue;
178     Если text.Length == 0 && reader.ValueTextEquals(LogEventPropertyName.Text)
180       Если reader.Read() && reader.TokenType == JsonTokenType.String
182         Записывает в text значение reader.GetUtf8String()
183         Переходит к следующей итерации — continue;
186     Если file == null && reader.ValueTextEquals(s_file)
188       Если reader.Read() && reader.TokenType == JsonTokenType.String
190         Записывает в file значение reader.GetString()
191         Переходит к следующей итерации — continue;
194     Вызывает reader.Skip()
198   Объявляет — byte[]? annotationBytes = GetAnnotations(type, text, file);
199   Если annotationBytes != null
201     Объявляет — int position = (int)reader.TokenStartIndex + shift;
203     Объявляет — byte[] newOutput = new byte[output.Length + annotationBytes.Length];
204     Вызывает output.Span.Slice(0, position).CopyTo(newOutput)
205     Вызывает annotationBytes.CopyTo(newOutput.AsSpan(position))
206     Вызывает output.Span.Slice(position).CopyTo(newOutput.AsSpan(position + annotationBytes.Length))
208     Записывает в output значение newOutput
209     Обновляет shift операцией += с annotationBytes.Length
213 Возвращает output
```

<a id="sym-15652"></a>

## GetAnnotations

Source/Programs/Shared/EpicGames.Perforce/PerforceMetadataLogger.cs, строка 216 · method

```
GetAnnotations(ReadOnlySpan<byte> type, ReadOnlySpan<byte> text, string? file)
```

AST · строки 216–247

```
218 Если type.SequenceEqual(s_sourceFileType) || type.SequenceEqual(s_assetType)
220   Объявляет — StringBuilder annotations = new();
222   Обновляет file операцией ??= с Encoding.UTF8.GetString(text)
224   Записывает в file значение file.Replace(@"\\", Path.DirectorySeparatorChar.ToString(), StringComparison.Ordinal)
225   Записывает в file значение file.Replace('\\', Path.DirectorySeparatorChar)
227   Перебор — foreach (ClientView client in _clients)
229     Объявляет — FileReference location = FileReference.Combine(client.BaseDir, file);
230     Если location.IsUnderDirectory(client.BaseDir)
232       Объявляет — string relativePath = location.MakeRelativeTo(client.BaseDir).Replace('\\', '/');
233       Вызывает annotations.Append($",\"relativePath\":\"{JsonEncodedText.Encode(relativePath)}\"")
235       Если client.ViewMap.TryMapFile(relativePath, StringComparison.OrdinalIgnoreCase, out string depotFile)
237         Записывает в depotFile значение $"{depotFile}@{client.Change}"
238         Вызывает annotations.Append($",\"depotPath\":\"{JsonEncodedText.Encode(depotFile)}\"")
239         Выходит из ближайшего цикла или switch — break;
244   Возвращает Encoding.UTF8.GetBytes(annotations.ToString())
246 Возвращает null
```

<a id="sym-15653"></a>

## PerforceValue

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 45 · method

```
PerforceValue(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 45–48

```
47 Записывает в Data значение data
```

<a id="sym-15654"></a>

## PerforceValue

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 54 · method

```
PerforceValue(string text)
```

Границы Ctags · строки 54–64

```
56 Объявляет — int length = Encoding.UTF8.GetByteCount(text);
58 Объявляет — byte[] buffer = new byte[1 + 4 + length];
59 Записывает в buffer[0] значение (byte)'s'
60 Вызывает BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(1, 4), length)
61 Вызывает Encoding.UTF8.GetBytes(text, buffer.AsSpan(5))
63 Записывает в Data значение buffer
```

<a id="sym-15655"></a>

## AsBool

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 95 · method

```
AsBool()
```

AST · строки 95–99

```
97 Объявляет — Utf8String @string = GetString();
98 Возвращает @string.Length == 0 || @string == StringConstants.True
```

<a id="sym-15656"></a>

## AsInteger

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 105 · method

```
AsInteger()
```

AST · строки 105–142

```
107 Если Type == PerforceValueType.Integer
109   Возвращает GetInteger()
111 Иначе
111   Если Type == PerforceValueType.String
113     Объявляет — Utf8String @string = GetString();
115     Объявляет — int value;
116     Объявляет — int bytesConsumed;
117     Если Utf8Parser.TryParse(@string.Span, out value, out bytesConsumed) && bytesConsumed == @string.Length
119       Возвращает value
121     Иначе
121       Если @string == StringConstants.New || @string == StringConstants.None
123         Возвращает -1
125       Иначе
125         Если @string.Length > 0 && @string[0] == '#' && Utf8Parser.TryParse(@string.Span.Slice(1), out value, out bytesConsumed) && bytesConsumed + 1 == @string.Length
127           Возвращает value
129         Иначе
129           Если @string == StringConstants.Default
131             Возвращает PerforceReflection.DefaultChange
134           Иначе
135             Выбрасывает исключение — throw new PerforceException($"Unable to parse {@string} as an integer");
139   Иначе
140     Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-15657"></a>

## AsLong

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 148 · method

```
AsLong()
```

AST · строки 148–160

```
150 Объявляет — Utf8String @string = AsString();
152 Объявляет — long value;
153 Объявляет — int bytesConsumed;
154 Если !Utf8Parser.TryParse(AsString().Span, out value, out bytesConsumed) || bytesConsumed != @string.Length
156   Выбрасывает исключение — throw new PerforceException($"Unable to parse {ToString()} as a long value");
159 Возвращает value
```

<a id="sym-15658"></a>

## AsDateTimeOffset

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 166 · method

```
AsDateTimeOffset()
```

AST · строки 166–170

```
168 Объявляет — string text = ToString();
169 Возвращает DateTimeOffset.Parse(Regex.Replace(text, "[a-zA-Z ]*$", ""))
```

<a id="sym-15659"></a>

## AsString

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 176 · method

```
AsString()
```

AST · строки 176–187

```
178 Выбор ветви — switch (Type)
179   Операция — { case PerforceValueType.String: return GetString(); case PerforceValueType.Integer: return new Utf8String(GetInteger().ToString()); default: throw new NotImplementedException(); }
```

<a id="sym-15660"></a>

## GetInteger

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 193 · method

```
GetInteger()
```

AST · строки 193–200

```
195 Если Type != PerforceValueType.Integer
197   Выбрасывает исключение — throw new InvalidOperationException("Value is not an integer");
199 Возвращает BinaryPrimitives.ReadInt32LittleEndian(Data.Span.Slice(1))
```

<a id="sym-15661"></a>

## GetString

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 206 · method

```
GetString()
```

AST · строки 206–217

```
208 Если IsEmpty
210   Возвращает Utf8String.Empty
212 Если Type != PerforceValueType.String
214   Выбрасывает исключение — throw new InvalidOperationException("Value is not a string");
216 Возвращает new Utf8String(Data.Slice(5))
```

<a id="sym-15662"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 223 · method

```
ToString()
```

AST · строки 223–226

```
225 Возвращает AsString().ToString()
```

<a id="sym-15663"></a>

## FromFields

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 245 · method

```
FromFields(IEnumerable<KeyValuePair<string, object>> fields, bool numberedListElements)
```

AST · строки 245–271

```
247 Объявляет — PerforceRecord record = new();
248 Перебор — foreach ((string name, object value) in fields)
250   Если value is string str
252     Вызывает record.Rows.Add(new KeyValuePair<Utf8String, PerforceValue>(new Utf8String(name), new PerforceValue(str)))
254   Иначе
254     Если value is List<string> list
256       Если numberedListElements
258         Вызывает record.Rows.AddRange(Enumerable.Range(0, list.Count).Select(x => new KeyValuePair<Utf8String, PerforceValue>(new Utf8String($"{name}{x}"), new PerforceValue(list[x]))))
261       Иначе
262         Вызывает record.Rows.AddRange(list.Select(x => new KeyValuePair<Utf8String, PerforceValue>(new Utf8String(name), new PerforceValue(x))))
266     Иначе
267       Выбрасывает исключение — throw new PerforceException("Unsupported formatting type for {0}", name);
270 Возвращает record
```

<a id="sym-15664"></a>

## CopyInto

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 278 · method

```
CopyInto(Utf8String[] keys, PerforceValue[] values)
```

AST · строки 278–315

```
281 Цикл — for (int valueIdx = 0; valueIdx < values.Length; valueIdx++)
283   Записывает в values[valueIdx] значение new PerforceValue()
287 Объявляет — int rowIdx = 0;
288 Цикл с условием — while (rowIdx < Rows.Count)
290   Объявляет — int initialRowIdx = rowIdx;
293   Объявляет — Utf8String rowKey = Rows[rowIdx].Key;
294   Цикл — for (int keyIdx = 0; keyIdx < keys.Length; keyIdx++)
296     Объявляет — Utf8String key = keys[keyIdx];
297     Если rowKey == key
300       Записывает в values[keyIdx] значение Rows[rowIdx].Value
301       Если ++rowIdx == Rows.Count
303         Выходит из ближайшего цикла или switch — break;
305       Записывает в rowKey значение Rows[rowIdx].Key
310   Если rowIdx == initialRowIdx
312     Операция — rowIdx++
```

<a id="sym-15665"></a>

## Serialize

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 321 · method

```
Serialize()
```

AST · строки 321–337

```
323 Объявляет — MemoryStream stream = new();
324 Область использования — using (BinaryWriter writer = new(stream))
326   Вызывает writer.Write((byte)'{')
327   Перебор — foreach ((Utf8String name, PerforceValue value) in Rows)
329     Вызывает writer.Write('s')
330     Вызывает writer.Write((int)name.Length)
331     Вызывает writer.Write(name.Span)
332     Вызывает writer.Write(value.Data.Span)
334   Вызывает writer.Write((byte)'0')
336 Возвращает stream.ToArray()
```

<a id="sym-15666"></a>

## Serialize

Source/Programs/Shared/EpicGames.Perforce/PerforceRecord.cs, строка 344 · method

```
Serialize(List<KeyValuePair<string, object>> keyValuePairs)
```

AST · строки 344–372

```
346 Объявляет — MemoryStream stream = new();
347 Область использования — using (BinaryWriter writer = new(stream))
349   Вызывает writer.Write((byte)'{')
350   Перебор — foreach (KeyValuePair<string, object> keyValuePair in keyValuePairs)
352     Вызывает writer.Write('s')
353     Объявляет — byte[] keyBytes = Encoding.UTF8.GetBytes(keyValuePair.Key);
354     Вызывает writer.Write((int)keyBytes.Length)
355     Вызывает writer.Write(keyBytes)
357     Если keyValuePair.Value is string str
359       Вызывает writer.Write('s')
360       Объявляет — byte[] valueBytes = Encoding.UTF8.GetBytes(str);
361       Вызывает writer.Write((int)valueBytes.Length)
362       Вызывает writer.Write(valueBytes)
365     Иначе
366       Выбрасывает исключение — throw new PerforceException("Unsupported formatting type for {0}", keyValuePair.Key);
369   Вызывает writer.Write((byte)'0')
371 Возвращает stream.ToArray()
```

<a id="sym-15667"></a>

## CreateRecordDelegate

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 33 · method

```
CreateRecordDelegate()
```

Явное объявление · строки 33–33

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-15668"></a>

## NestedRecordInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 38 · method

```
NestedRecordInfo(PropertyInfo PropertyInfo, CreateRecordDelegate CreateInstance)
```

Комментарий исходника

```
<summary>
Information about a nested record
</summary>
```

<a id="sym-15669"></a>

## TaggedPropertyNameAndRank

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 43 · method

```
TaggedPropertyNameAndRank(Utf8String Tag, int Rank)
```

Комментарий исходника

```
<summary>
Name and rank of a tagged property within a record
</summary>
```

<a id="sym-15670"></a>

## TaggedPropertyInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 98 · method

```
TaggedPropertyInfo(Utf8String name, bool optional, NestedRecordInfo[] parentRecords, PropertyInfo propertyInfo, ulong requiredTagBitMask)
```

Границы Ctags · строки 98–108

```
100 Записывает в Tag значение name
101 Записывает в Optional значение optional
102 Записывает в ParentRecords значение parentRecords
103 Записывает в PropertyInfo значение propertyInfo
104 Записывает в RequiredTagBitMask значение requiredTagBitMask
105 Записывает в Write значение (obj, writer) => throw new PerforceException($"Field {name} does not have a serializer.")
106 Записывает в ReadFromInteger значение (obj, value) => throw new PerforceException($"Field {name} was not expecting an integer value.")
107 Записывает в ReadFromString значение (obj, str) => throw new PerforceException($"Field {name} was not expecting a string value.")
```

<a id="sym-15671"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 111 · method

```
ToString()
```

AST · строки 111–123

```
113 Объявляет — StringBuilder fullName = new(Tag.ToString());
114 Если ParentRecords.Length > 0
116   Вызывает fullName.Append('0')
117   Цикл — for (int idx = 1; idx < ParentRecords.Length; idx++)
119     Вызывает fullName.Append(",0")
122 Возвращает fullName.ToString()
```

<a id="sym-15672"></a>

## CachedRecordInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 161 · method

```
CachedRecordInfo(Type type, CreateRecordDelegate createInstance)
```

Границы Ctags · строки 161–165

```
163 Записывает в Type значение type
164 Записывает в CreateInstance значение createInstance
```

<a id="sym-15673"></a>

## CachedEnumInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 202 · method

```
CachedEnumInfo(Type enumType)
```

Границы Ctags · строки 202–225

```
204 Записывает в _enumType значение enumType
206 Записывает в _bHasFlagsAttribute значение enumType.GetCustomAttribute<FlagsAttribute>() != null
208 Объявляет — FieldInfo[] fields = enumType.GetFields(BindingFlags.Public | BindingFlags.Static);
209 Перебор — foreach (FieldInfo field in fields)
211   Объявляет — PerforceEnumAttribute? attribute = field.GetCustomAttribute<PerforceEnumAttribute>();
212   Если attribute != null
214     Объявляет — object? value = field.GetValue(null);
215     Если value != null
217       Объявляет — Utf8String name = new(attribute.Name);
218       Записывает в _nameToValue[name] значение (int)value
219       Записывает в _valueToName[(int)value] значение name
221       Вызывает _nameValuePairs.Add(new KeyValuePair<string, int>(attribute.Name, (int)value))
```

<a id="sym-15674"></a>

## GetName

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 232 · method

```
GetName(int value)
```

AST · строки 232–232

```
232 Результат выражения — _valueToName[value]
```

<a id="sym-15675"></a>

## ParseInteger

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 239 · method

```
ParseInteger(int value)
```

AST · строки 239–242

```
241 Возвращает Enum.ToObject(_enumType, value)
```

<a id="sym-15676"></a>

## ParseString

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 249 · method

```
ParseString(Utf8String text)
```

AST · строки 249–252

```
251 Возвращает Enum.ToObject(_enumType, ParseToInteger(text))
```

<a id="sym-15677"></a>

## ParseToInteger

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 259 · method

```
ParseToInteger(Utf8String name)
```

AST · строки 259–298

```
261 Если _bHasFlagsAttribute
263   Объявляет — int result = 0;
264   Цикл — for (int offset = 0; offset < name.Length;)
266     Если name.Span[offset] == (byte)' '
268       Операция — offset++
271     Иначе
273       Объявляет — int startOffset = ++offset;
274       Цикл с условием — while (offset < name.Length && name.Span[offset] != (byte)' ')
276         Операция — offset++
280       Объявляет — Utf8String item = name.Slice(startOffset, offset - startOffset);
283       Объявляет — int itemValue;
284       Если _nameToValue.TryGetValue(item, out itemValue)
286         Обновляет result операцией |= с itemValue
290   Возвращает result
293 Иначе
294   Объявляет — int result;
295   Вызывает _nameToValue.TryGetValue(name, out result)
296   Возвращает result
```

<a id="sym-15678"></a>

## GetEnumText

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 305 · method

```
GetEnumText(int value)
```

AST · строки 305–346

```
307 Если _bHasFlagsAttribute
309   Объявляет — List<string> names = [];
311   Объявляет — int combinedIntegerValue = 0;
312   Перебор — foreach (KeyValuePair<string, int> pair in _nameValuePairs)
314     Если (value & pair.Value) != 0
316       Вызывает names.Add(pair.Key)
317       Обновляет combinedIntegerValue операцией |= с pair.Value
321   Если combinedIntegerValue != value
323     Выбрасывает исключение — throw new ArgumentException($"Invalid enum value {value}");
326   Возвращает String.Join(" ", names)
329 Иначе
330   Объявляет — string? name = null;
331   Перебор — foreach (KeyValuePair<string, int> pair in _nameValuePairs)
333     Если value == pair.Value
335       Записывает в name значение pair.Key
336       Выходит из ближайшего цикла или switch — break;
340   Если name == null
342     Выбрасывает исключение — throw new ArgumentException($"Invalid enum value {value}");
344   Возвращает name
```

<a id="sym-15679"></a>

## Serialize

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 394 · method

```
Serialize(object obj, IMemoryWriter writer)
```

AST · строки 394–406

```
396 Объявляет — CachedRecordInfo recordInfo = GetCachedRecordInfo(obj.GetType());
397 Перебор — foreach (TaggedPropertyInfo tagInfo in recordInfo.Properties)
399   Объявляет — object? value = tagInfo.PropertyInfo.GetValue(obj);
400   Если value != null
402     Вызывает WriteUtf8StringWithTag(writer, tagInfo.Tag)
403     Вызывает tagInfo.Write(writer, value!)
```

<a id="sym-15680"></a>

## WriteIntegerWithTag

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 408 · method

```
WriteIntegerWithTag(IMemoryWriter writer, int value)
```

AST · строки 408–413

```
410 Объявляет — Span<byte> span = writer.GetSpanAndAdvance(5);
411 Записывает в span[0] значение (byte)'i'
412 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(1, 4), value)
```

<a id="sym-15681"></a>

## WriteStringWithTag

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 415 · method

```
WriteStringWithTag(IMemoryWriter writer, string str)
```

AST · строки 415–422

```
417 Объявляет — int length = Encoding.UTF8.GetByteCount(str);
418 Объявляет — Span<byte> span = writer.GetSpanAndAdvance(1 + length + 4);
419 Записывает в span[0] значение (byte)'s'
420 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(1, 4), length)
421 Вызывает Encoding.UTF8.GetBytes(str, span.Slice(5))
```

<a id="sym-15682"></a>

## WriteUtf8StringWithTag

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 424 · method

```
WriteUtf8StringWithTag(IMemoryWriter writer, Utf8String str)
```

AST · строки 424–430

```
426 Объявляет — Span<byte> span = writer.GetSpanAndAdvance(1 + str.Length + 4);
427 Записывает в span[0] значение (byte)'s'
428 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(1, 4), str.Length)
429 Вызывает str.Span.CopyTo(span.Slice(5))
```

<a id="sym-15683"></a>

## GetCachedEnumInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 437 · method

```
GetCachedEnumInfo(Type enumType)
```

AST · строки 437–449

```
439 Объявляет — CachedEnumInfo? enumInfo;
440 Если !s_enumTypeToInfo.TryGetValue(enumType, out enumInfo)
442   Записывает в enumInfo значение new CachedEnumInfo(enumType)
443   Если !s_enumTypeToInfo.TryAdd(enumType, enumInfo)
445     Записывает в enumInfo значение s_enumTypeToInfo[enumType]
448 Возвращает enumInfo
```

<a id="sym-15684"></a>

## GetEnumText

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 457 · method

```
GetEnumText(Type enumType, object value)
```

AST · строки 457–460

```
459 Возвращает GetCachedEnumInfo(enumType).GetEnumText((int)value)
```

<a id="sym-15685"></a>

## GetCachedRecordInfo

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 467 · method

```
GetCachedRecordInfo(Type recordType)
```

AST · строки 467–485

```
469 Объявляет — CachedRecordInfo? record;
470 Если !s_recordTypeToInfo.TryGetValue(recordType, out record)
472   Записывает в record значение new CachedRecordInfo(recordType, GetCreateRecordDelegate(recordType))
475   Вызывает AddRecordProperties(recordType, record, [])
476   Записывает в record.NameAndRankToInfo значение record.Properties.ToDictionary(x => new TaggedPropertyNameAndRank(x.Tag, x.ParentRecords.Length), x => x)
479   Если !s_recordTypeToInfo.TryAdd(recordType, record)
481     Записывает в record значение s_recordTypeToInfo[recordType]
484 Возвращает record
```

<a id="sym-15686"></a>

## AddRecordProperties

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 487 · method

```
AddRecordProperties(Type recordType, CachedRecordInfo rootRecord, NestedRecordInfo[] parentRecords)
```

AST · строки 487–586

```
490 Объявляет — PropertyInfo[] properties = recordType.GetProperties(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance);
493 Перебор — foreach (PropertyInfo property in properties)
495   Объявляет — PerforceTagAttribute? tagAttribute = property.GetCustomAttribute<PerforceTagAttribute>();
496   Если tagAttribute != null
498     Объявляет — string tagName = tagAttribute.Name ?? property.Name;
500     Объявляет — ulong requiredTagBitMask = 0;
501     Если !tagAttribute.Optional && parentRecords.Length == 0
503       Записывает в requiredTagBitMask значение rootRecord.RequiredTagsBitMask + 1
504       Если requiredTagBitMask == 0
506         Выбрасывает исключение — throw new PerforceException("Too many required tags in {0}; max is {1}", recordType.Name, sizeof(ulong) * 8);
508       Обновляет rootRecord.RequiredTagsBitMask операцией |= с requiredTagBitMask
511     Объявляет — TaggedPropertyInfo tagInfo = new(new Utf8String(tagName), tagAttribute.Optional, parentRecords, property, requiredTagBitMask);
513     Объявляет — Type fieldType = property.PropertyType;
515     Объявляет — PropertyInfo propertyCopy = property;
516     Если fieldType == typeof(DateTime)
518       Записывает в tagInfo.Write значение (writer, value) => WriteUtf8StringWithTag(writer, new Utf8String(((long)((DateTime)value - UnixEpoch).TotalSeconds).ToString()))
519       Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsDateTime(value))
521     Иначе
521       Если fieldType == typeof(bool)
523         Записывает в tagInfo.Write значение (writer, value) => WriteUtf8StringWithTag(writer, ((bool)value) ? StringConstants.True : StringConstants.False)
524         Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsBool(value))
526       Иначе
526         Если fieldType == typeof(Nullable<bool>)
528           Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsNullableBool(value))
530         Иначе
530           Если fieldType == typeof(int)
532             Записывает в tagInfo.Write значение (writer, value) => WriteIntegerWithTag(writer, (int)value)
533             Записывает в tagInfo.ReadFromInteger значение (obj, value) => propertyCopy.SetValue(obj, value)
534             Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsInt(value))
536           Иначе
536             Если fieldType == typeof(long)
538               Записывает в tagInfo.Write значение (writer, value) => WriteUtf8StringWithTag(writer, new Utf8String(((long)value).ToString()))
539               Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsLong(value))
541             Иначе
541               Если fieldType == typeof(string)
543                 Записывает в tagInfo.Write значение (writer, value) => WriteStringWithTag(writer, (string)value)
544                 Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseString(value))
546               Иначе
546                 Если fieldType == typeof(Utf8String)
548                   Записывает в tagInfo.Write значение (writer, value) => WriteUtf8StringWithTag(writer, (Utf8String)value)
549                   Записывает в tagInfo.ReadFromString значение (obj, str) => propertyCopy.SetValue(obj, str.Clone())
551                 Иначе
551                   Если fieldType.IsEnum
553                     Объявляет — CachedEnumInfo enumInfo = GetCachedEnumInfo(fieldType);
554                     Записывает в tagInfo.Write значение (writer, value) => WriteUtf8StringWithTag(writer, enumInfo.GetName((int)value))
555                     Записывает в tagInfo.ReadFromInteger значение (obj, value) => propertyCopy.SetValue(obj, enumInfo.ParseInteger(value))
556                     Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, enumInfo.ParseString(value))
558                   Иначе
558                     Если fieldType == typeof(DateTimeOffset?)
560                       Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, ParseStringAsDateTimeOffset(value))
562                     Иначе
562                       Если fieldType == typeof(List<string>)
564                         Записывает в tagInfo.ReadFromString значение (obj, value) => ((List<string>)propertyCopy.GetValue(obj)!).Add(value.ToString())
566                       Иначе
566                         Если fieldType == typeof(ReadOnlyMemory<byte>)
568                           Записывает в tagInfo.ReadFromString значение (obj, value) => propertyCopy.SetValue(obj, value.Memory)
571                         Иначе
572                           Выбрасывает исключение — throw new PerforceException("Unsupported type of {0}.{1} for tag '{2}'", recordType.Name, fieldType.Name, tagName);
575     Вызывает rootRecord.Properties.Add(tagInfo)
578   Объявляет — PerforceRecordListAttribute? subElementAttribute = property.GetCustomAttribute<PerforceRecordListAttribute>();
579   Если subElementAttribute != null
581     Объявляет — Type newRecordType = property.PropertyType.GenericTypeArguments[0];
582     Объявляет — NestedRecordInfo newParentRecord = new(property, GetCreateRecordDelegate(newRecordType));
583     Вызывает AddRecordProperties(newRecordType, rootRecord, [.. parentRecords, newParentRecord])
```

<a id="sym-15687"></a>

## GetCreateRecordDelegate

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 588 · method

```
GetCreateRecordDelegate(Type type)
```

AST · строки 588–601

```
590 Объявляет — ConstructorInfo? constructor = type.GetConstructor(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance, null, Type.EmptyTypes, null);
591 Если constructor == null
593   Выбрасывает исключение — throw new PerforceException($"Unable to find default constructor for {type}");
596 Объявляет — DynamicMethod dynamicMethod = new("_", type, null);
597 Объявляет — ILGenerator generator = dynamicMethod.GetILGenerator();
598 Вызывает generator.Emit(OpCodes.Newobj, constructor)
599 Вызывает generator.Emit(OpCodes.Ret)
600 Возвращает (CreateRecordDelegate)dynamicMethod.CreateDelegate(typeof(CreateRecordDelegate))
```

<a id="sym-15688"></a>

## ParseString

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 603 · method

```
ParseString(Utf8String str)
```

AST · строки 603–606

```
605 Возвращает str.ToString()
```

<a id="sym-15689"></a>

## ParseStringAsDateTime

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 608 · method

```
ParseStringAsDateTime(Utf8String str)
```

AST · строки 608–621

```
610 Объявляет — string text = str.ToString();
612 Объявляет — DateTime time;
613 Если DateTime.TryParse(text, out time)
615   Возвращает time
618 Иначе
619   Возвращает UnixEpoch + TimeSpan.FromSeconds(Int64.Parse(text))
```

<a id="sym-15690"></a>

## ParseStringAsBool

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 623 · method

```
ParseStringAsBool(Utf8String str)
```

AST · строки 623–626

```
625 Возвращает str.Length == 0 || str == StringConstants.True
```

<a id="sym-15691"></a>

## ParseStringAsNullableBool

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 628 · method

```
ParseStringAsNullableBool(Utf8String str)
```

AST · строки 628–631

```
630 Возвращает str == StringConstants.True
```

<a id="sym-15692"></a>

## ParseStringAsInt

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 633 · method

```
ParseStringAsInt(Utf8String str)
```

AST · строки 633–657

```
635 Объявляет — int value;
636 Объявляет — int bytesConsumed;
637 Если Utf8Parser.TryParse(str.Span, out value, out bytesConsumed) && bytesConsumed == str.Length
639   Возвращает value
641 Иначе
641   Если str == StringConstants.New || str == StringConstants.None
643     Возвращает -1
645   Иначе
645     Если str.Length > 0 && str[0] == '#'
647       Возвращает ParseStringAsInt(str.Slice(1))
649     Иначе
649       Если str == StringConstants.Default
651         Возвращает DefaultChange
654       Иначе
655         Выбрасывает исключение — throw new PerforceException($"Unable to parse {str} as an integer");
```

<a id="sym-15693"></a>

## ParseStringAsLong

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 659 · method

```
ParseStringAsLong(Utf8String str)
```

AST · строки 659–668

```
661 Объявляет — long value;
662 Объявляет — int bytesConsumed;
663 Если !Utf8Parser.TryParse(str.Span, out value, out bytesConsumed) || bytesConsumed != str.Length
665   Выбрасывает исключение — throw new PerforceException($"Unable to parse {str} as a long value");
667 Возвращает value
```

<a id="sym-15694"></a>

## ParseStringAsDateTimeOffset

Source/Programs/Shared/EpicGames.Perforce/PerforceReflection.cs, строка 670 · method

```
ParseStringAsDateTimeOffset(Utf8String str)
```

AST · строки 670–674

```
672 Объявляет — string text = str.ToString();
673 Возвращает DateTimeOffset.Parse(Regex.Replace(text, "[^0-9]*$", ""))
```

<a id="sym-15695"></a>

## PerforceResponse

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 23 · method

```
PerforceResponse(object data)
```

Границы Ctags · строки 23–26

```
25 Записывает в InternalData значение data
```

<a id="sym-15696"></a>

## EnsureSuccess

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 70 · method

```
EnsureSuccess()
```

AST · строки 70–77

```
72 Объявляет — PerforceError? error = InternalData as PerforceError;
73 Если error != null
75   Выбрасывает исключение — throw new PerforceException(error);
```

<a id="sym-15697"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 83 · method

```
ToString()
```

AST · строки 83–86

```
85 Возвращает InternalData.ToString()
```

<a id="sym-15698"></a>

## PerforceResponse

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 100 · method

```
PerforceResponse(T data)
```

Границы Ctags · строки 100–103

```
102 Пустое тело функции.
```

<a id="sym-15699"></a>

## PerforceResponse

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 109 · method

```
PerforceResponse(PerforceInfo info)
```

Границы Ctags · строки 109–112

```
111 Пустое тело функции.
```

<a id="sym-15700"></a>

## PerforceResponse

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 118 · method

```
PerforceResponse(PerforceError error)
```

Границы Ctags · строки 118–121

```
120 Пустое тело функции.
```

<a id="sym-15701"></a>

## PerforceResponse

Source/Programs/Shared/EpicGames.Perforce/PerforceResponse.cs, строка 127 · method

```
PerforceResponse(PerforceResponse untypedResponse)
```

Границы Ctags · строки 127–131

```
129 Пустое тело функции.
```

<a id="sym-15702"></a>

## PerforceResponseList

Source/Programs/Shared/EpicGames.Perforce/PerforceResponseList.cs, строка 18 · method

```
PerforceResponseList()
```

Границы Ctags · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-15703"></a>

## PerforceResponseList

Source/Programs/Shared/EpicGames.Perforce/PerforceResponseList.cs, строка 26 · method

```
PerforceResponseList(IEnumerable<PerforceResponse<T>> responses)
```

Границы Ctags · строки 26–29

```
28 Пустое тело функции.
```

<a id="sym-15704"></a>

## EnsureSuccess

Source/Programs/Shared/EpicGames.Perforce/PerforceResponseList.cs, строка 81 · method

```
EnsureSuccess()
```

AST · строки 81–87

```
83 Перебор — foreach (PerforceResponse<T> response in this)
85   Вызывает response.EnsureSuccess()
```

<a id="sym-15705"></a>

## PerforceSettings

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 124 · method

```
PerforceSettings(IPerforceEnvironment environment)
```

Границы Ctags · строки 124–132

```
126 Записывает в ServerAndPort значение environment.GetValue("P4PORT") ?? "perforce:1666"
127 Записывает в UserName значение environment.GetValue("P4USER") ?? Environment.UserName
128 Записывает в Password значение environment.GetValue("P4PASSWD")
129 Записывает в HostName значение environment.GetValue("P4HOST")
130 Записывает в ClientName значение environment.GetValue("P4CLIENT")
131 Записывает в EnableHangMonitor значение true
```

<a id="sym-15706"></a>

## PerforceSettings

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 139 · method

```
PerforceSettings(string serverAndPort, string userName)
```

Границы Ctags · строки 139–144

```
141 Записывает в ServerAndPort значение serverAndPort
142 Записывает в UserName значение userName
143 Записывает в EnableHangMonitor значение true
```

<a id="sym-15707"></a>

## PerforceSettings

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 149 · method

```
PerforceSettings(IPerforceSettings other)
```

Границы Ctags · строки 149–160

```
151 Записывает в ServerAndPort значение other.ServerAndPort
152 Записывает в UserName значение other.UserName
153 Записывает в Password значение other.Password
154 Записывает в HostName значение other.HostName
155 Записывает в ClientName значение other.ClientName
156 Записывает в _appName значение other.AppName
157 Записывает в _appVersion значение other.AppVersion
158 Записывает в PreferNativeClient значение other.PreferNativeClient
159 Записывает в EnableHangMonitor значение other.EnableHangMonitor
```

<a id="sym-15708"></a>

## FromDirectory

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 167 · method

```
FromDirectory(DirectoryReference directory)
```

AST · строки 167–171

```
169 Объявляет — IPerforceEnvironment environment = PerforceEnvironment.FromDirectory(directory);
170 Возвращает new PerforceSettings(environment)
```

<a id="sym-15709"></a>

## MergeWith

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 182 · method

```
MergeWith(this IPerforceSettings settings, string? newServerAndPort = null, string? newUserName = null, string? newClientName = null)
```

AST · строки 182–198

```
184 Объявляет — PerforceSettings newSettings = new(settings);
185 Если !String.IsNullOrEmpty(newServerAndPort)
187   Записывает в newSettings.ServerAndPort значение newServerAndPort
189 Если !String.IsNullOrEmpty(newUserName)
191   Записывает в newSettings.UserName значение newUserName
193 Если !String.IsNullOrEmpty(newClientName)
195   Записывает в newSettings.ClientName значение newClientName
197 Возвращает newSettings
```

<a id="sym-15710"></a>

## GetArgumentsForExternalProgram

Source/Programs/Shared/EpicGames.Perforce/PerforceSettings.cs, строка 206 · method

```
GetArgumentsForExternalProgram(this IPerforceSettings settings, bool includeClient)
```

AST · строки 206–219

```
208 Объявляет — StringBuilder basicCommandArgs = new();
210 Вызывает basicCommandArgs.AppendFormat("-p \"{0}\"", settings.ServerAndPort)
211 Вызывает basicCommandArgs.AppendFormat(" -u \"{0}\"", settings.UserName)
213 Если includeClient && settings.ClientName != null
215   Вызывает basicCommandArgs.AppendFormat(" -c \"{0}\" ", settings.ClientName)
218 Возвращает basicCommandArgs.ToString()
```

<a id="sym-15711"></a>

## IsCodeFile

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 46 · method

```
IsCodeFile(string path)
```

AST · строки 46–56

```
48 Перебор — foreach (string codeExtension in CodeExtensions)
50   Если path.EndsWith(codeExtension, StringComparison.OrdinalIgnoreCase)
52     Возвращает true
55 Возвращает false
```

<a id="sym-15712"></a>

## EscapePath

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 61 · method

```
EscapePath(string path)
```

AST · строки 61–69

```
63 Объявляет — string newPath = path;
64 Записывает в newPath значение newPath.Replace("%", "%25", StringComparison.Ordinal)
65 Записывает в newPath значение newPath.Replace("*", "%2A", StringComparison.Ordinal)
66 Записывает в newPath значение newPath.Replace("#", "%23", StringComparison.Ordinal)
67 Записывает в newPath значение newPath.Replace("@", "%40", StringComparison.Ordinal)
68 Возвращает newPath
```

<a id="sym-15713"></a>

## UnescapePath

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 74 · method

```
UnescapePath(string path)
```

AST · строки 74–83

```
76 Объявляет — string newPath = path;
77 Записывает в newPath значение newPath.Replace("%40", "@", StringComparison.Ordinal)
78 Записывает в newPath значение newPath.Replace("%23", "#", StringComparison.Ordinal)
79 Записывает в newPath значение newPath.Replace("%2A", "*", StringComparison.Ordinal)
80 Записывает в newPath значение newPath.Replace("%2a", "*", StringComparison.Ordinal)
81 Записывает в newPath значение newPath.Replace("%25", "%", StringComparison.Ordinal)
82 Возвращает newPath
```

<a id="sym-15714"></a>

## UnescapePath

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 88 · method

```
UnescapePath(Utf8String path)
```

AST · строки 88–129

```
90 Объявляет — ReadOnlySpan<byte> pathSpan = path.Span;
91 Цикл — for (int inputIdx = 0; inputIdx < pathSpan.Length - 2; inputIdx++)
93   Если pathSpan[inputIdx] == '%'
96     Объявляет — byte[] buffer = new byte[path.Length];
97     Вызывает pathSpan.Slice(0, inputIdx).CopyTo(buffer.AsSpan())
100     Объявляет — int outputIdx = inputIdx;
101     Цикл с условием — while (inputIdx < pathSpan.Length)
104       Объявляет — int value = StringUtils.ParseHexByte(pathSpan, inputIdx + 1);
105       Если value == -1
107         Записывает в buffer[outputIdx++] значение (byte)'%'
108         Операция — inputIdx++
111       Иначе
112         Записывает в buffer[outputIdx++] значение (byte)value
113         Обновляет inputIdx операцией += с 3
117       Цикл с условием — while (inputIdx < pathSpan.Length && (pathSpan[inputIdx] != '%' || inputIdx + 2 >= pathSpan.Length))
119         Записывает в buffer[outputIdx++] значение pathSpan[inputIdx++]
124     Записывает в path значение new Utf8String(buffer.AsMemory(0, outputIdx))
125     Выходит из ближайшего цикла или switch — break;
128 Возвращает path
```

<a id="sym-15715"></a>

## TryGetDepotName

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 137 · method

```
TryGetDepotName(string depotPath, [NotNullWhen(true)] out string? depotName)
```

AST · строки 137–140

```
139 Возвращает TryGetClientName(depotPath, out depotName)
```

<a id="sym-15716"></a>

## TryGetClientName

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 148 · method

```
TryGetClientName(string clientPath, [NotNullWhen(true)] out string? clientName)
```

AST · строки 148–165

```
150 Если !clientPath.StartsWith("//", StringComparison.Ordinal)
152   Записывает в clientName значение null
153   Возвращает false
156 Объявляет — int slashIdx = clientPath.IndexOf('/', 2);
157 Если slashIdx == -1
159   Записывает в clientName значение null
160   Возвращает false
163 Записывает в clientName значение clientPath.Substring(2, slashIdx - 2)
164 Возвращает true
```

<a id="sym-15717"></a>

## GetClientOrDepotDirectoryName

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 172 · method

```
GetClientOrDepotDirectoryName(string clientFile)
```

AST · строки 172–183

```
174 Объявляет — int index = clientFile.LastIndexOf('/');
175 Если index == -1
177   Возвращает ""
180 Иначе
181   Возвращает clientFile.Substring(0, index)
```

<a id="sym-15718"></a>

## GetClientRelativePath

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 191 · method

```
GetClientRelativePath(string clientFile)
```

AST · строки 191–205

```
193 Если !clientFile.StartsWith("//", StringComparison.Ordinal)
195   Выбрасывает исключение — throw new ArgumentException("Invalid client path", nameof(clientFile));
198 Объявляет — int idx = clientFile.IndexOf('/', 2);
199 Если idx == -1
201   Выбрасывает исключение — throw new ArgumentException("Invalid client path", nameof(clientFile));
204 Возвращает clientFile.Substring(idx + 1)
```

<a id="sym-15719"></a>

## GetClientRelativePath

Source/Programs/Shared/EpicGames.Perforce/PerforceUtils.cs, строка 213 · method

```
GetClientRelativePath(DirectoryReference workspaceRoot, FileReference workspaceFile)
```

AST · строки 213–221

```
215 Если !workspaceFile.IsUnderDirectory(workspaceRoot)
217   Выбрасывает исключение — throw new ArgumentException($"File '{workspaceFile}' is not under workspace root '{workspaceRoot}'", nameof(workspaceFile));
220 Возвращает workspaceFile.MakeRelativeTo(workspaceRoot).Replace(Path.DirectorySeparatorChar, '/')
```

<a id="sym-15720"></a>

## PerforceViewFilter

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 25 · method

```
PerforceViewFilter(IEnumerable<PerforceViewFilterEntry> entries)
```

Границы Ctags · строки 25–35

```
27 Записывает в Entries значение [.. entries]
31 Если Entries.Count == 0 || !Entries[0].Include
33   Вызывает Entries.Insert(0, new PerforceViewFilterEntry(true, "...", "", ""))
```

<a id="sym-15721"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 41 · method

```
Parse(IEnumerable<string> entries)
```

AST · строки 41–44

```
43 Возвращает new PerforceViewFilter(entries.Select(x => PerforceViewFilterEntry.Parse(x)))
```

<a id="sym-15722"></a>

## IncludeFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 52 · method

```
IncludeFile(string file, StringComparison comparison)
```

AST · строки 52–63

```
54 Объявляет — bool included = false;
55 Перебор — foreach (PerforceViewFilterEntry entry in Entries)
57   Если entry.MatchFile(file, comparison)
59     Записывает в included значение entry.Include
62 Возвращает included
```

<a id="sym-15723"></a>

## IsFileWildcard

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 95 · method

```
IsFileWildcard()
```

AST · строки 95–95

```
95 Результат выражения — Wildcard.Length == 1
```

<a id="sym-15724"></a>

## IsPathWildcard

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 101 · method

```
IsPathWildcard()
```

AST · строки 101–101

```
101 Результат выражения — Wildcard.Length == 3
```

<a id="sym-15725"></a>

## PerforceViewFilterEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 108 · method

```
PerforceViewFilterEntry(bool include, string pathExpression)
```

Границы Ctags · строки 108–130

```
110 Записывает в Include значение include
112 Объявляет — Match match = Regex.Match(pathExpression, @"^(.*?)(\*|\.\.\.|%%1)(.*)$");
113 Если match.Success
115   Записывает в Prefix значение match.Groups[1].Value
116   Записывает в Suffix значение match.Groups[3].Value
117   Записывает в Wildcard значение match.Groups[2].Value
120 Иначе
121   Записывает в Prefix значение pathExpression
122   Записывает в Suffix значение String.Empty
123   Записывает в Wildcard значение String.Empty
126 Если !Prefix.StartsWith('/')
128   Записывает в Prefix значение '/' + Prefix
```

<a id="sym-15726"></a>

## PerforceViewFilterEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 139 · method

```
PerforceViewFilterEntry(bool include, string wildcard, string prefix, string suffix)
```

Границы Ctags · строки 139–145

```
141 Записывает в Include значение include
142 Записывает в Wildcard значение wildcard
143 Записывает в Prefix значение prefix
144 Записывает в Suffix значение suffix
```

<a id="sym-15727"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 152 · method

```
Parse(string entry)
```

AST · строки 152–160

```
154 Объявляет — Match match = Regex.Match(entry, @"^\s*(-?)\s*(.*[^ ])\s*$");
155 Если !match.Success
157   Выбрасывает исключение — throw new PerforceException($"Unable to parse view filter entry: {entry}");
159 Возвращает new PerforceViewFilterEntry(match.Groups[1].Length == 0, match.Groups[2].Value)
```

<a id="sym-15728"></a>

## MatchFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 168 · method

```
MatchFile(string path, StringComparison comparison)
```

AST · строки 168–190

```
170 Если !path.StartsWith('/')
172   Записывает в path значение '/' + path
175 Если Wildcard.Length == 0
178   Возвращает String.Equals(path, Prefix, comparison)
181 Если !path.StartsWith(Prefix, comparison) || !path.EndsWith(Suffix, comparison)
183   Возвращает false
185 Если IsFileWildcard() && path.AsSpan(Prefix.Length, path.Length - Suffix.Length - Prefix.Length).IndexOf('/') != -1
187   Возвращает false
189 Возвращает true
```

<a id="sym-15729"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceViewFilter.cs, строка 193 · method

```
ToString()
```

AST · строки 193–202

```
195 Объявляет — StringBuilder builder = new();
196 Если !Include
198   Вызывает builder.Append('-')
200 Вызывает builder.Append($"{Prefix}{Wildcard}{Suffix}")
201 Возвращает builder.ToString()
```

<a id="sym-15730"></a>

## PerforceViewMap

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 24 · method

```
PerforceViewMap()
```

Границы Ctags · строки 24–27

```
26 Записывает в Entries значение []
```

<a id="sym-15731"></a>

## PerforceViewMap

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 33 · method

```
PerforceViewMap(IEnumerable<PerforceViewMapEntry> entries)
```

Границы Ctags · строки 33–36

```
35 Записывает в Entries значение [.. entries]
```

<a id="sym-15732"></a>

## PerforceViewMap

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 42 · method

```
PerforceViewMap(PerforceViewMap other)
```

Границы Ctags · строки 42–45

```
44 Записывает в Entries значение [.. other.Entries]
```

<a id="sym-15733"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 51 · method

```
Parse(IEnumerable<string> entries)
```

AST · строки 51–54

```
53 Возвращает new PerforceViewMap(entries.Select(x => PerforceViewMapEntry.Parse(x)))
```

<a id="sym-15734"></a>

## Invert

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 60 · method

```
Invert()
```

AST · строки 60–68

```
62 Объявляет — List<PerforceViewMapEntry> entries = [];
63 Перебор — foreach (PerforceViewMapEntry entry in Entries)
65   Вызывает entries.Add(new PerforceViewMapEntry(entry.Include, entry.Target, entry.Source))
67 Возвращает new PerforceViewMap(entries)
```

<a id="sym-15735"></a>

## MatchFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 76 · method

```
MatchFile(string file, StringComparison comparison)
```

AST · строки 76–87

```
78 Объявляет — bool included = false;
79 Перебор — foreach (PerforceViewMapEntry entry in Entries)
81   Если entry.MatchFile(file, comparison)
83     Записывает в included значение entry.Include
86 Возвращает included
```

<a id="sym-15736"></a>

## MapFiles

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 95 · method

```
MapFiles(IEnumerable<string> sourceFiles, StringComparison comparison)
```

AST · строки 95–104

```
97 Перебор — foreach (string sourceFile in sourceFiles)
99   Если TryMapFile(sourceFile, comparison, out string? targetFile)
101     Передаёт управление итератору — yield return targetFile;
```

<a id="sym-15737"></a>

## TryMapFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 113 · method

```
TryMapFile(string sourceFile, StringComparison comparison, out string targetFile)
```

AST · строки 113–134

```
115 Объявляет — PerforceViewMapEntry? mapEntry = null;
116 Перебор — foreach (PerforceViewMapEntry entry in Entries)
118   Если entry.MatchFile(sourceFile, comparison)
120     Записывает в mapEntry значение entry
124 Если mapEntry != null && mapEntry.Include
126   Записывает в targetFile значение mapEntry.MapFile(sourceFile)
127   Возвращает true
130 Иначе
131   Записывает в targetFile значение String.Empty
132   Возвращает false
```

<a id="sym-15738"></a>

## GetRootPaths

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 140 · method

```
GetRootPaths(StringComparison comparison)
```

AST · строки 140–170

```
142 Объявляет — List<string> rootPaths = [];
143 Перебор — foreach (PerforceViewMapEntry entry in Entries)
145   Если entry.Include
147     Объявляет — int lastSlashIdx = entry.SourcePrefix.LastIndexOf('/');
148     Объявляет — ReadOnlySpan<char> rootPath = entry.SourcePrefix.AsSpan(0, lastSlashIdx + 1);
150     Цикл — for (int idx = 0; ; idx++)
152       Если idx == rootPaths.Count
154         Вызывает rootPaths.Add(rootPath.ToString())
155         Выходит из ближайшего цикла или switch — break;
157       Иначе
157         Если rootPaths[idx].AsSpan().StartsWith(rootPath, comparison)
159           Записывает в rootPaths[idx] значение rootPath.ToString()
160           Выходит из ближайшего цикла или switch — break;
162         Иначе
162           Если rootPath.StartsWith(rootPaths[idx], comparison)
164             Выходит из ближайшего цикла или switch — break;
169 Возвращает rootPaths
```

<a id="sym-15739"></a>

## IsFileWildcard

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 222 · method

```
IsFileWildcard()
```

AST · строки 222–222

```
222 Результат выражения — Wildcard.Length == 1
```

<a id="sym-15740"></a>

## IsPathWildcard

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 228 · method

```
IsPathWildcard()
```

AST · строки 228–228

```
228 Результат выражения — Wildcard.Length == 3
```

<a id="sym-15741"></a>

## PerforceViewMapEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 234 · method

```
PerforceViewMapEntry(PerforceViewMapEntry other)
```

Границы Ctags · строки 234–237

```
236 Пустое тело функции.
```

<a id="sym-15742"></a>

## PerforceViewMapEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 245 · method

```
PerforceViewMapEntry(bool include, string source, string target)
```

Границы Ctags · строки 245–275

```
247 Записывает в Include значение include
249 Объявляет — Match match = Regex.Match(source, @"^(.*?)(\*|\.\.\.|%%1)(.*)$");
250 Если match.Success
252   Объявляет — string wildcardStr = match.Groups[2].Value;
254   Записывает в SourcePrefix значение match.Groups[1].Value
255   Записывает в SourceSuffix значение match.Groups[3].Value
256   Записывает в Wildcard значение match.Groups[2].Value
258   Объявляет — int otherIdx = target.IndexOf(wildcardStr, StringComparison.Ordinal);
259   Записывает в TargetPrefix значение target.Substring(0, otherIdx)
260   Записывает в TargetSuffix значение target.Substring(otherIdx + Wildcard.Length)
262   Если wildcardStr.Equals("%%1", StringComparison.Ordinal)
264     Записывает в Wildcard значение "*"
268 Иначе
269   Записывает в SourcePrefix значение source
270   Записывает в SourceSuffix значение String.Empty
271   Записывает в TargetPrefix значение target
272   Записывает в TargetSuffix значение String.Empty
273   Записывает в Wildcard значение String.Empty
```

<a id="sym-15743"></a>

## PerforceViewMapEntry

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 286 · method

```
PerforceViewMapEntry(bool include, string wildcard, string sourcePrefix, string sourceSuffix, string targetPrefix, string targetSuffix)
```

Границы Ctags · строки 286–294

```
288 Записывает в Include значение include
289 Записывает в Wildcard значение wildcard
290 Записывает в SourcePrefix значение sourcePrefix
291 Записывает в SourceSuffix значение sourceSuffix
292 Записывает в TargetPrefix значение targetPrefix
293 Записывает в TargetSuffix значение targetSuffix
```

<a id="sym-15744"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 301 · method

```
Parse(string entry)
```

AST · строки 301–309

```
303 Объявляет — Match match = Regex.Match(entry, @"^\s*(-?)\s*([^ ]+)\s+([^ ]+)\s*$");
304 Если !match.Success
306   Выбрасывает исключение — throw new PerforceException($"Unable to parse view map entry: {entry}");
308 Возвращает new PerforceViewMapEntry(match.Groups[1].Length == 0, match.Groups[2].Value, match.Groups[3].Value)
```

<a id="sym-15745"></a>

## MapFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 316 · method

```
MapFile(string sourceFile)
```

AST · строки 316–320

```
318 Объявляет — int count = sourceFile.Length - SourceSuffix.Length - SourcePrefix.Length;
319 Возвращает String.Concat(TargetPrefix, sourceFile.AsSpan(SourcePrefix.Length, count), TargetSuffix)
```

<a id="sym-15746"></a>

## MatchFile

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 328 · method

```
MatchFile(string path, StringComparison comparison)
```

AST · строки 328–346

```
330 Если Wildcard.Length == 0
332   Возвращает String.Equals(path, SourcePrefix, comparison)
335 Иначе
336   Если !path.StartsWith(SourcePrefix, comparison) || !path.EndsWith(SourceSuffix, comparison)
338     Возвращает false
340   Если IsFileWildcard() && path.AsSpan(SourcePrefix.Length, path.Length - SourceSuffix.Length - SourcePrefix.Length).IndexOf('/') != -1
342     Возвращает false
344   Возвращает true
```

<a id="sym-15747"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/PerforceViewMap.cs, строка 349 · method

```
ToString()
```

AST · строки 349–358

```
351 Объявляет — StringBuilder builder = new();
352 Если !Include
354   Вызывает builder.Append('-')
356 Вызывает builder.Append($"{SourcePrefix}{Wildcard}{SourceSuffix} {TargetPrefix}{Wildcard}{TargetSuffix}")
357 Возвращает builder.ToString()
```

<a id="sym-15748"></a>

## AddRecord

Source/Programs/Shared/EpicGames.Perforce/Records/AddRecord.cs, строка 43 · method

```
AddRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15749"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/AddRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15750"></a>

## AnnotateLineRecord

Source/Programs/Shared/EpicGames.Perforce/Records/AnnotateLineRecord.cs, строка 39 · method

```
AnnotateLineRecord()
```

Границы Ctags · строки 39–42

```
41 Записывает в DepotFile значение null!
```

<a id="sym-15751"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/AnnotateLineRecord.cs, строка 48 · method

```
ToString()
```

AST · строки 48–51

```
50 Возвращает String.Format("FileLoc {0}, from rev {1} to {2} on {3}", DepotFile, LowerRev, UpperRev, Time)
```

<a id="sym-15752"></a>

## AnnotateRecord

Source/Programs/Shared/EpicGames.Perforce/Records/AnnotateRecord.cs, строка 76 · method

```
AnnotateRecord()
```

Границы Ctags · строки 76–84

```
78 Записывает в Type значение null!
79 Записывает в UserName значение null!
80 Записывает в ClientName значение null!
81 Записывает в Data значение null!
82 Записывает в UpperCl значение null!
83 Записывает в LowerCl значение null!
```

<a id="sym-15753"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/AnnotateRecord.cs, строка 90 · method

```
ToString()
```

AST · строки 90–100

```
92 Если Data == null
94   Возвращает String.Format("Data for revision {0}, CL {1}", RevisionNumber, ChangeNumber)
97 Иначе
98   Возвращает String.Format("CL {0} by {1}, on {2}, line = {3}", LowerCl, UserName, Time, Data)
```

<a id="sym-15754"></a>

## ClientRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ClientRecord.cs, строка 100 · method

```
ClientRecord()
```

Границы Ctags · строки 100–105

```
102 Записывает в Name значение null!
103 Записывает в Owner значение null!
104 Записывает в Root значение null!
```

<a id="sym-15755"></a>

## ClientRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ClientRecord.cs, строка 113 · method

```
ClientRecord(string name, string owner, string root)
```

Границы Ctags · строки 113–118

```
115 Записывает в Name значение name
116 Записывает в Owner значение owner
117 Записывает в Root значение root
```

<a id="sym-15756"></a>

## ClientsRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ClientsRecord.cs, строка 87 · method

```
ClientsRecord()
```

Границы Ctags · строки 87–92

```
89 Записывает в Name значение null!
90 Записывает в Owner значение null!
91 Записывает в Root значение null!
```

<a id="sym-15757"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/ClientsRecord.cs, строка 98 · method

```
ToString()
```

AST · строки 98–101

```
100 Возвращает Name
```

<a id="sym-15758"></a>

## DeleteRecord

Source/Programs/Shared/EpicGames.Perforce/Records/DeleteRecord.cs, строка 43 · method

```
DeleteRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15759"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/DeleteRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15760"></a>

## GetStreamDepth

Source/Programs/Shared/EpicGames.Perforce/Records/DepotRecord.cs, строка 53 · method

```
GetStreamDepth()
```

AST · строки 53–66

```
55 Объявляет — int result;
56 Если Int32.TryParse(StreamDepthString, out result)
58   Возвращает result
60 Объявляет — int slashCount = StreamDepthString.Count(f => f == '/');
61 Если slashCount > 0
63   Возвращает slashCount - 2
65 Возвращает -1
```

<a id="sym-15761"></a>

## DescribeFileRecord

Source/Programs/Shared/EpicGames.Perforce/Records/DescribeFileRecord.cs, строка 49 · method

```
DescribeFileRecord()
```

Границы Ctags · строки 49–53

```
51 Записывает в DepotFile значение null!
52 Записывает в Type значение null!
```

<a id="sym-15762"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/DescribeFileRecord.cs, строка 59 · method

```
ToString()
```

AST · строки 59–62

```
61 Возвращает DepotFile
```

<a id="sym-15763"></a>

## DescribeRecord

Source/Programs/Shared/EpicGames.Perforce/Records/DescribeRecord.cs, строка 70 · method

```
DescribeRecord()
```

Границы Ctags · строки 70–75

```
72 Записывает в User значение null!
73 Записывает в Client значение null!
74 Записывает в Description значение null!
```

<a id="sym-15764"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/DescribeRecord.cs, строка 81 · method

```
ToString()
```

AST · строки 81–84

```
83 Возвращает String.Format("{0}: {1}", Number, Description)
```

<a id="sym-15765"></a>

## DirsRecord

Source/Programs/Shared/EpicGames.Perforce/Records/DirsRecord.cs, строка 19 · method

```
DirsRecord()
```

Границы Ctags · строки 19–22

```
21 Записывает в Dir значение null!
```

<a id="sym-15766"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/DirsRecord.cs, строка 28 · method

```
ToString()
```

AST · строки 28–31

```
30 Возвращает Dir
```

<a id="sym-15767"></a>

## EditRecord

Source/Programs/Shared/EpicGames.Perforce/Records/EditRecord.cs, строка 43 · method

```
EditRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15768"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/EditRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15769"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/FStatRecord.cs, строка 148 · method

```
ToString()
```

AST · строки 148–151

```
150 Возвращает DepotFile ?? ClientFile ?? Path ?? base.ToString()
```

<a id="sym-15770"></a>

## FileLogRecord

Source/Programs/Shared/EpicGames.Perforce/Records/FileLogRecord.cs, строка 27 · method

```
FileLogRecord()
```

Границы Ctags · строки 27–30

```
29 Записывает в DepotPath значение null!
```

<a id="sym-15771"></a>

## FileLogRecord

Source/Programs/Shared/EpicGames.Perforce/Records/FileLogRecord.cs, строка 37 · method

```
FileLogRecord(string depotPath, List<RevisionRecord> revisions)
```

Границы Ctags · строки 37–41

```
39 Записывает в DepotPath значение depotPath
40 Записывает в Revisions значение revisions
```

<a id="sym-15772"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/FileLogRecord.cs, строка 47 · method

```
ToString()
```

AST · строки 47–50

```
49 Возвращает DepotPath
```

<a id="sym-15773"></a>

## FileType

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 171 · method

```
FileType(uint encoded)
```

Границы Ctags · строки 171–174

```
173 Записывает в Encoded значение encoded
```

<a id="sym-15774"></a>

## Parse

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 192 · method

```
Parse(ReadOnlySpan<byte> text)
```

AST · строки 192–202

```
194 Если TryParse(text, out FileType type)
196   Возвращает type
199 Иначе
200   Выбрасывает исключение — throw new InvalidCastException($"Cannot parse text ('{Encoding.UTF8.GetString(text)}') as FileType");
```

<a id="sym-15775"></a>

## TryParse

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 210 · method

```
TryParse(ReadOnlySpan<byte> text, out FileType type)
```

AST · строки 210–232

```
212 Объявляет — int plusIdx = text.IndexOf((byte)'+');
213 Если plusIdx == -1
215   Если TryParseBase(text, out FileTypeBase @base)
217     Записывает в type значение new FileType(@base)
218     Возвращает true
222 Иначе
223   Если TryParseBase(text.Slice(0, plusIdx), out FileTypeBase @base) && TryParseModifiers(text.Slice(plusIdx + 1), out (FileTypeModifiers, int) modifiers)
225     Записывает в type значение new FileType(@base, modifiers.Item1, modifiers.Item2)
226     Возвращает true
230 Записывает в type значение default
231 Возвращает false
```

<a id="sym-15776"></a>

## TryParseBase

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 240 · method

```
TryParseBase(ReadOnlySpan<byte> text, out FileTypeBase @base)
```

AST · строки 240–253

```
242 Цикл — for (int idx = 0; idx < s_baseNames.Length; idx++)
244   Если text.SequenceEqual(s_baseNames[idx].Span)
246     Записывает в @base значение (FileTypeBase)idx
247     Возвращает true
251 Записывает в @base значение 0
252 Возвращает false
```

<a id="sym-15777"></a>

## TryParseModifiers

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 261 · method

```
TryParseModifiers(ReadOnlySpan<byte> text, out (FileTypeModifiers, int) result)
```

AST · строки 261–315

```
263 Объявляет — FileTypeModifiers modifiers = 0;
264 Объявляет — int numRevisions = 0;
266 Цикл — for (int idx = 0; idx < text.Length; idx++)
268   Выбор ветви — switch (text[idx])
269     Операция — { case (byte)'w': modifiers |= FileTypeModifiers.AlwaysWritable; break; case (byte)'x': modifiers |= FileTypeModifiers.Executable; break; case (byte)'k': modifiers |= FileTypeModifiers.KeywordExpansion; break; case (byte)'o': modifiers |= FileTypeModifiers.KeywordExpansionOld; break; case (byte)'l': modifiers |= FileTypeModifiers.ExclusiveOpen; break; case (byte)'C': modifiers |= FileTypeModifiers.StoreFullRevisionsCompressed; break; case (byte)'D': modifiers |= FileTypeModifiers.StoreDeltas; break; case (byte)'F': modifiers |= FileTypeModifiers.StoreFullRevisionsUncompressed; break; case (byte)'S': while (idx + 1 < text.Length && (text[idx + 1] >= '0' && text[idx + 1] <= '9')) { numRevisions = (numRevisions * 10) + (text[++idx] - '0'); } if (numRevisions == 0) { numRevisions = 1; } break; case (byte)'m': modifiers |= FileTypeModifiers.Modtime; break; default: result = (0, 0); return false; }
313 Записывает в result значение (modifiers, numRevisions)
314 Возвращает true
```

<a id="sym-15778"></a>

## operator ==

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 323 · method

```
operator ==(FileType a, FileType b)
```

Границы Ctags · строки 323–326

```
325 Возвращает a.Encoded == b.Encoded
```

<a id="sym-15779"></a>

## operator !=

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 334 · method

```
operator !=(FileType a, FileType b)
```

Границы Ctags · строки 334–337

```
336 Возвращает a.Encoded != b.Encoded
```

<a id="sym-15780"></a>

## Equals

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 346 · method

```
Equals(FileType other)
```

AST · строки 346–349

```
348 Возвращает Encoded == other.Encoded
```

<a id="sym-15781"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 352 · method

```
GetHashCode()
```

AST · строки 352–355

```
354 Возвращает (int)Encoded
```

<a id="sym-15782"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 358 · method

```
ToString()
```

AST · строки 358–416

```
360 Объявляет — StringBuilder type = new(s_baseNames[(int)Base].ToString());
362 Объявляет — int remainingModifiers = (int)Modifiers;
363 Если remainingModifiers != 0 || NumRevisions > 0
365   Вызывает type.Append('+')
366   Цикл с условием — while (remainingModifiers != 0)
368     Объявляет — FileTypeModifiers modifier = (FileTypeModifiers)(remainingModifiers & ~(remainingModifiers - 1));
369     Выбор ветви — switch (modifier)
370       Операция — { case FileTypeModifiers.AlwaysWritable: type.Append('w'); break; case FileTypeModifiers.Executable: type.Append('x'); break; case FileTypeModifiers.KeywordExpansion: type.Append('k'); break; case FileTypeModifiers.KeywordExpansionOld: type.Append('o'); break; case FileTypeModifiers.ExclusiveOpen: type.Append('l'); break; case FileTypeModifiers.StoreFullRevisionsCompressed: type.Append('C'); break; case FileTypeModifiers.StoreDeltas: type.Append('D'); break; case FileTypeModifiers.StoreFullRevisionsUncompressed: type.Append('F'); break; case FileTypeModifiers.Modtime: type.Append('m'); break; case FileTypeModifiers.ArchiveTriggerRequired: type.Append('X'); break; }
402     Обновляет remainingModifiers операцией ^= с (int)modifier
405   Если NumRevisions == 1
407     Вызывает type.Append('S')
409   Иначе
409     Если NumRevisions > 1
411       Вызывает type.Append($"S{NumRevisions}")
415 Возвращает type.ToString()
```

<a id="sym-15783"></a>

## ReadFileType

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 428 · method

```
ReadFileType(this MemoryReader reader)
```

AST · строки 428–431

```
430 Возвращает new FileType(reader.ReadUInt32())
```

<a id="sym-15784"></a>

## WriteFileType

Source/Programs/Shared/EpicGames.Perforce/Records/FileType.cs, строка 438 · method

```
WriteFileType(this MemoryWriter writer, FileType fileType)
```

AST · строки 438–441

```
440 Вызывает writer.WriteUInt32(fileType.Encoded)
```

<a id="sym-15785"></a>

## IntegrationRecord

Source/Programs/Shared/EpicGames.Perforce/Records/IntegrationRecord.cs, строка 39 · method

```
IntegrationRecord()
```

Границы Ctags · строки 39–42

```
41 Записывает в OtherFile значение null!
```

<a id="sym-15786"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/IntegrationRecord.cs, строка 48 · method

```
ToString()
```

AST · строки 48–58

```
50 Если StartRevisionNumber + 1 == EndRevisionNumber
52   Возвращает String.Format("{0} {1}#{2}", Action, OtherFile, EndRevisionNumber)
55 Иначе
56   Возвращает String.Format("{0} {1}#{2},#{3}", Action, OtherFile, StartRevisionNumber + 1, EndRevisionNumber)
```

<a id="sym-15787"></a>

## MoveRecord

Source/Programs/Shared/EpicGames.Perforce/Records/MoveRecord.cs, строка 43 · method

```
MoveRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15788"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/MoveRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15789"></a>

## ReconcileRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ReconcileRecord.cs, строка 43 · method

```
ReconcileRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15790"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/ReconcileRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15791"></a>

## ResolveRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ResolveRecord.cs, строка 61 · method

```
ResolveRecord()
```

Границы Ctags · строки 61–66

```
63 Записывает в ClientFile значение null!
64 Записывает в FromFile значение null!
65 Записывает в ResolveType значение null!
```

<a id="sym-15792"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/ResolveRecord.cs, строка 72 · method

```
ToString()
```

AST · строки 72–75

```
74 Возвращает ClientFile
```

<a id="sym-15793"></a>

## RevertRecord

Source/Programs/Shared/EpicGames.Perforce/Records/RevertRecord.cs, строка 43 · method

```
RevertRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в OldAction значение null!
48 Записывает в Action значение null!
```

<a id="sym-15794"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/RevertRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает ClientFile
```

<a id="sym-15795"></a>

## RevisionRecord

Source/Programs/Shared/EpicGames.Perforce/Records/RevisionRecord.cs, строка 82 · method

```
RevisionRecord()
```

Границы Ctags · строки 82–88

```
84 Записывает в Type значение null!
85 Записывает в UserName значение null!
86 Записывает в ClientName значение null!
87 Записывает в Description значение null!
```

<a id="sym-15796"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/RevisionRecord.cs, строка 94 · method

```
ToString()
```

AST · строки 94–97

```
96 Возвращает String.Format("#{0} change {1} {2} on {3} by {4}@{5}", RevisionNumber, ChangeNumber, Action, Time, UserName, ClientName)
```

<a id="sym-15797"></a>

## ShelveRecord

Source/Programs/Shared/EpicGames.Perforce/Records/ShelveRecord.cs, строка 37 · method

```
ShelveRecord()
```

Границы Ctags · строки 37–41

```
39 Записывает в DepotFile значение null!
40 Записывает в Action значение null!
```

<a id="sym-15798"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/ShelveRecord.cs, строка 47 · method

```
ToString()
```

AST · строки 47–50

```
49 Возвращает DepotFile
```

<a id="sym-15799"></a>

## StreamRecord

Source/Programs/Shared/EpicGames.Perforce/Records/StreamRecord.cs, строка 94 · method

```
StreamRecord()
```

Границы Ctags · строки 94–99

```
96 Записывает в Stream значение null!
97 Записывает в Name значение null!
98 Записывает в Owner значение null!
```

<a id="sym-15800"></a>

## StreamRecord

Source/Programs/Shared/EpicGames.Perforce/Records/StreamRecord.cs, строка 111 · method

```
StreamRecord(string stream, string owner, string name, string parent, string type, string parentView, List<string> paths)
```

Границы Ctags · строки 111–120

```
113 Записывает в Stream значение stream
114 Записывает в Owner значение owner
115 Записывает в Name значение name
116 Записывает в Parent значение parent
117 Записывает в Type значение type
118 Записывает в ParentView значение parentView
119 Записывает в Paths значение paths
```

<a id="sym-15801"></a>

## StreamsRecord

Source/Programs/Shared/EpicGames.Perforce/Records/StreamsRecord.cs, строка 93 · method

```
StreamsRecord()
```

Границы Ctags · строки 93–98

```
95 Записывает в Stream значение null!
96 Записывает в Owner значение null!
97 Записывает в Name значение null!
```

<a id="sym-15802"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/StreamsRecord.cs, строка 104 · method

```
ToString()
```

AST · строки 104–107

```
106 Возвращает Name
```

<a id="sym-15803"></a>

## Merge

Source/Programs/Shared/EpicGames.Perforce/Records/SubmitRecord.cs, строка 26 · method

```
Merge(SubmitRecord other)
```

AST · строки 26–36

```
28 Если other.OriginalChangeNumber != -1
30   Записывает в OriginalChangeNumber значение other.OriginalChangeNumber
32 Если other.SubmittedChangeNumber != -1
34   Записывает в SubmittedChangeNumber значение other.SubmittedChangeNumber
```

<a id="sym-15804"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/SubmitRecord.cs, строка 42 · method

```
ToString()
```

AST · строки 42–45

```
44 Возвращает SubmittedChangeNumber.ToString()
```

<a id="sym-15805"></a>

## UndoRecord

Source/Programs/Shared/EpicGames.Perforce/Records/UndoRecord.cs, строка 43 · method

```
UndoRecord()
```

Границы Ctags · строки 43–49

```
45 Записывает в DepotFile значение null!
46 Записывает в ClientFile значение null!
47 Записывает в Action значение null!
48 Записывает в Type значение null!
```

<a id="sym-15806"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/UndoRecord.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает DepotFile
```

<a id="sym-15807"></a>

## UnshelveRecord

Source/Programs/Shared/EpicGames.Perforce/Records/UnshelveRecord.cs, строка 31 · method

```
UnshelveRecord()
```

Границы Ctags · строки 31–35

```
33 Записывает в DepotFile значение null!
34 Записывает в Action значение null!
```

<a id="sym-15808"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/UnshelveRecord.cs, строка 41 · method

```
ToString()
```

AST · строки 41–44

```
43 Возвращает DepotFile
```

<a id="sym-15809"></a>

## UserRecord

Source/Programs/Shared/EpicGames.Perforce/Records/UserRecord.cs, строка 64 · method

```
UserRecord()
```

Границы Ctags · строки 64–70

```
66 Записывает в UserName значение null!
67 Записывает в Email значение null!
68 Записывает в FullName значение null!
69 Записывает в Type значение null!
```

<a id="sym-15810"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/UserRecord.cs, строка 76 · method

```
ToString()
```

AST · строки 76–79

```
78 Возвращает FullName
```

<a id="sym-15811"></a>

## WhereRecord

Source/Programs/Shared/EpicGames.Perforce/Records/WhereRecord.cs, строка 37 · method

```
WhereRecord()
```

Границы Ctags · строки 37–42

```
39 Записывает в DepotFile значение null!
40 Записывает в ClientFile значение null!
41 Записывает в Path значение null!
```

<a id="sym-15812"></a>

## ToString

Source/Programs/Shared/EpicGames.Perforce/Records/WhereRecord.cs, строка 48 · method

```
ToString()
```

AST · строки 48–51

```
50 Возвращает DepotFile
```

<a id="sym-15813"></a>

## CloudStorage

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 64 · method

```
CloudStorage(IOptionsSnapshot<CloudStorageOptions> options, ILogger<CloudStorage> logger, IServiceProvider provider)
```

Границы Ctags · строки 64–69

```
66 Записывает в _options значение options
67 Записывает в _logger значение logger
68 Записывает в _provider значение provider
```

<a id="sym-15814"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 72 · method

```
LoginAsync(bool unattended = true, CloudBuildOptionsOverride? optionsOverride = null)
```

AST · строки 72–94

```
74 Если _options.Value.OidcTokenExePath == null && _options.Value.AccessToken == null
76   Возвращает ICloudStorage.LoggedInStatus.LoginNotConfigured
79 Если _options.Value.AccessToken != null
82   Возвращает ICloudStorage.LoggedInStatus.LoggedIn
85 Защищённый блок — try
87   Объявляет — string? _ = await GetAccessTokenAsync(unattended, optionsOverride);
89   Обработчик исключения — catch (NotLoggedInException)
91     Возвращает ICloudStorage.LoggedInStatus.InteractiveLoginRequired
93 Возвращает ICloudStorage.LoggedInStatus.LoggedIn
```

<a id="sym-15815"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 96 · method

```
GetAccessTokenAsync(bool unattended = true, CloudBuildOptionsOverride? optionsOverride = null)
```

AST · строки 96–145

```
98 Если _options.Value.AccessToken != null
100   Возвращает _options.Value.AccessToken
103 Если optionsOverride?.AccessToken != null
105   Возвращает optionsOverride.AccessToken
108 Если optionsOverride?.DefaultHost == null && optionsOverride?.OverrideHost == null && _options.Value.Host == null
110   Выбрасывает исключение — throw new CloudStorageException("No host configured");
113 Объявляет — Uri host = new(optionsOverride?.OverrideHost ?? optionsOverride?.DefaultHost ?? _options.Value.Host!);
116 Объявляет — ClientAuthConfigurationV1? authConfig = await ProviderConfigurationFactory.ReadRemoteAuthConfigurationAsync(host, ProviderConfigurationFactory.DefaultEncryptionKey);
117 Если authConfig?.DefaultProvider == null
119   Выбрасывает исключение — throw new CloudStorageException($"Failed to determine default auth provider from {host}");
122 Объявляет — IConfiguration config = ProviderConfigurationFactory.BindOptions(authConfig);
123 Объявляет — using ITokenStore tokenStore = _provider.GetService<ITokenStore>() ?? TokenStoreFactory.CreateTokenStore();
125 Объявляет — OidcTokenManager tokenManager = OidcTokenManager.CreateTokenManager(config, tokenStore);
127 Объявляет — bool allowInteractiveLogin = !unattended || _options.Value.AllowAuthPrompt;
128 Защищённый блок — try
130   Объявляет — IOidcTokenInfo tokenInfo = await tokenManager.GetAccessToken(authConfig.DefaultProvider);
132   Возвращает tokenInfo.AccessToken
134   Обработчик исключения — catch (NotLoggedInException)
136     Если !allowInteractiveLogin
138       Выбрасывает исключение — throw;
141     Объявляет — IOidcTokenInfo tokenInfo = await tokenManager.LoginAsync(authConfig.DefaultProvider);
143     Возвращает tokenInfo.AccessToken
```

<a id="sym-15816"></a>

## DownloadBuildAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 148 · method

```
DownloadBuildAsync(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 148–152

```
150 Объявляет — NamespaceId? ns = _options.Value.NamespaceId != null ? new NamespaceId(_options.Value.NamespaceId) : null;
151 Возвращает DownloadBuildAsync(ns, bucketId, buildId, outputDir, includeFiles, excludeFiles, downloadOptions, progress, optionsOverride, cancellationToken)
```

<a id="sym-15817"></a>

## DownloadBuildAsyncEx

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 155 · method

```
DownloadBuildAsyncEx(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<string>? includeFiles = null, List<string>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 155–159

```
157 Объявляет — NamespaceId? ns = _options.Value.NamespaceId != null ? new NamespaceId(_options.Value.NamespaceId) : null;
158 Возвращает DownloadBuildAsync(ns, bucketId, buildId, outputDir, includeFiles, excludeFiles, downloadOptions, progress, optionsOverride, cancellationToken)
```

<a id="sym-15818"></a>

## DownloadBuild

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 162 · method

```
DownloadBuild(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 162–165

```
164 Вызывает DownloadBuildAsync(bucketId, buildId, outputDir, includeFiles, excludeFiles, downloadOptions, progress, optionsOverride, cancellationToken).Wait(cancellationToken)
```

<a id="sym-15819"></a>

## DownloadBuildEx

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 168 · method

```
DownloadBuildEx(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<string>? includeFiles = null, List<string>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 168–171

```
170 Вызывает DownloadBuildAsyncEx(bucketId, buildId, outputDir, includeFiles, excludeFiles, downloadOptions, progress, optionsOverride, cancellationToken).Wait(cancellationToken)
```

<a id="sym-15820"></a>

## DownloadBuildFromUriAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 174 · method

```
DownloadBuildFromUriAsync(Uri uri, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 174–193

```
176 Объявляет — string path = uri.AbsolutePath;
178 Записывает в path значение path.Replace("api/v2/builds/", "", StringComparison.OrdinalIgnoreCase)
179 Объявляет — string[] components = path.Split('/', StringSplitOptions.RemoveEmptyEntries);
180 Если components.Length != 3
182   Вызывает _logger.LogError("Failed to base uri path {Uri}, did not match expected format of namespace/bucket/buildId", path)
183   Выбрасывает исключение — throw new ArgumentException("Uri did not match expected format of namespace/bucket/buildId", nameof(uri));
186 Объявляет — string namespaceId = components[0];
187 Объявляет — string bucketId = components[1];
188 Объявляет — string buildId = components[2];
190 Обновляет optionsOverride операцией ??= с new CloudBuildOptionsOverride()
191 Записывает в optionsOverride.DefaultHost значение uri.GetLeftPart(UriPartial.Authority)
192 Возвращает DownloadBuildAsync(new NamespaceId(namespaceId), new StringId(bucketId), CbObjectId.Parse(buildId), outputDir, includeFiles, excludeFiles, downloadOptions, progress, optionsOverride, cancellationToken)
```

<a id="sym-15821"></a>

## ToZenWildcard

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 230 · method

```
ToZenWildcard(DirectoryReference outputDirectory, FilePattern filePattern)
```

AST · строки 230–248

```
232 Вложенное определение — static IEnumerable<string> GetTokens(FilePattern pattern)
241 Объявляет — string s = Path.Combine(filePattern.BaseDirectory.MakeRelativeTo(outputDirectory), String.Join(String.Empty, GetTokens(filePattern)));
243 Если s.StartsWith(".\\", StringComparison.OrdinalIgnoreCase)
245   Записывает в s значение s.Replace(".\\", "", StringComparison.OrdinalIgnoreCase)
247 Возвращает s
```

<a id="sym-15822"></a>

## FindBuilds

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 251 · method

```
FindBuilds(Regex bucketRegex, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 251–363

```
253 Объявляет — string? ns = GetCurrentNamespace(optionsOverride);
254 Если ns == null
256   Выбрасывает исключение — throw new CloudStorageException("Unable to determine namespace to find builds for, make sure to set the default namespace or override it in the options override");
259 Объявляет — string tempInputFile = Path.Combine(Path.GetTempPath(), Path.GetRandomFileName());
260 Объявляет — string tempOutputFile = Path.Combine(Path.GetTempPath(), Path.GetRandomFileName());
261 Записывает в tempInputFile значение Path.ChangeExtension(tempInputFile, "cbo")
262 Записывает в tempOutputFile значение Path.ChangeExtension(tempOutputFile, "cbo")
263 Защищённый блок — try
266   Объявляет — CbWriter writer = new();
267   Вызывает writer.BeginObject()
268   Вызывает writer.WriteObject("query", query)
269   Вызывает writer.WriteString("bucketRegex", bucketRegex.ToString())
270   Если searchOptions != null
272     Объявляет — CloudBuildSearchOptions options = searchOptions;
273     Вызывает writer.BeginObject("options")
274     Если options.Skip.HasValue
276       Вызывает writer.WriteInteger("skip", options.Skip.Value)
278     Если options.Max.HasValue
280       Вызывает writer.WriteInteger("max", options.Max.Value)
282     Если options.Limit.HasValue
284       Вызывает writer.WriteInteger("limit", options.Limit.Value)
286     Если options.IncludeTTL.HasValue
288       Вызывает writer.WriteBool("includeTtl", options.IncludeTTL.Value)
290     Вызывает writer.EndObject()
292   Вызывает writer.EndObject()
294   Вызывает File.WriteAllBytes(tempInputFile, writer.ToByteArray())
296   Объявляет — string cmdline = $"builds list {_options.Value.GetHostCliArgs(optionsOverride)} --namespace {ns} --query-path \"{tempInputFile}\" --result-path \"{tempOutputFile}\"";
298   Объявляет — int exitCode = RunZenCliAsync(cmdline, optionsOverride: optionsOverride, cancellationToken: cancellationToken).Result;
300   Вызывает EnsureZenExitCodeSuccess(exitCode)
301   Объявляет — byte[] b = File.ReadAllBytes(tempOutputFile);
302   Объявляет — CbObject o = new(b);
304   Объявляет — bool partialResult = o["partialResult"].AsBool();
305   Если partialResult
308     Вызывает _logger.LogWarning("Partial request result, not returning all possible values. Try tweaking your search options to allow for scanning more objects, reducing the wide your search goes or implementing pagination")
311   Перебор — foreach (CbField result in o["results"].AsArray())
313     Объявляет — CbObject metadata = result["metadata"].AsObject();
314     Если metadata.Equals(CbObject.Empty)
317       Переходит к следующей итерации — continue;
320     Объявляет — string buildName = metadata["name"].AsString();
321     Объявляет — string bucketIdString = result["bucketId"].AsString();
322     Вызывает StringId.TryParse(new Utf8String(bucketIdString), 256, out StringId bucketId, out string? _)
323     Объявляет — string buildIdString = result["buildId"].AsString();
324     Объявляет — CbObjectId buildId = CbObjectId.Parse(buildIdString);
325     Объявляет — DateTime createdAt = metadata["createdAt"].IsDateTime() ? metadata["createdAt"].AsDateTime() : DateTime.Parse(metadata["createdAt"].AsString());
326     Объявляет — CbField commitField = metadata["commit"];
328     Объявляет — string? commit = null;
329     Если commitField.Equals(CbField.Empty)
332       Записывает в commit значение null
334     Иначе
334       Если commitField.IsInteger()
336         Записывает в commit значение commitField.AsInt64().ToString()
338       Иначе
338         Если commitField.IsFloat()
341           Записывает в commit значение ((long)commitField.AsDouble()).ToString()
343         Иначе
343           Если commitField.IsString()
345             Записывает в commit значение commitField.AsString()
348     Передаёт управление итератору — yield return new FindBuildResponse(buildName, buildId, bucketId, commit, createdAt, metadata);
351 finally
353   Если File.Exists(tempInputFile)
355     Вызывает File.Delete(tempInputFile)
358   Если File.Exists(tempOutputFile)
360     Вызывает File.Delete(tempOutputFile)
```

<a id="sym-15823"></a>

## FindBuildsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 366 · method

```
FindBuildsAsync(Regex bucketRegex, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, [EnumeratorCancellation] CancellationToken cancellationToken = default)
```

AST · строки 366–374

```
368 Операция — await Task.CompletedTask
370 Перебор — foreach (FindBuildResponse build in FindBuilds(bucketRegex, query, searchOptions, optionsOverride, cancellationToken))
372   Передаёт управление итератору — yield return build;
```

<a id="sym-15824"></a>

## BuildRegex

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 376 · method

```
BuildRegex(string project, string? type, string? branch)
```

AST · строки 376–390

```
378 Объявляет — string regex = ICloudStorage.SanitizeBucketValue(project);
379 Если !String.IsNullOrEmpty(type)
381   Обновляет regex операцией += с $"\\.{ICloudStorage.SanitizeBucketValue(type)}"
383 Если !String.IsNullOrEmpty(branch)
385   Обновляет regex операцией += с $"\\.{ICloudStorage.SanitizeBucketValue(branch)}"
388 Обновляет regex операцией += с "\\.*"
389 Возвращает new Regex(regex)
```

<a id="sym-15825"></a>

## FindBuildsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 393 · method

```
FindBuildsAsync(string project, string? type, string? branch, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 393–398

```
395 Объявляет — Regex regex = BuildRegex(project, type, branch);
397 Возвращает FindBuildsAsync(regex, query, searchOptions, optionsOverride, cancellationToken)
```

<a id="sym-15826"></a>

## FindBuilds

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 401 · method

```
FindBuilds(string project, string? type, string? branch, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 401–406

```
403 Объявляет — Regex regex = BuildRegex(project, type, branch);
405 Возвращает FindBuilds(regex, query, searchOptions, optionsOverride, cancellationToken)
```

<a id="sym-15827"></a>

## AsZenExitCodeValue

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 408 · method

```
AsZenExitCodeValue(int exitCode)
```

AST · строки 408–416

```
410 Если !Enum.IsDefined(typeof(ZenExitCodes), exitCode)
412   Выбрасывает исключение — throw new NotImplementedException($"Unknown zen exit code: {exitCode}");
415 Возвращает (ZenExitCodes)exitCode
```

<a id="sym-15828"></a>

## ListBuildContentsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 419 · method

```
ListBuildContentsAsync(StringId bucketId, CbObjectId buildId, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 419–516

```
421 Объявляет — string? ns = GetCurrentNamespace(optionsOverride);
422 Если ns == null
424   Выбрасывает исключение — throw new Exception("Unable to determine namespace, so unable to list contents");
427 Объявляет — string? hostString = optionsOverride?.OverrideHost ?? optionsOverride?.DefaultHost ?? _options.Value.Host;
428 Если String.IsNullOrEmpty(hostString)
430   Выбрасывает исключение — throw new ArgumentException("Expected host option to be set either in the global config or the per invocation options override to be able to list contents");
432 Объявляет — Uri host = new(hostString, UriKind.Absolute);
433 Объявляет — Uri uri = new(host,$"/api/v2/builds/{ns}/{bucketId}/{buildId}");
435 Объявляет — string tempOutputFile = Path.Combine(Path.GetTempPath(), Path.GetRandomFileName());
436 Записывает в tempOutputFile значение Path.ChangeExtension(tempOutputFile, "cbo")
438 Объявляет — CbObject o;
439 Защищённый блок — try
441   Объявляет — string cmdline = $"builds ls --cloud-url={uri} --result-path \"{tempOutputFile}\"";
442   Объявляет — int exitCode = await RunZenCliAsync(cmdline, optionsOverride: optionsOverride, cancellationToken: cancellationToken);
444   Вызывает EnsureZenExitCodeSuccess(exitCode)
446   Объявляет — byte[] b = await File.ReadAllBytesAsync(tempOutputFile, cancellationToken);
447   Записывает в o значение new(b)
449 finally
451   Если File.Exists(tempOutputFile)
453     Вызывает File.Delete(tempOutputFile)
457 Объявляет — CbField parts = o["parts"];
458 Если parts.Equals(CbField.Empty)
460   Выбрасывает исключение — throw new Exception("Failed to parse output file when listing content, unable to find parts field");
463 Объявляет — Dictionary<string, PartContents> partsDict = [];
465 Перебор — foreach (CbField part in parts.AsArray())
467   Объявляет — Dictionary<string, FileDescription> foundFiles = [];
469   Объявляет — CbObject objectPart = part.AsObject();
470   Объявляет — CbObjectId partId = objectPart["id"].AsObjectId();
471   Объявляет — string partName = objectPart["partName"].AsString();
472   Объявляет — ulong partSize = 0;
474   Перебор — foreach (CbField files in objectPart["files"].AsArray())
476     Объявляет — CbObject filesObject = files.AsObject();
477     Объявляет — string path = filesObject["path"].AsString();
479     Объявляет — CbField attributesField = filesObject.Find("attributes");
480     Объявляет — int attributes = 0;
481     Если !attributesField.Equals(CbField.Empty)
483       Записывает в attributes значение attributesField.AsInt32()
486     Объявляет — CbField modeField = filesObject.Find("mode");
487     Объявляет — int mode = 0;
488     Если !modeField.Equals(CbField.Empty)
490       Записывает в mode значение modeField.AsInt32()
492     Объявляет — ulong rawSize = filesObject["rawSize"].AsUInt64();
494     Объявляет — IoHash rawHash = IoHash.Zero;
496     Объявляет — CbField rawHashField = filesObject.Find("rawHash");
497     Если !rawHashField.Equals(CbField.Empty)
500       Записывает в rawHash значение rawHashField.AsHash()
502     Обновляет partSize операцией += с rawSize
503     Вызывает foundFiles.Add(path, new FileDescription {Attributes = attributes, RawHash = rawHash, Mode = mode, RawSize = rawSize})
506   Вызывает partsDict.Add(partName, new PartContents { PartId = partId, PartName = partName, TotalSize = partSize, Files = foundFiles })
515 Возвращает new BuildContents { Parts = partsDict }
```

<a id="sym-15829"></a>

## EnsureZenExitCodeSuccess

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 518 · method

```
EnsureZenExitCodeSuccess(int exitCode)
```

AST · строки 518–526

```
520 Если exitCode != 0
522   Объявляет — string msg = AsZenExitCodeValue(exitCode).ToString();
523   Вызывает _logger.LogError("Zen non-zero exit code {ExitCode} ({Message})", exitCode, msg)
524   Выбрасывает исключение — throw new CloudStorageException($"Zen exited with non-success exit code: {exitCode} ({msg})");
```

<a id="sym-15830"></a>

## Reconfigure

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 529 · method

```
Reconfigure(Action<CloudStorageOptions> action)
```

AST · строки 529–537

```
531 Вызывает action(_options.Value)
534 Вызывает Validator.ValidateObject(_options.Value, new ValidationContext(_options.Value), validateAllProperties: true)
536 Возвращает Task.CompletedTask
```

<a id="sym-15831"></a>

## ImportSnapshotAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 546 · method

```
ImportSnapshotAsync(string localFileName, string localRootPath, string engineDir, string cookedPlatformDir, bool forceImport = false, bool asyncImport = false, CancellationToken cancellationToken = default)
```

AST · строки 546–583

```
581 Операция — await Task.CompletedTask
582 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-15832"></a>

## RunZenCliAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 585 · method

```
RunZenCliAsync(string cmdline, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

AST · строки 585–708

```
587 Объявляет — FileReference zenExe = _options.Value.ZenExePath!;
589 Объявляет — string? accessToken = _options.Value.AccessToken;
590 Если _options.Value.FetchAccessTokenInProcess
592   Записывает в accessToken значение await GetAccessTokenAsync(unattended: true, optionsOverride)
596 Объявляет — Dictionary<string, string>? env = null;
597 Если !String.IsNullOrEmpty(accessToken)
599   Обновляет cmdline операцией += с " --access-token-env UE_CloudDataCacheAccessToken "
601   Записывает в env значение []
603   Перебор — foreach (DictionaryEntry entry in Environment.GetEnvironmentVariables())
605     Если entry is { Key: string k, Value: string v }
607       Записывает в env[k] значение v
611   Вызывает env.Add("UE_CloudDataCacheAccessToken", accessToken)
613 Иначе
613   Если _options.Value.OidcTokenExePath != null
615     Объявляет — string unattendedOption = _options.Value.AllowAuthPrompt ? "--oidctoken-exe-unattended=true" : "";
616     Обновляет cmdline операцией += с $" --oidctoken-exe-path=\"{_options.Value.OidcTokenExePath}\" {unattendedOption}"
620 Если progress != null
622   Обновляет cmdline операцией += с " --log-progress"
625 Иначе
627   Обновляет cmdline операцией += с " --plain-progress"
630 Вызывает _logger.Log(LogLevel.Information, "Running: {App} with {CommandLine}", zenExe.FullName, cmdline)
632 Объявляет — ILogger? zenLogger = null;
634 Если _options.Value.EchoZenCliToLog && optionsOverride?.EchoLogger == null
636   Объявляет — ILoggerFactory loggerFactory = _provider.GetRequiredService<ILoggerFactory>();
637   Записывает в zenLogger значение loggerFactory.CreateLogger("ZenCli")
639 Иначе
639   Если _options.Value.EchoZenCliToLog
641     Записывает в zenLogger значение optionsOverride?.EchoLogger
644 Если _options.Value.EchoZenCliToStdout && _options.Value.WriteLogEventStatements
647   Вызывает Console.WriteLine("<-- Suspend Log Parsing -->")
650 Защищённый блок — try
652   Объявляет — const int WarnAtAttempts = 2;
654   Объявляет — int[] waitDurationSeconds = [60, 300, 900, 3600];
655   Объявляет — int maxRetryAttempts = waitDurationSeconds.Length;
657   Цикл — for (int retryAttempt = 0; retryAttempt < maxRetryAttempts; retryAttempt++)
659     Объявляет — int exitCode = await RunProcessAsync(zenExe.FullName, cmdline, env: env, echoStdout: _options.Value.EchoZenCliToStdout, echoLogger: zenLogger, progress: progress, cancellationToken: cancellationToken);
661     Объявляет — int waitDuration = waitDurationSeconds[retryAttempt];
663     Объявляет — ZenExitCodes zenExitCode = AsZenExitCodeValue(exitCode);
665     Если zenExitCode is ZenExitCodes.HttpServiceUnavailable or ZenExitCodes.HttpBadGateway or ZenExitCodes.HttpGatewayTimeout or ZenExitCodes.HttpTimeout
667       Если retryAttempt + 1 == maxRetryAttempts
670         Вызывает _logger.LogError("Zen returned http status code {ExitCode}({ExitCodeMessage}) after {RetryAttempts} retries. Giving up.", exitCode, AsZenExitCodeValue(exitCode), retryAttempt)
676       Иначе
677         Если retryAttempt + 1 == WarnAtAttempts
679           Вызывает _logger.LogWarning( "Zen returned http status code {ExitCode}({ExitCodeMessage}) after {RetryAttempts} retries. This is a indication of an infrastructure issue.", exitCode, AsZenExitCodeValue(exitCode), retryAttempt)
684         Иначе
685           Вызывает _logger.LogInformation( "Http Status code {ExitCode}({ExitCodeMessage}) returned from zen. Waiting {WaitDuration}s before trying.", exitCode, AsZenExitCodeValue(exitCode), waitDuration)
690         Операция — await Task.Delay(TimeSpan.FromSeconds(waitDuration), cancellationToken)
691         Переходит к следующей итерации — continue;
695     Возвращает exitCode
698   Выбрасывает исключение — throw new CloudStorageException($"Failed to run zen cli, gave up after {maxRetryAttempts} attempts");
700 finally
702   Если _options.Value.EchoZenCliToStdout && _options.Value.WriteLogEventStatements
705     Вызывает Console.WriteLine("<-- Resume Log Parsing -->")
```

<a id="sym-15833"></a>

## RunProcessAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 710 · method

```
RunProcessAsync(string cmd, string arguments, string? workingDirectory = null, Dictionary<string, string>? env = null, IProgress<(float, string)>? progress = null, bool echoStdout = false, ILogger? echoLogger = null, CancellationToken cancellationToken = default)
```

AST · строки 710–750

```
712 Объявляет — using ManagedProcessGroup managedProcessGroup = new();
713 Объявляет — using ManagedProcess managedProcess = new(managedProcessGroup, cmd, arguments, workingDirectory, env, ProcessPriorityClass.Normal, flags: ManagedProcessFlags.MergeOutputPipes);
715 Вызывает _options.Value.OnProcessCreated?.Invoke(managedProcess)
717 Объявляет — ProgressValue progressValue = new();
718 Цикл с условием — while (managedProcess.TryReadLine(out string? line, cancellationToken))
720   Если progress != null && line.StartsWith(ProgressTextReader.DirectivePrefix, StringComparison.Ordinal)
722     Записывает в line значение ProgressTextReader.ParseLine(line, progressValue)
723     Вызывает progress.Report((progressValue.Current.Item2, progressValue.Current.Item1))
725     Если String.IsNullOrEmpty(line)
728       Переходит к следующей итерации — continue;
732   Если echoLogger != null
734     Вызывает EchoToLogger(echoLogger, line)
736   Если echoStdout
738     Вызывает Console.WriteLine(line)
742 Вызывает cancellationToken.ThrowIfCancellationRequested()
744 Операция — await managedProcess.WaitForExitAsync(cancellationToken)
745 Вызывает _options.Value.OnProcessExited?.Invoke(managedProcess)
747 Вызывает cancellationToken.ThrowIfCancellationRequested()
749 Возвращает managedProcess.ExitCode
```

<a id="sym-15834"></a>

## EchoToLogger

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorage.cs, строка 752 · method

```
EchoToLogger(ILogger zenLogger, string line)
```

AST · строки 752–781

```
755 Объявляет — Match match = s_logLinePattern.Match(line);
756 Если match.Success
761   Объявляет — string message = match.Groups["message"].Value;
763   Объявляет — LogLevel level = match.Groups["severity"].Value switch { "error" => LogLevel.Error, "warning" => LogLevel.Warning, _ => LogLevel.Information, };
770   Операция — #pragma warning disable CA2254
771   Вызывает zenLogger.Log(level, message)
772   Операция — #pragma warning restore CA2254
775 Иначе
777   Операция — #pragma warning disable CA2254
778   Вызывает zenLogger.LogInformation(line)
779   Операция — #pragma warning restore CA2254
```

<a id="sym-15835"></a>

## AddCloudStorage

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageExtensions.cs, строка 17 · method

```
AddCloudStorage(this IServiceCollection serviceCollection)
```

AST · строки 17–25

```
22 Вызывает serviceCollection.AddTransient<ICloudStorage, CloudStorage>()
24 Вызывает serviceCollection.AddOptions<CloudStorageOptions>()
```

<a id="sym-15836"></a>

## AddCloudStorage

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageExtensions.cs, строка 32 · method

```
AddCloudStorage(this IServiceCollection serviceCollection, Action<CloudStorageOptions> configureCloudStorage)
```

AST · строки 32–36

```
34 Вызывает serviceCollection.Configure(configureCloudStorage)
35 Вызывает AddCloudStorage(serviceCollection)
```

<a id="sym-15837"></a>

## CloudStorageQueryBuilder

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 20 · method

```
CloudStorageQueryBuilder()
```

Границы Ctags · строки 20–24

```
23 Вызывает _writer.BeginObject()
```

<a id="sym-15838"></a>

## Equals

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 32 · method

```
Equals(string fieldName, T value)
```

AST · строки 32–39

```
34 Вызывает ThrowOnLocked()
36 Вызывает _writer.BeginObject(fieldName)
37 Вызывает WriteValue("$eq", value)
38 Вызывает _writer.EndObject()
```

<a id="sym-15839"></a>

## NotEquals

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 47 · method

```
NotEquals(string fieldName, T value)
```

AST · строки 47–54

```
49 Вызывает ThrowOnLocked()
51 Вызывает _writer.BeginObject(fieldName)
52 Вызывает WriteValue("$neq", value)
53 Вызывает _writer.EndObject()
```

<a id="sym-15840"></a>

## LessThen

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 62 · method

```
LessThen(string fieldName, T value)
```

AST · строки 62–69

```
64 Вызывает ThrowOnLocked()
66 Вызывает _writer.BeginObject(fieldName)
67 Вызывает WriteValue("$lt", value)
68 Вызывает _writer.EndObject()
```

<a id="sym-15841"></a>

## LessThenOrEqual

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 77 · method

```
LessThenOrEqual(string fieldName, T value)
```

AST · строки 77–84

```
79 Вызывает ThrowOnLocked()
81 Вызывает _writer.BeginObject(fieldName)
82 Вызывает WriteValue("$lte", value)
83 Вызывает _writer.EndObject()
```

<a id="sym-15842"></a>

## GreaterThen

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 92 · method

```
GreaterThen(string fieldName, T value)
```

AST · строки 92–99

```
94 Вызывает ThrowOnLocked()
96 Вызывает _writer.BeginObject(fieldName)
97 Вызывает WriteValue("$gt", value)
98 Вызывает _writer.EndObject()
```

<a id="sym-15843"></a>

## GreaterThenOrEqual

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 107 · method

```
GreaterThenOrEqual(string fieldName, T value)
```

AST · строки 107–114

```
109 Вызывает ThrowOnLocked()
111 Вызывает _writer.BeginObject(fieldName)
112 Вызывает WriteValue("$gte", value)
113 Вызывает _writer.EndObject()
```

<a id="sym-15844"></a>

## In

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 122 · method

```
In(string fieldName, IEnumerable<T> values)
```

AST · строки 122–134

```
124 Вызывает ThrowOnLocked()
126 Вызывает _writer.BeginObject(fieldName)
127 Вызывает _writer.BeginArray("$in")
128 Перебор — foreach (T value in values)
130   Вызывает WriteValue(null, value)
132 Вызывает _writer.EndArray()
133 Вызывает _writer.EndObject()
```

<a id="sym-15845"></a>

## NotIn

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 142 · method

```
NotIn(string fieldName, IEnumerable<T> values)
```

AST · строки 142–154

```
144 Вызывает ThrowOnLocked()
146 Вызывает _writer.BeginObject(fieldName)
147 Вызывает _writer.BeginArray("$nin")
148 Перебор — foreach (T value in values)
150   Вызывает WriteValue(null, value)
152 Вызывает _writer.EndArray()
153 Вызывает _writer.EndObject()
```

<a id="sym-15846"></a>

## Done

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 160 · method

```
Done()
```

AST · строки 160–171

```
162 Если _generatedObject != null
164   Возвращает _generatedObject
167 Вызывает _writer.EndObject()
168 Записывает в _generatedObject значение _writer.ToObject()
170 Возвращает _generatedObject
```

<a id="sym-15847"></a>

## WriteValue

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 173 · method

```
WriteValue(string? fieldName, T value)
```

AST · строки 173–190

```
175 Объявляет — CbConverter<T> converter = CbConverter.GetConverter<T>();
177 Если converter == null
179   Выбрасывает исключение — throw new NotImplementedException($"Failed to find a converter for type \"{typeof(T)}\", you may want to try to use a basic type like string");
182 Если fieldName != null
184   Вызывает converter.WriteNamed(_writer, fieldName, value)
187 Иначе
188   Вызывает converter.Write(_writer, value)
```

<a id="sym-15848"></a>

## ThrowOnLocked

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/CloudStorageQueryBuilder.cs, строка 192 · method

```
ThrowOnLocked()
```

AST · строки 192–198

```
194 Если _generatedObject != null
196   Выбрасывает исключение — throw new Exception("Query builder is locked, more filters can not be added after the object has been fetched");
```

<a id="sym-15849"></a>

## FindBuildResponse

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 28 · method

```
FindBuildResponse( string Name, CbObjectId BuildId, StringId BucketId, string? Commit, DateTime CreatedAt, CbObject Metadata)
```

Границы Ctags с фрагментами · строки 28–65

```
39 Объявляет — public CbObjectId BuildId
39 Фрагмент с неоднозначным синтаксисом — get
39 Операция — ;
39 Фрагмент с неоднозначным синтаксисом — init
39 Операция — ;
39 Записывает в  значение BuildId
44 Объявляет — public StringId BucketId
44 Фрагмент с неоднозначным синтаксисом — get
44 Операция — ;
44 Фрагмент с неоднозначным синтаксисом — init
44 Операция — ;
44 Записывает в  значение BucketId
49 Объявляет — public string? Commit
49 Фрагмент с неоднозначным синтаксисом — get
49 Операция — ;
49 Фрагмент с неоднозначным синтаксисом — init
49 Операция — ;
49 Записывает в  значение Commit
54 Объявляет — public string Name
54 Фрагмент с неоднозначным синтаксисом — get
54 Операция — ;
54 Фрагмент с неоднозначным синтаксисом — init
54 Операция — ;
54 Записывает в  значение Name
59 Объявляет — public DateTime CreatedAt
59 Фрагмент с неоднозначным синтаксисом — get
59 Операция — ;
59 Фрагмент с неоднозначным синтаксисом — init
59 Операция — ;
59 Записывает в  значение CreatedAt
64 Объявляет — public CbObject Metadata
64 Фрагмент с неоднозначным синтаксисом — get
64 Операция — ;
64 Фрагмент с неоднозначным синтаксисом — init
64 Операция — ;
64 Записывает в  значение Metadata
```

<a id="sym-15850"></a>

## PartContents

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 70 · method

```
PartContents(string PartName, CbObjectId PartId, ulong TotalSize, Dictionary<string, FileDescription> Files)
```

Границы Ctags с фрагментами · строки 70–91

```
75 Объявляет — public required string PartName
75 Фрагмент с неоднозначным синтаксисом — get
75 Операция — ;
75 Фрагмент с неоднозначным синтаксисом — init
75 Операция — ;
75 Записывает в  значение PartName
80 Объявляет — public CbObjectId PartId
80 Фрагмент с неоднозначным синтаксисом — get
80 Операция — ;
80 Фрагмент с неоднозначным синтаксисом — init
80 Операция — ;
80 Записывает в  значение PartId
85 Объявляет — public required ulong TotalSize
85 Фрагмент с неоднозначным синтаксисом — get
85 Операция — ;
85 Фрагмент с неоднозначным синтаксисом — init
85 Операция — ;
85 Записывает в  значение TotalSize
90 Объявляет — public required Dictionary<string, FileDescription> Files
90 Фрагмент с неоднозначным синтаксисом — get
90 Операция — ;
90 Фрагмент с неоднозначным синтаксисом — init
90 Операция — ;
90 Записывает в  значение Files
```

<a id="sym-15851"></a>

## FileDescription

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 96 · method

```
FileDescription(IoHash RawHash, ulong RawSize, int Attributes, int Mode)
```

Границы Ctags с фрагментами · строки 96–117

```
101 Объявляет — public required IoHash RawHash
101 Фрагмент с неоднозначным синтаксисом — get
101 Операция — ;
101 Фрагмент с неоднозначным синтаксисом — init
101 Операция — ;
101 Записывает в  значение RawHash
106 Объявляет — public required ulong RawSize
106 Фрагмент с неоднозначным синтаксисом — get
106 Операция — ;
106 Фрагмент с неоднозначным синтаксисом — init
106 Операция — ;
106 Записывает в  значение RawSize
111 Объявляет — public required int Attributes
111 Фрагмент с неоднозначным синтаксисом — get
111 Операция — ;
111 Фрагмент с неоднозначным синтаксисом — init
111 Операция — ;
111 Записывает в  значение Attributes
116 Объявляет — public required int Mode
116 Фрагмент с неоднозначным синтаксисом — get
116 Операция — ;
116 Фрагмент с неоднозначным синтаксисом — init
116 Операция — ;
116 Записывает в  значение Mode
```

<a id="sym-15852"></a>

## CloudStorageException

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 238 · method

```
CloudStorageException(string msg)
```

Комментарий исходника

```
<summary>
General exception thrown from Cloud Storage
</summary>
<param name="msg">Error message</param>
```

<a id="sym-15853"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 271 · method

```
LoginAsync(bool unattended = true, CloudBuildOptionsOverride? optionsOverride = null)
```

Комментарий исходника

```
<summary>
Login against cloud storage, will trigger an interactive login unless set to unattended
</summary>
<param name="unattended">Set as false to allow interactive logins</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<returns></returns>
```

<a id="sym-15854"></a>

## DownloadBuildAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 286 · method

```
DownloadBuildAsync(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Download a build using all the required fields
</summary>
<param name="bucketId">The bucket</param>
<param name="buildId">The id of the build</param>
<param name="outputDir">The directory to write the build to</param>
<param name="includeFiles">List of file patterns of files to download, if specified only files matching these patterns are downloaded</param>
<param name="excludeFiles">List of file patterns to exclude. If combined with include files these apply after the include files</param>
<param name="downloadOptions">Advanced options for reconfiguring the download</param>
<param name="progress">Progress reporting</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15855"></a>

## DownloadBuildAsyncEx

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 300 · method

```
DownloadBuildAsyncEx(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<string>? includeFiles = null, List<string>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Download a build using all the required fields. Ex: Pass file patterns as strings directly to <paramref name="includeFiles"/> and <paramref name="excludeFiles"/> params.
</summary>
<param name="bucketId">The bucket</param>
<param name="buildId">The id of the build</param>
<param name="outputDir">The directory to write the build to</param>
<param name="includeFiles">List of file patterns of files to download, if specified only files matching these patterns are downloaded</param>
<param name="excludeFiles">List of file patterns to exclude. If combined with include files these apply after the include files</param>
<param name="downloadOptions">Advanced options for reconfiguring the download</param>
<param name="progress">Progress reporting</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
```

<a id="sym-15856"></a>

## DownloadBuild

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 315 · method

```
DownloadBuild(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Download a build using all the required fields
</summary>
<param name="bucketId">The bucket</param>
<param name="buildId">The id of the build</param>
<param name="outputDir">The directory to write the build to</param>
<param name="includeFiles">List of file patterns of files to download, if specified only files matching these patterns are downloaded</param>
<param name="excludeFiles">List of file patterns to exclude. If combined with include files these apply after the include files</param>
<param name="downloadOptions">Advanced options for reconfiguring the download</param>
<param name="progress">Progress reporting</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15857"></a>

## DownloadBuildEx

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 330 · method

```
DownloadBuildEx(StringId bucketId, CbObjectId buildId, DirectoryReference outputDir, List<string>? includeFiles = null, List<string>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Download a build using all the required fields. Ex: Pass file patterns as strings directly to <paramref name="includeFiles"/> and <paramref name="excludeFiles"/> params.
</summary>
<param name="bucketId">The bucket</param>
<param name="buildId">The id of the build</param>
<param name="outputDir">The directory to write the build to</param>
<param name="includeFiles">List of file patterns of files to download, if specified only files matching these patterns are downloaded</param>
<param name="excludeFiles">List of file patterns to exclude. If combined with include files these apply after the include files</param>
<param name="downloadOptions">Advanced options for reconfiguring the download</param>
<param name="progress">Progress reporting</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15858"></a>

## DownloadBuildFromUriAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 344 · method

```
DownloadBuildFromUriAsync(Uri uri, DirectoryReference outputDir, List<FilePattern>? includeFiles = null, List<FilePattern>? excludeFiles = null, CloudBuildDownloadOptions? downloadOptions = null, IProgress<(float, string)>? progress = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Download a build using a single uri value that encodes everything needed to locate the build
</summary>
<param name="uri">The uri to download from</param>
<param name="outputDir">The directory to write the build to</param>
<param name="includeFiles">List of file patterns of files to download, if specified only files matching these patterns are downloaded</param>
<param name="excludeFiles">List of file patterns to exclude. If combined with include files these apply after the include files</param>
<param name="downloadOptions">Advanced options for reconfiguring the download</param>
<param name="progress">Progress reporting</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15859"></a>

## FindBuildsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 355 · method

```
FindBuildsAsync(Regex bucketRegex, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Search for builds in UE Cloud Storage using a regular expression to describe which buckets the build might be in
</summary>
<param name="bucketRegex">A regex that describe which buckets the build might be in</param>
<param name="query">CbObject that describes the query, see UE Cloud Storage documentation</param>
<param name="searchOptions">Optional set of options for the search</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15860"></a>

## FindBuilds

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 366 · method

```
FindBuilds(Regex bucketRegex, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Search for builds in UE Cloud Storage using a regular expression to describe which buckets the build might be in
</summary>
<param name="bucketRegex">A regex that describe which buckets the build might be in</param>
<param name="query">CbObject that describes the query, see UE Cloud Storage documentation</param>
<param name="searchOptions">Optional set of options for the search</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15861"></a>

## FindBuildsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 379 · method

```
FindBuildsAsync(string project, string? type, string? branch, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Search for builds in UE Cloud Storage using common components
</summary>
<param name="project">The project you are searching builds for</param>
<param name="type">The type of build you are searching for, if omitted all types are considered</param>
<param name="branch">The branch you which to search, if omitted all branches are searched</param>
<param name="query">CbObject that describes the query, see UE Cloud Storage documentation</param>
<param name="searchOptions">Optional set of options for the search</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15862"></a>

## FindBuilds

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 392 · method

```
FindBuilds(string project, string? type, string? branch, CbObject query, CloudBuildSearchOptions? searchOptions = null, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Search for builds in UE Cloud Storage using common components
</summary>
<param name="project">The project you are searching builds for</param>
<param name="type">The type of build you are searching for, if omitted all types are considered</param>
<param name="branch">The branch you which to search, if omitted all branches are searched</param>
<param name="query">CbObject that describes the query, see UE Cloud Storage documentation</param>
<param name="searchOptions">Optional set of options for the search</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15863"></a>

## ListBuildContentsAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 402 · method

```
ListBuildContentsAsync(StringId bucketId, CbObjectId buildId, CloudBuildOptionsOverride? optionsOverride = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
List the contents of a build
</summary>
<param name="bucketId">The bucket the build is in</param>
<param name="buildId">The unique id of the build</param>
<param name="optionsOverride">Optional per invocation overrides of options</param>
<param name="cancellationToken">A cancellation token</param>
<returns></returns>
```

<a id="sym-15864"></a>

## Reconfigure

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 409 · method

```
Reconfigure(Action<CloudStorageOptions> action)
```

Комментарий исходника

```
<summary>
Override the configuration of this instance of cloud storage, mostly useful if you get configuration from another source then the default inis / environment variables
</summary>
<param name="action">Action that reconfigures the options</param>
<returns></returns>
```

<a id="sym-15865"></a>

## SanitizeBucketValue

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 416 · method

```
SanitizeBucketValue(string s)
```

AST · строки 416–425

```
419 Записывает в s значение s.ToLower()
421 Записывает в s значение s.TrimStart('+')
422 Записывает в s значение s.Replace("+", "-", StringComparison.OrdinalIgnoreCase)
424 Возвращает s.Replace(".", "-", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-15866"></a>

## ImportSnapshotAsync

Source/Programs/Shared/EpicGames.ProjectStore/CloudStorage/ICloudStorage.cs, строка 445 · method

```
ImportSnapshotAsync(string localFileName, string localRootPath, string engineDir, string cookedPlatformDir, bool forceImport = false, bool asyncImport = false, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Import a snapshot to the local zen
</summary>
<param name="localFileName"></param>
<param name="localRootPath"></param>
<param name="engineDir"></param>
<param name="cookedPlatformDir"></param>
<param name="forceImport"></param>
<param name="asyncImport"></param>
<param name="cancellationToken"></param>
<returns></returns>
```

<a id="sym-15867"></a>

## BuildIndexException

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 108 · method

```
BuildIndexException()
```

Границы Ctags · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-15868"></a>

## BuildIndexException

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 113 · method

```
BuildIndexException(string message)
```

Границы Ctags · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-15869"></a>

## BuildIndexException

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 118 · method

```
BuildIndexException(string message, Exception innerException)
```

Границы Ctags · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-15870"></a>

## RunAppDelegate

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 130 · method

```
RunAppDelegate(string app, string commandLine)
```

Явное объявление · строки 130–130

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-15871"></a>

## Build

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 151 · method

```
Build(RunAppDelegate runApp)
```

Границы Ctags · строки 151–154

```
153 Записывает в RunApp значение runApp
```

<a id="sym-15872"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 163 · method

```
Import(FileReference projectFile, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

Явное объявление · строки 163–163

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15873"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 175 · method

```
Import(FileReference projectFile, DirectoryReference rootDirectory, DirectoryReference engineDirectory, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

Явное объявление · строки 175–175

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15874"></a>

## GetChangelist

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 180 · method

```
GetChangelist()
```

Явное объявление · строки 180–180

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15875"></a>

## GetHostAddresses

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 182 · method

```
GetHostAddresses()
```

AST · строки 182–185

```
184 Возвращает [.. Dns.GetHostAddresses("", System.Net.Sockets.AddressFamily.InterNetwork).Select(addr => addr.ToString())]
```

<a id="sym-15876"></a>

## GetDefaultJsonSerializerOptions

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 190 · method

```
GetDefaultJsonSerializerOptions()
```

AST · строки 190–200

```
192 Объявляет — JsonSerializerOptions options = new();
193 Записывает в options.AllowTrailingCommas значение true
194 Записывает в options.ReadCommentHandling значение JsonCommentHandling.Skip
195 Записывает в options.PropertyNameCaseInsensitive значение true
196 Записывает в options.PropertyNamingPolicy значение new LowerCaseNamingPolicy()
197 Вызывает options.Converters.Add(new JsonStringEnumConverter())
198 Записывает в options.NumberHandling значение JsonNumberHandling.AllowReadingFromString
199 Возвращает options
```

<a id="sym-15877"></a>

## ConvertName

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 204 · method

```
ConvertName(string name)
```

AST · строки 204–204

```
204 Результат выражения — name.ToLower()
```

<a id="sym-15878"></a>

## GetProjectID

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 216 · method

```
GetProjectID(FileReference projectFile)
```

AST · строки 216–224

```
218 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(projectFile.FullName.Replace("\\", "/", StringComparison.InvariantCulture));
219 Объявляет — byte[] hashed = System.Security.Cryptography.MD5.HashData(bytes);
221 Объявляет — string hexString = Convert.ToHexString(hashed).ToLowerInvariant();
223 Возвращает projectFile.GetFileNameWithoutAnyExtensions() + "." + hexString.Substring(0, 8)
```

<a id="sym-15879"></a>

## CreateProject

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 230 · method

```
CreateProject(FileReference projectFile)
```

AST · строки 230–233

```
232 Вызывает CreateProject(projectFile, Unreal.RootDirectory, Unreal.EngineDirectory)
```

<a id="sym-15880"></a>

## CreateProject

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 241 · method

```
CreateProject(FileReference projectFile, DirectoryReference rootDirectory, DirectoryReference engineDirectory)
```

AST · строки 241–248

```
243 Объявляет — string projectId = GetProjectID(projectFile);
244 Объявляет — StringBuilder projectCreateCommandLine = new();
245 Вызывает projectCreateCommandLine.AppendFormat("project-create --force-update {0} {1} {2} {3} {4}", projectId, rootDirectory.FullName, engineDirectory.FullName, projectFile.Directory.FullName, projectFile.FullName)
247 Вызывает RunApp(GetZenExecutable(engineDirectory).FullName, projectCreateCommandLine.ToString())
```

<a id="sym-15881"></a>

## GetZenExecutable

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 253 · method

```
GetZenExecutable(DirectoryReference engineDirectory)
```

AST · строки 253–259

```
255 Объявляет — string platform = (OperatingSystem.IsWindows() ? "Win64" : (OperatingSystem.IsMacOS() ? "Mac" : "Linux"));
258 Возвращает new FileReference(Path.Combine(engineDirectory.FullName, "Binaries", platform, String.Format("zen{0}", RuntimePlatform.ExeExtension)))
```

<a id="sym-15882"></a>

## GetZenHostAuth

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 266 · method

```
GetZenHostAuth()
```

AST · строки 266–313

```
268 Защищённый блок — try
270   Объявляет — string? authJson = null;
271   Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
273     Объявляет — using Microsoft.Win32.RegistryKey? key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Epic Games\Zen");
274     Записывает в authJson значение key?.GetValue("HostAuth") as string
277   Иначе
283     Объявляет — string appSettingsDir;
284     Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
286       Записывает в appSettingsDir значение Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Library", "Application Support", "Epic")
290     Иначе
291       Записывает в appSettingsDir значение Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".config", "Epic")
295     Объявляет — string iniPath = Path.Combine(appSettingsDir, "Epic Games", "KeyValueStore.ini");
296     Если File.Exists(iniPath)
298       Записывает в authJson значение ReadIniValue(iniPath, "Zen", "HostAuth")
302   Если !String.IsNullOrEmpty(authJson)
304     Объявляет — using JsonDocument doc = JsonDocument.Parse(authJson);
305     Возвращает doc.RootElement.Clone()
308   Обработчик исключения — catch
312 Возвращает null
```

<a id="sym-15883"></a>

## ReadIniValue

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 321 · method

```
ReadIniValue(string iniPath, string sectionName, string keyName)
```

AST · строки 321–348

```
323 Объявляет — bool inSection = false;
324 Объявляет — string sectionHeader = $"[{sectionName}]";
325 Перебор — foreach (string rawLine in File.ReadLines(iniPath))
327   Объявляет — string line = rawLine.Trim();
328   Если line.StartsWith('[')
330     Записывает в inSection значение String.Equals(line, sectionHeader, StringComparison.OrdinalIgnoreCase)
331     Переходит к следующей итерации — continue;
333   Если inSection
335     Объявляет — int eqIndex = line.IndexOf('=', StringComparison.Ordinal);
336     Если eqIndex > 0 && String.Equals(line.Substring(0, eqIndex), keyName, StringComparison.OrdinalIgnoreCase)
338       Объявляет — string raw = line.Substring(eqIndex + 1);
339       Если raw.Length >= 2 && raw[0] == '"' && raw[^1] == '"'
341         Возвращает UnescapeIniQuotedString(raw.AsSpan(1, raw.Length - 2))
343       Возвращает raw
347 Возвращает null
```

<a id="sym-15884"></a>

## UnescapeIniQuotedString

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 353 · method

```
UnescapeIniQuotedString(ReadOnlySpan<char> value)
```

AST · строки 353–376

```
355 Объявляет — StringBuilder sb = new(value.Length);
356 Цикл — for (int i = 0; i < value.Length; i++)
358   Если value[i] != '\\' || i + 1 >= value.Length
360     Вызывает sb.Append(value[i])
361     Переходит к следующей итерации — continue;
363   Объявляет — char esc = value[++i];
364   Выбор ветви — switch (esc)
365     Операция — { case '\\': sb.Append('\\'); break; case '"': sb.Append('"'); break; case '\'': sb.Append('\''); break; case 'n': sb.Append('\n'); break; case 'r': sb.Append('\r'); break; case 't': sb.Append('\t'); break; default: sb.Append('\\'); sb.Append(esc); break; }
375 Возвращает sb.ToString()
```

<a id="sym-15885"></a>

## WriteProjectStoreFile

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 384 · method

```
WriteProjectStoreFile(string projectId, string platform, DirectoryReference platformCookDirectory)
```

AST · строки 384–407

```
386 Если !DirectoryReference.Exists(platformCookDirectory)
388   Вызывает DirectoryReference.CreateDirectory(platformCookDirectory)
391 Объявляет — FileReference projectStoreFile = new(Path.Combine(platformCookDirectory.FullName, "ue.projectstore"));
393 Объявляет — ProjectStoreData data = new();
394 Записывает в data.ZenServer значение new ZenServerStoreData()
395 Записывает в data.ZenServer.IsLocalHost значение true
396 Записывает в data.ZenServer.HostName значение "[::1]"
397 Записывает в data.ZenServer.HostPort значение 8558
398 Записывает в data.ZenServer.HostAuth значение GetZenHostAuth()
399 Записывает в data.ZenServer.ProjectId значение projectId
400 Записывает в data.ZenServer.OplogId значение platform
401 Вызывает data.ZenServer.RemoteHostNames.AddRange(GetHostAddresses())
403 Объявляет — string json = JsonSerializer.Serialize(data, GetDefaultJsonSerializerOptions());
404 Вызывает FileReference.WriteAllText(projectStoreFile, json)
406 Возвращает projectStoreFile
```

<a id="sym-15886"></a>

## LoadSnapshotDescriptors

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 513 · method

```
LoadSnapshotDescriptors(string snapshotDescriptorJSON)
```

AST · строки 513–522

```
515 Объявляет — SnapshotDescriptorCollection? jsonDescriptors = JsonSerializer.Deserialize<SnapshotDescriptorCollection>(snapshotDescriptorJSON, GetDefaultJsonSerializerOptions());
516 Если jsonDescriptors == null || jsonDescriptors.Snapshots == null
518   Выбрасывает исключение — throw new BuildIndexException("Failed to deserialize snapshot descriptors");
521 Вызывает _snapshotDescriptors.Snapshots.AddRange(jsonDescriptors.Snapshots)
```

<a id="sym-15887"></a>

## FileshareBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 530 · method

```
FileshareBuild(string snapshotDescriptorJSON, int changelist, RunAppDelegate runApp)
```

Границы Ctags · строки 530–535

```
533 Записывает в _changelist значение changelist
534 Вызывает LoadSnapshotDescriptors(snapshotDescriptorJSON)
```

<a id="sym-15888"></a>

## FileshareBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 543 · method

```
FileshareBuild(FileReference snapshotDescriptor, int changelist, RunAppDelegate runApp)
```

Границы Ctags · строки 543–549

```
546 Записывает в _changelist значение changelist
547 Объявляет — string data = FileReference.ReadAllText(snapshotDescriptor);
548 Вызывает LoadSnapshotDescriptors(data)
```

<a id="sym-15889"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 552 · method

```
Import(FileReference projectFile, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

AST · строки 552–555

```
554 Вызывает Import(projectFile, Unreal.RootDirectory, Unreal.EngineDirectory, platformCookedDirectory, forceImport, asyncImport)
```

<a id="sym-15890"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 558 · method

```
Import(FileReference projectFile, DirectoryReference rootDirectory, DirectoryReference engineDirectory, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

AST · строки 558–617

```
560 Объявляет — string projectId = GetProjectID(projectFile);
561 Вызывает CreateProject(projectFile, rootDirectory, engineDirectory)
563 Если _snapshotDescriptors == null || _snapshotDescriptors.Snapshots == null
565   Выбрасывает исключение — throw new BuildIndexException("Failed to deserialize snapshot descriptors");
568 Перебор — foreach (SnapshotDescriptor descriptor in _snapshotDescriptors.Snapshots)
570   Записывает в platformCookedDirectory значение new DirectoryReference(platformCookedDirectory.FullName.Replace("{Platform}", descriptor.TargetPlatform, StringComparison.Ordinal))
571   Объявляет — FileReference projectStoreFile = WriteProjectStoreFile(projectId, descriptor.TargetPlatform, platformCookedDirectory);
573   Объявляет — string oplogName = descriptor.TargetPlatform;
575   Объявляет — StringBuilder oplogCreateCommandLine = new();
576   Вызывает oplogCreateCommandLine.AppendFormat("oplog-create --force-update {0} {1}", projectId, oplogName)
578   Объявляет — StringBuilder oplogImportCommandLine = new();
579   Вызывает oplogImportCommandLine.AppendFormat("oplog-import {0} {1} {2} --clean", projectId, oplogName, projectStoreFile.FullName)
581   Если forceImport
583     Вызывает oplogImportCommandLine.AppendFormat(" --force")
586   Если asyncImport
588     Вызывает oplogImportCommandLine.AppendFormat(" --async")
591   Выбор ветви — switch (descriptor.Type)
592     Операция — { case SnapshotStorageType.Cloud: oplogImportCommandLine.AppendFormat(" --cloud {0}", descriptor.Host); oplogImportCommandLine.AppendFormat(" --namespace {0}", descriptor.Namespace); oplogImportCommandLine.AppendFormat(" --bucket {0}", descriptor.Bucket); oplogImportCommandLine.AppendFormat(" --key {0}", descriptor.Key); oplogImportCommandLine.AppendFormat(" --assume-http2"); break; case SnapshotStorageType.Zen: oplogImportCommandLine.AppendFormat(" --zen {0}", descriptor.Host); oplogImportCommandLine.AppendFormat(" --source-project {0}", descriptor.ProjectId); oplogImportCommandLine.AppendFormat(" --source-oplog {0}", descriptor.OplogId); break; case SnapshotStorageType.File: oplogImportCommandLine.AppendFormat(" --file {0}", descriptor.Directory); oplogImportCommandLine.AppendFormat(" --name {0}", descriptor.Filename); break; default: break; }
613   Объявляет — FileReference zenExe = GetZenExecutable(engineDirectory);
614   Вызывает RunApp(zenExe.FullName, oplogCreateCommandLine.ToString())
615   Вызывает RunApp(zenExe.FullName, oplogImportCommandLine.ToString())
```

<a id="sym-15891"></a>

## GetChangelist

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 620 · method

```
GetChangelist()
```

AST · строки 620–623

```
622 Возвращает _changelist
```

<a id="sym-15892"></a>

## UnrealCloudDDCBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 646 · method

```
UnrealCloudDDCBuild(UnrealCloudDDCBuildData buildData, string host, string ns, string bucket, string accessToken, RunAppDelegate runApp)
```

Границы Ctags · строки 646–654

```
649 Записывает в _buildData значение buildData
650 Записывает в _host значение host
651 Записывает в _namespace значение ns
652 Записывает в _bucket значение bucket
653 Записывает в _accessToken значение accessToken
```

<a id="sym-15893"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 657 · method

```
Import(FileReference projectFile, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

AST · строки 657–660

```
659 Вызывает Import(projectFile, Unreal.RootDirectory, Unreal.EngineDirectory, platformCookedDirectory, forceImport, asyncImport)
```

<a id="sym-15894"></a>

## Import

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 663 · method

```
Import(FileReference projectFile, DirectoryReference rootDirectory, DirectoryReference engineDirectory, DirectoryReference platformCookedDirectory, bool forceImport, bool asyncImport)
```

AST · строки 663–698

```
665 Объявляет — string projectId = GetProjectID(projectFile);
666 Вызывает CreateProject(projectFile, rootDirectory, engineDirectory)
668 Записывает в platformCookedDirectory значение new DirectoryReference(platformCookedDirectory.FullName.Replace("{Platform}", _buildData.Metadata.CookPlatform, StringComparison.Ordinal))
669 Объявляет — FileReference projectStoreFile = WriteProjectStoreFile(projectId, _buildData.Metadata.CookPlatform, platformCookedDirectory);
671 Объявляет — string oplogName = _buildData.Metadata.CookPlatform;
673 Объявляет — StringBuilder oplogCreateCommandLine = new();
674 Вызывает oplogCreateCommandLine.AppendFormat("oplog-create --force-update {0} {1}", projectId, oplogName)
676 Объявляет — StringBuilder oplogImportCommandLine = new();
677 Вызывает oplogImportCommandLine.AppendFormat("oplog-import {0} {1} {2} --clean", projectId, oplogName, projectStoreFile.FullName)
679 Если forceImport
681   Вызывает oplogImportCommandLine.AppendFormat(" --force")
684 Если asyncImport
686   Вызывает oplogImportCommandLine.AppendFormat(" --async")
689 Вызывает oplogImportCommandLine.AppendFormat(" --namespace {0}", _namespace)
690 Вызывает oplogImportCommandLine.AppendFormat(" --access-token {0}", _accessToken)
691 Вызывает oplogImportCommandLine.AppendFormat(" --bucket {0}", _bucket)
692 Вызывает oplogImportCommandLine.AppendFormat(" --builds {0}", _host)
693 Вызывает oplogImportCommandLine.AppendFormat(" --builds-id {0}", _buildData.BuildId)
695 Объявляет — FileReference zenExe = GetZenExecutable(engineDirectory);
696 Вызывает RunApp(zenExe.FullName, oplogCreateCommandLine.ToString())
697 Вызывает RunApp(zenExe.FullName, oplogImportCommandLine.ToString())
```

<a id="sym-15895"></a>

## GetChangelist

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 701 · method

```
GetChangelist()
```

AST · строки 701–704

```
703 Возвращает _buildData.Metadata.Changelist
```

<a id="sym-15896"></a>

## BuildIndex

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 716 · method

```
BuildIndex(RunAppDelegate runApp)
```

Границы Ctags · строки 716–719

```
718 Записывает в RunApp значение runApp
```

<a id="sym-15897"></a>

## GetAvailableChangelists

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 737 · method

```
GetAvailableChangelists(string branch, string project, string platform, string runtime)
```

Явное объявление · строки 737–737

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15898"></a>

## GetBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 749 · method

```
GetBuild(string branch, string project, string platform, string runtime, int changelist, bool getClosestPreceding)
```

Явное объявление · строки 749–749

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-15899"></a>

## FileshareBuildIndex

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 765 · method

```
FileshareBuildIndex(DirectoryReference buildRoot, RunAppDelegate runApp)
```

Границы Ctags · строки 765–781

```
768 Если buildRoot == null || String.IsNullOrEmpty(buildRoot.FullName)
770   Выбрасывает исключение — throw new BuildIndexException("Must provide a root directory to search for snapshots");
773 Иначе
774   Если !DirectoryReference.Exists(buildRoot)
776     Выбрасывает исключение — throw new BuildIndexException(String.Format("Unable to find build root {0}", buildRoot.FullName));
779   Записывает в _buildRoot значение buildRoot
```

<a id="sym-15900"></a>

## GetBuildsDir

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 783 · method

```
GetBuildsDir(string branch, string project, string platform, string runtime)
```

AST · строки 783–813

```
785 Объявляет — string escapedBranch = branch.Replace("/", "+", StringComparison.InvariantCultureIgnoreCase);
786 Объявляет — DirectoryReference buildsDir = DirectoryReference.Combine(_buildRoot, escapedBranch);
787 Объявляет — DirectoryReference projectBuildsDir = DirectoryReference.Combine(buildsDir, project);
789 Если DirectoryReference.Exists(projectBuildsDir)
791   Записывает в buildsDir значение projectBuildsDir
794 Объявляет — TextInfo textInfo = new CultureInfo("en-US", false).TextInfo;
796 Объявляет — string runtimeSuffix = (runtime == "game" ? "" : textInfo.ToTitleCase(runtime));
798 Если platform.Equals("win64", StringComparison.OrdinalIgnoreCase)
800   Записывает в buildsDir значение DirectoryReference.Combine(buildsDir, "Windows" + runtimeSuffix)
803 Иначе
804   Записывает в buildsDir значение DirectoryReference.Combine(buildsDir, textInfo.ToTitleCase(platform) + runtimeSuffix)
807 Если !DirectoryReference.Exists(buildsDir)
809   Выбрасывает исключение — throw new BuildIndexException("Unable to find build index");
812 Возвращает buildsDir
```

<a id="sym-15901"></a>

## GetAvailableChangelists

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 816 · method

```
GetAvailableChangelists(string branch, string project, string platform, string runtime)
```

AST · строки 816–831

```
818 Объявляет — DirectoryReference buildsDir = GetBuildsDir(branch, project, platform, runtime);
819 Объявляет — List<DirectoryReference> directories = [.. DirectoryReference.EnumerateDirectories(buildsDir)];
820 Объявляет — List<int> changelists = [];
822 Перебор — foreach (DirectoryReference d in directories)
824   Если Int32.TryParse(d.GetDirectoryName(), out int changelist)
826     Вызывает changelists.Add(changelist)
830 Возвращает changelists
```

<a id="sym-15902"></a>

## GetBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 834 · method

```
GetBuild(string branch, string project, string platform, string runtime, int changelist, bool getClosestPreceding)
```

AST · строки 834–853

```
836 Объявляет — DirectoryReference buildsDir = GetBuildsDir(branch, project, platform, runtime);
837 Объявляет — List<int> changelists = GetAvailableChangelists(branch, project, platform, runtime);
838 Объявляет — int foundChangelistIndex = changelists.FindLastIndex(cl => cl < changelist);
840 Если foundChangelistIndex == -1
842   Выбрасывает исключение — throw new BuildIndexException("Unable to find changelists in build index");
845 Объявляет — int foundChangelist = changelists[foundChangelistIndex];
846 Если foundChangelist != changelist && !getClosestPreceding
848   Выбрасывает исключение — throw new BuildIndexException(String.Format("Unable to find exact match for changelist {0}", changelist));
851 Объявляет — DirectoryReference buildDir = DirectoryReference.Combine(buildsDir, changelist.ToString());
852 Возвращает new FileshareBuild(DirectoryReference.EnumerateFiles(buildDir).First(), foundChangelist, RunApp)
```

<a id="sym-15903"></a>

## UnrealCloudDDCBuildIndex

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 930 · method

```
UnrealCloudDDCBuildIndex(string host, string ns, string cloudAuthServiceName, RunAppDelegate runApp)
```

Границы Ctags · строки 930–936

```
933 Записывает в _host значение host
934 Записывает в _namespace значение ns
935 Записывает в _accessToken значение GetAccessToken(cloudAuthServiceName)
```

<a id="sym-15904"></a>

## UnrealCloudDDCBuildIndex

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 946 · method

```
UnrealCloudDDCBuildIndex(string host, string ns, IOidcTokenInfo accessTokenInfo, RunAppDelegate runApp)
```

Границы Ctags · строки 946–952

```
949 Записывает в _host значение host
950 Записывает в _namespace значение ns
951 Записывает в _accessToken значение accessTokenInfo.AccessToken!
```

<a id="sym-15905"></a>

## CreateBuildIndexAsync

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 964 · method

```
CreateBuildIndexAsync(string host, string ns, RunAppDelegate runApp, bool allowInteractiveLogin = false)
```

AST · строки 964–993

```
966 Объявляет — ClientAuthConfigurationV1? authConfig = await ProviderConfigurationFactory.ReadRemoteAuthConfigurationAsync(new Uri(host), ProviderConfigurationFactory.DefaultEncryptionKey);
967 Если authConfig?.DefaultProvider == null
969   Выбрасывает исключение — throw new BuildIndexException(String.Format("Failed to determine default auth provider from {0}", host));
972 Объявляет — IConfiguration config = ProviderConfigurationFactory.BindOptions(authConfig);
973 Область использования — using (ITokenStore tokenStore = TokenStoreFactory.CreateTokenStore())
975   Объявляет — OidcTokenManager tokenManager = OidcTokenManager.CreateTokenManager(config, tokenStore);
977   Защищённый блок — try
979     Объявляет — IOidcTokenInfo tokenInfo = await tokenManager.GetAccessToken(authConfig.DefaultProvider);
980     Возвращает new UnrealCloudDDCBuildIndex(host, ns, tokenInfo, runApp)
982     Обработчик исключения — catch (NotLoggedInException)
984       Если !allowInteractiveLogin
986         Выбрасывает исключение — throw;
989       Объявляет — IOidcTokenInfo tokenInfo = await tokenManager.LoginAsync(authConfig.DefaultProvider);
990       Возвращает new UnrealCloudDDCBuildIndex(host, ns, tokenInfo, runApp)
```

<a id="sym-15906"></a>

## GetAccessToken

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1001 · method

```
GetAccessToken(string cloudAuthServiceName)
```

AST · строки 1001–1030

```
1003 Объявляет — string binaryType = "win-x64";
1004 Если OperatingSystem.IsMacOS()
1006   Записывает в binaryType значение "osx-x64"
1008 Иначе
1008   Если OperatingSystem.IsLinux()
1010     Записывает в binaryType значение "linux-x64"
1013 Объявляет — DirectoryReference oidcDir = DirectoryReference.Combine(Unreal.RootDirectory, "Engine", "Binaries", "DotNET", "OidcToken", binaryType);
1014 Объявляет — FileReference oidcExe = new(Path.Combine(oidcDir.FullName, "OidcToken" + RuntimePlatform.ExeExtension));
1015 Объявляет — FileReference outputFile = new(Path.Combine(Path.GetTempPath(), Path.GetTempFileName()));
1017 Объявляет — StringBuilder commandLine = new();
1019 Вызывает commandLine.AppendFormat(" --Service={0} --OutFile={1}", cloudAuthServiceName, outputFile.FullName)
1020 Вызывает RunApp(oidcExe.FullName, commandLine.ToString())
1022 Объявляет — string oidcOutput = FileReference.ReadAllText(outputFile);
1023 Объявляет — AccessTokenOutput? token = JsonSerializer.Deserialize<AccessTokenOutput>(oidcOutput);
1024 Если token == null || token.Token == null
1026   Выбрасывает исключение — throw new BuildIndexException("Failed to parse OidcToken output");
1029 Возвращает token.Token
```

<a id="sym-15907"></a>

## GetBucket

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1044 · method

```
GetBucket(string project, string branch, string platform, string runtime)
```

AST · строки 1044–1067

```
1046 Записывает в project значение project.ToLowerInvariant()
1047 Записывает в branch значение StringId.Sanitize(branch).ToString().Replace(".", "-", StringComparison.Ordinal)
1048 Записывает в platform значение platform.ToLowerInvariant()
1049 Записывает в runtime значение runtime.ToLowerInvariant()
1051 Если platform == "win64"
1053   Записывает в platform значение "windows"
1056 Если runtime != "game"
1058   Обновляет platform операцией += с runtime
1061 Если platform == "windowsserver"
1063   Записывает в platform значение "linuxserver"
1066 Возвращает String.Format("{0}.oplog.{1}.{2}", project, branch, platform)
```

<a id="sym-15908"></a>

## GetAvailablePlatforms

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1076 · method

```
GetAvailablePlatforms(string branch, string project)
```

AST · строки 1076–1122

```
1078 Объявляет — Uri uri = new(String.Format("{0}/api/v2/builds/{1}", _host, _namespace));
1080 Объявляет — HttpResponseMessage response;
1081 Область использования — using (HttpClient client = new())
1083   Область использования — using (HttpRequestMessage request = new())
1085     Записывает в request.Method значение HttpMethod.Get
1086     Записывает в request.RequestUri значение uri
1087     Записывает в request.Headers.Authorization значение new AuthenticationHeaderValue("Bearer", _accessToken)
1089     Записывает в response значение client.Send(request)
1093 Объявляет — string body;
1094 Область использования — using (StreamReader reader = new(response.Content.ReadAsStream()))
1096   Записывает в body значение reader.ReadToEnd()
1099 Если !response.IsSuccessStatusCode
1101   Выбрасывает исключение — throw new BuildIndexException(String.Format("Failed to query builds: {0} ({1})", response.ReasonPhrase, body));
1104 Объявляет — QueryBucketsResponse? buckets = JsonSerializer.Deserialize<QueryBucketsResponse>(body, Build.GetDefaultJsonSerializerOptions());
1105 Если buckets == null
1107   Выбрасывает исключение — throw new BuildIndexException("Failed to deserialize bucket info returned from Unreal Cloud");
1110 Записывает в branch значение StringId.Sanitize(branch).ToString()
1114 Возвращает [.. buckets.Buckets .Select(b => b.Split(".")) .Where(b => b.Length == 4 && b[0].Equals(project, StringComparison.OrdinalIgnoreCase) && b[1].Equals("oplog", StringComparison.OrdinalIgnoreCase) && b[2].Equals(branch, StringComparison.OrdinalIgnoreCase)) .Select(b => b[3].ToLower())]
```

<a id="sym-15909"></a>

## QueryBuilds

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1124 · method

```
QueryBuilds(string branch, string project, string platform, string runtime, int changelist = 0)
```

AST · строки 1124–1170

```
1126 Объявляет — string bucket = GetBucket(project, branch, platform, runtime);
1127 Объявляет — Uri uri = new(String.Format("{0}/api/v2/builds/{1}/{2}/search", _host, _namespace, bucket));
1129 Объявляет — HttpResponseMessage response;
1130 Область использования — using (HttpClient client = new())
1132   Область использования — using (HttpRequestMessage request = new())
1134     Записывает в request.RequestUri значение uri
1135     Записывает в request.Method значение HttpMethod.Post
1137     Если changelist > 0
1139       Записывает в request.Content значение new StringContent(String.Format("{{\"query\": {{\"isPreflight\": {{\"$eq\": false}}, \"runtime\": {{\"$eq\": \"{0}\"}}, \"changelist\": {{\"$lte\": {1}}}, \"branch\": {{\"$eq\": \"{2}\"}}}}}}", runtime, changelist, branch), MediaTypeHeaderValue.Parse("application/json"))
1142     Иначе
1143       Записывает в request.Content значение new StringContent(String.Format("{{\"query\": {{\"isPreflight\": {{\"$eq\": false}}, \"runtime\": {{\"$eq\": \"{0}\"}}, \"branch\": {{\"$eq\": \"{1}\"}}}}}}", runtime, branch), MediaTypeHeaderValue.Parse("application/json"))
1146     Записывает в request.Headers.Authorization значение new AuthenticationHeaderValue("Bearer", _accessToken)
1148     Записывает в response значение client.Send(request)
1152 Объявляет — string body;
1153 Область использования — using (StreamReader reader = new(response.Content.ReadAsStream()))
1155   Записывает в body значение reader.ReadToEnd()
1158 Если !response.IsSuccessStatusCode
1160   Выбрасывает исключение — throw new BuildIndexException(String.Format("Failed to query builds: {0} ({1})", response.ReasonPhrase, body));
1163 Объявляет — QueryBuildsResponse? builds = JsonSerializer.Deserialize<QueryBuildsResponse>(body, Build.GetDefaultJsonSerializerOptions());
1164 Если builds == null
1166   Выбрасывает исключение — throw new BuildIndexException("Failed to deserialize build info returned from Unreal Cloud DDC");
1169 Возвращает builds.Results
```

<a id="sym-15910"></a>

## GetAvailableChangelists

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1173 · method

```
GetAvailableChangelists(string branch, string project, string platform, string runtime)
```

AST · строки 1173–1176

```
1175 Возвращает [.. QueryBuilds(branch, project, platform, runtime).Select(b => b.Metadata.Changelist)]
```

<a id="sym-15911"></a>

## GetBuild

Source/Programs/Shared/EpicGames.ProjectStore/ProjectStoreTypes.cs, строка 1179 · method

```
GetBuild(string branch, string project, string platform, string runtime, int changelist, bool getClosestPreceding)
```

AST · строки 1179–1196

```
1181 Объявляет — List<UnrealCloudDDCBuildData> builds = QueryBuilds(branch, project, platform, runtime, changelist);
1183 Если builds.Count == 0
1185   Выбрасывает исключение — throw new BuildIndexException("No snapshots found");
1188 Вызывает builds.SortBy(b => b.Metadata.Changelist)
1190 Если !getClosestPreceding && builds.Last().Metadata.Changelist != changelist
1192   Выбрасывает исключение — throw new BuildIndexException("Exact match for target changelist requested, but no snapshots matching that changelist were found");
1195 Возвращает new UnrealCloudDDCBuild(builds.Last(), _host, _namespace, GetBucket(project, branch, platform, runtime), _accessToken, RunApp)
```

<a id="sym-15912"></a>

## TestRecord

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 17 · method

```
TestRecord(int Number, string String, Utf8String StringU8)
```

Явное объявление · строки 17–17

```
17 Первичный конструктор типа TestRecord. При создании экземпляра передаются параметры (int Number, string String, Utf8String StringU8). Вид объявления — record_declaration.
```

<a id="sym-15913"></a>

## RoundTrip

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 20 · method

```
RoundTrip()
```

AST · строки 20–32

```
22 Объявляет — TestRecord input = new(123, "hello", new Utf8String("world"));
24 Объявляет — RedisValue value = RedisSerializer.Serialize(input);
26 Вызывает Assert.AreEqual("123|hello|world", (string?)value)
28 Объявляет — TestRecord output = RedisSerializer.Deserialize<TestRecord>(value);
29 Вызывает Assert.AreEqual(123, output.Number)
30 Вызывает Assert.AreEqual("hello", output.String)
31 Вызывает Assert.AreEqual(new Utf8String("world"), output.StringU8)
```

<a id="sym-15914"></a>

## EscapedCharacters

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 35 · method

```
EscapedCharacters()
```

AST · строки 35–47

```
37 Объявляет — TestRecord input = new(123, "|||", new Utf8String("\\"));
39 Объявляет — RedisValue value = RedisSerializer.Serialize(input);
41 Вызывает Assert.AreEqual("123|\\|\\|\\||\\\\", (string?)value)
43 Объявляет — TestRecord output = RedisSerializer.Deserialize<TestRecord>(value);
44 Вызывает Assert.AreEqual(123, output.Number)
45 Вызывает Assert.AreEqual("|||", output.String)
46 Вызывает Assert.AreEqual(new Utf8String("\\"), output.StringU8)
```

<a id="sym-15915"></a>

## TestStringRecord

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 66 · method

```
TestStringRecord(int Number, TestStringType Instance)
```

Явное объявление · строки 66–66

```
66 Первичный конструктор типа TestStringRecord. При создании экземпляра передаются параметры (int Number, TestStringType Instance). Вид объявления — record_declaration.
```

<a id="sym-15916"></a>

## CustomStringConverter

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 69 · method

```
CustomStringConverter()
```

AST · строки 69–81

```
71 Объявляет — TestStringRecord input = new(123, new TestStringType { Number = 0 });
73 Объявляет — RedisClassConverter<TestStringRecord> converter = new();
74 Объявляет — RedisValue value = converter.ToRedisValue(input);
76 Вызывает Assert.AreEqual("123|hello", (string?)value)
78 Объявляет — TestStringRecord output = converter.FromRedisValue(value);
79 Вызывает Assert.AreEqual(123, output.Number)
80 Вызывает Assert.AreEqual(123, output.Instance.Number)
```

<a id="sym-15917"></a>

## TestUtf8StringRecord

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 100 · method

```
TestUtf8StringRecord(int Number, TestUtf8StringType Instance)
```

Явное объявление · строки 100–100

```
100 Первичный конструктор типа TestUtf8StringRecord. При создании экземпляра передаются параметры (int Number, TestUtf8StringType Instance). Вид объявления — record_declaration.
```

<a id="sym-15918"></a>

## CustomUtf8StringConverter

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 103 · method

```
CustomUtf8StringConverter()
```

AST · строки 103–115

```
105 Объявляет — TestUtf8StringRecord input = new(123, new TestUtf8StringType { Number = 0 });
107 Объявляет — RedisClassConverter<TestUtf8StringRecord> converter = new();
108 Объявляет — RedisValue value = converter.ToRedisValue(input);
110 Вызывает Assert.AreEqual("123|hello", (string?)value)
112 Объявляет — TestUtf8StringRecord output = converter.FromRedisValue(value);
113 Вызывает Assert.AreEqual(123, output.Number)
114 Вызывает Assert.AreEqual(123, output.Instance.Number)
```

<a id="sym-15919"></a>

## ProtobufTest

Source/Programs/Shared/EpicGames.Redis.Tests/SerializationTests.cs, строка 125 · method

```
ProtobufTest()
```

AST · строки 125–137

```
127 Объявляет — ProtoClass cls = new();
128 Записывает в cls.Text значение "hello world"
130 Объявляет — RedisValue value = RedisSerializer.Serialize(cls);
132 Объявляет — ProtoClass clsPb = Serializer.Deserialize<ProtoClass>(((byte[]?)value).AsMemory());
133 Вызывает Assert.AreEqual("hello world", clsPb.Text)
135 Объявляет — ProtoClass clsRedis = RedisSerializer.Deserialize<ProtoClass>(value);
136 Вызывает Assert.AreEqual("hello world", clsRedis.Text)
```

<a id="sym-15920"></a>

## RedisClassConverter

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 26 · method

```
RedisClassConverter()
```

Границы Ctags · строки 26–64

```
28 Объявляет — Type type = typeof(T);
29 Записывает в _properties значение type.GetProperties(BindingFlags.Public | BindingFlags.Instance)
31 Записывает в _typeReaders значение new Func<Utf8String, object?>[_properties.Length]
32 Записывает в _typeWriters значение new Action<object?, Utf8StringBuilder>[_properties.Length]
34 Цикл — for (int idx = 0; idx < _properties.Length; idx++)
36   Объявляет — Type propertyType = _properties[idx].PropertyType;
37   Если propertyType == typeof(Utf8String)
39     Записывает в _typeReaders[idx] значение str => str
40     Записывает в _typeWriters[idx] значение (obj, builder) => WriteEscapedString((Utf8String)obj!, builder)
42   Иначе
42     Если TryGetUtf8StringTypeConverter(propertyType, out TypeConverter? converter)
44       Записывает в _typeReaders[idx] значение str => converter.ConvertFrom(str)
45       Записывает в _typeWriters[idx] значение (obj, builder) => WriteEscapedString((Utf8String)converter.ConvertTo(obj, typeof(Utf8String))!, builder)
47     Иначе
47       Если TryGetStringTypeConverter(propertyType, out converter)
49         Записывает в _typeReaders[idx] значение str => converter.ConvertFromInvariantString(str.ToString())
50         Записывает в _typeWriters[idx] значение (obj, builder) => WriteEscapedString(new Utf8String(converter.ConvertToInvariantString(obj) ?? String.Empty), builder)
53       Иначе
54         Выбрасывает исключение — throw new InvalidOperationException($"Unable to create converter to/from strings for {propertyType.Name}");
58 Объявляет — ConstructorInfo? constructor = type.GetConstructor(BindingFlags.Instance | BindingFlags.Public, _properties.ConvertAll(x => x.PropertyType));
59 Если constructor == null
61   Выбрасывает исключение — throw new InvalidOperationException("No constructor found with same arguments as properties. Try using a record type.");
63 Записывает в _constructor значение constructor
```

<a id="sym-15921"></a>

## TryGetUtf8StringTypeConverter

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 66 · method

```
TryGetUtf8StringTypeConverter(Type propertyType, [NotNullWhen(true)] out TypeConverter? converter)
```

AST · строки 66–70

```
68 Записывает в converter значение TypeDescriptor.GetConverter(propertyType)
69 Возвращает converter != null && converter.CanConvertFrom(typeof(Utf8String)) && converter.CanConvertTo(typeof(Utf8String))
```

<a id="sym-15922"></a>

## TryGetStringTypeConverter

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 72 · method

```
TryGetStringTypeConverter(Type propertyType, [NotNullWhen(true)] out TypeConverter? converter)
```

AST · строки 72–76

```
74 Записывает в converter значение TypeDescriptor.GetConverter(propertyType)
75 Возвращает converter != null && converter.CanConvertFrom(typeof(string)) && converter.CanConvertTo(typeof(string))
```

<a id="sym-15923"></a>

## ReadEscapedString

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 78 · method

```
ReadEscapedString(byte[] data, ref int idx)
```

AST · строки 78–112

```
80 Объявляет — int startIdx = idx;
81 Объявляет — int endIdx = startIdx;
82 Объявляет — int outIdx = startIdx;
84 Цикл — for (; endIdx < data.Length; endIdx++, outIdx++)
86   Если data[endIdx] == '|'
88     Операция — endIdx++
89     Выходит из ближайшего цикла или switch — break;
91   Иначе
91     Если data[endIdx] == '\\'
93       Цикл — for (; endIdx < data.Length; endIdx++, outIdx++)
95         Если data[endIdx] == '|'
97           Операция — endIdx++
98           Выходит из ближайшего цикла или switch — break;
100         Если data[endIdx] == '\\'
102           Операция — endIdx++
104         Записывает в data[outIdx] значение data[endIdx]
106       Выходит из ближайшего цикла или switch — break;
110 Записывает в idx значение endIdx
111 Возвращает new Utf8String(data.AsMemory(startIdx, outIdx - startIdx))
```

<a id="sym-15924"></a>

## WriteEscapedString

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 114 · method

```
WriteEscapedString(Utf8String str, Utf8StringBuilder builder)
```

AST · строки 114–130

```
116 Если str.Length > 0
118   Объявляет — int minIdx = 0;
119   Цикл — for (int idx = 0; idx < str.Length; idx++)
121     Если str[idx] == '\\' || str[idx] == '|'
123       Вызывает builder.Append(str.Substring(minIdx, idx - minIdx))
124       Вызывает builder.Append((byte)'\\')
125       Записывает в minIdx значение idx
128   Вызывает builder.Append(str.Substring(minIdx))
```

<a id="sym-15925"></a>

## AppendProperty

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 132 · method

```
AppendProperty(T value, int propertyIdx, Utf8StringBuilder builder)
```

AST · строки 132–136

```
134 Объявляет — object? arg = _properties[propertyIdx].GetValue(value);
135 Вызывает _typeWriters[propertyIdx](arg, builder)
```

<a id="sym-15926"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/Converters/RedisClassConverter.cs, строка 139 · method

```
ToRedisValue(T value)
```

AST · строки 139–152

```
141 Объявляет — Utf8StringBuilder builder = new();
142 Если _properties.Length > 0
144   Вызывает AppendProperty(value, 0, builder)
145   Цикл — for (int idx = 1; idx < _properties.Length; idx++)
147     Вызывает builder.Append((byte)'|')
148     Вызывает AppendProperty(value, idx, builder)
151 Возвращает builder.ToString()
```

<a id="sym-15927"></a>

## RedisProtobufConverter

Source/Programs/Shared/EpicGames.Redis/Converters/RedisProtobufConverter.cs, строка 23 · method

```
RedisProtobufConverter()
```

Границы Ctags · строки 23–26

```
25 Записывает в _descriptor значение new T().Descriptor
```

<a id="sym-15928"></a>

## FromRedisValue

Source/Programs/Shared/EpicGames.Redis/Converters/RedisProtobufConverter.cs, строка 29 · method

```
FromRedisValue(RedisValue value)
```

AST · строки 29–32

```
31 Возвращает (T)_descriptor.Parser.ParseFrom((byte[])value!)
```

<a id="sym-15929"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/Converters/RedisProtobufConverter.cs, строка 35 · method

```
ToRedisValue(T value)
```

AST · строки 35–38

```
37 Возвращает value.ToByteArray()
```

<a id="sym-15930"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/Converters/RedisProtobufConverter.cs, строка 48 · method

```
ToRedisValue(T value)
```

AST · строки 48–55

```
50 Область использования — using (MemoryStream stream = new())
52   Вызывает Serializer.Serialize(stream, value)
53   Возвращает stream.ToArray()
```

<a id="sym-15931"></a>

## FromRedisValue

Source/Programs/Shared/EpicGames.Redis/Converters/RedisProtobufConverter.cs, строка 58 · method

```
FromRedisValue(RedisValue value)
```

AST · строки 58–65

```
60 Область использования — using (ReadOnlyMemoryStream stream = new(value))
62   Объявляет — T result = Serializer.Deserialize<T>(stream);
63   Возвращает result
```

<a id="sym-15932"></a>

## KeyExists

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 30 · method

```
KeyExists(this IRedisTypedKey key)
```

AST · строки 30–31

```
31 Результат выражения — Condition.KeyExists(key.Inner)
```

<a id="sym-15933"></a>

## KeyNotExists

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 34 · method

```
KeyNotExists(this IRedisTypedKey key)
```

AST · строки 34–35

```
35 Результат выражения — Condition.KeyNotExists(key.Inner)
```

<a id="sym-15934"></a>

## KeyDeleteAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 42 · method

```
KeyDeleteAsync(this IDatabaseAsync target, IRedisTypedKey key, CommandFlags flags = CommandFlags.None)
```

AST · строки 42–43

```
43 Результат выражения — target.KeyDeleteAsync(key.Inner, flags)
```

<a id="sym-15935"></a>

## KeyDeleteAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 46 · method

```
KeyDeleteAsync(this IDatabaseAsync target, IRedisTypedKey[] keys, CommandFlags flags = CommandFlags.None)
```

AST · строки 46–47

```
47 Результат выражения — target.KeyDeleteAsync(keys, flags)
```

<a id="sym-15936"></a>

## KeyExistsAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 54 · method

```
KeyExistsAsync(this IDatabaseAsync target, IRedisTypedKey key, CommandFlags flags = CommandFlags.None)
```

AST · строки 54–55

```
55 Результат выражения — target.KeyExistsAsync(key.Inner, flags)
```

<a id="sym-15937"></a>

## KeyExistsAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 58 · method

```
KeyExistsAsync(this IDatabaseAsync target, IEnumerable<IRedisTypedKey> keys, CommandFlags flags = CommandFlags.None)
```

AST · строки 58–59

```
59 Результат выражения — target.KeyExistsAsync(keys.ToArray(), flags)
```

<a id="sym-15938"></a>

## KeyExpireAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 66 · method

```
KeyExpireAsync(this IDatabaseAsync target, IRedisTypedKey key, DateTime? expiry = null, ExpireWhen when = ExpireWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 66–67

```
67 Результат выражения — target.KeyExpireAsync(key.Inner, expiry, when, flags)
```

<a id="sym-15939"></a>

## KeyExpireAsync

Source/Programs/Shared/EpicGames.Redis/IRedisTypedKey.cs, строка 70 · method

```
KeyExpireAsync(this IDatabaseAsync target, IRedisTypedKey key, TimeSpan? expiry, ExpireWhen when = ExpireWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 70–71

```
71 Результат выражения — target.KeyExpireAsync(key.Inner, expiry, when, flags)
```

<a id="sym-15940"></a>

## RedisChannel

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 32 · method

```
RedisChannel(Utf8String value, RedisChannel.PatternMode mode)
```

AST файла · строки 32–32

```
32 Результат выражения — Channel = new RedisChannel(value.Memory.ToArray(), mode)
```

<a id="sym-15941"></a>

## RedisChannel

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 39 · method

```
RedisChannel(string value, RedisChannel.PatternMode mode)
```

AST файла · строки 39–39

```
39 Результат выражения — Channel = new RedisChannel(value, mode)
```

<a id="sym-15942"></a>

## RedisChannel

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 46 · method

```
RedisChannel(byte[] value, RedisChannel.PatternMode mode)
```

AST файла · строки 46–46

```
46 Результат выражения — Channel = new RedisChannel(value, mode)
```

<a id="sym-15943"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 55 · method

```
GetHashCode()
```

AST · строки 55–55

```
55 Результат выражения — Channel.GetHashCode()
```

<a id="sym-15944"></a>

## operator ==

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 58 · method

```
operator ==(RedisChannel<T> left, RedisChannel<T> right)
```

Комментарий исходника

```
<summary>Compares two instances for equality</summary>
```

<a id="sym-15945"></a>

## operator !=

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 61 · method

```
operator !=(RedisChannel<T> left, RedisChannel<T> right)
```

Комментарий исходника

```
<summary>Compares two instances for equality</summary>
```

<a id="sym-15946"></a>

## operator RedisChannel<T>

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 73 · method

```
operator RedisChannel<T>(string key)
```

Комментарий исходника

```
<summary>
Create a channel name from a byte array.
</summary>
<param name="key">The byte array to get a channel from.</param>
```

<a id="sym-15947"></a>

## PublishAsync

Source/Programs/Shared/EpicGames.Redis/RedisChannel.cs, строка 88 · method

```
PublishAsync(this IDatabaseAsync database, RedisChannel<T> channel, T item, CommandFlags flags = CommandFlags.None)
```

AST · строки 88–92

```
90 Объявляет — RedisValue value = RedisSerializer.Serialize(item);
91 Возвращает database.PublishAsync(channel.Channel, value, flags)
```

<a id="sym-15948"></a>

## RedisConnectionPool

Source/Programs/Shared/EpicGames.Redis/RedisConnectionPool.cs, строка 26 · method

```
RedisConnectionPool(int poolSize, string redisConfString, int defaultDatabaseIndex = -1)
```

Границы Ctags · строки 26–42

```
28 Записывает в _defaultDatabaseIndex значение defaultDatabaseIndex
29 Записывает в _connections значение new Lazy<IConnectionMultiplexer>[poolSize]
30 Цикл — for (int i = 0; i < poolSize; i++)
32   Вложенное определение — static void ConfigureOptions(ConfigurationOptions options)
40   Записывает в _connections[i] значение new Lazy<IConnectionMultiplexer>(() => ConnectionMultiplexer.Connect(redisConfString, ConfigureOptions))
```

<a id="sym-15949"></a>

## Dispose

Source/Programs/Shared/EpicGames.Redis/RedisConnectionPool.cs, строка 45 · method

```
Dispose()
```

AST · строки 45–54

```
47 Цикл — for (int idx = 0; idx < _connections.Length; idx++)
49   Если _connections[idx].IsValueCreated
51     Вызывает _connections[idx].Value.Dispose()
```

<a id="sym-15950"></a>

## GetConnection

Source/Programs/Shared/EpicGames.Redis/RedisConnectionPool.cs, строка 62 · method

```
GetConnection()
```

AST · строки 62–98

```
64 Объявляет — long existingConnectionLoad = 0;
65 Объявляет — IConnectionMultiplexer? existingConnection = null;
66 Объявляет — Lazy<IConnectionMultiplexer>? newConnection = null;
69 Перебор — foreach (Lazy<IConnectionMultiplexer> connection in _connections)
71   Если connection.IsValueCreated
73     Объявляет — ServerCounters counters = connection.Value.GetCounters();
74     Если existingConnection == null || counters.TotalOutstanding < existingConnectionLoad
76       Записывает в existingConnection значение connection.Value
77       Записывает в existingConnectionLoad значение counters.TotalOutstanding
81   Иначе
82     Обновляет newConnection операцией ??= с connection
87 Если existingConnection == null || existingConnectionLoad >= 10
89   Если newConnection != null
91     Возвращает newConnection.Value
96 Вызывает Debug.Assert(existingConnection != null)
97 Возвращает existingConnection
```

<a id="sym-15951"></a>

## GetDatabase

Source/Programs/Shared/EpicGames.Redis/RedisConnectionPool.cs, строка 104 · method

```
GetDatabase()
```

AST · строки 104–107

```
106 Возвращает GetConnection().GetDatabase(_defaultDatabaseIndex)
```

<a id="sym-15952"></a>

## AsKey

Source/Programs/Shared/EpicGames.Redis/RedisExtensions.cs, строка 17 · method

```
AsKey(this RedisValue value)
```

AST · строки 17–20

```
19 Возвращает (byte[])value!
```

<a id="sym-15953"></a>

## AsValue

Source/Programs/Shared/EpicGames.Redis/RedisExtensions.cs, строка 27 · method

```
AsValue(this RedisKey key)
```

AST · строки 27–30

```
29 Возвращает (byte[])key!
```

<a id="sym-15954"></a>

## RedisHash

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 14 · method

```
RedisHash(IDatabaseAsync Database, RedisHashKey<T> Key)
```

Комментарий исходника

```
<summary>
Redis hash, with members corresponding to the property names of a type
</summary>
```

<a id="sym-15955"></a>

## RedisHash

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 19 · method

```
RedisHash(IDatabaseAsync Database, RedisHashKey<TName, TValue> Key)
```

Комментарий исходника

```
<summary>
Redis hash, with members of the given key and value types
</summary>
```

<a id="sym-15956"></a>

## HashEqual

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 29 · method

```
HashEqual(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector, TValue value)
```

AST · строки 29–30

```
30 Результат выражения — target.Key.HashEqual(selector, value)
```

<a id="sym-15957"></a>

## HashEqual

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 33 · method

```
HashEqual(this RedisHash<TName, TValue> target, TName name, TValue value)
```

AST · строки 33–34

```
34 Результат выражения — target.Key.HashEqual(name, value)
```

<a id="sym-15958"></a>

## HashExists

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 37 · method

```
HashExists(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector)
```

AST · строки 37–38

```
38 Результат выражения — target.Key.HashExists(selector)
```

<a id="sym-15959"></a>

## HashExists

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 41 · method

```
HashExists(this RedisHash<TName, TValue> target, TName name)
```

AST · строки 41–42

```
42 Результат выражения — target.Key.HashExists(name)
```

<a id="sym-15960"></a>

## HashLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 45 · method

```
HashLengthEqual(this RedisHash<TName, TValue> target, long length)
```

AST · строки 45–46

```
46 Результат выражения — target.Key.HashLengthEqual(length)
```

<a id="sym-15961"></a>

## HashLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 49 · method

```
HashLengthGreaterThan(this RedisHash<TName, TValue> target, long length)
```

AST · строки 49–50

```
50 Результат выражения — target.Key.HashLengthGreaterThan(length)
```

<a id="sym-15962"></a>

## HashLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 53 · method

```
HashLengthLessThan(this RedisHash<TName, TValue> target, long length)
```

AST · строки 53–54

```
54 Результат выражения — target.Key.HashLengthLessThan(length)
```

<a id="sym-15963"></a>

## HashNotExists

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 57 · method

```
HashNotExists(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector)
```

AST · строки 57–58

```
58 Результат выражения — target.Key.HashNotExists(selector)
```

<a id="sym-15964"></a>

## HashNotExists

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 61 · method

```
HashNotExists(this RedisHash<TName, TValue> target, TName name)
```

AST · строки 61–62

```
62 Результат выражения — target.Key.HashNotExists(name)
```

<a id="sym-15965"></a>

## HashNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 65 · method

```
HashNotEqual(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector, TValue value)
```

AST · строки 65–66

```
66 Результат выражения — target.Key.HashNotEqual(selector, value)
```

<a id="sym-15966"></a>

## HashNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 69 · method

```
HashNotEqual(this RedisHash<TName, TValue> target, TName name, TValue value)
```

AST · строки 69–70

```
70 Результат выражения — target.Key.HashNotEqual(name, value)
```

<a id="sym-15967"></a>

## DecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 77 · method

```
DecrementAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, long>> selector, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 77–78

```
78 Результат выражения — target.Database.HashDecrementAsync(target.Key, selector, value, flags)
```

<a id="sym-15968"></a>

## DecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 81 · method

```
DecrementAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, double>> selector, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 81–82

```
82 Результат выражения — target.Database.HashDecrementAsync(target.Key, selector, value, flags)
```

<a id="sym-15969"></a>

## DecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 85 · method

```
DecrementAsync(this RedisHash<TName, long> target, TName name, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 85–86

```
86 Результат выражения — target.Database.HashDecrementAsync(target.Key, name, value, flags)
```

<a id="sym-15970"></a>

## DecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 89 · method

```
DecrementAsync(this RedisHash<TName, double> target, TName name, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 89–90

```
90 Результат выражения — target.Database.HashDecrementAsync(target.Key, name, value, flags)
```

<a id="sym-15971"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 97 · method

```
DeleteAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, double>> selector, CommandFlags flags = CommandFlags.None)
```

AST · строки 97–98

```
98 Результат выражения — target.Database.HashDeleteAsync(target.Key, selector, flags)
```

<a id="sym-15972"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 101 · method

```
DeleteAsync(this RedisHash<TName, TValue> target, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 101–102

```
102 Результат выражения — target.Database.HashDeleteAsync(target.Key, name, flags)
```

<a id="sym-15973"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 105 · method

```
DeleteAsync(this RedisHash<TName, TValue> target, TName[] names, CommandFlags flags = CommandFlags.None)
```

AST · строки 105–106

```
106 Результат выражения — target.Database.HashDeleteAsync(target.Key, names, flags)
```

<a id="sym-15974"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 113 · method

```
ExistsAsync(this RedisHash<TName, TValue> target, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 113–114

```
114 Результат выражения — target.Database.HashExistsAsync(target.Key, name, flags)
```

<a id="sym-15975"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 121 · method

```
GetAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector, CommandFlags flags = CommandFlags.None)
```

AST · строки 121–122

```
122 Результат выражения — target.Database.HashGetAsync(target.Key, selector, flags)
```

<a id="sym-15976"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 125 · method

```
GetAsync(this RedisHash<TName, TValue> target, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 125–126

```
126 Результат выражения — target.Database.HashGetAsync(target.Key, name, flags)
```

<a id="sym-15977"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 129 · method

```
GetAsync(this RedisHash<TName, TValue> target, TName[] names, CommandFlags flags = CommandFlags.None)
```

AST · строки 129–130

```
130 Результат выражения — target.Database.HashGetAsync(target.Key, names, flags)
```

<a id="sym-15978"></a>

## GetAllAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 137 · method

```
GetAllAsync(this RedisHash<TName, TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 137–138

```
138 Результат выражения — target.Database.HashGetAllAsync(target.Key, flags)
```

<a id="sym-15979"></a>

## IncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 145 · method

```
IncrementAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, long>> selector, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 145–146

```
146 Результат выражения — target.Database.HashIncrementAsync(target.Key, selector, value, flags)
```

<a id="sym-15980"></a>

## IncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 149 · method

```
IncrementAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, double>> selector, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 149–150

```
150 Результат выражения — target.Database.HashIncrementAsync(target.Key, selector, value, flags)
```

<a id="sym-15981"></a>

## IncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 153 · method

```
IncrementAsync(this RedisHash<TName, long> target, TName name, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 153–154

```
154 Результат выражения — target.Database.HashIncrementAsync(target.Key, name, value, flags)
```

<a id="sym-15982"></a>

## IncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 157 · method

```
IncrementAsync(this RedisHash<TName, double> target, TName name, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 157–158

```
158 Результат выражения — target.Database.HashIncrementAsync(target.Key, name, value, flags)
```

<a id="sym-15983"></a>

## KeysAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 165 · method

```
KeysAsync(this RedisHash<TName, TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 165–166

```
166 Результат выражения — target.Database.HashKeysAsync(target.Key, flags)
```

<a id="sym-15984"></a>

## LengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 173 · method

```
LengthAsync(this RedisHash<TName, TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 173–174

```
174 Результат выражения — target.Database.HashLengthAsync(target.Key, flags)
```

<a id="sym-15985"></a>

## ScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 181 · method

```
ScanAsync(this RedisHash<TName, TValue> target, RedisValue pattern, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 181–182

```
182 Результат выражения — target.Database.HashScanAsync(target.Key, pattern, pageSize, cursor, pageOffset, flags)
```

<a id="sym-15986"></a>

## SetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 189 · method

```
SetAsync(this RedisHash<TRecord> target, Expression<Func<TRecord, TValue>> selector, TValue value, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 189–190

```
190 Результат выражения — target.Database.HashSetAsync(target.Key, selector, value, when, flags)
```

<a id="sym-15987"></a>

## SetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 193 · method

```
SetAsync(this RedisHash<TName, TValue> target, TName name, TValue value, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 193–194

```
194 Результат выражения — target.Database.HashSetAsync(target.Key, name, value, when, flags)
```

<a id="sym-15988"></a>

## SetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 197 · method

```
SetAsync(this RedisHash<TName, TValue> target, IEnumerable<HashEntry<TName, TValue>> entries, CommandFlags flags = CommandFlags.None)
```

AST · строки 197–198

```
198 Результат выражения — target.Database.HashSetAsync(target.Key, entries, flags)
```

<a id="sym-15989"></a>

## ValuesAsync

Source/Programs/Shared/EpicGames.Redis/RedisHash.cs, строка 205 · method

```
ValuesAsync(this RedisHash<TName, TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 205–206

```
206 Результат выражения — target.Database.HashValuesAsync(target.Key, flags)
```

<a id="sym-15990"></a>

## RedisHashKey

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 17 · method

```
RedisHashKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 17–24

```
23 Вложенное определение — public static implicit operator RedisHashKey<T>(string key) => new(new RedisKey(key));
```

<a id="sym-15991"></a>

## RedisHashKey

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 31 · method

```
RedisHashKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 31–38

```
37 Вложенное определение — public static implicit operator RedisHashKey<TName, TValue>(string key) => new(new RedisKey(key));
```

<a id="sym-15992"></a>

## HashEntry

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 54 · method

```
HashEntry(TName name, TValue value)
```

Границы Ctags · строки 54–58

```
56 Записывает в Name значение name
57 Записывает в Value значение value
```

<a id="sym-15993"></a>

## Deconstruct

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 63 · method

```
Deconstruct(out TName name, out TValue value)
```

AST · строки 63–67

```
65 Записывает в name значение Name
66 Записывает в value значение Value
```

<a id="sym-15994"></a>

## operator HashEntry

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 73 · method

```
operator HashEntry(HashEntry<TName, TValue> entry)
```

Границы Ctags · строки 73–76

```
75 Возвращает new HashEntry(RedisSerializer.Serialize(entry.Name), RedisSerializer.Serialize(entry.Value))
```

<a id="sym-15995"></a>

## operator KeyValuePair<TName, TValue>

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 82 · method

```
operator KeyValuePair<TName, TValue>(HashEntry<TName, TValue> entry)
```

Границы Ctags · строки 82–85

```
84 Возвращает new KeyValuePair<TName, TValue>(entry.Name, entry.Value)
```

<a id="sym-15996"></a>

## HashEqual

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 108 · method

```
HashEqual(this RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector, TValue value)
```

AST · строки 108–112

```
110 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
111 Возвращает Condition.HashEqual(key.Inner, memberExpression.Member.Name, RedisSerializer.Serialize(value))
```

<a id="sym-15997"></a>

## HashEqual

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 115 · method

```
HashEqual(this RedisHashKey<TName, TValue> key, TName name, TValue value)
```

AST · строки 115–116

```
116 Результат выражения — Condition.HashEqual(key.Inner, RedisSerializer.Serialize(name), RedisSerializer.Serialize(value))
```

<a id="sym-15998"></a>

## HashExists

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 119 · method

```
HashExists(this RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector)
```

AST · строки 119–123

```
121 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
122 Возвращает Condition.HashExists(key.Inner, memberExpression.Member.Name)
```

<a id="sym-15999"></a>

## HashExists

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 126 · method

```
HashExists(this RedisHashKey<TName, TValue> key, TName name)
```

AST · строки 126–127

```
127 Результат выражения — Condition.HashExists(key.Inner, RedisSerializer.Serialize(name))
```

<a id="sym-16000"></a>

## HashLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 130 · method

```
HashLengthEqual(this RedisHashKey<TName, TValue> key, long length)
```

AST · строки 130–131

```
131 Результат выражения — Condition.HashLengthEqual(key.Inner, length)
```

