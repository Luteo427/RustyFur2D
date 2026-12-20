# Записи 5001–6000

[По модулям](README.md) · [Предыдущий том](symbols-0005.md) · [Следующий том](symbols-0007.md)

<a id="sym-5001"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 188 · method

```
FindConsumedTagNames()
```

AST · строки 188–191

```
190 Передаёт управление итератору — yield break;
```

<a id="sym-5002"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 197 · method

```
FindProducedTagNames()
```

AST · строки 197–200

```
199 Передаёт управление итератору — yield break;
```

<a id="sym-5003"></a>

## SpawnAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 215 · method

```
SpawnAsync(string exe, string arguments = null, string workingDir = null, string environment = null, string environmentFile = null, bool? logOutput = null, int? errorLevel = null)
```

AST · строки 215–227

```
217 Объявляет — SpawnTaskParameters parameters = new SpawnTaskParameters();
218 Записывает в parameters.Exe значение exe
219 Записывает в parameters.Arguments значение arguments
220 Записывает в parameters.WorkingDir значение workingDir
221 Записывает в parameters.Environment значение environment
222 Записывает в parameters.EnvironmentFile значение environmentFile
223 Записывает в parameters.LogOutput значение logOutput ?? parameters.LogOutput
224 Записывает в parameters.ErrorLevel значение errorLevel ?? parameters.ErrorLevel
226 Операция — await ExecuteAsync(new SpawnTask(parameters))
```

<a id="sym-5004"></a>

## StageTask

Source/Programs/AutomationTool/BuildGraph/Tasks/StageTask.cs, строка 79 · method

```
StageTask(StageTaskParameters parameters)
```

Границы Ctags · строки 79–82

```
81 Записывает в _parameters значение parameters
```

<a id="sym-5005"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/StageTask.cs, строка 90 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 90–166

```
93 Объявляет — FileReference projectFile = _parameters.Project;
94 Если _parameters.Project != null && !FileReference.Exists(projectFile)
96   Выбрасывает исключение — throw new AutomationException("Couldn't find project '{0}'", projectFile.FullName);
100 Объявляет — DirectoryReference sourceEngineDir = Unreal.EngineDirectory;
101 Объявляет — DirectoryReference sourceProjectDir = (projectFile == null) ? sourceEngineDir : projectFile.Directory;
104 Объявляет — DirectoryReference targetDir = _parameters.ToDir;
105 Объявляет — DirectoryReference targetEngineDir = DirectoryReference.Combine(targetDir, "Engine");
106 Объявляет — DirectoryReference targetProjectDir = (projectFile == null) ? targetEngineDir : DirectoryReference.Combine(targetDir, projectFile.GetFileNameWithoutExtension());
109 Объявляет — FileReference receiptFileName = TargetReceipt.GetDefaultPath(sourceProjectDir, _parameters.Target, _parameters.Platform, _parameters.Configuration, UnrealArchitectures.FromString(_parameters.Architecture, _parameters.Platform));
112 Объявляет — TargetReceipt receipt;
113 Если !TargetReceipt.TryRead(receiptFileName, out receipt)
115   Выбрасывает исключение — throw new AutomationException("Couldn't read receipt '{0}'", receiptFileName);
119 Объявляет — HashSet<FileReference> sourceFiles = new HashSet<FileReference>();
120 Перебор — foreach (BuildProduct buildProduct in receipt.BuildProducts)
122   Вызывает sourceFiles.Add(buildProduct.Path)
124 Перебор — foreach (RuntimeDependency runtimeDependency in receipt.RuntimeDependencies.Where(x => x.Type != StagedFileType.UFS))
126   Вызывает sourceFiles.Add(runtimeDependency.Path)
130 Объявляет — List<FileReference> targetFiles = new List<FileReference>();
131 Перебор — foreach (FileReference sourceFile in sourceFiles)
134   Объявляет — FileReference targetFile;
135   Если sourceFile.IsUnderDirectory(sourceEngineDir)
137     Записывает в targetFile значение FileReference.Combine(targetEngineDir, sourceFile.MakeRelativeTo(sourceEngineDir))
140   Иначе
141     Записывает в targetFile значение FileReference.Combine(targetProjectDir, sourceFile.MakeRelativeTo(sourceProjectDir))
145   Если _parameters.Overwrite || !FileReference.Exists(targetFile)
147     Вызывает DirectoryReference.CreateDirectory(targetFile.Directory)
148     Вызывает CommandUtils.CopyFile(sourceFile.FullName, targetFile.FullName)
150     Вызывает CommandUtils.SetFileAttributes(targetFile.FullName, ReadOnly: false)
154   Вызывает targetFiles.Add(targetFile)
158 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
160   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(targetFiles)
164 Вызывает buildProducts.UnionWith(targetFiles)
165 Возвращает Task.CompletedTask
```

<a id="sym-5006"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/StageTask.cs, строка 171 · method

```
Write(XmlWriter writer)
```

AST · строки 171–174

```
173 Вызывает Write(writer, _parameters)
```

<a id="sym-5007"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/StageTask.cs, строка 180 · method

```
FindConsumedTagNames()
```

AST · строки 180–183

```
182 Передаёт управление итератору — yield break;
```

<a id="sym-5008"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/StageTask.cs, строка 189 · method

```
FindProducedTagNames()
```

AST · строки 189–192

```
191 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5009"></a>

## StripTask

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 68 · method

```
StripTask(StripTaskParameters parameters)
```

Границы Ctags · строки 68–71

```
70 Записывает в _parameters значение parameters
```

<a id="sym-5010"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 79 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 79–126

```
82 Объявляет — DirectoryReference baseDir = _parameters.BaseDir;
85 Объявляет — DirectoryReference outputDir = _parameters.OutputDir;
88 Объявляет — FileReference[] sourceFiles = ResolveFilespec(baseDir, _parameters.Files, tagNameToFileSet).OrderBy(x => x.FullName).ToArray();
91 Объявляет — FileReference[] targetFiles = sourceFiles.Select(x => FileReference.Combine(outputDir, x.MakeRelativeTo(baseDir))).ToArray();
94 Объявляет — Platform targetPlatform = Platform.GetPlatform(_parameters.Platform);
95 Цикл — for (int idx = 0; idx < sourceFiles.Length; idx++)
97   Вызывает DirectoryReference.CreateDirectory(targetFiles[idx].Directory)
98   Если sourceFiles[idx] == targetFiles[idx]
100     Вызывает Logger.LogInformation("Stripping symbols: {Arg0}", sourceFiles[idx].FullName)
103   Иначе
104     Вызывает Logger.LogInformation("Stripping symbols: {Arg0} -> {Arg1}", sourceFiles[idx].FullName, targetFiles[idx].FullName)
107   Если _parameters.StripAll
109     Вызывает targetPlatform.StripAllSymbols(sourceFiles[idx], targetFiles[idx])
112   Иначе
113     Вызывает targetPlatform.StripSymbols(sourceFiles[idx], targetFiles[idx])
118 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
120   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(targetFiles)
124 Вызывает buildProducts.UnionWith(targetFiles)
125 Возвращает Task.CompletedTask
```

<a id="sym-5011"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 131 · method

```
Write(XmlWriter writer)
```

AST · строки 131–134

```
133 Вызывает Write(writer, _parameters)
```

<a id="sym-5012"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 140 · method

```
FindConsumedTagNames()
```

AST · строки 140–143

```
142 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5013"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 149 · method

```
FindProducedTagNames()
```

AST · строки 149–152

```
151 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5014"></a>

## StripAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/StripTask.cs, строка 165 · method

```
StripAsync(FileSet files, UnrealTargetPlatform platform, DirectoryReference baseDir = null, DirectoryReference outputDir = null)
```

AST · строки 165–173

```
167 Объявляет — StripTaskParameters parameters = new StripTaskParameters();
168 Записывает в parameters.Platform значение platform
169 Записывает в parameters.BaseDir значение baseDir
170 Записывает в parameters.Files значение String.Join(";", files.Flatten().Values.Select(x => x.FullName))
171 Записывает в parameters.OutputDir значение outputDir
172 Возвращает await ExecuteAsync(new StripTask(parameters))
```

<a id="sym-5015"></a>

## SubmitTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SubmitTask.cs, строка 92 · method

```
SubmitTask(SubmitTaskParameters parameters)
```

Границы Ctags · строки 92–95

```
94 Записывает в _parameters значение parameters
```

<a id="sym-5016"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SubmitTask.cs, строка 103 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 103–186

```
105 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
106 Если files.Count == 0
108   Вызывает Logger.LogInformation("No files to submit.")
110 Иначе
110   Если !CommandUtils.AllowSubmit
112     Вызывает Logger.LogWarning("Submitting to Perforce is disabled by default. Run with the -submit argument to allow.")
115   Иначе
116     Защищённый блок — try
119       Объявляет — P4Connection submitP4 = CommandUtils.P4;
120       Если _parameters.Workspace != null
123         Объявляет — P4ClientInfo client = new P4ClientInfo();
124         Записывает в client.Owner значение CommandUtils.P4Env.User
125         Записывает в client.Host значение Unreal.MachineName
126         Записывает в client.RootPath значение _parameters.RootDir.FullName ?? Unreal.RootDirectory.FullName
127         Записывает в client.Name значение $"{_parameters.Workspace}_{Regex.Replace(client.Host, "[^a-zA-Z0-9]", "-")}_{ContentHash.MD5((CommandUtils.P4Env.ServerAndPort ?? "").ToUpperInvariant())}"
128         Записывает в client.Options значение P4ClientOption.NoAllWrite | P4ClientOption.Clobber | P4ClientOption.NoCompress | P4ClientOption.Unlocked | P4ClientOption.NoModTime | P4ClientOption.RmDir
129         Записывает в client.LineEnd значение P4LineEnd.Local
130         Если !String.IsNullOrEmpty(_parameters.Branch)
132           Вызывает client.View.Add(new KeyValuePair<string, string>($"{_parameters.Branch}/...", $"/..."))
135         Иначе
136           Записывает в client.Stream значение _parameters.Stream ?? CommandUtils.P4Env.Branch
138         Вызывает CommandUtils.P4.CreateClient(client, AllowSpew: _parameters.P4Verbose)
141         Записывает в submitP4 значение new P4Connection(client.Owner, client.Name)
145       Объявляет — int newCl = submitP4.CreateChange(Description: _parameters.Description.Replace("\\n", "\n", StringComparison.Ordinal));
146       Перебор — foreach (FileReference file in files)
148         Вызывает submitP4.Revert(String.Format("-k \"{0}\"", file.FullName), AllowSpew: _parameters.P4Verbose)
149         Вызывает submitP4.Sync(String.Format("-k \"{0}\"", file.FullName), AllowSpew: _parameters.P4Verbose)
150         Вызывает submitP4.Add(newCl, String.Format("\"{0}\"", file.FullName))
151         Вызывает submitP4.Edit(newCl, String.Format("\"{0}\"", file.FullName), AllowSpew: _parameters.P4Verbose)
152         Если _parameters.FileType != null
154           Вызывает submitP4.P4(String.Format("reopen -t \"{0}\" \"{1}\"", _parameters.FileType, file.FullName), AllowSpew: _parameters.P4Verbose)
159       Если _parameters.RevertUnchanged
161         Вызывает submitP4.RevertUnchanged(newCl)
162         Если submitP4.TryDeleteEmptyChange(newCl)
164           Вызывает Logger.LogInformation("No files to submit; ignored.")
165           Возвращает Task.CompletedTask
170       Объявляет — int submittedCl;
171       Вызывает submitP4.Submit(newCl, out submittedCl, Force: _parameters.Force)
172       Если submittedCl <= 0
174         Выбрасывает исключение — throw new AutomationException("Submit failed.");
177       Вызывает Logger.LogInformation("Submitted in changelist {SubmittedCL}", submittedCl)
179       Обработчик исключения — catch (P4Exception ex)
181         Вызывает Logger.LogError(KnownLogEvents.Systemic_Perforce, "{Message}", ex.Message)
182         Выбрасывает исключение — throw new AutomationException(ex.ErrorCode, ex, "{0}", ex.Message) { OutputFormat = AutomationExceptionOutputFormat.Silent };
185 Возвращает Task.CompletedTask
```

<a id="sym-5017"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SubmitTask.cs, строка 191 · method

```
Write(XmlWriter writer)
```

AST · строки 191–194

```
193 Вызывает Write(writer, _parameters)
```

<a id="sym-5018"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SubmitTask.cs, строка 200 · method

```
FindConsumedTagNames()
```

AST · строки 200–203

```
202 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5019"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SubmitTask.cs, строка 209 · method

```
FindProducedTagNames()
```

AST · строки 209–212

```
211 Передаёт управление итератору — yield break;
```

<a id="sym-5020"></a>

## SymGenTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 58 · method

```
SymGenTask(SymGenTaskParameters parameters)
```

Границы Ctags · строки 58–61

```
60 Записывает в _parameters значение parameters
```

<a id="sym-5021"></a>

## ArchitecturesInBinary

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 63 · method

```
ArchitecturesInBinary(FileReference binary)
```

AST · строки 63–81

```
65 Если BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Mac
67   Возвращает null
70 Объявляет — List<UnrealArch> arches = new();
71 Объявляет — string output = Utils.RunLocalProcessAndReturnStdOut("sh", $"-c 'file \"{binary.FullName}\"'");
72 Если output.Contains("arm64", StringComparison.InvariantCulture)
74   Вызывает arches.Add(UnrealArch.Arm64)
76 Если output.Contains("x86_64", StringComparison.InvariantCulture)
78   Вызывает arches.Add(UnrealArch.X64)
80 Возвращает new UnrealArchitectures(arches)
```

<a id="sym-5022"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 89 · method

```
Execute(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 89–267

```
91 Объявляет — bool bUseRadSym = _parameters.UseRadSym;
94 Объявляет — string symbolDumperExecutable = null;
97 Объявляет — FileReference[] sourceFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet).OrderBy(x => x.FullName).ToArray();
99 Объявляет — string radSymDymperExecuable = Unreal.RootDirectory + @"\Engine\Extras\rad\Binaries\Win64\radbin.exe";
100 Объявляет — string radProcessSymExecuable = Unreal.RootDirectory + @"\Engine\Extras\rad\Binaries\Win64\symbol_path_fixer.exe";
103 Объявляет — FileReference[] symbolSourceFiles;
104 Объявляет — string workingDirectory = null;
105 Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64
107   Записывает в symbolDumperExecutable значение Unreal.RootDirectory + @"\Engine\Source\ThirdParty\Breakpad\src\tools\windows\binaries\dump_syms.exe"
108   Объявляет — string[] symbolFileExtensions = { ".pdb", ".nss", ".nrs" };
109   Записывает в symbolSourceFiles значение sourceFiles.Where(x => symbolFileExtensions.Contains(x.GetExtension())).ToArray()
111   Записывает в workingDirectory значение Unreal.RootDirectory + @"\Engine\Binaries\Win64"
113 Иначе
113   Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
115     Записывает в symbolDumperExecutable значение Unreal.RootDirectory + "/Engine/Source/ThirdParty/Breakpad/src/tools/mac/binaries/dump_syms"
116     Объявляет — List<FileReference> files = sourceFiles.Where(x => x.HasExtension(".dSYM")).ToList();
119     Вызывает Directory.CreateDirectory(Unreal.RootDirectory + "/Engine/Intermediate/Unzipped")
120     Объявляет — FileReference[] zippedFiles = sourceFiles.Where(x => x.FullName.Contains(".dSYM.zip", StringComparison.InvariantCulture)).ToArray();
121     Перебор — foreach (FileReference sourceFile in zippedFiles)
123       Объявляет — string[] unzippedFiles = CommandUtils.UnzipFiles(sourceFile.FullName, Unreal.RootDirectory + "/Engine/Intermediate/Unzipped").ToArray();
124       Вызывает files.Add(new FileReference(Unreal.RootDirectory + "/Engine/Intermediate/Unzipped/" + sourceFile.GetFileNameWithoutExtension()))
126     Перебор — foreach (FileReference sourceFile in files)
128       Вызывает Logger.LogInformation("Source File: {Arg0}", sourceFile.FullName)
130     Записывает в symbolSourceFiles значение files.Where(x => x.HasExtension(".dSYM")).ToArray()
132   Иначе
132     Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Linux
134       Записывает в symbolDumperExecutable значение Unreal.RootDirectory + "/Engine/Binaries/Linux/dump_syms"
135       Объявляет — string[] symbolFileExtensions = { ".debug" };
136       Записывает в symbolSourceFiles значение sourceFiles.Where(x => symbolFileExtensions.Contains(x.GetExtension())).ToArray()
139     Иначе
140       Выбрасывает исключение — throw new AutomationException("Symbol generation failed: Unknown platform {0}", BuildHostPlatform.Current.Platform);
144 Перебор — foreach (string fileName in symbolSourceFiles.Select(x => Path.ChangeExtension(x.FullName, ".psym")))
146   Если File.Exists(fileName)
148     Защищённый блок — try
150       Вызывает File.Delete(fileName)
152       Обработчик исключения — catch (Exception ex)
154         Выбрасывает исключение — throw new AutomationException("Symbol generation failed: Unable to delete existing symbol file: \"{0}\". Error: {1}", fileName, ex.Message.TrimEnd());
159 Если symbolSourceFiles.Length == 0
161   Вызывает Logger.LogInformation("No symbol files to convert.")
165 Объявляет — ConcurrentBag<FileReference> symbolFiles = new ConcurrentBag<FileReference>();
167 Вызывает Parallel.ForEach(symbolSourceFiles, (sourceFile) => { string symbolFileName = Path.ChangeExtension(sourceFile.FullName, ".psym"); string radSymbolTemp = Path.ChangeExtension(sourceFile.FullName, ".radpsym"); // Check if higher priority debug file or binary already created symbols if (File.Exists(symbolFileName)) { return; } Logger.LogInformation("Dumping Symbols: {Arg0} to {SymbolFileName}", sourceFile.FullName, symbolFileName); string dumpSymsArgs; string symbolDumperExeForFile = symbolDumperExecutable; if (bUseRadSym && sourceFile.GetExtension() == ".pdb") { symbolDumperExeForFile = radSymDymperExecuable; dumpSymsArgs = $"--breakpad {sourceFile.FullName} -out:{radSymbolTemp}"; } else { string extraOptions = ""; if (BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac) { // dump_syms has a bug where if a universal binary is fed into it, on an Intel mac, it will fail to find the current architecture // (but not on Arm macs). Specify the host architecture as a param to cause expected behavior (until we make one output per Arch) if (ArchitecturesInBinary(sourceFile).bIsMultiArch) { // ExtraOptions = $"-a {MacExports.HostArchitecture.AppleName} "; // Since IBs are universal and we typically only care about arm symbols, force // the arch to always be arm. extraOptions = $"-a arm64 "; } } dumpSymsArgs = extraOptions + "\"" + sourceFile.FullName + "\""; } IProcessResult result = CommandUtils.Run(symbolDumperExeForFile, dumpSymsArgs, null, CommandUtils.ERunOptions.AppMustExist, null, FilterSpew, null, workingDirectory); if (result.ExitCode == 0) { if (bUseRadSym) { // rad dumper outputs to a file, we thunk to a custom exe to do symbol munging for speed. CommandUtils.Run(radProcessSymExecuable, radSymbolTemp + " " + Unreal.RootDirectory.FullName, null, CommandUtils.ERunOptions.AppMustExist, null, FilterSpew, null, workingDirectory); File.Move(radSymbolTemp, symbolFileName); symbolFiles.Add(new FileReference(symbolFileName)); } else { // Use streaming approach to avoid 2GB string limitation // Read directly from the process output without materializing it as a string try { using (StringBuilderReader reader = result.GetOutputReader()) { if (reader != null) { using (StreamWriter writer = new StreamWriter(symbolFileName)) { ProcessSymbols(reader, writer); symbolFiles.Add(new FileReference(symbolFileName)); } } } } catch (Exception ex) { // There was a problem generating symbols with the dump_syms tool throw new AutomationException($"Symbol generation failed: Error Generating Symbols for {symbolFileName}, Error: {ExceptionUtils.FormatException(ex)}"); } } } else { if (BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Mac && !bUseRadSym) { // If we fail, lets re-run with a verbose, -v to check for the error we are seeing // -v not available on Mac CommandUtils.Run(symbolDumperExecutable, "-v " + sourceFile.FullName, null, CommandUtils.ERunOptions.AppMustExist, null, null, null, workingDirectory); } // There was a problem generating symbols with the dump_syms tool throw new AutomationException("Symbol generation failed: Error Generating Symbols: {0}", symbolFileName); } })
260 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
262   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(symbolFiles)
266 Вызывает buildProducts.UnionWith(symbolFiles)
```

<a id="sym-5023"></a>

## ProcessSymbols

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 273 · method

```
ProcessSymbols(StringBuilderReader reader, TextWriter writer)
```

AST · строки 273–330

```
275 Объявляет — char[] fieldSeparator = { ' ' };
276 Объявляет — string rootDirectory = CommandUtils.ConvertSeparators(PathSeparator.Slash, Unreal.RootDirectory.FullName).TrimEnd('/');
278 Объявляет — bool bSawModule = false;
279 Цикл с условием — while (reader.ReadLine(out ReadOnlySpan<char> lineSpan))
281   Если lineSpan.Contains(" = ", StringComparison.InvariantCulture)
283     Вызывает Logger.LogInformation("{Text}", lineSpan.ToString())
284     Переходит к следующей итерации — continue;
287   Если !bSawModule
289     Если !lineSpan.StartsWith("MODULE", StringComparison.InvariantCulture)
291       Переходит к следующей итерации — continue;
294     Записывает в bSawModule значение true
298   Если lineSpan.StartsWith("FILE", StringComparison.InvariantCulture)
301     Объявляет — string line = lineSpan.ToString();
302     Объявляет — string[] fields = line.Split(fieldSeparator, 3);
305     Если fields.Length == 3
307       Объявляет — string fileName = CommandUtils.ConvertSeparators(PathSeparator.Slash, fields[2]);
310       Если File.Exists(fileName) && fileName.StartsWith(rootDirectory, StringComparison.OrdinalIgnoreCase)
313         Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64
315           Записывает в fileName значение FileUtils.FindCorrectCase(new FileInfo(fileName)).FullName
319         Вызывает writer.WriteLine(String.Format("FILE {0} {1}", fields[1], fileName.Substring(rootDirectory.Length + 1).Replace('\\', '/')))
320         Переходит к следующей итерации — continue;
325   Вызывает writer.WriteLine(lineSpan)
328 Возвращает true
```

<a id="sym-5024"></a>

## FilterSpew

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 335 · method

```
FilterSpew(string message)
```

AST · строки 335–346

```
337 Перебор — foreach (string filterString in s_outputFilterStrings)
339   Если message.Contains(filterString, StringComparison.InvariantCulture)
341     Возвращает null
345 Возвращает message
```

<a id="sym-5025"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 356 · method

```
Write(XmlWriter writer)
```

AST · строки 356–359

```
358 Вызывает Write(writer, _parameters)
```

<a id="sym-5026"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 365 · method

```
FindConsumedTagNames()
```

AST · строки 365–368

```
367 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5027"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 374 · method

```
FindProducedTagNames()
```

AST · строки 374–377

```
376 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5028"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/Tasks/SymGenTask.cs, строка 385 · method

```
Execute()
```

AST · строки 385–394

```
387 Объявляет — BuildGraph.Tasks.SymGenTaskParameters symGenParams = new BuildGraph.Tasks.SymGenTaskParameters();
388 Записывает в symGenParams.Files значение ParseRequiredStringParam("Files")
390 Объявляет — BuildGraph.Tasks.SymGenTask symGenTask = new BuildGraph.Tasks.SymGenTask(symGenParams);
391 Вызывает symGenTask.Execute(null, new HashSet<FileReference>(), new Dictionary<string, HashSet<FileReference>>())
393 Возвращает ExitCode.Success
```

<a id="sym-5029"></a>

## SymStoreTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SymStoreTask.cs, строка 112 · method

```
SymStoreTask(SymStoreTaskParameters parameters)
```

Границы Ctags · строки 112–115

```
114 Записывает в _parameters значение parameters
```

<a id="sym-5030"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SymStoreTask.cs, строка 123 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 123–166

```
126 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
129 Объявляет — DirectoryReference storeDir = ResolveDirectory(_parameters.StoreDir);
132 Объявляет — Platform targetPlatform = Platform.GetPlatform(_parameters.Platform);
134 Объявляет — List<FileReference> sourceFiles = new List<FileReference>();
136 Если _parameters.IndexSources && targetPlatform.SymbolServerSourceIndexingRequiresListOfSourceFiles
138   Вызывает Logger.LogInformation("Discovering source code files...")
140   Записывает в sourceFiles значение ResolveFilespec(Unreal.RootDirectory, _parameters.SourceFiles, tagNameToFileSet).ToList()
143 Вызывает CommandUtils.OptionallyTakeLock(targetPlatform.SymbolServerRequiresLock, storeDir, TimeSpan.FromMinutes(60), () => { // symstore has issues with processing same file in multiple folders, so run multiple passes with only unique filenames bool anyError = false; while (files.Count > 0) { List<FileReference> publishFiles = files.DistinctBy(x => x.GetFileName().ToUpperInvariant()).ToList(); files = [.. files.Except(publishFiles)]; if (!targetPlatform.PublishSymbols(storeDir, publishFiles, _parameters.IndexSources, sourceFiles, _parameters.Product, _parameters.Branch, _parameters.Change, _parameters.BuildVersion, _parameters.VFSMapping)) { anyError = true; } } if (anyError) { throw new AutomationException("Failure publishing symbol files."); } })
165 Возвращает Task.CompletedTask
```

<a id="sym-5031"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SymStoreTask.cs, строка 171 · method

```
Write(XmlWriter writer)
```

AST · строки 171–174

```
173 Вызывает Write(writer, _parameters)
```

<a id="sym-5032"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SymStoreTask.cs, строка 180 · method

```
FindConsumedTagNames()
```

AST · строки 180–183

```
182 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5033"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SymStoreTask.cs, строка 189 · method

```
FindProducedTagNames()
```

AST · строки 189–192

```
191 Передаёт управление итератору — yield break;
```

<a id="sym-5034"></a>

## TagReceiptTask

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 93 · method

```
TagReceiptTask(TagReceiptTaskParameters parameters)
```

Границы Ctags · строки 93–105

```
95 Записывает в _parameters значение parameters
97 Если !String.IsNullOrEmpty(_parameters.BuildProductType)
99   Записывает в _buildProductType значение (BuildProductType)Enum.Parse(typeof(BuildProductType), _parameters.BuildProductType)
101 Если !String.IsNullOrEmpty(_parameters.StagedFileType)
103   Записывает в _stagedFileType значение (StagedFileType)Enum.Parse(typeof(StagedFileType), _parameters.StagedFileType)
```

<a id="sym-5035"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 113 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 113–132

```
116 Если _parameters.ProjectDir != null
118   Вызывает Logger.LogWarning("The ProjectDir argument to the TagReceipt parameter is deprecated. This path is now determined automatically from the receipt.")
122 Объявляет — DirectoryReference engineDir = _parameters.EngineDir ?? Unreal.EngineDirectory;
125 Объявляет — IEnumerable<FileReference> targetFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
128 Объявляет — HashSet<FileReference> files = await Execute(engineDir, targetFiles, _parameters.BuildProducts, _buildProductType, _parameters.RuntimeDependencies, _stagedFileType);
131 Вызывает FindOrAddTagSet(tagNameToFileSet, _parameters.With).UnionWith(files)
```

<a id="sym-5036"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 134 · method

```
Execute(DirectoryReference engineDir, IEnumerable<FileReference> targetFiles, bool buildProducts, BuildProductType? buildProductType, bool runtimeDependencies, StagedFileType? stagedFileType = null)
```

AST · строки 134–199

```
136 Объявляет — HashSet<FileReference> files = new HashSet<FileReference>();
138 Перебор — foreach (FileReference targetFile in targetFiles)
141   Если targetFile.GetExtension() != ".target"
143     Выбрасывает исключение — throw new AutomationException("Invalid file passed to TagReceipt task ({0})", targetFile.FullName);
147   Объявляет — TargetReceipt receipt;
148   Если !TargetReceipt.TryRead(targetFile, engineDir, out receipt)
150     Вызывает Logger.LogWarning("Unable to load file using TagReceipt task ({Arg0})", targetFile.FullName)
151     Переходит к следующей итерации — continue;
154   Если buildProducts
156     Перебор — foreach (BuildProduct buildProduct in receipt.BuildProducts)
158       Если buildProductType.HasValue && buildProduct.Type != buildProductType.Value
160         Переходит к следующей итерации — continue;
162       Если stagedFileType.HasValue && TargetReceipt.GetStageTypeFromBuildProductType(buildProduct) != stagedFileType.Value
164         Переходит к следующей итерации — continue;
166       Вызывает files.Add(buildProduct.Path)
170   Если runtimeDependencies
172     Перебор — foreach (RuntimeDependency runtimeDependency in receipt.RuntimeDependencies)
175       Если buildProductType.HasValue
177         Переходит к следующей итерации — continue;
179       Если stagedFileType.HasValue && runtimeDependency.Type != stagedFileType.Value
181         Переходит к следующей итерации — continue;
185       Объявляет — FileReference dependencyPath = runtimeDependency.Path;
186       Если FileReference.Exists(dependencyPath)
188         Вызывает files.Add(dependencyPath)
190       Иначе
190         Если runtimeDependency.Type != UnrealBuildTool.StagedFileType.DebugNonUFS
192           Вызывает Logger.LogWarning("File listed as RuntimeDependency in {Arg0} does not exist ({Arg1})", targetFile.FullName, dependencyPath.FullName)
198 Возвращает Task.FromResult(files)
```

<a id="sym-5037"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 204 · method

```
Write(XmlWriter writer)
```

AST · строки 204–207

```
206 Вызывает Write(writer, _parameters)
```

<a id="sym-5038"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 213 · method

```
FindConsumedTagNames()
```

AST · строки 213–216

```
215 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5039"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 222 · method

```
FindProducedTagNames()
```

AST · строки 222–225

```
224 Возвращает FindTagNamesFromList(_parameters.With)
```

<a id="sym-5040"></a>

## TagReceiptsAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/TagReceiptTask.cs, строка 236 · method

```
TagReceiptsAsync(this FileSet files, DirectoryReference engineDir = null, bool buildProducts = false, BuildProductType? buildProductType = null, bool runtimeDependencies = false, StagedFileType? stagedFileType = null)
```

AST · строки 236–240

```
238 Объявляет — HashSet<FileReference> result = await TagReceiptTask.Execute(engineDir ?? Unreal.EngineDirectory, files, buildProducts, buildProductType, runtimeDependencies, stagedFileType);
239 Возвращает FileSet.FromFiles(Unreal.RootDirectory, result)
```

<a id="sym-5041"></a>

## TagTask

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 67 · method

```
TagTask(TagTaskParameters parameters)
```

Границы Ctags · строки 67–70

```
69 Записывает в _parameters значение parameters
```

<a id="sym-5042"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 78 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 78–129

```
81 Объявляет — DirectoryReference baseDir = _parameters.BaseDir ?? Unreal.RootDirectory;
84 Объявляет — List<string> excludeRules = ParseRules(baseDir, _parameters.Except ?? "", tagNameToFileSet);
87 Объявляет — HashSet<FileReference> files = new HashSet<FileReference>();
88 Если !String.IsNullOrEmpty(_parameters.Files)
90   Вызывает files.UnionWith(ResolveFilespecWithExcludePatterns(baseDir, _parameters.Files, excludeRules, tagNameToFileSet))
94 Если !String.IsNullOrEmpty(_parameters.FileLists)
96   Объявляет — HashSet<FileReference> fileLists = ResolveFilespec(baseDir, _parameters.FileLists, tagNameToFileSet);
97   Перебор — foreach (FileReference fileList in fileLists)
99     Если !FileReference.Exists(fileList)
101       Выбрасывает исключение — throw new AutomationException("Specified file list '{0}' does not exist", fileList);
104     Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(fileList);
105     Перебор — foreach (string line in lines)
107       Объявляет — string trimLine = line.Trim();
108       Если trimLine.Length > 0
110         Вызывает files.Add(FileReference.Combine(baseDir, trimLine))
117 Если _parameters.Filter != null
119   Объявляет — FileFilter filter = new FileFilter();
120   Вызывает filter.AddRules(ParseRules(baseDir, _parameters.Filter, tagNameToFileSet))
121   Вызывает files.RemoveWhere(x => !filter.Matches(x.FullName))
125 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.With))
127   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(files)
```

<a id="sym-5043"></a>

## ParseRules

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 138 · method

```
ParseRules(DirectoryReference baseDir, string delimitedPatterns, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 138–178

```
141 Объявляет — List<string> patterns = SplitDelimitedList(delimitedPatterns);
144 Объявляет — List<string> rules = new List<string>();
145 Перебор — foreach (string pattern in patterns)
147   Если pattern.StartsWith("#", StringComparison.Ordinal)
150     Объявляет — HashSet<FileReference> files = FindOrAddTagSet(tagNameToFileSet, pattern);
151     Перебор — foreach (FileReference file in files)
153       Вызывает rules.Add(file.FullName)
157   Иначе
159     Если pattern.StartsWith("...", StringComparison.Ordinal)
161       Вызывает rules.Add(pattern)
163     Иначе
163       Если !pattern.Contains('/', StringComparison.Ordinal)
165         Вызывает rules.Add(".../" + pattern)
167       Иначе
167         Если !pattern.StartsWith("/", StringComparison.Ordinal)
169           Вызывает rules.Add(baseDir.FullName + "/" + pattern)
172         Иначе
173           Вызывает rules.Add(baseDir.FullName + pattern)
177 Возвращает rules
```

<a id="sym-5044"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 183 · method

```
Write(XmlWriter writer)
```

AST · строки 183–186

```
185 Вызывает Write(writer, _parameters)
```

<a id="sym-5045"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 192 · method

```
FindConsumedTagNames()
```

AST · строки 192–214

```
194 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Files))
196   Передаёт управление итератору — yield return tagName;
199 Если !String.IsNullOrEmpty(_parameters.Filter)
201   Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Filter))
203     Передаёт управление итератору — yield return tagName;
207 Если !String.IsNullOrEmpty(_parameters.Except)
209   Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Except))
211     Передаёт управление итератору — yield return tagName;
```

<a id="sym-5046"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/TagTask.cs, строка 220 · method

```
FindProducedTagNames()
```

AST · строки 220–223

```
222 Возвращает FindTagNamesFromList(_parameters.With)
```

<a id="sym-5047"></a>

## UnzipTask

Source/Programs/AutomationTool/BuildGraph/Tasks/UnzipTask.cs, строка 60 · method

```
UnzipTask(UnzipTaskParameters parameters)
```

Границы Ctags · строки 60–63

```
62 Записывает в _parameters значение parameters
```

<a id="sym-5048"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UnzipTask.cs, строка 71 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 71–101

```
73 Объявляет — DirectoryReference toDir = _parameters.ToDir;
76 Объявляет — IEnumerable<FileReference> zipFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.ZipFile, tagNameToFileSet);
79 Объявляет — HashSet<FileReference> outputFiles = new HashSet<FileReference>();
80 Перебор — foreach (FileReference zipFile in zipFiles)
82   Если _parameters.UseLegacyUnzip
84     Вызывает outputFiles.UnionWith(CommandUtils.LegacyUnzipFiles(zipFile.FullName, toDir.FullName, _parameters.OverwriteFiles).Select(x => new FileReference(x)))
87   Иначе
88     Вызывает outputFiles.UnionWith(CommandUtils.UnzipFiles(zipFile, toDir, _parameters.OverwriteFiles))
93 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
95   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(outputFiles)
99 Вызывает buildProducts.UnionWith(outputFiles)
100 Возвращает Task.CompletedTask
```

<a id="sym-5049"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/UnzipTask.cs, строка 106 · method

```
Write(XmlWriter writer)
```

AST · строки 106–109

```
108 Вызывает Write(writer, _parameters)
```

<a id="sym-5050"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/UnzipTask.cs, строка 115 · method

```
FindConsumedTagNames()
```

AST · строки 115–118

```
117 Возвращает FindTagNamesFromFilespec(_parameters.ZipFile)
```

<a id="sym-5051"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/UnzipTask.cs, строка 124 · method

```
FindProducedTagNames()
```

AST · строки 124–127

```
126 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5052"></a>

## UploadCloudSymbolsTask

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 68 · method

```
UploadCloudSymbolsTask(UploadCloudSymbolsTaskParameters parameters)
```

Границы Ctags · строки 68–71

```
70 Записывает в _parameters значение parameters
```

<a id="sym-5053"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 79 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 79–129

```
82 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
84 Объявляет — using HttpClient httpClient = new HttpClient();
85 Записывает в httpClient.BaseAddress значение GetCloudHost()
86 Вызывает httpClient.DefaultRequestHeaders.Accept.Clear()
87 Вызывает httpClient.DefaultRequestHeaders.Accept.Add(new MediaTypeWithQualityHeaderValue(CustomMediaTypeNames.UnrealCompactBinary))
88 Записывает в httpClient.DefaultRequestHeaders.Authorization значение new AuthenticationHeaderValue("Bearer", GetAccessToken())
90 Перебор — foreach (FileReference file in files)
92   Объявляет — string moduleName = file.GetFileName();
94   Если !Path.GetExtension(moduleName).Equals(".pdb", StringComparison.OrdinalIgnoreCase)
96     Вызывает Logger.LogInformation("Skipping file {FileName}", moduleName)
97     Переходит к следующей итерации — continue;
100   Вызывает Logger.LogInformation("Uploading module {ModuleName}", moduleName)
102   Операция — #pragma warning disable CA2000 // BinaryReader leaves the Stream open, so this `using` statement will dispose it
103   Объявляет — await using Stream fileStream = File.OpenRead(file.FullName);
104   Операция — #pragma warning restore CA2000
106   Объявляет — List<ChunkMetadata> chunks = await ChunkAsync(fileStream);
107   Объявляет — Dictionary<IoHash, ChunkMetadata> chunksByHash = chunks.ToDictionary(c => c.Hash, c => c);
109   Объявляет — NeedsResponse putModuleResponse = await PutModuleAsync(httpClient, moduleName, fileStream, chunks);
111   Перебор — foreach (IoHash ioHash in putModuleResponse.Needs)
113     Если chunksByHash.TryGetValue(ioHash, out ChunkMetadata chunkMetadata)
115       Вызывает Logger.LogInformation("Uploading hash {IoHash} for module {ModuleName} with size {Size}", chunkMetadata.Hash, moduleName, chunkMetadata.Length)
117       Объявляет — byte[] chunk = new byte[chunkMetadata.Length];
118       Вызывает fileStream.Seek(chunkMetadata.Offset, SeekOrigin.Begin)
119       Операция — await fileStream.ReadExactlyAsync(chunk, 0, chunk.Length)
121       Операция — await PutBlobAsync(httpClient, moduleName, chunkMetadata.Hash, chunk)
124     Иначе
125       Выбрасывает исключение — throw new AutomationException("Needed chunk with hash {0} was not found in file {1}", ioHash, file.FullName);
```

<a id="sym-5054"></a>

## GetCloudHost

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 131 · method

```
GetCloudHost()
```

AST · строки 131–156

```
133 Объявляет — string publishHostEnvVar = "UE-CloudPublishHost";
135 Если !OperatingSystem.IsWindows()
137   Записывает в publishHostEnvVar значение publishHostEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
140 Объявляет — string result;
142 Если !String.IsNullOrEmpty(_parameters.Host)
144   Записывает в result значение _parameters.Host
146 Иначе
146   Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(publishHostEnvVar))
148     Записывает в result значение Environment.GetEnvironmentVariable(publishHostEnvVar)!
151   Иначе
152     Выбрасывает исключение — throw new AutomationException($"Missing {publishHostEnvVar} environment variable; unable to determine cloud host.");
155 Возвращает new Uri(result)
```

<a id="sym-5055"></a>

## GetAccessToken

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 158 · method

```
GetAccessToken()
```

AST · строки 158–183

```
160 Объявляет — string accessTokenEnvVar = "UE-CloudDataCacheAccessToken";
162 Если !OperatingSystem.IsWindows()
164   Записывает в accessTokenEnvVar значение accessTokenEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
167 Объявляет — string result;
169 Если !String.IsNullOrEmpty(_parameters.AccessToken)
171   Записывает в result значение _parameters.AccessToken
173 Иначе
173   Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(accessTokenEnvVar))
175     Записывает в result значение Environment.GetEnvironmentVariable(accessTokenEnvVar)!
178   Иначе
179     Выбрасывает исключение — throw new AutomationException($"Missing {accessTokenEnvVar} environment variable; unable to find access token to use.");
182 Возвращает result
```

<a id="sym-5056"></a>

## ChunkMetadata

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 185 · method

```
ChunkMetadata(IoHash hash, long offset, long length)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-5056)

<a id="sym-5057"></a>

## ChunkAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 192 · method

```
ChunkAsync(Stream stream, int fixedChunkSize = 64 * 1024 * 1024)
```

AST · строки 192–222

```
194 Вызывает stream.Seek(0, SeekOrigin.Begin)
196 Объявляет — long minLastChunkSize = Math.Min(128 * 1024, fixedChunkSize / 32);
197 Объявляет — byte[] buffer = new byte[fixedChunkSize + minLastChunkSize];
199 Объявляет — List<ChunkMetadata> results = new List<ChunkMetadata>();
201 Объявляет — long offset = 0;
203 Цикл с условием — while (offset < stream.Length)
205   Объявляет — long bytesLeft = stream.Length - offset;
206   Объявляет — long chunkSize = Math.Min(bytesLeft, fixedChunkSize);
208   Если bytesLeft - chunkSize < minLastChunkSize
210     Записывает в chunkSize значение bytesLeft
213   Операция — await stream.ReadExactlyAsync(buffer, 0, (int)chunkSize)
215   Объявляет — IoHash hash = IoHash.Compute(new ReadOnlySpan<byte>(buffer, 0, (int)chunkSize));
216   Вызывает results.Add(new ChunkMetadata(hash, offset, chunkSize))
218   Обновляет offset операцией += с chunkSize
221 Возвращает results
```

<a id="sym-5058"></a>

## PutModuleAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 224 · method

```
PutModuleAsync(HttpClient httpClient, string moduleName, Stream stream, List<ChunkMetadata> chunks)
```

AST · строки 224–237

```
226 Записывает в (string pdbIdentifier, int pdbAge) значение ExtractModuleInformation(moduleName, stream)
227 Объявляет — byte[] putSymbolsPayload = CreatePutSymbolsPayload(chunks, moduleName, pdbIdentifier, pdbAge, stream.Length);
229 Объявляет — using HttpResponseMessage response = await CallWithRetriesAsync(async () => { using ByteArrayContent requestContent = new ByteArrayContent(putSymbolsPayload); requestContent.Headers.ContentType = new MediaTypeHeaderValue(CustomMediaTypeNames.UnrealCompactBinary); return await httpClient.PutAsync(new Uri($"api/v1/symbols/{_parameters.Namespace}/{moduleName}", UriKind.Relative), requestContent); });
236 Возвращает await response.Content.ReadAsCompactBinaryAsync<NeedsResponse>()
```

<a id="sym-5059"></a>

## PutBlobAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 239 · method

```
PutBlobAsync(HttpClient httpClient, string moduleName, IoHash hash, byte[] chunk)
```

AST · строки 239–251

```
241 Объявляет — using MemoryStream compressedStream = new MemoryStream();
242 Вызывает CompressedBuffer.CompressContent(compressedStream, OodleCompressorType.Mermaid, OodleCompressionLevel.VeryFast, chunk)
243 Объявляет — byte[] compressedChunk = compressedStream.ToArray();
245 Объявляет — using HttpResponseMessage response = await CallWithRetriesAsync(async () => { using ByteArrayContent requestContent = new ByteArrayContent(compressedChunk); requestContent.Headers.ContentType = new MediaTypeHeaderValue(CustomMediaTypeNames.UnrealCompressedBuffer); return await httpClient.PutAsync(new Uri($"api/v1/symbols/{_parameters.Namespace}/{moduleName}/blobs/{hash}", UriKind.Relative), requestContent); });
```

<a id="sym-5060"></a>

## CallWithRetriesAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 253 · method

```
CallWithRetriesAsync(Func<Task<HttpResponseMessage>> func, int maxAttempts = 10, double initialBackoffSeconds = 0.5, double maxBackoffSeconds = 60.0)
```

AST · строки 253–300

```
255 Объявляет — TimeSpan backoff = TimeSpan.FromSeconds(initialBackoffSeconds);
256 Объявляет — TimeSpan maxBackoff = TimeSpan.FromSeconds(maxBackoffSeconds);
258 Цикл — for (int attempt = 0; attempt < maxAttempts; attempt++)
260   Объявляет — HttpResponseMessage? result = null;
262   Защищённый блок — try
264     Записывает в result значение await func()
265     Вызывает result.EnsureSuccessStatusCode()
266     Возвращает result
268     Обработчик исключения — catch (HttpRequestException e)
270       Вызывает result?.Dispose()
272       Выбор ветви — switch (e.StatusCode)
273         Операция — { case HttpStatusCode.RequestTimeout: case HttpStatusCode.TooManyRequests: case HttpStatusCode.InternalServerError: case HttpStatusCode.BadGateway: case HttpStatusCode.ServiceUnavailable: case HttpStatusCode.GatewayTimeout: break; default: throw new AutomationException("Response with status code {0} cannot be retried", e.StatusCode ?? 0); }
286   Если attempt < maxAttempts - 1
288     Операция — await Task.Delay(backoff)
290     Обновляет backoff операцией *= с 2
292     Если backoff > maxBackoff
294       Записывает в backoff значение maxBackoff
299 Выбрасывает исключение — throw new AutomationException("Exhausted retry attempts");
```

<a id="sym-5061"></a>

## CreatePutSymbolsPayload

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 302 · method

```
CreatePutSymbolsPayload(List<ChunkMetadata> pdbChunks, string moduleName, string pdbIdentifier, int pdbAge, long pdbSize)
```

AST · строки 302–325

```
304 Объявляет — CbWriter writer = new CbWriter();
305 Вызывает writer.BeginObject()
307 Вызывает writer.BeginArray("pdbChunks")
309 Перебор — foreach (ChunkMetadata chunkMetadata in pdbChunks)
311   Вызывает writer.WriteBinaryAttachmentValue(chunkMetadata.Hash)
314 Вызывает writer.EndArray()
316 Вызывает writer.WriteString("moduleName", moduleName)
317 Вызывает writer.WriteString("pdbIdentifier", pdbIdentifier)
318 Вызывает writer.WriteInteger("pdbAge", pdbAge)
319 Вызывает writer.WriteInteger("pdbSize", pdbSize)
321 Вызывает writer.EndObject()
323 Объявляет — byte[] putObjectRequestPayload = writer.ToByteArray();
324 Возвращает putObjectRequestPayload
```

<a id="sym-5062"></a>

## ExtractModuleInformation

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 327 · method

```
ExtractModuleInformation(string moduleName, Stream stream)
```

AST · строки 327–337

```
329 Объявляет — string extension = Path.GetExtension(moduleName);
330 Выбор ветви — switch (extension)
331   Операция — { case ".pdb": return ExtractModuleInformationPdb(stream); default: throw new NotImplementedException($"Unhandled extension type: {extension}"); }
```

<a id="sym-5063"></a>

## ExtractModuleInformationPdb

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 339 · method

```
ExtractModuleInformationPdb(Stream stream)
```

AST · строки 339–498

```
346 Вызывает stream.Seek(0, SeekOrigin.Begin)
347 Объявляет — using BinaryReader reader = new BinaryReader(stream, Encoding.ASCII, leaveOpen: true);
350 Объявляет — const string MagicHeader = "Microsoft C/C++ MSF 7.00\r\n\u001aDS\0\0\0";
351 Объявляет — byte[] magicBytes = reader.ReadBytes(MagicHeader.Length);
352 Объявляет — string magicString = Encoding.ASCII.GetString(magicBytes);
353 Если !String.Equals(magicString, MagicHeader, StringComparison.OrdinalIgnoreCase)
355   Выбрасывает исключение — throw new Exception("Failed to find expected magic for pdb header");
359 Объявляет — int blockSize = reader.ReadInt32();
360 Объявляет — int freeBlockMapIndex = reader.ReadInt32();
361 Объявляет — int blockCount = reader.ReadInt32();
362 Объявляет — int directoryStreamLength = reader.ReadInt32();
363 Объявляет — int _ = reader.ReadInt32();
364 Объявляет — int hintBlock = reader.ReadInt32();
366 Выбор ветви — switch (blockSize)
367   Операция — { case 512: case 1024: case 2048: case 4096: break; default: throw new Exception($"Unsupported block size: {blockSize}"); }
377 Если freeBlockMapIndex != 1 && freeBlockMapIndex != 2
379   Выбрасывает исключение — throw new Exception("Unexpected free block map index");
382 Если blockCount * (long)blockSize != reader.BaseStream.Length
384   Выбрасывает исключение — throw new Exception("Unexpected pdb stream length");
388 Объявляет — long freeBlockOffset = (long)blockSize * hintBlock;
389 Вызывает reader.BaseStream.Seek(freeBlockOffset, SeekOrigin.Begin)
391 Объявляет — int directoryStreamBlockCount = (int)Math.Ceiling((double)directoryStreamLength / blockSize);
392 Объявляет — int[] directoryBlocks = new int[directoryStreamBlockCount];
393 Цикл — for (int i = 0; i < directoryStreamBlockCount; ++i)
395   Записывает в directoryBlocks[i] значение reader.ReadInt32()
398 Объявляет — byte[] streamDirectory = new byte[directoryStreamBlockCount * blockSize];
399 Объявляет — int streamDirectoryOffset = 0;
401 Перебор — foreach (int directoryBlock in directoryBlocks)
403   Вызывает reader.BaseStream.Seek((long)blockSize * directoryBlock, SeekOrigin.Begin)
404   Обновляет streamDirectoryOffset операцией += с reader.Read(streamDirectory, streamDirectoryOffset, blockSize)
408 Объявляет — using Stream streamDirectoryStream = new MemoryStream(streamDirectory);
409 Объявляет — using BinaryReader streamDirectoryReader = new BinaryReader(streamDirectoryStream);
410 Объявляет — int streamCount = streamDirectoryReader.ReadInt32();
412 Объявляет — int[] streamLengths = new int[streamCount];
413 Цикл — for (int i = 0; i < streamCount; ++i)
415   Записывает в streamLengths[i] значение streamDirectoryReader.ReadInt32()
419 Объявляет — List<List<int>> blocks = new List<List<int>>();
420 Перебор — foreach (int streamLength in streamLengths)
422   Объявляет — List<int> blocklist = new List<int>();
424   Если streamLength > 0
426     Объявляет — int streamBlockCount = (int)Math.Ceiling((double)streamLength / blockSize);
428     Цикл — for (int j = 0; j < streamBlockCount; ++j)
430       Вызывает blocklist.Add(streamDirectoryReader.ReadInt32())
434   Вызывает blocks.Add(blocklist)
437 Объявляет — int? pdbVersion = null;
438 Объявляет — int? pdbSignature = null;
439 Объявляет — int? pdbAge = null;
440 Объявляет — Guid? pdbGuid = null;
442 Объявляет — bool infoFound = false;
444 Цикл — for (int i = 0; i < streamCount; ++i)
446   Если infoFound
448     Выходит из ближайшего цикла или switch — break;
451   Объявляет — int streamLength = streamLengths[i];
453   Если streamLength <= 0
455     Переходит к следующей итерации — continue;
458   Объявляет — byte[] streamBuffer = new byte[streamLength];
459   Объявляет — int destinationIndex = 0;
461   Объявляет — List<int> streamBlocks = blocks[i];
462   Перебор — foreach (int streamBlock in streamBlocks)
464     Вызывает reader.BaseStream.Seek(streamBlock * (long)blockSize, SeekOrigin.Begin)
465     Обновляет destinationIndex операцией += с reader.Read(streamBuffer, destinationIndex, Math.Min(blockSize, streamBuffer.Length - destinationIndex))
469   Объявляет — MemoryStream ms = new MemoryStream(streamBuffer);
470   Объявляет — using BinaryReader streamReader = new BinaryReader(ms);
471   Выбор ветви — switch (i)
472     Операция — { case 1: // PdbInfoStream pdbVersion = streamReader.ReadInt32(); pdbSignature = streamReader.ReadInt32(); pdbAge = streamReader.ReadInt32(); pdbGuid = new Guid(streamReader.ReadBytes(16)); infoFound = true; break; case 3: // DBIStream break; default: break; }
492 Если pdbGuid == null || pdbAge == null
494   Выбрасывает исключение — throw new Exception("No PDBInfoStream found, was this really a pdb?");
497 Возвращает (pdbGuid.Value.ToString("N").ToUpperInvariant(), pdbAge.Value)
```

<a id="sym-5064"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 503 · method

```
Write(XmlWriter writer)
```

AST · строки 503–506

```
505 Вызывает Write(writer, _parameters)
```

<a id="sym-5065"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 512 · method

```
FindConsumedTagNames()
```

AST · строки 512–515

```
514 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5066"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 521 · method

```
FindProducedTagNames()
```

AST · строки 521–524

```
523 Передаёт управление итератору — yield break;
```

<a id="sym-5067"></a>

## NeedsResponse

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 528 · method

```
NeedsResponse()
```

Границы Ctags · строки 528–531

```
530 Записывает в Needs значение new List<IoHash>()
```

<a id="sym-5068"></a>

## NeedsResponse

Source/Programs/AutomationTool/BuildGraph/Tasks/UploadCloudSymbolsTask.cs, строка 533 · method

```
NeedsResponse(List<IoHash> needs)
```

Границы Ctags · строки 533–536

```
535 Записывает в Needs значение needs
```

<a id="sym-5069"></a>

## WaitTask

Source/Programs/AutomationTool/BuildGraph/Tasks/WaitTask.cs, строка 35 · method

```
WaitTask(WaitTaskParameters parameters)
```

Границы Ctags · строки 35–38

```
37 Записывает в _parameters значение parameters
```

<a id="sym-5070"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/WaitTask.cs, строка 46 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 46–49

```
48 Операция — await Task.Delay(TimeSpan.FromSeconds(_parameters.Seconds))
```

<a id="sym-5071"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/WaitTask.cs, строка 54 · method

```
Write(XmlWriter writer)
```

AST · строки 54–57

```
56 Вызывает Write(writer, _parameters)
```

<a id="sym-5072"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WaitTask.cs, строка 63 · method

```
FindConsumedTagNames()
```

AST · строки 63–66

```
65 Передаёт управление итератору — yield break;
```

<a id="sym-5073"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WaitTask.cs, строка 72 · method

```
FindProducedTagNames()
```

AST · строки 72–75

```
74 Передаёт управление итератору — yield break;
```

<a id="sym-5074"></a>

## WriteJsonValueTask

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 56 · method

```
WriteJsonValueTask(WriteJsonValueTaskParameters parameters)
```

Границы Ctags · строки 56–59

```
58 Записывает в _parameters значение parameters
```

<a id="sym-5075"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 64 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 64–103

```
66 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.File, tagNameToFileSet);
68 Объявляет — JsonNode? valueNode;
69 Защищённый блок — try
71   Записывает в valueNode значение String.IsNullOrEmpty(_parameters.Value) ? null : JsonNode.Parse(_parameters.Value)
73   Обработчик исключения — catch (Exception ex)
75     Выбрасывает исключение — throw new AutomationException(ex, $"Unable to parse '{_parameters.Value}': {ex.Message}");
78 Перебор — foreach (FileReference jsonFile in files)
80   Объявляет — string jsonText = FileReference.Exists(jsonFile) ? await FileReference.ReadAllTextAsync(jsonFile) : "{}";
82   Если !_parameters.Key.StartsWith("$", StringComparison.Ordinal)
84     Выбрасывает исключение — throw new AutomationException("Key must be in JsonPath format (eg. $.Foo.Bar[123])");
87   Объявляет — JsonNode? rootNode;
88   Защищённый блок — try
90     Записывает в rootNode значение JsonNode.Parse(jsonText, documentOptions: new JsonDocumentOptions { CommentHandling = JsonCommentHandling.Skip })
92     Обработчик исключения — catch (Exception ex)
94       Выбрасывает исключение — throw new AutomationException($"Error parsing {jsonFile}: {ex.Message}");
96   Записывает в rootNode значение MergeValue(_parameters.Key, 1, rootNode, valueNode)
98   Объявляет — string newJsonText = rootNode?.ToJsonString(new JsonSerializerOptions { WriteIndented = true }) ?? String.Empty;
100   Вызывает DirectoryReference.CreateDirectory(jsonFile.Directory)
101   Операция — await FileReference.WriteAllTextAsync(jsonFile, newJsonText)
```

<a id="sym-5076"></a>

## MergeValue

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 105 · method

```
MergeValue(string key, int minIdx, JsonNode? prevValue, JsonNode? value)
```

AST · строки 105–174

```
107 Если minIdx == key.Length
109   Возвращает value
113 Объявляет — int maxIdx = minIdx + 1;
114 Цикл с условием — while (maxIdx < key.Length && key[maxIdx] != '[' && key[maxIdx] != '.')
116   Операция — maxIdx++
120 Если key[minIdx] == '.'
122   Объявляет — JsonObject? obj = prevValue as JsonObject;
123   Если obj != null
125     Записывает в obj значение obj.Deserialize<JsonObject>()
127   Обновляет obj операцией ??= с new JsonObject()
129   Объявляет — string propertyName = key.Substring(minIdx + 1, maxIdx - (minIdx + 1));
131   Объявляет — JsonNode? nextNode;
132   Вызывает obj.TryGetPropertyValue(propertyName, out nextNode)
133   Записывает в obj[propertyName] значение MergeValue(key, maxIdx, nextNode, value)
135   Возвращает obj
137 Иначе
137   Если key[minIdx] == '['
139     Если key[maxIdx - 1] != ']'
141       Выбрасывает исключение — throw new AutomationException("Missing ']' in array subscript in Json path expression '{Key}'");
144     Объявляет — string indexStr = key.Substring(minIdx + 1, (maxIdx - 1) - (minIdx + 1)).Trim();
146     Объявляет — int index = Int32.MaxValue;
147     Если indexStr.Length > 0
149       Записывает в index значение Int32.Parse(indexStr)
152     Объявляет — JsonArray? array = prevValue as JsonArray;
153     Если array != null
155       Записывает в array значение array.Deserialize<JsonArray>()
157     Обновляет array операцией ??= с new JsonArray()
159     Если index < array.Count
161       Записывает в array[index] значение MergeValue(key, maxIdx, array[index], value)
164     Иначе
165       Вызывает array.Add(MergeValue(key, maxIdx, null, value))
168     Возвращает array
171   Иначе
172     Выбрасывает исключение — throw new AutomationException($"Unable to parse JSON path after '{key}'");
```

<a id="sym-5077"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 179 · method

```
Write(XmlWriter writer)
```

AST · строки 179–182

```
181 Вызывает Write(writer, _parameters)
```

<a id="sym-5078"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 187 · method

```
FindConsumedTagNames()
```

AST · строки 187–193

```
189 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.File))
191   Передаёт управление итератору — yield return tagName;
```

<a id="sym-5079"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteJsonValueTask.cs, строка 198 · method

```
FindProducedTagNames()
```

AST · строки 198–201

```
200 Передаёт управление итератору — yield break;
```

<a id="sym-5080"></a>

## WriteTextFileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteTextFileTask.cs, строка 65 · method

```
WriteTextFileTask(WriteTextFileTaskParameters parameters)
```

Границы Ctags · строки 65–68

```
67 Записывает в _parameters значение parameters
```

<a id="sym-5081"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteTextFileTask.cs, строка 76 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 76–120

```
78 Объявляет — string fileText = _parameters.Text;
81 Если !String.IsNullOrEmpty(_parameters.Files)
83   Если !String.IsNullOrWhiteSpace(fileText)
85     Обновляет fileText операцией += с Environment.NewLine
88   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
89   Если files.Any()
91     Обновляет fileText операцией += с String.Join(Environment.NewLine, files.Select(f => f.FullName))
96 Если !DirectoryReference.Exists(_parameters.File.Directory)
98   Вызывает DirectoryReference.CreateDirectory(_parameters.File.Directory)
101 Если _parameters.Append
103   Вызывает Logger.LogInformation("{Text}", String.Format("Appending text to file '{0}': {1}", _parameters.File, fileText))
104   Операция — await FileReference.AppendAllTextAsync(_parameters.File, Environment.NewLine + fileText)
107 Иначе
108   Вызывает Logger.LogInformation("{Text}", String.Format("Writing text to file '{0}': {1}", _parameters.File, fileText))
109   Операция — await FileReference.WriteAllTextAsync(_parameters.File, fileText)
113 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
115   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).Add(_parameters.File)
119 Вызывает buildProducts.Add(_parameters.File)
```

<a id="sym-5082"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteTextFileTask.cs, строка 125 · method

```
Write(XmlWriter writer)
```

AST · строки 125–128

```
127 Вызывает Write(writer, _parameters)
```

<a id="sym-5083"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteTextFileTask.cs, строка 134 · method

```
FindConsumedTagNames()
```

AST · строки 134–140

```
136 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Files))
138   Передаёт управление итератору — yield return tagName;
```

<a id="sym-5084"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/WriteTextFileTask.cs, строка 146 · method

```
FindProducedTagNames()
```

AST · строки 146–149

```
148 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5085"></a>

## ZenExportSnapshotTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 264 · method

```
ZenExportSnapshotTask(ZenExportSnapshotTaskParameters parameters)
```

Границы Ctags · строки 264–267

```
266 Записывает в _parameters значение parameters
```

<a id="sym-5086"></a>

## ZenExeFileReference

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 273 · method

```
ZenExeFileReference()
```

AST · строки 273–276

```
275 Возвращает ResolveFile(String.Format("Engine/Binaries/{0}/zen{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""))
```

<a id="sym-5087"></a>

## ZenLaunch

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 284 · method

```
ZenLaunch(FileReference projectFile)
```

AST · строки 284–293

```
287 Объявляет — FileReference zenLaunchExe = ResolveFile(String.Format("Engine/Binaries/{0}/ZenLaunch{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""));
289 Объявляет — StringBuilder zenLaunchCommandline = new StringBuilder();
290 Вызывает zenLaunchCommandline.AppendFormat("{0} -SponsorProcessID={1}", CommandUtils.MakePathSafeToUseWithCommandLine(projectFile.FullName), Environment.ProcessId)
292 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenLaunchExe.FullName, zenLaunchCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5088"></a>

## GetDefaultJsonSerializerOptions

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 295 · method

```
GetDefaultJsonSerializerOptions()
```

AST · строки 295–303

```
297 Объявляет — JsonSerializerOptions options = new JsonSerializerOptions();
298 Записывает в options.AllowTrailingCommas значение true
299 Записывает в options.ReadCommentHandling значение JsonCommentHandling.Skip
300 Записывает в options.PropertyNameCaseInsensitive значение true
301 Вызывает options.Converters.Add(new JsonStringEnumConverter())
302 Возвращает options
```

<a id="sym-5089"></a>

## LoadJson

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 326 · method

```
LoadJson(FileReference file)
```

AST · строки 326–330

```
328 Объявляет — byte[] data = FileReference.ReadAllBytes(file);
329 Возвращает JsonSerializer.Deserialize<T>(data, GetDefaultJsonSerializerOptions())!
```

<a id="sym-5090"></a>

## SanitizeOplogName

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 332 · method

```
SanitizeOplogName(string name)
```

AST · строки 332–335

```
334 Возвращает name.Replace('/', '_').Replace(' ', '_').Replace('+', '_').Replace('-', '_')
```

<a id="sym-5091"></a>

## GetCloudBucketName

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 337 · method

```
GetCloudBucketName()
```

AST · строки 337–347

```
339 Объявляет — string bucketName = _parameters.DestinationCloudBucket;
340 Объявляет — string projectNameAsBucketName = _parameters.Project.GetFileNameWithoutAnyExtensions().ToLowerInvariant();
341 Если String.IsNullOrEmpty(bucketName)
343   Записывает в bucketName значение projectNameAsBucketName
345 Записывает в bucketName значение SanitizeBucketName(bucketName)
346 Возвращает bucketName
```

<a id="sym-5092"></a>

## WriteExportSource

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 349 · method

```
WriteExportSource(JsonWriter writer, SnapshotStorageType destinationStorageType, ExportSourceData exportSource, string name, string destinationId)
```

AST · строки 349–414

```
351 Объявляет — string targetPlatform = _parameters.SnapshotDescriptorPlatform;
352 Если String.IsNullOrEmpty(targetPlatform)
354   Записывает в targetPlatform значение exportSource._targetPlatform
356 Вызывает writer.WriteObjectStart()
357 Выбор ветви — switch (destinationStorageType)
358   Операция — { case SnapshotStorageType.Builds: case SnapshotStorageType.Cloud: string bucketName = GetCloudBucketName(); string hostName = _parameters.SnapshotDescriptorCloudHost; if (String.IsNullOrEmpty(hostName)) { hostName = _parameters.DestinationCloudHost; } string httpVersion = _parameters.SnapshotDescriptorCloudHttpVersion; if (String.IsNullOrEmpty(httpVersion)) { httpVersion = _parameters.DestinationCloudHttpVersion; } string storageTypeName = "cloud"; string storageIdentifierName = "key"; if (destinationStorageType == SnapshotStorageType.Builds) { storageTypeName = "builds"; storageIdentifierName = "builds-id"; } writer.WriteValue("name", name); writer.WriteValue("type", storageTypeName); writer.WriteValue("targetplatform", targetPlatform); writer.WriteValue("host", hostName); if (!String.IsNullOrEmpty(httpVersion) && !httpVersion.Equals("None", StringComparison.OrdinalIgnoreCase)) { writer.WriteValue("httpversion", httpVersion); } writer.WriteValue("namespace", _parameters.DestinationCloudNamespace); writer.WriteValue("bucket", bucketName); writer.WriteValue(storageIdentifierName, destinationId); break; case SnapshotStorageType.Zen: string projectName = _parameters.Project.GetFileNameWithoutAnyExtensions().ToLowerInvariant() + ".oplog"; writer.WriteValue("name", name); writer.WriteValue("type", "zen"); writer.WriteValue("targetplatform", targetPlatform); writer.WriteValue("host", _parameters.DestinationZenHost); writer.WriteValue("projectid", projectName); writer.WriteValue("oplogid", SanitizeOplogName(name)); break; case SnapshotStorageType.File: writer.WriteValue("name", name); writer.WriteValue("type", "file"); writer.WriteValue("targetplatform", targetPlatform); writer.WriteValue("directory", _parameters.DestinationFileDir.FullName); writer.WriteValue("filename", _parameters.DestinationFileName); break; }
413 Вызывает writer.WriteObjectEnd()
```

<a id="sym-5093"></a>

## TryRunAndLogWithoutSpew

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 416 · method

```
TryRunAndLogWithoutSpew(string app, string commandLine, bool ignoreFailure, out int exitCode)
```

AST · строки 416–439

```
418 Объявляет — ProcessResult.SpewFilterCallbackType silentOutputFilter = new ProcessResult.SpewFilterCallbackType(line => { return null; });
422 Защищённый блок — try
424   Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, app, commandLine, MaxSuccessCode: 0, Options: CommandUtils.ERunOptions.Default, SpewFilterCallback: silentOutputFilter)
426   Обработчик исключения — catch (CommandUtils.CommandFailedException e)
428     Если !ignoreFailure
430       Вызывает Logger.LogWarning("{Text}", e.ToString())
433     Записывает в exitCode значение (int)e.ErrorCode
434     Возвращает false
437 Записывает в exitCode значение 0
438 Возвращает true
```

<a id="sym-5094"></a>

## TryExportOplogCommand

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 441 · method

```
TryExportOplogCommand(string app, string commandLine)
```

AST · строки 441–467

```
443 Объявляет — int attempt = 0;
445 Объявляет — int[] waitDurationWebSeconds = [60, 300, 900, 3600];
446 Объявляет — int attemptLimit = waitDurationWebSeconds.Length;
448 Цикл с условием — while (attempt < attemptLimit)
450   Если TryRunAndLogWithoutSpew(app, commandLine, false, out int exitCode)
452     Возвращает true
456   Объявляет — bool isGatewayError = exitCode is 502 or 504 or 69 or 92 or 93 or 84;
457   Объявляет — int waitDuration = isGatewayError ? waitDurationWebSeconds[attempt] : 0;
458   Объявляет — bool willRetry = attempt < (attemptLimit - 1);
459   Вызывает Logger.LogWarning("Attempt {AttemptNum} of exporting the oplog failed, {Action}...", attempt + 1, willRetry ? $"retrying after {waitDuration}s" : "abandoning")
460   Если willRetry
462     Вызывает Thread.Sleep(TimeSpan.FromSeconds(waitDuration))
464   Записывает в attempt значение attempt + 1
466 Возвращает false
```

<a id="sym-5095"></a>

## IsValidCharacter

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 469 · method

```
IsValidCharacter(char character)
```

AST · строки 469–469

```
469 Результат выражения — character <= 0x7f && IsValidCharacter((byte)character)
```

<a id="sym-5096"></a>

## IsValidCharacter

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 471 · method

```
IsValidCharacter(byte character)
```

AST · строки 471–486

```
473 Если character >= 'a' && character <= 'z'
475   Возвращает true
477 Если character >= '0' && character <= '9'
479   Возвращает true
481 Если character == '-' || character == '_' || character == '.'
483   Возвращает true
485 Возвращает false
```

<a id="sym-5097"></a>

## SanitizeBucketName

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 488 · method

```
SanitizeBucketName(string inString)
```

AST · строки 488–528

```
491 Объявляет — const int MaxLength = 256;
492 Объявляет — StringBuilder result = new StringBuilder();
493 Цикл — for (int idx = 0; idx < inString.Length && result.Length < MaxLength; idx++)
495   Объявляет — char character = (char)inString[idx];
496   Если character >= 'A' && character <= 'Z'
498     Вызывает result.Append((char)('a' + (character - 'A')))
500   Иначе
500     Если character == '.'
502       Если result.Length > 0
504         Если result[^1] == '-'
506           Записывает в result[^1] значение character
509         Иначе
510           Вызывает result.Append(character)
514     Иначе
514       Если IsValidCharacter(character)
516         Вызывает result.Append(character)
518       Иначе
518         Если result.Length > 0 && result[^1] != '-' && result[^1] != '.'
520           Вызывает result.Append('-')
523 Цикл с условием — while (result.Length > 0 && (result[^1] == '-' || result[^1] == '.'))
525   Вызывает result.Remove(result.Length - 1, 1)
527 Возвращает result.ToString()
```

<a id="sym-5098"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 536 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 536–890

```
538 Объявляет — SnapshotStorageType destinationStorageType = SnapshotStorageType.Invalid;
539 Если !String.IsNullOrEmpty(_parameters.DestinationStorageType)
541   Записывает в destinationStorageType значение (SnapshotStorageType)Enum.Parse(typeof(SnapshotStorageType), _parameters.DestinationStorageType)
544 Объявляет — FileReference projectFile = _parameters.Project;
545 Если !FileReference.Exists(projectFile)
547   Выбрасывает исключение — throw new AutomationException("Missing project file - {0}", projectFile.FullName);
550 Вызывает ZenLaunch(projectFile)
552 Объявляет — List<ExportSourceData> exportSources = new List<ExportSourceData>();
553 Перебор — foreach (string platform in _parameters.Platform.Split('+'))
555   Объявляет — DirectoryReference platformCookedDirectory;
556   Если String.IsNullOrEmpty(_parameters.OverridePlatformCookedDir)
558     Записывает в platformCookedDirectory значение DirectoryReference.Combine(projectFile.Directory, "Saved", "Cooked", platform)
561   Иначе
562     Записывает в platformCookedDirectory значение new DirectoryReference(_parameters.OverridePlatformCookedDir.Replace("{Platform}", platform, StringComparison.InvariantCultureIgnoreCase))
564   Если !DirectoryReference.Exists(platformCookedDirectory)
566     Выбрасывает исключение — throw new AutomationException("Cook output directory not found ({0})", platformCookedDirectory.FullName);
569   Объявляет — FileReference projectStoreFile = FileReference.Combine(platformCookedDirectory, "ue.projectstore");
570   Объявляет — ProjectStoreData? parsedProjectStore = null;
571   Если TryLoadJson(projectStoreFile, out parsedProjectStore) && (parsedProjectStore != null) && (parsedProjectStore.ZenServer != null)
573     Объявляет — ExportSourceData newExportSource = new ExportSourceData();
574     Записывает в newExportSource._isLocalHost значение parsedProjectStore.ZenServer.IsLocalHost
575     Записывает в newExportSource._hostName значение parsedProjectStore.ZenServer.HostName
576     Записывает в newExportSource._hostPort значение parsedProjectStore.ZenServer.HostPort
577     Записывает в newExportSource._projectId значение parsedProjectStore.ZenServer.ProjectId
578     Записывает в newExportSource._oplogId значение parsedProjectStore.ZenServer.OplogId
579     Записывает в newExportSource._targetPlatform значение platform
580     Записывает в newExportSource._snapshotBaseDescriptor значение null
582     Если _parameters.SnapshotBaseDescriptorFile != null
584       Объявляет — FileReference platformSnapshotBase = new FileReference(_parameters.SnapshotBaseDescriptorFile.FullName.Replace("{Platform}", platform, StringComparison.InvariantCultureIgnoreCase));
586       Объявляет — SnapshotDescriptorCollection? parsedDescriptorCollection = null;
587       Если TryLoadJson(platformSnapshotBase, out parsedDescriptorCollection) && (parsedDescriptorCollection != null) && (parsedDescriptorCollection.Snapshots != null)
589         Перебор — foreach (SnapshotDescriptor parsedDescriptor in parsedDescriptorCollection.Snapshots)
591           Если parsedDescriptor.TargetPlatform == platform
593             Записывает в newExportSource._snapshotBaseDescriptor значение parsedDescriptor
594             Выходит из ближайшего цикла или switch — break;
600     Вызывает exportSources.Add(newExportSource)
603 Объявляет — int exportIndex;
604 Объявляет — string[] exportNames = new string[exportSources.Count];
605 Объявляет — string[] exportIds = new string[exportSources.Count];
606 Объявляет — List<ExportSourceData> successfullyExportedSources = new List<ExportSourceData>();
609 Объявляет — FileReference zenExe = ZenExeFileReference();
612 Объявляет — StringBuilder oplogExportCommandline = new StringBuilder();
613 Вызывает oplogExportCommandline.Append("oplog-export --embedloosefiles")
614 Если _parameters.ForceExport
616   Вызывает oplogExportCommandline.Append(" --force")
619 Выбор ветви — switch (destinationStorageType)
620   Операция — { case SnapshotStorageType.Builds: case SnapshotStorageType.Cloud: ProjectProperties properties = ProjectUtils.GetProjectProperties(_parameters.Project); ConfigHierarchy config = properties.EngineConfigs[HostPlatform.Current.HostEditorPlatform]; bool foundConfig = config.TryGetValueGeneric("StorageServers", "Cloud", out CloudConfiguration cloudConfig); if (String.IsNullOrEmpty(_parameters.DestinationCloudHost)) { if (!foundConfig || String.IsNullOrEmpty(cloudConfig.Host)) { throw new AutomationException("Missing destination cloud host"); } _parameters.DestinationCloudHost = cloudConfig.Host.Split(";")[0]; } if (String.IsNullOrEmpty(_parameters.DestinationCloudNamespace)) { if (!foundConfig || String.IsNullOrEmpty(cloudConfig.BuildsNamespace)) { throw new AutomationException(String.Format("Missing destination cloud namespace {0}", cloudConfig.BuildsNamespace)); } _parameters.DestinationCloudNamespace = cloudConfig.BuildsNamespace; } if (String.IsNullOrEmpty(_parameters.DestinationIdentifier)) { throw new AutomationException("Missing destination identifier when exporting to cloud"); } string bucketName = GetCloudBucketName(); string storageTypeName = "cloud"; string storageIdentifierName = "key"; if (destinationStorageType == SnapshotStorageType.Builds) { storageTypeName = "builds"; storageIdentifierName = "builds-id"; } oplogExportCommandline.AppendFormat(" --{0} {1} --namespace {2} --bucket {3}", storageTypeName, _parameters.DestinationCloudHost, _parameters.DestinationCloudNamespace, bucketName); if (!String.IsNullOrEmpty(_parameters.DestinationCloudHttpVersion)) { if (_parameters.DestinationCloudHttpVersion.Equals("http2-only", StringComparison.OrdinalIgnoreCase)) { oplogExportCommandline.Append(" --assume-http2"); } else { throw new AutomationException("Unexpected destination cloud http version"); } } exportIndex = 0; foreach (ExportSourceData exportSource in exportSources) { string hostUrlArg = String.Format("--hosturl http://{0}:{1}", exportSource._isLocalHost ? "localhost" : exportSource._hostName, exportSource._hostPort); string baseKeyArg = String.Empty; if ((destinationStorageType == SnapshotStorageType.Cloud) && (exportSource._snapshotBaseDescriptor != null) && !String.IsNullOrEmpty(exportSource._snapshotBaseDescriptor.Key)) { if (exportSource._snapshotBaseDescriptor.Type == SnapshotStorageType.Cloud) { baseKeyArg = " --basekey " + exportSource._snapshotBaseDescriptor.Key; } else { Logger.LogWarning("Base snapshot descriptor was for a snapshot storage type {Type}, but we're producing a snapshot of type cloud.  Skipping use of base snapshot.", exportSource._snapshotBaseDescriptor.Type); } } StringBuilder exportSingleSourceCommandline = new StringBuilder(oplogExportCommandline.Length); exportSingleSourceCommandline.Append(oplogExportCommandline); StringBuilder destinationNameBuilder = new StringBuilder(); destinationNameBuilder.AppendFormat("{0}.{1}.{2}", bucketName, _parameters.DestinationIdentifier, exportSource._oplogId); exportNames[exportIndex] = destinationNameBuilder.ToString().ToLowerInvariant(); string destinationId; if (destinationStorageType == SnapshotStorageType.Builds) { StringBuilder metadata = new StringBuilder(); metadata.AppendFormat("type=oplog;createdAt={0}", DateTime.UtcNow.ToString("O")); // Add keys for the job that's executing
							string? stepId = null;
							string? jobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
							if (!String.IsNullOrEmpty(jobId))
							{
								metadata.AppendFormat(";job={0}", jobId);

								stepId = Environment.GetEnvironmentVariable("UE_HORDE_STEPID");
								if (!String.IsNullOrEmpty(stepId))
								{
									metadata.AppendFormat(";step={0}", stepId);
								}
							}

							string? hordeUrl = Environment.GetEnvironmentVariable("UE_HORDE_URL");
							// if we are running in horde and have the required environment variables we append a link back to the horde job into metadata
							if (!String.IsNullOrEmpty(hordeUrl) && !String.IsNullOrEmpty(jobId) && !String.IsNullOrEmpty(stepId))
							{
								metadata.Append($";buildurl={hordeUrl}job/{jobId}?step={stepId}");
							}

							if (!String.IsNullOrEmpty(_parameters.Metadata))
							{
								metadata.AppendFormat(";{0}", _parameters.Metadata);
							}

							exportSingleSourceCommandline.AppendFormat(" --builds-metadata \"{0}\"", metadata.ToString());
							CbObjectId objectId = CbObjectId.NewObjectId();
							destinationId = objectId.ToString().ToLowerInvariant();
						}
						else
						{
							IoHash destinationKeyHash = IoHash.Compute(Encoding.UTF8.GetBytes(exportNames[exportIndex]));
							destinationId = destinationKeyHash.ToString().ToLowerInvariant();
						}

						exportIds[exportIndex] = destinationId;
						exportSingleSourceCommandline.AppendFormat(" {0} --{1} {2} {3} {4} {5}", hostUrlArg, storageIdentifierName, destinationId, baseKeyArg, exportSource._projectId, exportSource._oplogId);
						if (_parameters.SkipExport || TryExportOplogCommand(zenExe.FullName, exportSingleSourceCommandline.ToString()))
						{
							successfullyExportedSources.Add(exportSource);
						}

						exportIndex = exportIndex + 1;
					}

					break;
				case SnapshotStorageType.Zen:
					if (String.IsNullOrEmpty(_parameters.DestinationZenHost))
					{
						throw new AutomationException("Missing destination zen host");
					}
					if (String.IsNullOrEmpty(_parameters.DestinationIdentifier))
					{
						throw new AutomationException("Missing destination identifier when exporting to zen");
					}

					string projectName = projectFile.GetFileNameWithoutAnyExtensions().ToLowerInvariant() + ".oplog";

					StringBuilder createProjectCommandline = new StringBuilder();
					createProjectCommandline.AppendFormat("project-create --hosturl {0} {1}", _parameters.DestinationZenHost, projectName);
					TryRunAndLogWithoutSpew(zenExe.FullName, createProjectCommandline.ToString(), true, out int _);

					oplogExportCommandline.AppendFormat(" --zen {0}", _parameters.DestinationZenHost);

					exportIndex = 0;
					foreach (ExportSourceData exportSource in exportSources)
					{
						string hostUrlArg = String.Format("--hosturl http://{0}:{1}", exportSource._isLocalHost ? "localhost" : exportSource._hostName, exportSource._hostPort);

						StringBuilder exportSingleSourceCommandline = new StringBuilder(oplogExportCommandline.Length);
						exportSingleSourceCommandline.Append(oplogExportCommandline);

						StringBuilder destinationKeyBuilder = new StringBuilder();
						destinationKeyBuilder.AppendFormat("{0}.{1}", _parameters.DestinationIdentifier, exportSource._oplogId);
						exportNames[exportIndex] = destinationKeyBuilder.ToString().ToLowerInvariant();
						string destinationOplog = SanitizeOplogName(exportNames[exportIndex]);

						exportSingleSourceCommandline.AppendFormat(" {0} --target-project {1} --target-oplog {2} {3} {4}", hostUrlArg, projectName, destinationOplog, exportSource._projectId, exportSource._oplogId);
						if (_parameters.SkipExport || TryExportOplogCommand(zenExe.FullName, exportSingleSourceCommandline.ToString()))
						{
							successfullyExportedSources.Add(exportSource);
						}

						exportIndex = exportIndex + 1;
					}

					break;
				case SnapshotStorageType.File:
					string defaultProjectId = ProjectUtils.GetProjectPathId(projectFile);
					exportIndex = 0;
					foreach (ExportSourceData exportSource in exportSources)
					{
						StringBuilder exportNameBuilder = new StringBuilder();
						exportNameBuilder.AppendFormat("{0}.{1}.{2}", projectFile.GetFileNameWithoutAnyExtensions().ToLowerInvariant(), _parameters.DestinationIdentifier, exportSource._oplogId);
						exportNames[exportIndex] = exportNameBuilder.ToString().ToLowerInvariant();

						StringBuilder exportSingleSourceCommandline = new StringBuilder(oplogExportCommandline.Length);
						exportSingleSourceCommandline.Append(oplogExportCommandline);

						string destinationFileName = exportSource._oplogId;
						if (!String.IsNullOrEmpty(_parameters.DestinationFileName))
						{
							destinationFileName = _parameters.DestinationFileName.Replace("{Platform}", exportSource._targetPlatform, StringComparison.InvariantCultureIgnoreCase);
						}

						string projectId = String.IsNullOrEmpty(exportSource._projectId) ? defaultProjectId : exportSource._projectId;
						string baseNameArg = String.Empty;
						DirectoryReference platformDestinationFileDir = new DirectoryReference(_parameters.DestinationFileDir.FullName.Replace("{Platform}", exportSource._targetPlatform, StringComparison.InvariantCultureIgnoreCase));
						if ((exportSource._snapshotBaseDescriptor != null) && !String.IsNullOrEmpty(exportSource._snapshotBaseDescriptor.Directory) && !String.IsNullOrEmpty(exportSource._snapshotBaseDescriptor.Filename))
						{
							if (exportSource._snapshotBaseDescriptor.Type == SnapshotStorageType.File)
							{
								FileReference baseSnapshotFile = new FileReference(Path.Combine(exportSource._snapshotBaseDescriptor.Directory, exportSource._snapshotBaseDescriptor.Filename));
								if (FileReference.Exists(baseSnapshotFile))
								{
									baseNameArg = " --basename " + CommandUtils.MakePathSafeToUseWithCommandLine(baseSnapshotFile.FullName);
								}
								else
								{
									Logger.LogWarning("Base snapshot descriptor missing.  Skipping use of base snapshot.");
								}
							}
							else
							{
								Logger.LogWarning("Base snapshot descriptor was for a snapshot storage type {Type}, but we're producing a snapshot of type file. Skipping use of base snapshot.", exportSource._snapshotBaseDescriptor.Type);
							}
						}
						exportSingleSourceCommandline.AppendFormat(" --file {0} --name {1} {2} {3} {4}", CommandUtils.MakePathSafeToUseWithCommandLine(platformDestinationFileDir.FullName), destinationFileName, baseNameArg, projectId, exportSource._oplogId);

						if (_parameters.SkipExport || TryExportOplogCommand(zenExe.FullName, exportSingleSourceCommandline.ToString()))
						{
							successfullyExportedSources.Add(exportSource);
						}

						exportIndex = exportIndex + 1;
					}
					break;
				default:
					throw new AutomationException("Unknown/invalid/unimplemented destination storage type - {0}", _parameters.DestinationStorageType); }
846 Если (_parameters.SnapshotDescriptorFile != null) && successfullyExportedSources.Any()
848   Если _parameters.SnapshotDescriptorFile.FullName.Contains("{Platform}", StringComparison.OrdinalIgnoreCase)
851     Записывает в exportIndex значение 0
852     Перебор — foreach (ExportSourceData exportSource in successfullyExportedSources)
854       Объявляет — FileReference platformSnapshotDescriptorFile = new FileReference(_parameters.SnapshotDescriptorFile.FullName.Replace("{Platform}", exportSource._targetPlatform, StringComparison.InvariantCultureIgnoreCase));
855       Вызывает DirectoryReference.CreateDirectory(platformSnapshotDescriptorFile.Directory)
856       Область использования — using (JsonWriter writer = new JsonWriter(platformSnapshotDescriptorFile))
858         Вызывает writer.WriteObjectStart()
859         Вызывает writer.WriteArrayStart("snapshots")
860         Вызывает WriteExportSource(writer, destinationStorageType, exportSource, exportNames[exportIndex], exportIds[exportIndex])
861         Вызывает writer.WriteArrayEnd()
862         Вызывает writer.WriteObjectEnd()
864       Записывает в exportIndex значение exportIndex + 1
868   Иначе
870     Вызывает DirectoryReference.CreateDirectory(_parameters.SnapshotDescriptorFile.Directory)
871     Область использования — using (JsonWriter writer = new JsonWriter(_parameters.SnapshotDescriptorFile))
873       Вызывает writer.WriteObjectStart()
874       Вызывает writer.WriteArrayStart("snapshots")
876       Записывает в exportIndex значение 0
877       Перебор — foreach (ExportSourceData exportSource in successfullyExportedSources)
879         Вызывает WriteExportSource(writer, destinationStorageType, exportSource, exportNames[exportIndex], exportIds[exportIndex])
880         Записывает в exportIndex значение exportIndex + 1
883       Вызывает writer.WriteArrayEnd()
884       Вызывает writer.WriteObjectEnd()
889 Возвращает Task.CompletedTask
```

<a id="sym-5099"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 895 · method

```
Write(XmlWriter writer)
```

AST · строки 895–898

```
897 Вызывает Write(writer, _parameters)
```

<a id="sym-5100"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 904 · method

```
FindConsumedTagNames()
```

AST · строки 904–907

```
906 Передаёт управление итератору — yield break;
```

<a id="sym-5101"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 913 · method

```
FindProducedTagNames()
```

AST · строки 913–916

```
915 Передаёт управление итератору — yield break;
```

<a id="sym-5102"></a>

## CloudConfiguration

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenExportSnapshotTask.cs, строка 927 · method

```
CloudConfiguration()
```

Границы Ctags · строки 927–927

```
927 Пустое тело функции.
```

<a id="sym-5103"></a>

## ZenImportOplogTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 117 · method

```
ZenImportOplogTask(ZenImportOplogTaskParameters parameters)
```

Границы Ctags · строки 117–120

```
119 Записывает в _parameters значение parameters
```

<a id="sym-5104"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 128 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 128–188

```
130 Объявляет — SnapshotStorageType importMethod = SnapshotStorageType.Invalid;
131 Если !String.IsNullOrEmpty(_parameters.ImportType)
133   Записывает в importMethod значение (SnapshotStorageType)Enum.Parse(typeof(SnapshotStorageType), _parameters.ImportType)
136 Записывает в _projectFile значение _parameters.Project
137 Если !FileReference.Exists(_projectFile)
139   Выбрасывает исключение — throw new AutomationException("Missing project file - {0}", _projectFile.FullName);
142 Вызывает ZenExportSnapshotTask.ZenLaunch(_projectFile)
145 Объявляет — FileReference zenExe = ZenExportSnapshotTask.ZenExeFileReference();
147 Если String.IsNullOrEmpty(_parameters.RootDir)
149   Выбрасывает исключение — throw new AutomationException("RootDir was not specified");
151 Если String.IsNullOrEmpty(_parameters.ProjectName)
153   Выбрасывает исключение — throw new AutomationException("ProjectName was not specified");
157 Объявляет — string rootDir = _parameters.RootDir;
158 Объявляет — string engineDir = System.IO.Path.Combine(_parameters.RootDir, "Engine");
159 Объявляет — string projectDir = System.IO.Path.Combine(_parameters.RootDir, _projectFile.GetFileNameWithoutAnyExtensions());
160 Объявляет — string hostUrlArg = String.Format("--hosturl http://{0}:{1}", _parameters.HostName, _parameters.HostPort);
161 Объявляет — StringBuilder oplogProjectCreateCommandline = new StringBuilder();
162 Вызывает oplogProjectCreateCommandline.AppendFormat("project-create -p {0} --rootdir {1} --enginedir {2} --projectdir {3} --projectfile {4} {5}", _parameters.ProjectName, rootDir, engineDir, projectDir, _projectFile.FullName, hostUrlArg)
170 Вызывает Logger.LogInformation("Running '{Arg0} {Arg1}'", CommandUtils.MakePathSafeToUseWithCommandLine(zenExe.FullName), oplogProjectCreateCommandline.ToString())
171 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenExe.FullName, oplogProjectCreateCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
174 Выбор ветви — switch (importMethod)
175   Операция — { case SnapshotStorageType.File: ImportFromFile(zenExe); break; case SnapshotStorageType.Cloud: ImportFromCloud(zenExe); break; default: throw new AutomationException("Unknown/invalid/unimplemented import type - {0}", _parameters.ImportType); }
186 Вызывает WriteProjectStoreFile()
187 Возвращает Task.CompletedTask
```

<a id="sym-5105"></a>

## ImportFromFile

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 190 · method

```
ImportFromFile(FileReference zenExe)
```

AST · строки 190–208

```
192 Если String.IsNullOrEmpty(_parameters.OplogName)
194   Выбрасывает исключение — throw new AutomationException("OplogName was not specified");
197 Перебор — foreach (string fileToImport in _parameters.Files.Split(','))
199   Если DirectoryReference.Exists(new DirectoryReference(fileToImport))
201     Объявляет — StringBuilder oplogImportCommandline = new StringBuilder();
202     Вызывает oplogImportCommandline.AppendFormat("oplog-import --file {0} --oplog {1} -p {2}", fileToImport, _parameters.OplogName, _parameters.ProjectName)
204     Вызывает Logger.LogInformation("Running '{Arg0} {Arg1}'", CommandUtils.MakePathSafeToUseWithCommandLine(zenExe.FullName), oplogImportCommandline.ToString())
205     Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenExe.FullName, oplogImportCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5106"></a>

## WriteProjectStoreFile

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 210 · method

```
WriteProjectStoreFile()
```

AST · строки 210–234

```
212 Объявляет — DirectoryReference platformCookedDirectory = DirectoryReference.Combine(_projectFile.Directory, "Saved", "Cooked", _parameters.Platform);
213 Если !DirectoryReference.Exists(platformCookedDirectory)
215   Вызывает DirectoryReference.CreateDirectory(platformCookedDirectory)
217 Объявляет — ProjectStoreData projectStore = new ProjectStoreData();
218 Записывает в projectStore.ZenServer значение new ZenServerStoreData { ProjectId = _parameters.ProjectName, OplogId = _parameters.OplogName }
224 Объявляет — JsonSerializerOptions serializerOptions = new JsonSerializerOptions { AllowTrailingCommas = true, ReadCommentHandling = JsonCommentHandling.Skip, PropertyNameCaseInsensitive = true };
230 Вызывает serializerOptions.Converters.Add(new JsonStringEnumConverter())
232 Объявляет — FileReference projectStoreFile = FileReference.Combine(platformCookedDirectory, "ue.projectstore");
233 Вызывает File.WriteAllText(projectStoreFile.FullName, JsonSerializer.Serialize(projectStore, serializerOptions), new UTF8Encoding(encoderShouldEmitUTF8Identifier: false))
```

<a id="sym-5107"></a>

## ImportFromCloud

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 236 · method

```
ImportFromCloud(FileReference zenExe)
```

AST · строки 236–265

```
238 Если String.IsNullOrEmpty(_parameters.CloudURL)
240   Выбрасывает исключение — throw new AutomationException("Missing destination cloud host");
242 Если String.IsNullOrEmpty(_parameters.Namespace)
244   Выбрасывает исключение — throw new AutomationException("Missing destination cloud namespace");
246 Если String.IsNullOrEmpty(_parameters.Key)
248   Выбрасывает исключение — throw new AutomationException("Missing destination cloud storage key");
251 Объявляет — string bucketName = _parameters.Bucket;
252 Объявляет — string projectNameAsBucketName = _projectFile.GetFileNameWithoutAnyExtensions().ToLowerInvariant();
253 Если String.IsNullOrEmpty(bucketName)
255   Записывает в bucketName значение projectNameAsBucketName
258 Объявляет — string hostUrlArg = String.Format("--hosturl http://{0}:{1}", _parameters.HostName, _parameters.HostPort);
259 Объявляет — StringBuilder oplogImportCommandline = new StringBuilder();
260 Вызывает oplogImportCommandline.AppendFormat("oplog-import {0} --cloud {1} --namespace {2} --bucket {3}", hostUrlArg, _parameters.CloudURL, _parameters.Namespace, bucketName)
261 Вызывает oplogImportCommandline.AppendFormat(" {0}", _parameters.Key)
263 Вызывает Logger.LogInformation("Running '{Arg0} {Arg1}'", CommandUtils.MakePathSafeToUseWithCommandLine(zenExe.FullName), oplogImportCommandline.ToString())
264 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenExe.FullName, oplogImportCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5108"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 270 · method

```
Write(XmlWriter writer)
```

AST · строки 270–273

```
272 Вызывает Write(writer, _parameters)
```

<a id="sym-5109"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 279 · method

```
FindConsumedTagNames()
```

AST · строки 279–282

```
281 Передаёт управление итератору — yield break;
```

<a id="sym-5110"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportOplogTask.cs, строка 288 · method

```
FindProducedTagNames()
```

AST · строки 288–291

```
290 Передаёт управление итератору — yield break;
```

<a id="sym-5111"></a>

## ZenImportSnapshotTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 203 · method

```
ZenImportSnapshotTask(ZenImportSnapshotTaskParameters parameters)
```

Границы Ctags · строки 203–206

```
205 Записывает в _parameters значение parameters
```

<a id="sym-5112"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 211 · method

```
Write(XmlWriter writer)
```

AST · строки 211–214

```
213 Вызывает Write(writer, _parameters)
```

<a id="sym-5113"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 220 · method

```
FindConsumedTagNames()
```

AST · строки 220–223

```
222 Передаёт управление итератору — yield break;
```

<a id="sym-5114"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 229 · method

```
FindProducedTagNames()
```

AST · строки 229–232

```
231 Передаёт управление итератору — yield break;
```

<a id="sym-5115"></a>

## RunAndLogWithoutSpew

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 234 · method

```
RunAndLogWithoutSpew(string app, string commandLine)
```

AST · строки 234–248

```
236 Объявляет — ProcessResult.SpewFilterCallbackType silentOutputFilter = new ProcessResult.SpewFilterCallbackType(line => { return null; });
240 Защищённый блок — try
242   Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, app, commandLine, MaxSuccessCode: 0, Options: CommandUtils.ERunOptions.Default, SpewFilterCallback: silentOutputFilter)
244   Обработчик исключения — catch (CommandUtils.CommandFailedException e)
246     Выбрасывает исключение — throw new AutomationException("Zen command failed: {0}", e.ToString());
```

<a id="sym-5116"></a>

## ZenExeFileReference

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 250 · method

```
ZenExeFileReference()
```

AST · строки 250–253

```
252 Возвращает ResolveFile(String.Format("Engine/Binaries/{0}/zen{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""))
```

<a id="sym-5117"></a>

## ZenLaunch

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 255 · method

```
ZenLaunch(FileReference projectFile)
```

AST · строки 255–263

```
257 Объявляет — FileReference zenLaunchExe = ResolveFile(String.Format("Engine/Binaries/{0}/ZenLaunch{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""));
259 Объявляет — StringBuilder zenLaunchCommandline = new StringBuilder();
260 Вызывает zenLaunchCommandline.AppendFormat("{0} -SponsorProcessID={1}", CommandUtils.MakePathSafeToUseWithCommandLine(projectFile.FullName), Environment.ProcessId)
262 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenLaunchExe.FullName, zenLaunchCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5118"></a>

## ConvertName

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 267 · method

```
ConvertName(string name)
```

AST · строки 267–267

```
267 Результат выражения — name.ToLower()
```

<a id="sym-5119"></a>

## GetDefaultJsonSerializerOptions

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 270 · method

```
GetDefaultJsonSerializerOptions()
```

AST · строки 270–279

```
272 Объявляет — JsonSerializerOptions options = new JsonSerializerOptions();
273 Записывает в options.AllowTrailingCommas значение true
274 Записывает в options.ReadCommentHandling значение JsonCommentHandling.Skip
275 Записывает в options.PropertyNameCaseInsensitive значение true
276 Записывает в options.PropertyNamingPolicy значение new LowerCaseNamingPolicy()
277 Вызывает options.Converters.Add(new JsonStringEnumConverter())
278 Возвращает options
```

<a id="sym-5120"></a>

## GetDescriptors

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 281 · method

```
GetDescriptors(ZenImportSnapshotTaskParameters parameters)
```

AST · строки 281–324

```
283 Объявляет — SnapshotDescriptorCollection descriptors = new SnapshotDescriptorCollection();
284 Записывает в descriptors.Snapshots значение new List<SnapshotDescriptor>()
286 Если parameters.SnapshotDescriptorFile == null && String.IsNullOrEmpty(parameters.SnapshotDescriptorJSON)
288   Выбрасывает исключение — throw new AutomationException("Must provide one of either SnapshotDescriptorFile or SnapshotDescriptorJSON");
291 Если parameters.SnapshotDescriptorFile != null
293   Если !FileReference.Exists(parameters.SnapshotDescriptorFile)
295     Выбрасывает исключение — throw new AutomationException("Snapshot descriptor file {0} does not exist", parameters.SnapshotDescriptorFile.FullName);
298   Защищённый блок — try
300     Объявляет — byte[] data = FileReference.ReadAllBytes(parameters.SnapshotDescriptorFile);
301     Объявляет — SnapshotDescriptorCollection fileDescriptors = JsonSerializer.Deserialize<SnapshotDescriptorCollection>(data, GetDefaultJsonSerializerOptions());
302     Вызывает descriptors.Snapshots.AddRange(fileDescriptors.Snapshots)
304     Обработчик исключения — catch (Exception)
306       Выбрасывает исключение — throw new AutomationException("Failed to deserialize snapshot descriptors from file {0}", parameters.SnapshotDescriptorFile.FullName);
310 Если !String.IsNullOrEmpty(parameters.SnapshotDescriptorJSON)
312   Защищённый блок — try
314     Объявляет — SnapshotDescriptorCollection jsonDescriptors = JsonSerializer.Deserialize<SnapshotDescriptorCollection>(parameters.SnapshotDescriptorJSON, GetDefaultJsonSerializerOptions());
315     Вызывает descriptors.Snapshots.AddRange(jsonDescriptors.Snapshots)
317     Обработчик исключения — catch (Exception)
319       Выбрасывает исключение — throw new AutomationException("Failed to deserialize snapshot descriptors from property SnapshotDescriptorJSON");
323 Возвращает descriptors
```

<a id="sym-5121"></a>

## WriteProjectStoreFile

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 326 · method

```
WriteProjectStoreFile(string projectId, string platform, string host, int port)
```

AST · строки 326–368

```
328 Объявляет — DirectoryReference platformCookedDirectory;
330 Если String.IsNullOrEmpty(_parameters.OverridePlatformCookedDir)
332   Записывает в platformCookedDirectory значение DirectoryReference.Combine(_parameters.Project.Directory, "Saved", "Cooked", platform)
335 Иначе
336   Записывает в platformCookedDirectory значение new DirectoryReference(_parameters.OverridePlatformCookedDir.Replace("{Platform}", platform, StringComparison.InvariantCultureIgnoreCase))
339 Если !DirectoryReference.Exists(platformCookedDirectory)
341   Вызывает DirectoryReference.CreateDirectory(platformCookedDirectory)
344 Объявляет — FileReference projectStoreFile = new FileReference(Path.Combine(platformCookedDirectory.FullName, "ue.projectstore"));
346 Объявляет — ProjectStoreData data = new ProjectStoreData();
347 Записывает в data.ZenServer значение new ZenServerStoreData()
349 Записывает в data.ZenServer.IsLocalHost значение String.IsNullOrEmpty(host)
350 Записывает в data.ZenServer.HostName значение "[::1]"
351 Записывает в data.ZenServer.HostPort значение port
352 Записывает в data.ZenServer.ProjectId значение projectId
353 Записывает в data.ZenServer.OplogId значение platform
355 Если !String.IsNullOrEmpty(host)
357   Вызывает data.ZenServer.RemoteHostNames.Add(host)
360 Иначе
361   Вызывает data.ZenServer.RemoteHostNames.AddRange(GetHostAddresses())
364 Объявляет — string json = JsonSerializer.Serialize(data, GetDefaultJsonSerializerOptions());
365 Вызывает FileReference.WriteAllText(projectStoreFile, json)
367 Возвращает projectStoreFile
```

<a id="sym-5122"></a>

## GetProjectID

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 371 · method

```
GetProjectID()
```

AST · строки 371–382

```
373 Область использования — using (System.Security.Cryptography.MD5 hasher = System.Security.Cryptography.MD5.Create())
375   Объявляет — byte[] bytes = System.Text.Encoding.UTF8.GetBytes(_parameters.Project.FullName.Replace("\\", "/", StringComparison.InvariantCulture));
376   Объявляет — byte[] hashed = hasher.ComputeHash(bytes);
378   Объявляет — string hexString = Convert.ToHexString(hashed).ToLowerInvariant();
380   Возвращает _parameters.Project.GetFileNameWithoutAnyExtensions() + "." + hexString.Substring(0, 8)
```

<a id="sym-5123"></a>

## GetHostNameFQDN

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 384 · method

```
GetHostNameFQDN()
```

AST · строки 384–405

```
386 Объявляет — string hostName = Dns.GetHostName();
389 Если !hostName.Contains('.', StringComparison.InvariantCulture)
391   Объявляет — IPAddress[] ipAddresses = Dns.GetHostAddresses("");
393   Перебор — foreach (IPAddress ipAddress in ipAddresses)
395     Объявляет — string hostNameTemp = Dns.GetHostEntry(ipAddress).HostName;
396     Если hostNameTemp.Contains('.', StringComparison.InvariantCulture)
398       Записывает в hostName значение hostNameTemp
399       Выходит из ближайшего цикла или switch — break;
404 Возвращает hostName
```

<a id="sym-5124"></a>

## GetHostAddresses

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 407 · method

```
GetHostAddresses()
```

AST · строки 407–413

```
409 Возвращает Dns.GetHostAddresses("", System.Net.Sockets.AddressFamily.InterNetwork) .Select(addr => addr.ToString()) .Append($"hostname://{GetHostNameFQDN()}") .ToArray()
```

<a id="sym-5125"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenImportSnapshotTask.cs, строка 421 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 421–508

```
424 Записывает в _parameters.Project значение FileReference.FindCorrectCase(_parameters.Project)
425 Объявляет — SnapshotDescriptorCollection descriptors = GetDescriptors(_parameters);
427 Объявляет — string host;
428 Если String.IsNullOrEmpty(_parameters.RemoteZenHost)
430   Вызывает ZenLaunch(_parameters.Project)
431   Записывает в host значение "localhost:8558"
434 Иначе
435   Записывает в host значение _parameters.RemoteZenHost + ":" + _parameters.RemoteZenPort.ToString()
438 Объявляет — string projectId = String.IsNullOrEmpty(_parameters.DestinationProjectId) ? GetProjectID() : _parameters.DestinationProjectId;
440 Объявляет — DirectoryReference rootDir = Unreal.RootDirectory;
441 Объявляет — DirectoryReference engineDir = new DirectoryReference(Path.Combine(Unreal.RootDirectory.FullName, "Engine"));
442 Объявляет — DirectoryReference projectDir = _parameters.Project.Directory;
444 Объявляет — StringBuilder projectCreateCommandLine = new StringBuilder();
445 Вызывает projectCreateCommandLine.AppendFormat("project-create --force-update {0} {1} {2} {3} {4}", projectId, rootDir.FullName, engineDir.FullName, projectDir.FullName, _parameters.Project.FullName)
446 Вызывает projectCreateCommandLine.AppendFormat(" --hosturl {0}", host)
448 Объявляет — FileReference zenExe = ZenExeFileReference();
449 Вызывает RunAndLogWithoutSpew(zenExe.FullName, projectCreateCommandLine.ToString())
451 Перебор — foreach (SnapshotDescriptor descriptor in descriptors.Snapshots)
453   Объявляет — FileReference projectStoreFile = WriteProjectStoreFile(projectId, descriptor.TargetPlatform, _parameters.RemoteZenHost, _parameters.RemoteZenPort);
455   Объявляет — string oplogName = descriptor.TargetPlatform;
457   Объявляет — StringBuilder oplogCreateCommandLine = new StringBuilder();
458   Вызывает oplogCreateCommandLine.AppendFormat("oplog-create --force-update {0} {1}", projectId, oplogName)
459   Вызывает oplogCreateCommandLine.AppendFormat(" --hosturl {0}", host)
461   Объявляет — StringBuilder oplogImportCommandLine = new StringBuilder();
462   Вызывает oplogImportCommandLine.AppendFormat("oplog-import {0} {1} {2} --clean", projectId, oplogName, projectStoreFile.FullName)
463   Вызывает oplogImportCommandLine.AppendFormat(" --hosturl {0}", host)
465   Если _parameters.ForceImport
467     Вызывает oplogImportCommandLine.AppendFormat(" --force")
470   Если _parameters.AsyncImport
472     Вызывает oplogImportCommandLine.AppendFormat(" --async")
475   Выбор ветви — switch (descriptor.Type)
476     Операция — { case SnapshotStorageType.Cloud: oplogImportCommandLine.AppendFormat(" --cloud {0}", descriptor.Host); oplogImportCommandLine.AppendFormat(" --namespace {0}", descriptor.Namespace); oplogImportCommandLine.AppendFormat(" --bucket {0}", descriptor.Bucket); oplogImportCommandLine.AppendFormat(" --key {0}", descriptor.Key); oplogImportCommandLine.AppendFormat(" --assume-http2"); break; case SnapshotStorageType.Zen: oplogImportCommandLine.AppendFormat(" --zen {0}", descriptor.Host); oplogImportCommandLine.AppendFormat(" --source-project {0}", descriptor.ProjectId); oplogImportCommandLine.AppendFormat(" --source-oplog {0}", descriptor.OplogId); break; case SnapshotStorageType.File: oplogImportCommandLine.AppendFormat(" --file {0}", descriptor.Directory); oplogImportCommandLine.AppendFormat(" --name {0}", descriptor.Filename); break; case SnapshotStorageType.Builds: oplogImportCommandLine.AppendFormat(" --builds {0}", descriptor.Host); oplogImportCommandLine.AppendFormat(" --builds-id {0}", descriptor.BuildsId); oplogImportCommandLine.AppendFormat(" --namespace {0}", descriptor.Namespace); oplogImportCommandLine.AppendFormat(" --bucket {0}", descriptor.Bucket); break; default: break; }
503   Вызывает RunAndLogWithoutSpew(zenExe.FullName, oplogCreateCommandLine.ToString())
504   Вызывает RunAndLogWithoutSpew(zenExe.FullName, oplogImportCommandLine.ToString())
507 Возвращает Task.CompletedTask
```

<a id="sym-5126"></a>

## ZenLaunch

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 38 · method

```
ZenLaunch(FileReference projectFile)
```

AST · строки 38–47

```
41 Объявляет — FileReference zenLaunchExe = ResolveFile(String.Format("Engine/Binaries/{0}/ZenLaunch{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""));
43 Объявляет — StringBuilder zenLaunchCommandline = new StringBuilder();
44 Вызывает zenLaunchCommandline.AppendFormat("{0} -SponsorProcessID={1}", CommandUtils.MakePathSafeToUseWithCommandLine(projectFile.FullName), Environment.ProcessId)
46 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenLaunchExe.FullName, zenLaunchCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5127"></a>

## ZenLaunchTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 58 · method

```
ZenLaunchTask(ZenLaunchTaskParameters parameters)
```

Границы Ctags · строки 58–61

```
60 Записывает в _parameters значение parameters
```

<a id="sym-5128"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 69 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 69–74

```
71 Вызывает ZenLaunch(_parameters.Project)
73 Возвращает Task.CompletedTask
```

<a id="sym-5129"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 79 · method

```
Write(XmlWriter writer)
```

AST · строки 79–82

```
81 Вызывает Write(writer, _parameters)
```

<a id="sym-5130"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 88 · method

```
FindConsumedTagNames()
```

AST · строки 88–91

```
90 Передаёт управление итератору — yield break;
```

<a id="sym-5131"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenLaunchTask.cs, строка 97 · method

```
FindProducedTagNames()
```

AST · строки 97–100

```
99 Передаёт управление итератору — yield break;
```

<a id="sym-5132"></a>

## ZenMirrorTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 54 · method

```
ZenMirrorTask(ZenMirrorTaskParameters parameters)
```

Границы Ctags · строки 54–57

```
56 Записывает в _parameters значение parameters
```

<a id="sym-5133"></a>

## ZenExeFileReference

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 63 · method

```
ZenExeFileReference()
```

AST · строки 63–68

```
65 Возвращает ResolveFile(String.Format("Engine/Binaries/{0}/zen{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""))
```

<a id="sym-5134"></a>

## ZenLaunch

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 76 · method

```
ZenLaunch(FileReference projectFile)
```

AST · строки 76–89

```
79 Объявляет — FileReference zenLaunchExe = ResolveFile(String.Format("Engine/Binaries/{0}/ZenLaunch{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""));
83 Объявляет — StringBuilder zenLaunchCommandline = new StringBuilder();
84 Вызывает zenLaunchCommandline.AppendFormat("{0} -SponsorProcessID={1}", CommandUtils.MakePathSafeToUseWithCommandLine(projectFile.FullName), Environment.ProcessId)
87 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenLaunchExe.FullName, zenLaunchCommandline.ToString(), Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-5135"></a>

## TryRunAndLogWithoutSpew

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 91 · method

```
TryRunAndLogWithoutSpew(string app, string commandLine, bool ignoreFailure)
```

AST · строки 91–111

```
93 Объявляет — ProcessResult.SpewFilterCallbackType silentOutputFilter = new ProcessResult.SpewFilterCallbackType(line => { return null; });
97 Защищённый блок — try
99   Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, app, commandLine, MaxSuccessCode: 0, Options: CommandUtils.ERunOptions.Default, SpewFilterCallback: silentOutputFilter)
102   Обработчик исключения — catch (CommandUtils.CommandFailedException e)
104     Если !ignoreFailure
106       Вызывает Logger.LogWarning("{Text}", e.ToString())
108     Возвращает false
110 Возвращает true
```

<a id="sym-5136"></a>

## TryRunMirrorCommand

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 113 · method

```
TryRunMirrorCommand(string app, string commandLine)
```

AST · строки 113–128

```
115 Объявляет — int attemptLimit = 2;
116 Объявляет — int attempt = 0;
117 Цикл с условием — while (attempt < attemptLimit)
119   Если TryRunAndLogWithoutSpew(app, commandLine, false)
121     Возвращает true
123   Вызывает Logger.LogWarning("Attempt {AttemptNum} of mirroring the oplog failed, {Action}...", attempt + 1, attempt < (attemptLimit - 1) ? "retrying" : "abandoning")
125   Записывает в attempt значение attempt + 1
127 Возвращает false
```

<a id="sym-5137"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 136 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 136–177

```
139 Объявляет — FileReference projectFile = _parameters.Project;
140 Если !FileReference.Exists(projectFile)
142   Выбрасывает исключение — throw new AutomationException("Missing project file - {0}", projectFile.FullName);
144 Если String.IsNullOrEmpty(_parameters.Platform)
146   Выбрасывает исключение — throw new AutomationException("Missing platform");
149 Вызывает ZenLaunch(projectFile)
151 Объявляет — DirectoryReference destinationFileDir = _parameters.DestinationFileDir;
152 Если destinationFileDir == null || destinationFileDir.FullName.Length == 0
154   Записывает в destinationFileDir значение DirectoryReference.Combine(projectFile.Directory, "Saved", "Cooked", _parameters.Platform)
159 Объявляет — FileReference zenExe = ZenExeFileReference();
162 Объявляет — StringBuilder commandLine = new StringBuilder();
163 Вызывает commandLine.Append("oplog-mirror")
165 Вызывает commandLine.Append(" --project ")
166 Вызывает commandLine.Append(ProjectUtils.GetProjectPathId(projectFile))
168 Вызывает commandLine.Append(" --oplog ")
169 Вызывает commandLine.Append(_parameters.Platform)
171 Вызывает commandLine.Append(" --target ")
172 Вызывает commandLine.Append(destinationFileDir.FullName)
174 Вызывает TryRunMirrorCommand(zenExe.FullName, commandLine.ToString())
176 Возвращает Task.CompletedTask
```

<a id="sym-5138"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 182 · method

```
Write(XmlWriter writer)
```

AST · строки 182–185

```
184 Вызывает Write(writer, _parameters)
```

<a id="sym-5139"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 191 · method

```
FindConsumedTagNames()
```

AST · строки 191–194

```
193 Передаёт управление итератору — yield break;
```

<a id="sym-5140"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZenMirrorTask.cs, строка 200 · method

```
FindProducedTagNames()
```

AST · строки 200–203

```
202 Передаёт управление итератору — yield break;
```

<a id="sym-5141"></a>

## ZipTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ZipTask.cs, строка 69 · method

```
ZipTask(ZipTaskParameters parameters)
```

Границы Ctags · строки 69–72

```
71 Записывает в _parameters значение parameters
```

<a id="sym-5142"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ZipTask.cs, строка 80 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 80–120

```
83 Объявляет — List<FileReference> files;
84 Если _parameters.Files == null
86   Записывает в files значение DirectoryReference.EnumerateFiles(_parameters.FromDir, "*", System.IO.SearchOption.AllDirectories).ToList()
89 Иначе
90   Записывает в files значение ResolveFilespec(_parameters.FromDir, _parameters.Files, tagNameToFileSet).ToList()
94 Вызывает Logger.LogInformation("Adding {NumFiles} files to {ZipFile}...", files.Count, _parameters.ZipFile)
96 Объявляет — HashSet<FileReference> executableFiles = null;
97 Если _parameters.ExecutableFiles != null
99   Записывает в executableFiles значение ResolveFilespec(_parameters.FromDir, _parameters.ExecutableFiles, tagNameToFileSet)
100   Перебор — foreach (FileReference executableFile in files.Intersect(executableFiles))
102     Вызывает Logger.LogInformation("  Executable file: {File}", executableFile)
106 Вызывает CommandUtils.ZipFiles(_parameters.ZipFile, _parameters.FromDir, files, executableFiles)
109 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
111   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).Add(_parameters.ZipFile)
114 Если !_parameters.SkipDefaultTag
117   Вызывает buildProducts.Add(_parameters.ZipFile)
119 Возвращает Task.CompletedTask
```

<a id="sym-5143"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ZipTask.cs, строка 125 · method

```
Write(XmlWriter writer)
```

AST · строки 125–128

```
127 Вызывает Write(writer, _parameters)
```

<a id="sym-5144"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZipTask.cs, строка 134 · method

```
FindConsumedTagNames()
```

AST · строки 134–137

```
136 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-5145"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ZipTask.cs, строка 143 · method

```
FindProducedTagNames()
```

AST · строки 143–146

```
145 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-5146"></a>

## TempStorageBlockRef

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 47 · method

```
TempStorageBlockRef()
```

Границы Ctags · строки 47–51

```
49 Записывает в NodeName значение String.Empty
50 Записывает в OutputName значение String.Empty
```

<a id="sym-5147"></a>

## TempStorageBlockRef

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 58 · method

```
TempStorageBlockRef(string nodeName, string outputName)
```

Границы Ctags · строки 58–62

```
60 Записывает в NodeName значение nodeName
61 Записывает в OutputName значение outputName
```

<a id="sym-5148"></a>

## GetHashCode

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 79 · method

```
GetHashCode()
```

AST · строки 79–82

```
81 Возвращает ToString().GetHashCode(StringComparison.OrdinalIgnoreCase)
```

<a id="sym-5149"></a>

## ToString

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 88 · method

```
ToString()
```

AST · строки 88–91

```
90 Возвращает String.Format("{0}/{1}", NodeName, OutputName)
```

<a id="sym-5150"></a>

## TempStorageFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 127 · method

```
TempStorageFile()
```

Границы Ctags · строки 127–130

```
129 Записывает в RelativePath значение String.Empty
```

<a id="sym-5151"></a>

## TempStorageFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 137 · method

```
TempStorageFile(FileInfo fileInfo, DirectoryReference rootDir)
```

Границы Ctags · строки 137–158

```
140 Объявляет — FileReference file = new FileReference(fileInfo);
141 Если !file.IsUnderDirectory(rootDir)
143   Выбрасывает исключение — throw new AutomationException("Attempt to add file to temp storage manifest that is outside the root directory ({0})", file.FullName);
145 Если !fileInfo.Exists
147   Выбрасывает исключение — throw new AutomationException("Attempt to add file to temp storage manifest that does not exist ({0})", file.FullName);
150 Записывает в RelativePath значение file.MakeRelativeTo(rootDir).Replace(Path.DirectorySeparatorChar, '/')
151 Записывает в LastWriteTimeUtcTicks значение fileInfo.LastWriteTimeUtc.Ticks
152 Записывает в Length значение fileInfo.Length
154 Если GenerateDigest()
156   Записывает в Digest значение ContentHash.MD5(file).ToString()
```

<a id="sym-5152"></a>

## Compare

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 165 · method

```
Compare(DirectoryReference rootDir)
```

AST · строки 165–184

```
167 Объявляет — string? message;
168 Если Compare(rootDir, out message)
170   Если message != null
172     Вызывает Logger.LogInformation("{Text}", message)
174   Возвращает true
177 Иначе
178   Если message != null
180     Вызывает Logger.LogError("{Text}", message)
182   Возвращает false
```

<a id="sym-5153"></a>

## Compare

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 192 · method

```
Compare(DirectoryReference rootDir, [NotNullWhen(false)] out string? message)
```

AST · строки 192–256

```
194 Объявляет — FileReference localFile = ToFileReference(rootDir);
197 Объявляет — FileInfo info = new FileInfo(localFile.FullName);
198 Если !info.Exists
200   Записывает в message значение String.Format("Missing file from manifest - {0}", RelativePath)
201   Возвращает false
205 Если info.Length != Length
207   Если TempStorage.IsDuplicateBuildProduct(localFile)
209     Записывает в message значение String.Format("Ignored file size mismatch for {0} - was {1} bytes, expected {2} bytes", RelativePath, info.Length, Length)
210     Возвращает true
213   Иначе
214     Записывает в message значение String.Format("File size differs from manifest - {0} is {1} bytes, expected {2} bytes", RelativePath, info.Length, Length)
215     Возвращает false
220 Объявляет — TimeSpan timeDifference = new TimeSpan(info.LastWriteTimeUtc.Ticks - LastWriteTimeUtcTicks);
221 Если timeDifference.TotalSeconds >= -2 && timeDifference.TotalSeconds <= +2
223   Записывает в message значение null
224   Возвращает true
228 Объявляет — DateTime expectedLocal = new DateTime(LastWriteTimeUtcTicks, DateTimeKind.Utc).ToLocalTime();
229 Если Digest != null
231   Объявляет — string localDigest = ContentHash.MD5(localFile).ToString();
232   Если Digest.Equals(localDigest, StringComparison.Ordinal)
234     Записывает в message значение null
235     Возвращает true
238   Иначе
239     Записывает в message значение String.Format("Digest mismatch for {0} - was {1} ({2}), expected {3} ({4}), TimeDifference {5}", RelativePath, localDigest, info.LastWriteTime, Digest, expectedLocal, timeDifference)
240     Возвращает false
244 Иначе
245   Если RequireMatchingTimestamps() && !TempStorage.IsDuplicateBuildProduct(localFile)
247     Записывает в message значение String.Format("File date/time mismatch for {0} - was {1}, expected {2}, TimeDifference {3}", RelativePath, info.LastWriteTime, expectedLocal, timeDifference)
248     Возвращает false
251   Иначе
252     Записывает в message значение String.Format("Ignored file date/time mismatch for {0} - was {1}, expected {2}, TimeDifference {3}", RelativePath, info.LastWriteTime, expectedLocal, timeDifference)
253     Возвращает true
```

<a id="sym-5154"></a>

## RequireMatchingTimestamps

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 262 · method

```
RequireMatchingTimestamps()
```

AST · строки 262–265

```
264 Возвращает !RelativePath.Contains("/Binaries/DotNET/", StringComparison.OrdinalIgnoreCase) && !RelativePath.Contains("/Binaries/Mac/", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-5155"></a>

## GenerateDigest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 271 · method

```
GenerateDigest()
```

AST · строки 271–274

```
273 Возвращает RelativePath.EndsWith(".version", StringComparison.OrdinalIgnoreCase) || RelativePath.EndsWith(".modules", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-5156"></a>

## ShouldSerializeDigest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 280 · method

```
ShouldSerializeDigest()
```

AST · строки 280–283

```
282 Возвращает Digest != null
```

<a id="sym-5157"></a>

## ToFileReference

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 290 · method

```
ToFileReference(DirectoryReference rootDir)
```

AST · строки 290–293

```
292 Возвращает FileReference.Combine(rootDir, RelativePath.Replace('/', Path.DirectorySeparatorChar))
```

<a id="sym-5158"></a>

## TempStorageZipFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 317 · method

```
TempStorageZipFile()
```

Границы Ctags · строки 317–320

```
319 Записывает в Name значение String.Empty
```

<a id="sym-5159"></a>

## TempStorageZipFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 326 · method

```
TempStorageZipFile(FileInfo info)
```

Границы Ctags · строки 326–330

```
328 Записывает в Name значение info.Name
329 Записывает в Length значение info.Length
```

<a id="sym-5160"></a>

## TempStorageBlockManifest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 361 · method

```
TempStorageBlockManifest()
```

Границы Ctags · строки 361–365

```
363 Записывает в Files значение Array.Empty<TempStorageFile>()
364 Записывает в ZipFiles значение Array.Empty<TempStorageZipFile>()
```

<a id="sym-5161"></a>

## TempStorageBlockManifest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 372 · method

```
TempStorageBlockManifest(FileInfo[] files, DirectoryReference rootDir)
```

Границы Ctags · строки 372–376

```
374 Записывает в Files значение files.Select(x => new TempStorageFile(x, rootDir)).ToArray()
375 Записывает в ZipFiles значение Array.Empty<TempStorageZipFile>()
```

<a id="sym-5162"></a>

## GetTotalSize

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 382 · method

```
GetTotalSize()
```

AST · строки 382–390

```
384 Объявляет — long result = 0;
385 Перебор — foreach (TempStorageFile file in Files)
387   Обновляет result операцией += с file.Length
389 Возвращает result
```

<a id="sym-5163"></a>

## Load

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 396 · method

```
Load(FileReference file)
```

AST · строки 396–402

```
398 Область использования — using (StreamReader reader = new(file.FullName))
400   Возвращает (TempStorageBlockManifest)(s_serializer.Deserialize(reader) ?? throw new InvalidOperationException())
```

<a id="sym-5164"></a>

## Save

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 408 · method

```
Save(FileReference file)
```

AST · строки 408–418

```
410 Область использования — using (StreamWriter writer = new StreamWriter(file.FullName))
412   Объявляет — XmlWriterSettings writerSettings = new() { Indent = true };
413   Область использования — using (XmlWriter xmlWriter = XmlWriter.Create(writer, writerSettings))
415     Вызывает s_serializer.Serialize(xmlWriter, this)
```

<a id="sym-5165"></a>

## TempStorageTagManifest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 463 · method

```
TempStorageTagManifest()
```

Границы Ctags · строки 463–469

```
465 Записывает в LocalFiles значение Array.Empty<string>()
466 Записывает в ExternalFiles значение Array.Empty<string>()
467 Записывает в Blocks значение Array.Empty<TempStorageBlockRef>()
468 Записывает в ArtifactKeys значение Array.Empty<string>()
```

<a id="sym-5166"></a>

## TempStorageTagManifest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 478 · method

```
TempStorageTagManifest(IEnumerable<FileReference> files, DirectoryReference rootDir, IEnumerable<TempStorageBlockRef> blocks, IEnumerable<string> artifactKeys)
```

Границы Ctags · строки 478–498

```
480 Объявляет — List<string> newLocalFiles = new List<string>();
481 Объявляет — List<string> newExternalFiles = new List<string>();
482 Перебор — foreach (FileReference file in files)
484   Если file.IsUnderDirectory(rootDir)
486     Вызывает newLocalFiles.Add(file.MakeRelativeTo(rootDir).Replace(Path.DirectorySeparatorChar, '/'))
489   Иначе
490     Вызывает newExternalFiles.Add(file.FullName.Replace(Path.DirectorySeparatorChar, '/'))
493 Записывает в LocalFiles значение newLocalFiles.ToArray()
494 Записывает в ExternalFiles значение newExternalFiles.ToArray()
496 Записывает в Blocks значение blocks.ToArray()
497 Записывает в ArtifactKeys значение artifactKeys.ToArray()
```

<a id="sym-5167"></a>

## Load

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 504 · method

```
Load(FileReference file)
```

AST · строки 504–510

```
506 Область использования — using (StreamReader reader = new StreamReader(file.FullName))
508   Возвращает (TempStorageTagManifest)s_serializer.Deserialize(reader)!
```

<a id="sym-5168"></a>

## Save

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 516 · method

```
Save(FileReference file)
```

AST · строки 516–526

```
518 Область использования — using (StreamWriter writer = new StreamWriter(file.FullName))
520   Объявляет — XmlWriterSettings writerSettings = new() { Indent = true };
521   Область использования — using (XmlWriter xmlWriter = XmlWriter.Create(writer, writerSettings))
523     Вызывает s_serializer.Serialize(xmlWriter, this)
```

<a id="sym-5169"></a>

## ToFileSet

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 533 · method

```
ToFileSet(DirectoryReference rootDir)
```

AST · строки 533–539

```
535 Объявляет — HashSet<FileReference> files = new HashSet<FileReference>();
536 Вызывает files.UnionWith(LocalFiles.Select(x => FileReference.Combine(rootDir, x)))
537 Вызывает files.UnionWith(ExternalFiles.Select(x => new FileReference(x)))
538 Возвращает files
```

<a id="sym-5170"></a>

## TempStorage

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 581 · method

```
TempStorage(DirectoryReference rootDir, DirectoryReference localDir, DirectoryReference? sharedDir, bool writeToSharedStorage)
```

Границы Ctags · строки 581–587

```
583 Записывает в _rootDir значение rootDir
584 Записывает в _localDir значение localDir
585 Записывает в _sharedDir значение sharedDir
586 Записывает в _writeToSharedStorage значение writeToSharedStorage
```

<a id="sym-5171"></a>

## CleanLocal

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 592 · method

```
CleanLocal()
```

AST · строки 592–595

```
594 Вызывает CommandUtils.DeleteDirectoryContents(_localDir.FullName)
```

<a id="sym-5172"></a>

## CleanLocalNode

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 601 · method

```
CleanLocalNode(string nodeName)
```

AST · строки 601–609

```
603 Объявляет — DirectoryReference nodeDir = GetDirectoryForNode(_localDir, nodeName);
604 Если DirectoryReference.Exists(nodeDir)
606   Вызывает CommandUtils.DeleteDirectoryContents(nodeDir.FullName)
607   Вызывает CommandUtils.DeleteDirectory_NoExceptions(nodeDir.FullName)
```

<a id="sym-5173"></a>

## IsComplete

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 616 · method

```
IsComplete(string nodeName)
```

AST · строки 616–637

```
619 Объявляет — FileReference localFile = GetCompleteMarkerFile(_localDir, nodeName);
620 Если FileReference.Exists(localFile)
622   Возвращает true
626 Если _sharedDir != null
628   Объявляет — FileReference sharedFile = GetCompleteMarkerFile(_sharedDir, nodeName);
629   Если FileReference.Exists(sharedFile)
631     Возвращает true
636 Возвращает false
```

<a id="sym-5174"></a>

## MarkAsComplete

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 643 · method

```
MarkAsComplete(string nodeName)
```

AST · строки 643–657

```
646 Объявляет — FileReference localFile = GetCompleteMarkerFile(_localDir, nodeName);
647 Вызывает DirectoryReference.CreateDirectory(localFile.Directory)
648 Вызывает File.OpenWrite(localFile.FullName).Close()
651 Если _sharedDir != null && _writeToSharedStorage
653   Объявляет — FileReference sharedFile = GetCompleteMarkerFile(_sharedDir, nodeName);
654   Вызывает DirectoryReference.CreateDirectory(sharedFile.Directory)
655   Вызывает File.OpenWrite(sharedFile.FullName).Close()
```

<a id="sym-5175"></a>

## CheckLocalIntegrity

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 666 · method

```
CheckLocalIntegrity(string nodeName, IEnumerable<string> tagNames, FileFilter ignoreModified)
```

AST · строки 666–749

```
669 Объявляет — FileReference completeMarkerFile = GetCompleteMarkerFile(_localDir, nodeName);
670 Если !FileReference.Exists(completeMarkerFile)
672   Возвращает false
676 Объявляет — HashSet<TempStorageBlockRef> blocks = new HashSet<TempStorageBlockRef>();
677 Перебор — foreach (string tagName in tagNames)
680   Объявляет — FileReference localFileListLocation = GetTaggedFileListLocation(_localDir, nodeName, tagName);
681   Если !FileReference.Exists(localFileListLocation)
683     Возвращает false
687   Если _sharedDir != null
690     Объявляет — FileReference sharedFileListLocation = GetManifestLocation(_sharedDir, nodeName, tagName);
691     Если !FileReference.Exists(sharedFileListLocation)
693       Возвращает false
697     Объявляет — byte[] localManifestBytes = File.ReadAllBytes(localFileListLocation.FullName);
698     Объявляет — byte[] sharedManifestBytes = Array.Empty<byte>();
699     Вызывает PerformActionWithRetries(() => sharedManifestBytes = File.ReadAllBytes(sharedFileListLocation.FullName), 3, TimeSpan.FromSeconds(1))
700     Если !localManifestBytes.SequenceEqual(sharedManifestBytes)
702       Возвращает false
707   Объявляет — TempStorageTagManifest localFileList = TempStorageTagManifest.Load(localFileListLocation);
708   Вызывает blocks.UnionWith(localFileList.Blocks)
712 Перебор — foreach (TempStorageBlockRef block in blocks)
715   Объявляет — FileReference localManifestFile = GetManifestLocation(_localDir, block.NodeName, block.OutputName);
716   Если !FileReference.Exists(localManifestFile)
718     Возвращает false
722   Если _sharedDir != null
725     Объявляет — FileReference sharedManifestFile = GetManifestLocation(_sharedDir, block.NodeName, block.OutputName);
726     Если !FileReference.Exists(sharedManifestFile)
728       Возвращает false
732     Объявляет — byte[] localManifestBytes = File.ReadAllBytes(localManifestFile.FullName);
733     Объявляет — byte[] sharedManifestBytes = Array.Empty<byte>();
734     Вызывает PerformActionWithRetries(() => sharedManifestBytes = File.ReadAllBytes(sharedManifestFile.FullName), 3, TimeSpan.FromSeconds(1))
735     Если !localManifestBytes.SequenceEqual(sharedManifestBytes)
737       Возвращает false
742   Объявляет — TempStorageBlockManifest localManifest = TempStorageBlockManifest.Load(localManifestFile);
743   Если localManifest.Files.Any(x => !ignoreModified.Matches(x.ToFileReference(_rootDir).FullName) && !x.Compare(_rootDir))
745     Возвращает false
748 Возвращает true
```

<a id="sym-5176"></a>

## ReadTagFileList

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 757 · method

```
ReadTagFileList(string nodeName, string tagName)
```

AST · строки 757–809

```
759 Операция — #pragma warning disable CA1508 // False positive; FileList is always null
760 Объявляет — TempStorageTagManifest? fileList = null;
763 Объявляет — FileReference localFileListLocation = GetTaggedFileListLocation(_localDir, nodeName, tagName);
764 Если FileReference.Exists(localFileListLocation)
766   Вызывает Logger.LogInformation("Reading tag \"{NodeName}\":\"{TagName}\" from local file {File}", nodeName, tagName, localFileListLocation.FullName)
767   Записывает в fileList значение TempStorageTagManifest.Load(localFileListLocation)
770 Иначе
772   Если _sharedDir == null
774     Выбрасывает исключение — throw new AutomationException("Missing local file list - {0}", localFileListLocation.FullName);
778   Объявляет — int attempts = 5;
779   Объявляет — FileReference sharedFileListLocation;
780   Записывает в sharedFileListLocation значение GetTaggedFileListLocation(_sharedDir, nodeName, tagName)
781   Вызывает PerformActionWithRetries(() => { if (!FileReference.Exists(sharedFileListLocation)) { throw new AutomationException("Missing local or shared file list - {0}", sharedFileListLocation.FullName); } }, attempts, TimeSpan.FromSeconds(5))
789   Защищённый блок — try
791     Вызывает PerformActionWithRetries(() => { // Read the shared manifest Logger.LogInformation("Copying tag \"{NodeName}\":\"{TagName}\" from {SourceFile} to {TargetFile}", nodeName, tagName, sharedFileListLocation.FullName, localFileListLocation.FullName); fileList = TempStorageTagManifest.Load(sharedFileListLocation); }, attempts, TimeSpan.FromSeconds(5))
798     Обработчик исключения — catch
800       Выбрасывает исключение — throw new AutomationException("Local or shared file list {0} was found but failed to be read", sharedFileListLocation.FullName);
804   Вызывает DirectoryReference.CreateDirectory(localFileListLocation.Directory)
805   Вызывает fileList?.Save(localFileListLocation)
807 Возвращает fileList
808 Операция — #pragma warning restore CA1508
```

<a id="sym-5177"></a>

## WriteFileList

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 820 · method

```
WriteFileList(string nodeName, string tagName, IEnumerable<FileReference> files, IEnumerable<TempStorageBlockRef> blocks, IEnumerable<string> artifactKeys)
```

AST · строки 820–853

```
823 Объявляет — TempStorageTagManifest fileList = new TempStorageTagManifest(files, _rootDir, blocks, artifactKeys);
826 Объявляет — FileReference localFileListLocation = GetTaggedFileListLocation(_localDir, nodeName, tagName);
827 Если _sharedDir != null && _writeToSharedStorage
829   Объявляет — FileReference sharedFileListLocation = GetTaggedFileListLocation(_sharedDir, nodeName, tagName);
831   Защищённый блок — try
833     Вызывает PerformActionWithRetries(() => { Logger.LogInformation("Saving file list to {Arg0} and {Arg1}", localFileListLocation.FullName, sharedFileListLocation.FullName); DirectoryReference.CreateDirectory(sharedFileListLocation.Directory); fileList.Save(sharedFileListLocation); }, 3, TimeSpan.FromSeconds(5))
840     Обработчик исключения — catch (Exception ex)
842       Выбрасывает исключение — throw new AutomationException("Failed to save file list {0} to {1}, exception: {2}", localFileListLocation, sharedFileListLocation, ex);
846 Иначе
847   Вызывает Logger.LogInformation("Saving file list to {Arg0}", localFileListLocation.FullName)
851 Вызывает DirectoryReference.CreateDirectory(localFileListLocation.Directory)
852 Вызывает fileList.Save(localFileListLocation)
```

<a id="sym-5178"></a>

## Archive

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 863 · method

```
Archive(string nodeName, string? blockName, FileReference[] buildProducts, bool pushToRemote = true)
```

AST · строки 863–906

```
865 Область использования — using (IScope scope = GlobalTracer.Instance.BuildSpan("StoreToTempStorage").StartActive())
868   Объявляет — FileInfo[] files = buildProducts.Select(x => new FileInfo(x.FullName)).ToArray();
869   Объявляет — TempStorageBlockManifest manifest = new TempStorageBlockManifest(files, _rootDir);
872   Объявляет — DirectoryReference localNodeDir = GetDirectoryForNode(_localDir, nodeName);
873   Вызывает DirectoryReference.CreateDirectory(localNodeDir)
876   Объявляет — bool remote = _sharedDir != null && pushToRemote && _writeToSharedStorage;
877   Если remote
880     Объявляет — FileReference sharedManifestFile = GetManifestLocation(_sharedDir!, nodeName, blockName);
881     Вызывает DirectoryReference.CreateDirectory(sharedManifestFile.Directory)
884     Объявляет — FileInfo[] zipFiles = ParallelZipFiles(files, _rootDir, sharedManifestFile.Directory, localNodeDir, sharedManifestFile.GetFileNameWithoutExtension());
885     Записывает в manifest.ZipFiles значение zipFiles.Select(x => new TempStorageZipFile(x)).ToArray()
888     Вызывает Logger.LogInformation("Saving block \"{NodeName}\":\"{BlockName}\" manifest to {File}", nodeName, blockName, sharedManifestFile.FullName)
889     Вызывает PerformActionWithRetries(() => manifest.Save(sharedManifestFile), 3, TimeSpan.FromSeconds(5))
893   Объявляет — FileReference localManifestFile = GetManifestLocation(_localDir, nodeName, blockName);
894   Вызывает Logger.LogInformation("Saving block \"{NodeName}\":\"{BlockName}\" manifest to {File}", nodeName, blockName, localManifestFile.FullName)
895   Вызывает manifest.Save(localManifestFile)
898   Объявляет — long zipFilesTotalSize = (manifest.ZipFiles == null) ? 0 : manifest.ZipFiles.Sum(x => x.Length);
899   Вызывает scope.Span.SetTag("numFiles", files.Length)
900   Вызывает scope.Span.SetTag("manifestSize", manifest.GetTotalSize())
901   Вызывает scope.Span.SetTag("manifestZipFilesSize", zipFilesTotalSize)
902   Вызывает scope.Span.SetTag("isRemote", remote)
903   Вызывает scope.Span.SetTag("blockName", blockName)
904   Возвращает manifest
```

<a id="sym-5179"></a>

## Retrieve

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 915 · method

```
Retrieve(string nodeName, string? outputName, FileFilter ignoreModified)
```

AST · строки 915–1008

```
917 Область использования — using (IScope scope = GlobalTracer.Instance.BuildSpan("RetrieveFromTempStorage").StartActive())
920   Объявляет — FileReference localManifestFile = GetManifestLocation(_localDir, nodeName, outputName);
921   Объявляет — bool local = FileReference.Exists(localManifestFile);
924   Объявляет — TempStorageBlockManifest? manifest = null;
925   Если local
927     Вызывает Logger.LogInformation("Reading tag \"{NodeName}\":\"{TagName}\" manifest from {File}", nodeName, outputName, localManifestFile.FullName)
928     Записывает в manifest значение TempStorageBlockManifest.Load(localManifestFile)
931   Иначе
933     Если _sharedDir == null
935       Выбрасывает исключение — throw new AutomationException("Missing local manifest for node - {0}", localManifestFile.FullName);
939     Объявляет — FileReference sharedManifestFile = GetManifestLocation(_sharedDir, nodeName, outputName);
942     Если !FileReference.Exists(sharedManifestFile)
944       Выбрасывает исключение — throw new AutomationException("Missing local or shared manifest for node - {0}", sharedManifestFile.FullName);
948     Вызывает Logger.LogInformation("Copying tag \"{NodeName}\":\"{TagName}\" from {SourceFile} to {TargetFile}", nodeName, outputName, sharedManifestFile.FullName, localManifestFile.FullName)
949     Вызывает PerformActionWithRetries(() => manifest = TempStorageBlockManifest.Load(sharedManifestFile), 3, TimeSpan.FromSeconds(5))
952     Объявляет — DirectoryReference sharedNodeDir = GetDirectoryForNode(_sharedDir, nodeName);
953     Объявляет — FileInfo[] zipFiles = manifest!.ZipFiles.Select(x => new FileInfo(FileReference.Combine(sharedNodeDir, x.Name).FullName)).ToArray();
954     Объявляет — string result = ParallelUnzipFiles(zipFiles, _rootDir);
955     Если !String.IsNullOrWhiteSpace(result)
957       Объявляет — string logPath = CommandUtils.CombinePaths(CmdEnv.LogFolder, $"Copy Manifest - {nodeName}.log");
958       Вызывает Logger.LogInformation("Saving copy log to {LogPath}", logPath)
959       Вызывает Directory.CreateDirectory(Path.GetDirectoryName(logPath)!)
960       Вызывает File.WriteAllText(logPath, result)
964     Перебор — foreach (TempStorageFile manifestFile in manifest.Files)
966       Объявляет — FileReference file = manifestFile.ToFileReference(_rootDir);
967       Вызывает System.IO.File.SetLastWriteTimeUtc(file.FullName, new DateTime(manifestFile.LastWriteTimeUtcTicks, DateTimeKind.Utc))
971     Вызывает DirectoryReference.CreateDirectory(localManifestFile.Directory)
972     Вызывает manifest.Save(localManifestFile)
976   Объявляет — List<string> modifiedFileMessages = new List<string>();
977   Перебор — foreach (TempStorageFile file in manifest.Files)
979     Объявляет — string? message;
980     Если !ignoreModified.Matches(file.ToFileReference(_rootDir).FullName) && !file.Compare(_rootDir, out message)
982       Вызывает modifiedFileMessages.Add(message)
985   Если modifiedFileMessages.Count > 0
987     Объявляет — string modifiedFileList = "";
988     Если modifiedFileMessages.Count < 100
990       Записывает в modifiedFileList значение String.Join("\n", modifiedFileMessages.Select(x => $"  {x}"))
993     Иначе
994       Записывает в modifiedFileList значение String.Join("\n", modifiedFileMessages.Take(100).Select(x => $"  {x}"))
995       Обновляет modifiedFileList операцией += с $"\n  ...and {modifiedFileMessages.Count - 100} more."
997     Выбрасывает исключение — throw new AutomationException($"Files have been modified:\n{modifiedFileList}");
1001   Вызывает scope.Span.SetTag("numFiles", manifest.Files.Length)
1002   Вызывает scope.Span.SetTag("manifestSize", manifest.Files.Sum(x => x.Length))
1003   Вызывает scope.Span.SetTag("manifestZipFilesSize", local ? 0 : manifest.ZipFiles.Sum(x => x.Length))
1004   Вызывает scope.Span.SetTag("isRemote", !local)
1005   Вызывает scope.Span.SetTag("outputName", outputName)
1006   Возвращает manifest
```

<a id="sym-5180"></a>

## PerformActionWithRetries

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1010 · method

```
PerformActionWithRetries(Action retryAction, int retryCount, TimeSpan waitTime)
```

AST · строки 1010–1029

```
1012 Цикл с условием — while (retryCount-- > 0)
1014   Защищённый блок — try
1016     Вызывает retryAction()
1017     Выходит из ближайшего цикла или switch — break;
1019     Обработчик исключения — catch
1021       Если retryCount == 0
1023         Выбрасывает исключение — throw;
1026       Вызывает Thread.Sleep(waitTime)
```

<a id="sym-5181"></a>

## ParallelZipFiles

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1044 · method

```
ParallelZipFiles(FileInfo[] inputFiles, DirectoryReference rootDir, DirectoryReference outputDir, DirectoryReference stagingDir, string zipBaseName)
```

AST · строки 1044–1131

```
1047 Объявляет — var filesInfo = inputFiles .Select(inputFile => new { File = new FileReference(inputFile), FileSize = inputFile.Length }) .ToList();
1052 Объявляет — const long MinFileSizeToZipInParallel = 1024 * 1024 * 100L;
1053 Объявляет — bool zipInParallel = filesInfo.Sum(fileInfo => fileInfo.FileSize) >= MinFileSizeToZipInParallel;
1057 Объявляет — ConcurrentQueue<FileReference> filesToZip = new(filesInfo.OrderByDescending(fileInfo => fileInfo.FileSize).Select(fileInfo => fileInfo.File));
1059 Объявляет — ConcurrentBag<FileInfo> zipFiles = new ConcurrentBag<FileInfo>();
1061 Объявляет — DirectoryReference zipDir = stagingDir ?? outputDir;
1068 Объявляет — List<Thread> zipThreads = ( from CoreNum in Enumerable.Range(0, zipInParallel ? Environment.ProcessorCount : 1) select new Thread((object? indexObject) => { int index = (int)indexObject!; FileReference zipFileName = FileReference.Combine(zipDir, String.Format("{0}{1}.zip", zipBaseName, zipInParallel ? "-" + index.ToString("00") : "")); // don't create the zip unless we have at least one file to add FileReference? file; if (filesToZip.TryDequeue(out file)) { try { // Create one zip per thread using the given basename using (ZipArchive zipArchive = ZipFile.Open(zipFileName.FullName, ZipArchiveMode.Create)) { // pull from the queue until we are out of files. do { // use fastest compression. In our best case we are CPU bound, so this is a good tradeoff, // cutting overall time by 2/3 while only modestly increasing the compression ratio (22.7% -> 23.8% for RootEditor PDBs). // This is in cases of a super hot cache, so the operation was largely CPU bound. ZipArchiveExtensions.CreateEntryFromFile_CrossPlatform(zipArchive, file.FullName, CommandUtils.ConvertSeparators(PathSeparator.Slash, file.MakeRelativeTo(rootDir)), CompressionLevel.Fastest); } while (filesToZip.TryDequeue(out file)); } } catch (IOException) { Logger.LogError("Unable to open file for TempStorage zip: \"{Arg0}\"", zipFileName.FullName); throw new AutomationException("Unable to open file {0}", zipFileName.FullName); } zipFiles.Add(new FileInfo(zipFileName.FullName)); } })).ToList();
1103 Цикл — for (int index = 0; index < zipThreads.Count; index++)
1105   Объявляет — Thread thread = zipThreads[index];
1106   Вызывает thread.Start(index)
1109 Вызывает zipThreads.ForEach(thread => thread.Join())
1111 Если zipFiles.Any() && !String.IsNullOrWhiteSpace(stagingDir?.FullName)
1113   Защищённый блок — try
1115     Объявляет — string copyResult = CopyDirectory(zipDir, outputDir);
1116     Объявляет — string logPath = CommandUtils.CombinePaths(CmdEnv.LogFolder, $"Copy Files to Temp Storage.log");
1117     Вызывает Logger.LogInformation("Saving copy log to {LogPath}", logPath)
1118     Вызывает Directory.CreateDirectory(Path.GetDirectoryName(logPath)!)
1119     Вызывает File.WriteAllText(logPath, String.Join(Environment.NewLine, copyResult))
1120     Вызывает Parallel.ForEach(zipFiles, (z) => z.Delete())
1121     Записывает в zipFiles значение new ConcurrentBag<FileInfo>(zipFiles.Select(z => new FileInfo(CommandUtils.MakeRerootedFilePath(z.FullName, stagingDir.FullName, outputDir.FullName))))
1123     Обработчик исключения — catch (IOException ex)
1125       Вызывает Logger.LogError("Unable to copy staging directory {Arg0} to {Arg1}, Ex: {Ex}", zipDir.FullName, outputDir.FullName, ex)
1126       Выбрасывает исключение — throw new AutomationException(ex, "Unable to copy staging directory {0} to {1}", zipDir.FullName, outputDir.FullName);
1130 Возвращает zipFiles.OrderBy(x => x.Name).ToArray()
```

<a id="sym-5182"></a>

## ParallelUnzipFiles

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1142 · method

```
ParallelUnzipFiles(FileInfo[] zipFiles, DirectoryReference rootDir)
```

AST · строки 1142–1244

```
1144 Объявляет — ConcurrentBag<string> copyResults = new ConcurrentBag<string>();
1145 Вызывает Parallel.ForEach(zipFiles, (zipFile) => { // Copy the ZIP to the local drive before unzipping to harden against network issues. copyResults.Add(CopyFile(zipFile, rootDir)); string localZipFile = CommandUtils.CombinePaths(rootDir.FullName, zipFile.Name); // unzip the files manually instead of caling ZipFile.ExtractToDirectory() because we need to overwrite readonly files. Because of this, creating the directories is up to us as well. List<string> extractedPaths = new List<string>(); int unzipFileAttempts = 3; while (unzipFileAttempts-- > 0) { try { using (ZipArchive zipArchive = System.IO.Compression.ZipFile.OpenRead(localZipFile)) { foreach (ZipArchiveEntry entry in zipArchive.Entries) { // Use CommandUtils.CombinePaths to ensure directory separators get converted correctly. string extractedFilename = CommandUtils.CombinePaths(rootDir.FullName, entry.FullName); // Skip this if it's already been extracted.
									if (extractedPaths.Contains(extractedFilename))
									{
										continue;
									}

									// Zips can contain empty dirs. Ours usually don't have them, but we should support it. if (Path.GetFileName(extractedFilename).Length == 0) { Directory.CreateDirectory(extractedFilename); extractedPaths.Add(extractedFilename); } else { // We must delete any existing file, even if it's readonly. .Net does not do this by default.
										if (File.Exists(extractedFilename))
										{
											InternalUtils.SafeDeleteFile(extractedFilename, true);
										}
										else
										{
											Directory.CreateDirectory(Path.GetDirectoryName(extractedFilename)!);
										}

										int unzipEntryAttempts = 3;
										while (unzipEntryAttempts-- > 0)
										{
											try
											{
												entry.ExtractToFile_CrossPlatform(extractedFilename, true);
												extractedPaths.Add(extractedFilename);
												break;
											}
											catch (IOException ioEx)
											{
												if (unzipEntryAttempts == 0)
												{
													throw;
												}

												Log.Logger.LogWarning(ioEx, "Failed to unzip '{File}' from '{LocalZipFile}' to '{ExtractedFilename}', retrying.. (Error: {Message})", entry.FullName, localZipFile, extractedFilename, ioEx.Message);
											}
										}
									}
								}
							}

							break;
						}
						catch (Exception ex)
						{
							if (unzipFileAttempts == 0)
							{
								Log.Logger.LogError(ex, "All retries exhausted attempting to unzip entries from '{LocalZipFile}'. Terminating.", localZipFile);
								string logPath = CommandUtils.CombinePaths(CmdEnv.LogFolder, $"Copy Manifest - {zipFile.Name}.log");
								Logger.LogInformation("Saving copy log to {LogPath}", logPath);
								Directory.CreateDirectory(Path.GetDirectoryName(logPath)!);
								File.WriteAllText(logPath, String.Join(Environment.NewLine, copyResults));
								throw;
							}

							// Some exceptions may be caused by networking hiccups. We want to retry in those cases.
							if ((ex is IOException || ex is InvalidDataException))
							{
								Log.Logger.LogWarning(ex, "Failed to unzip entries from '{LocalZipFile}' to '{TargetDir}', retrying.. (Error: {Message})", localZipFile, rootDir.FullName, ex.Message); } } finally { if (File.Exists(localZipFile)) { File.Delete(localZipFile); } } } })
1243 Возвращает String.Join(Environment.NewLine, copyResults)
```

<a id="sym-5183"></a>

## GetDirectoryForNode

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1252 · method

```
GetDirectoryForNode(DirectoryReference baseDir, string nodeName)
```

AST · строки 1252–1255

```
1254 Возвращает DirectoryReference.Combine(baseDir, nodeName)
```

<a id="sym-5184"></a>

## GetManifestLocation

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1263 · method

```
GetManifestLocation(DirectoryReference baseDir, string nodeName, string? blockName)
```

AST · строки 1263–1266

```
1265 Возвращает FileReference.Combine(baseDir, nodeName, String.IsNullOrEmpty(blockName) ? "Manifest.xml" : String.Format("Manifest-{0}.xml", blockName))
```

<a id="sym-5185"></a>

## GetTaggedFileListLocation

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1274 · method

```
GetTaggedFileListLocation(DirectoryReference baseDir, string nodeName, string tagName)
```

AST · строки 1274–1278

```
1276 Вызывает Debug.Assert(tagName.StartsWith("#", StringComparison.Ordinal))
1277 Возвращает FileReference.Combine(baseDir, nodeName, String.Format("Tag-{0}.xml", tagName.Substring(1)))
```

<a id="sym-5186"></a>

## GetCompleteMarkerFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1285 · method

```
GetCompleteMarkerFile(DirectoryReference baseDir, string nodeName)
```

AST · строки 1285–1288

```
1287 Возвращает FileReference.Combine(GetDirectoryForNode(baseDir, nodeName), "Complete")
```

<a id="sym-5187"></a>

## IsDuplicateBuildProduct

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1296 · method

```
IsDuplicateBuildProduct(FileReference localFile)
```

AST · строки 1296–1342

```
1298 Объявляет — string fileName = localFile.GetFileName();
1299 Если fileName.Equals("AgentInterface.dll", StringComparison.OrdinalIgnoreCase) || fileName.Equals("AgentInterface.pdb", StringComparison.OrdinalIgnoreCase)
1301   Возвращает true
1303 Если fileName.Equals("dxil.dll", StringComparison.OrdinalIgnoreCase)
1305   Возвращает true
1307 Если fileName.Equals("dxcompiler.dll", StringComparison.OrdinalIgnoreCase)
1309   Возвращает true
1311 Если fileName.StartsWith("tbb", StringComparison.OrdinalIgnoreCase) && fileName.EndsWith(".pdb", StringComparison.OrdinalIgnoreCase)
1313   Возвращает true
1315 Если fileName.EndsWith(".dll", StringComparison.OrdinalIgnoreCase)
1317   Возвращает true
1319 Если fileName.StartsWith("lib", StringComparison.OrdinalIgnoreCase) && fileName.EndsWith(".dylib", StringComparison.OrdinalIgnoreCase)
1321   Возвращает true
1323 Если fileName.StartsWith("lib", StringComparison.OrdinalIgnoreCase) && fileName.EndsWith(".so", StringComparison.OrdinalIgnoreCase)
1325   Возвращает true
1327 Если fileName.StartsWith("lib", StringComparison.OrdinalIgnoreCase) && fileName.Contains(".so.", StringComparison.OrdinalIgnoreCase)
1330   Возвращает true
1332 Если fileName.Equals("plugInfo.json", StringComparison.OrdinalIgnoreCase)
1334   Возвращает true
1336 Если (fileName.Equals("info.plist", StringComparison.OrdinalIgnoreCase) || fileName.Equals("coderesources", StringComparison.OrdinalIgnoreCase)) && localFile.FullName.Contains(".app/", StringComparison.OrdinalIgnoreCase)
1339   Возвращает true
1341 Возвращает false
```

<a id="sym-5188"></a>

## CopyFile

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1351 · method

```
CopyFile(FileInfo zipFile, DirectoryReference rootDir)
```

AST · строки 1351–1368

```
1353 Если RuntimePlatform.IsRunningOnWine()
1355   Объявляет — string sourceFile = zipFile.FullName;
1356   Объявляет — string destFile = Path.Join(rootDir.FullName, zipFile.Name);
1357   Вызывает File.Copy(sourceFile, destFile, true)
1358   Возвращает $".NET file copy. Source='{sourceFile}' Dest='{destFile}'"
1360 Иначе
1360   Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64
1362     Возвращает CommandUtils.RunAndLog(GetRoboCopyExe(), $"\"{zipFile.DirectoryName}\" \"{rootDir}\" \"{zipFile.Name}\" /w:5 /r:10", MaxSuccessCode: 3, Options: CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoLoggingOfRunCommand)
1365   Иначе
1366     Возвращает CommandUtils.RunAndLog("rsync", $"-v \"{zipFile.DirectoryName}/{zipFile.Name}\" \"{rootDir}/{zipFile.Name}\"", Options: CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoLoggingOfRunCommand)
```

<a id="sym-5189"></a>

## CopyDirectory

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1377 · method

```
CopyDirectory(DirectoryReference sourceDir, DirectoryReference destinationDir)
```

AST · строки 1377–1387

```
1379 Если RuntimePlatform.IsRunningOnWine()
1381   Возвращает CopyDirectoryDotNet(sourceDir, destinationDir)
1384 Иначе
1385   Возвращает CopyDirectoryExternalTool(sourceDir, destinationDir)
```

<a id="sym-5190"></a>

## CopyDirectoryExternalTool

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1397 · method

```
CopyDirectoryExternalTool(DirectoryReference sourceDir, DirectoryReference destinationDir)
```

AST · строки 1397–1407

```
1399 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64
1401   Возвращает CommandUtils.RunAndLog(GetRoboCopyExe(), $"\"{sourceDir}\" \"{destinationDir}\" * /S /w:5 /r:10", MaxSuccessCode: 3, Options: CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoLoggingOfRunCommand)
1404 Иначе
1405   Возвращает CommandUtils.RunAndLog("rsync", $"-vam --include=\"**\" \"{sourceDir}/\" \"{destinationDir}/\"", Options: CommandUtils.ERunOptions.AppMustExist | CommandUtils.ERunOptions.NoLoggingOfRunCommand)
```

<a id="sym-5191"></a>

## CopyDirectoryDotNet

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1416 · method

```
CopyDirectoryDotNet(DirectoryReference sourceDir, DirectoryReference destinationDir)
```

AST · строки 1416–1441

```
1418 Объявляет — DirectoryInfo dir = new(sourceDir.FullName);
1420 Если !dir.Exists
1422   Выбрасывает исключение — throw new DirectoryNotFoundException($"Source directory not found: {dir.FullName}");
1425 Объявляет — DirectoryInfo[] dirs = dir.GetDirectories();
1426 Вызывает Directory.CreateDirectory(destinationDir.FullName)
1428 Перебор — foreach (FileInfo file in dir.GetFiles())
1430   Объявляет — string targetFilePath = Path.Combine(destinationDir.FullName, file.Name);
1431   Вызывает file.CopyTo(targetFilePath, true)
1434 Перебор — foreach (DirectoryInfo subDir in dirs)
1436   Объявляет — string newDestinationDir = Path.Combine(destinationDir.FullName, subDir.Name);
1437   Вызывает CopyDirectoryDotNet(new DirectoryReference(subDir.FullName), new DirectoryReference(newDestinationDir))
1440 Возвращает ".NET directory copy"
```

<a id="sym-5192"></a>

## GetRoboCopyExe

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1443 · method

```
GetRoboCopyExe()
```

AST · строки 1443–1457

```
1445 Объявляет — string result = CommandUtils.CombinePaths(Environment.SystemDirectory, "robocopy.exe");
1446 Если !CommandUtils.FileExists(result)
1449   Объявляет — string sysNativeDirectory = Regex.Replace(Environment.SystemDirectory, "System32", "Sysnative", RegexOptions.IgnoreCase);
1450   Объявляет — string sysNativeExe = CommandUtils.CombinePaths(sysNativeDirectory, "robocopy.exe");
1451   Если CommandUtils.FileExists(sysNativeExe)
1453     Записывает в result значение sysNativeExe
1456 Возвращает result
```

<a id="sym-5193"></a>

## ExecuteBuild

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1468 · method

```
ExecuteBuild()
```

AST · строки 1468–1534

```
1471 Объявляет — DirectoryReference rootDir = new DirectoryReference(CommandUtils.CmdEnv.LocalRoot);
1473 Объявляет — DirectoryReference localDir = DirectoryReference.Combine(rootDir, "Engine", "Saved", "TestTempStorage-Local");
1474 Вызывает CommandUtils.CreateDirectory(localDir)
1475 Вызывает CommandUtils.DeleteDirectoryContents(localDir.FullName)
1477 Объявляет — DirectoryReference sharedDir = DirectoryReference.Combine(rootDir, "Engine", "Saved", "TestTempStorage-Shared");
1478 Вызывает CommandUtils.CreateDirectory(sharedDir)
1479 Вызывает CommandUtils.DeleteDirectoryContents(sharedDir.FullName)
1481 Объявляет — DirectoryReference workingDir = DirectoryReference.Combine(rootDir, "Engine", "Saved", "TestTempStorage-Working");
1482 Вызывает CommandUtils.CreateDirectory(workingDir)
1483 Вызывает CommandUtils.DeleteDirectoryContents(workingDir.FullName)
1486 Объявляет — TempStorage tempStore = new TempStorage(workingDir, localDir, sharedDir, true);
1489 Объявляет — DirectoryReference sourceDir = DirectoryReference.Combine(rootDir, "Engine", "Source", "Runtime");
1490 Если !CommandUtils.CopyDirectory_NoExceptions(sourceDir.FullName, workingDir.FullName, true)
1492   Выбрасывает исключение — throw new AutomationException("Couldn't copy {0} to {1}", sourceDir.FullName, workingDir.FullName);
1496 Объявляет — Dictionary<FileReference, DateTime> defaultOutput = SelectFiles(workingDir, 'a', 'f');
1497 Вызывает tempStore.Archive("TestNode", null, defaultOutput.Keys.ToArray(), false)
1499 Объявляет — Dictionary<FileReference, DateTime> namedOutput = SelectFiles(workingDir, 'g', 'i');
1500 Вызывает tempStore.Archive("TestNode", "NamedOutput", namedOutput.Keys.ToArray(), true)
1503 Объявляет — TempStorageBlockManifest defaultManifest = tempStore.Retrieve("TestNode", null, new FileFilter());
1504 Вызывает CheckManifest(workingDir, defaultManifest, defaultOutput)
1506 Объявляет — TempStorageBlockManifest namedManifest = tempStore.Retrieve("TestNode", "NamedOutput", new FileFilter());
1507 Вызывает CheckManifest(workingDir, namedManifest, namedOutput)
1510 Вызывает Logger.LogInformation("Clearing local folders...")
1511 Вызывает CommandUtils.DeleteDirectoryContents(workingDir.FullName)
1512 Вызывает CommandUtils.DeleteDirectoryContents(localDir.FullName)
1515 Вызывает Logger.LogInformation("Checking default manifest is now unavailable...")
1516 Объявляет — bool gotManifest;
1517 Защищённый блок — try
1519   Вызывает tempStore.Retrieve("TestNode", null, new FileFilter())
1520   Записывает в gotManifest значение true
1522   Обработчик исключения — catch
1524     Записывает в gotManifest значение false
1526 Если gotManifest
1528   Выбрасывает исключение — throw new AutomationException("Did not expect shared temp storage manifest to exist");
1532 Объявляет — TempStorageBlockManifest namedManifestFromShared = tempStore.Retrieve("TestNode", "NamedOutput", new FileFilter());
1533 Вызывает CheckManifest(workingDir, namedManifestFromShared, namedOutput)
```

<a id="sym-5194"></a>

## SelectFiles

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1543 · method

```
SelectFiles(DirectoryReference sourceDir, char charRangeBegin, char charRangeEnd)
```

AST · строки 1543–1555

```
1545 Объявляет — Dictionary<FileReference, DateTime> archiveFileToTime = new Dictionary<FileReference, DateTime>();
1546 Перебор — foreach (FileInfo fileInfo in new DirectoryInfo(sourceDir.FullName).EnumerateFiles("*", SearchOption.AllDirectories))
1548   Объявляет — char firstCharacter = Char.ToLower(fileInfo.Name[0]);
1549   Если firstCharacter >= charRangeBegin && firstCharacter <= charRangeEnd
1551     Вызывает archiveFileToTime.Add(new FileReference(fileInfo), fileInfo.LastWriteTimeUtc)
1554 Возвращает archiveFileToTime
```

<a id="sym-5195"></a>

## CheckManifest

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1563 · method

```
CheckManifest(DirectoryReference rootDir, TempStorageBlockManifest manifest, Dictionary<FileReference, DateTime> files)
```

AST · строки 1563–1589

```
1565 Если files.Count != manifest.Files.Length
1567   Выбрасывает исключение — throw new AutomationException("Number of files in manifest does not match");
1569 Перебор — foreach (TempStorageFile manifestFile in manifest.Files)
1571   Объявляет — FileReference file = manifestFile.ToFileReference(rootDir);
1572   Если !FileReference.Exists(file)
1574     Выбрасывает исключение — throw new AutomationException("File in manifest does not exist");
1577   Объявляет — DateTime originalTime;
1578   Если !files.TryGetValue(file, out originalTime)
1580     Выбрасывает исключение — throw new AutomationException("File in manifest did not exist previously");
1583   Объявляет — double diffSeconds = (new FileInfo(file.FullName).LastWriteTimeUtc - originalTime).TotalSeconds;
1584   Если Math.Abs(diffSeconds) > 2
1586     Выбрасывает исключение — throw new AutomationException("Incorrect timestamp for {0}", manifestFile.RelativePath);
```

<a id="sym-5196"></a>

## ExecuteBuild

Source/Programs/AutomationTool/BuildGraph/TempStorage.cs, строка 1602 · method

```
ExecuteBuild()
```

AST · строки 1602–1720

```
1604 Объявляет — string? tempStorageDir = ParseParamValue("TempStorageDir", null);
1605 Если tempStorageDir == null
1607   Выбрасывает исключение — throw new AutomationException("Missing -TempStorageDir parameter");
1610 Если !Directory.Exists(tempStorageDir)
1612   Вызывает Logger.LogInformation("Temp Storage folder '{TempStorageDir}' does not exist, no work to do.", tempStorageDir)
1613   Завершает вызов без значения
1616 Объявляет — string? days = ParseParamValue("Days", null);
1617 Если days == null
1619   Выбрасывает исключение — throw new AutomationException("Missing -Days parameter");
1622 Объявляет — double daysValue;
1623 Если !Double.TryParse(days, out daysValue)
1625   Выбрасывает исключение — throw new AutomationException("'{0}' is not a valid value for the -Days parameter", days);
1628 Объявляет — DateTime retainTime = DateTime.UtcNow - TimeSpan.FromDays(daysValue);
1631 Вызывает Logger.LogInformation("Scanning {TempStorageDir}...", tempStorageDir)
1632 Объявляет — int numBuilds = 0;
1633 Объявляет — List<DirectoryInfo> buildsToDelete = new List<DirectoryInfo>();
1634 Перебор — foreach (DirectoryInfo streamDirectory in new DirectoryInfo(tempStorageDir).EnumerateDirectories().OrderBy(x => x.Name))
1636   Вызывает Logger.LogInformation("Scanning {Path}...", streamDirectory.FullName)
1637   Защищённый блок — try
1639     Перебор — foreach (DirectoryInfo buildDirectory in streamDirectory.EnumerateDirectories())
1641       Защищённый блок — try
1643         Если !buildDirectory.EnumerateFiles("*", SearchOption.AllDirectories).Any(x => x.LastWriteTimeUtc > retainTime) && !buildDirectory.EnumerateDirectories("*", SearchOption.AllDirectories).Any(x => x.LastWriteTimeUtc > retainTime)
1646           Вызывает buildsToDelete.Add(buildDirectory)
1648         Операция — numBuilds++
1650         Обработчик исключения — catch (Exception ex)
1652           Вызывает Logger.LogError(ex, "Exception while trying to scan files under {BuildDirectory}: {Ex}", buildDirectory, ex)
1656     Обработчик исключения — catch (Exception ex)
1658       Вызывает Logger.LogError(ex, "Exception while trying to scan {StreamDirectory}: {Ex}", streamDirectory, ex)
1661 Вызывает Logger.LogInformation("Found {NumBuilds} builds; {Count} to delete.", numBuilds, buildsToDelete.Count)
1664 Объявляет — int idx = buildsToDelete.Count;
1665 Цикл с условием — while (idx-- > 0)
1667   Защищённый блок — try
1670     Если !buildsToDelete[idx].Exists
1672       Переходит к следующей итерации — continue;
1676     Объявляет — FileInfo? deleteInProgressFile = buildsToDelete[idx].GetFiles("DeleteInProgress.tmp").FirstOrDefault();
1677     Если deleteInProgressFile != null && deleteInProgressFile.LastWriteTimeUtc < (DateTimeOffset.UtcNow - TimeSpan.FromMinutes(20))
1679       Вызывает Logger.LogInformation("[{Index}/{Total}] {Path} flagged as delete in progress, skipping...", buildsToDelete.Count - idx, buildsToDelete.Count, buildsToDelete[idx].FullName)
1680       Переходит к следующей итерации — continue;
1683     Вызывает File.WriteAllBytes(Path.Combine(buildsToDelete[idx].FullName, "DeleteInProgress.tmp"), Array.Empty<byte>())
1684     Вызывает Logger.LogInformation("[{Index}/{Total}] Deleting {Path}...", buildsToDelete.Count - idx, buildsToDelete.Count, buildsToDelete[idx].FullName)
1685     Вызывает buildsToDelete[idx].Delete(true)
1687     Обработчик исключения — catch (Exception ex)
1689       Вызывает Logger.LogWarning("Failed to delete old manifest folder; will try one file at a time: {Ex}", ex)
1690       Вызывает CommandUtils.DeleteDirectory_NoExceptions(true, buildsToDelete[idx].FullName)
1695 Перебор — foreach (DirectoryInfo streamDirectory in new DirectoryInfo(tempStorageDir).EnumerateDirectories())
1697   Защищённый блок — try
1699     Если !streamDirectory.EnumerateDirectories().Any() && !streamDirectory.EnumerateFiles().Any()
1701       Защищённый блок — try
1703         Вызывает streamDirectory.Delete()
1705         Обработчик исключения — catch (IOException)
1709         Обработчик исключения — catch (Exception ex)
1711           Вызывает Logger.LogWarning("Unexpected failure trying to delete (potentially empty) stream directory {Path}: {Ex}", streamDirectory.FullName, ex)
1715     Обработчик исключения — catch (Exception ex)
1717       Вызывает Logger.LogError(ex, "Exception while trying to delete {StreamDirectory}: {Ex}", streamDirectory, ex)
```

<a id="sym-5197"></a>

## ConfigHelper

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 22 · method

```
ConfigHelper(UnrealTargetPlatform Platform, FileReference ProjectFile, bool bIsCookedCooker)
```

Границы Ctags · строки 22–28

```
24 Записывает в SharedConfigSection значение "CookedEditorSettings"
25 Записывает в SpecificConfigSection значение SharedConfigSection + (bIsCookedCooker ? "_CookedCooker" : "_CookedEditor")
27 Записывает в GameConfig значение ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, ProjectFile.Directory, Platform)
```

<a id="sym-5198"></a>

## GetBool

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 30 · method

```
GetBool(string Key)
```

AST · строки 30–39

```
32 Объявляет — bool Value;
34 Если !GameConfig.GetBool(SpecificConfigSection, Key, out Value)
36   Вызывает GameConfig.GetBool(SharedConfigSection, Key, out Value)
38 Возвращает Value
```

<a id="sym-5199"></a>

## GetString

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 41 · method

```
GetString(string Key)
```

AST · строки 41–53

```
43 Объявляет — string Value;
45 Если !GameConfig.GetString(SpecificConfigSection, Key, out Value)
47   Если !GameConfig.GetString(SharedConfigSection, Key, out Value)
49     Записывает в Value значение null
52 Возвращает Value
```

<a id="sym-5200"></a>

## GetArray

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 55 · method

```
GetArray(string Key)
```

AST · строки 55–71

```
57 Объявляет — List<string> Value = new List<string>();
58 Объявляет — List<string> Temp;
61 Если GameConfig.GetArray(SpecificConfigSection, Key, out Temp)
63   Вызывает Value.AddRange(Temp)
65 Если GameConfig.GetArray(SharedConfigSection, Key, out Temp)
67   Вызывает Value.AddRange(Temp)
70 Возвращает Value
```

<a id="sym-5201"></a>

## ModifyStageContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 112 · method

```
ModifyStageContext(ConfigHelper ConfigHelper, DirectoryReference EngineDirectory, ProjectParams Params, DeploymentContext SC, BuildCommand Command)
```

Границы Ctags · строки 112–149

```
114 Записывает в this.EngineDirectory значение EngineDirectory
115 Записывает в this.Command значение Command
116 Записывает в this.ConfigHelper значение ConfigHelper
118 Записывает в bStageShaderDirs значение ConfigHelper.GetBool("bStageShaderDirs")
119 Записывает в bStagePlatformBuildDirs значение ConfigHelper.GetBool("bStagePlatformBuildDirs")
120 Записывает в bStageExtrasDirs значение ConfigHelper.GetBool("bStageExtrasDirs")
121 Записывает в bStagePlatformDirs значение ConfigHelper.GetBool("bStagePlatformDirs")
122 Записывает в bStageUAT значение ConfigHelper.GetBool("bStageUAT")
123 Записывает в bIsForExternalDistribution значение ConfigHelper.GetBool("bIsForExternalDistribution")
124 Записывает в bStageCollections значение ConfigHelper.GetBool("bStageCollections")
125 Записывает в bStagePython значение ConfigHelper.GetBool("bStagePython")
128 Записывает в ProjectDirectory значение Params.RawProjectPath.Directory
129 Записывает в ProjectName значение Params.RawProjectPath.GetFileNameWithoutAnyExtensions()
130 Записывает в IniPlatformName значение ConfigHierarchy.GetIniPlatformName(SC.StageTargetPlatform.IniPlatformType)
131 Записывает в bIsDLC значение Params.DLCFile != null && SC.MetadataDir != null
133 Вызывает Logger.LogInformation("---> ReleaseOverrideDir = {Arg0}, MetadataDir = {Arg1}", Params.BasedOnReleaseVersionPathOverride, SC.MetadataDir)
137 Если Params.BasedOnReleaseVersionPathOverride != null
140   Записывает в ReleaseMetadataLocation значение DirectoryReference.Combine(new DirectoryReference(Params.BasedOnReleaseVersionPathOverride), "Metadata")
143 Иначе
144   Записывает в ReleaseMetadataLocation значение SC.MetadataDir
148 Записывает в CachedEditorDataLocation значение SC.MetadataDir
```

<a id="sym-5202"></a>

## Apply

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 151 · method

```
Apply(DeploymentContext SC)
```

AST · строки 151–229

```
153 Если bIsDLC
156   Вызывает RemoveReleasedFiles(SC)
160 Вызывает UncookMaps(SC)
161 Вызывает UnUFSFiles(SC)
164 Вызывает UFSFilesToStage.RemoveAll(x => NonUFSFilesToStage.Contains(x) || DebugNonUFSFilesToStage.Contains(x))
166 Объявляет — Dictionary<StagedFileReference, FileReference> StagedUFSFiles = MimicStageFiles(SC, UFSFilesToStage);
167 Объявляет — Dictionary<StagedFileReference, FileReference> StagedNonUFSFiles = MimicStageFiles(SC, NonUFSFilesToStage);
168 Объявляет — Dictionary<StagedFileReference, FileReference> StagedDebugNonUFSFiles = MimicStageFiles(SC, DebugNonUFSFilesToStage);
169 Объявляет — Dictionary<StagedFileReference, FileReference> StagedUncookFiles = MimicStageFiles(SC, FilesToUncook);
172 Перебор — foreach (var CookedFile in SC.FilesToStage.UFSFiles)
177   Вызывает StagedUFSFiles.Remove(CookedFile.Key)
181 Объявляет — List<StagedFileReference> UncookedFilesThatDoNotExist = new List<StagedFileReference>();
182 Объявляет — string[] CookedExtensions = { ".uasset", ".umap", ".ubulk", ".uexp", ".uptnl" };
183 Перебор — foreach (var UncookedFile in StagedUncookFiles)
185   Объявляет — string PathWithNoExtension = Path.ChangeExtension(UncookedFile.Key.Name, null);
188   Перебор — foreach (string CookedExtension in CookedExtensions)
190     Объявляет — StagedFileReference PathWithExtension = new StagedFileReference(PathWithNoExtension + CookedExtension);
191     Вызывает SC.FilesToStage.UFSFiles.Remove(PathWithExtension)
192     Вызывает StagedUFSFiles.Remove(PathWithExtension)
198   Объявляет — FileReference FullPathToUncooked = UncookedFile.Value;
199   Если !FullPathToUncooked.ToFileInfo().Exists
201     Вызывает UncookedFilesThatDoNotExist.Add(UncookedFile.Key)
204 Перебор — foreach (StagedFileReference UncookedFile in UncookedFilesThatDoNotExist)
206   Вызывает StagedUncookFiles.Remove(UncookedFile)
210 Вызывает SC.StageFiles(StagedFileType.UFS, StagedUFSFiles.Values)
213 Вызывает SC.StageFiles(StagedFileType.UFS, StagedUncookFiles.Values)
216 Вызывает SC.StageFiles(StagedFileType.NonUFS, StagedNonUFSFiles.Values)
219 Вызывает SC.StageFiles(StagedFileType.DebugNonUFS, StagedDebugNonUFSFiles.Values)
222 Вызывает HandleRestrictedFiles(SC, ref SC.FilesToStage.UFSFiles)
223 Вызывает HandleRestrictedFiles(SC, ref SC.FilesToStage.NonUFSFiles)
224 Вызывает HandleRestrictedFiles(SC, ref SC.FilesToStage.NonUFSDebugFiles)
227 Записывает в SC.FilesToStage.UFSFiles значение SC.FilesToStage.UFSFiles.Where(x => !SC.FilesToStage.NonUFSFiles.ContainsKey(x.Key) && !SC.FilesToStage.NonUFSDebugFiles.ContainsKey(x.Key)).ToDictionary(x => x.Key, x => x.Value)
```

<a id="sym-5203"></a>

## RemoveReleasedFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 232 · method

```
RemoveReleasedFiles(DeploymentContext SC)
```

AST · строки 232–264

```
234 Объявляет — HashSet<StagedFileReference> ShippedFiles = new HashSet<StagedFileReference>();
235 Объявляет — Action<string, string> FindShippedFiles = (string ParamName, string FileNamePortion) => { FileReference UFSManifestFile = Command.ParseOptionalFileReferenceParam(ParamName); if (UFSManifestFile == null) { UFSManifestFile = FileReference.Combine(ReleaseMetadataLocation, $"Manifest_{FileNamePortion}_{SC.StageTargetPlatform.PlatformType}.txt"); } if (FileReference.Exists(UFSManifestFile)) { foreach (string Line in File.ReadAllLines(UFSManifestFile.FullName)) { string[] Tokens = Line.Split("\t".ToCharArray()); if (Tokens?.Length > 1) { ShippedFiles.Add(new StagedFileReference(Tokens[0])); } } } };
255 Вызывает FindShippedFiles("ClientUFSManifest", "UFSFiles")
256 Вызывает FindShippedFiles("ClientNonUFSManifest", "NonUFSFiles")
257 Вызывает FindShippedFiles("ClientDebugManifest", "DebugFiles")
259 Вызывает ShippedFiles.RemoveWhere(x => x.HasExtension(".ttf") && !x.Name.Contains("LastResort"))
261 Вызывает UFSFilesToStage.RemoveAll(x => ShippedFiles.Contains(DeploymentContext.MakeRelativeStagedReference(SC, x)))
262 Вызывает NonUFSFilesToStage.RemoveAll(x => ShippedFiles.Contains(DeploymentContext.MakeRelativeStagedReference(SC, x)))
263 Вызывает DebugNonUFSFilesToStage.RemoveAll(x => ShippedFiles.Contains(DeploymentContext.MakeRelativeStagedReference(SC, x)))
```

<a id="sym-5204"></a>

## MimicStageFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 265 · method

```
MimicStageFiles(DeploymentContext SC, List<FileReference> SourceFiles)
```

AST · строки 265–279

```
267 Объявляет — Dictionary<StagedFileReference, FileReference> Mapping = new Dictionary<StagedFileReference, FileReference>();
269 Перебор — foreach (FileReference FileRef in new HashSet<FileReference>(SourceFiles))
271   Объявляет — DirectoryReference RootDir;
272   Объявляет — StagedFileReference StagedFile = DeploymentContext.MakeRelativeStagedReference(SC, FileRef, out RootDir);
275   Вызывает Mapping.Add(StagedFile, FileRef)
278 Возвращает Mapping
```

<a id="sym-5205"></a>

## HandleRestrictedFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 281 · method

```
HandleRestrictedFiles(DeploymentContext SC, ref Dictionary<StagedFileReference, FileReference> Files)
```

AST · строки 281–299

```
284 Если bIsForExternalDistribution
286   Объявляет — Int32 OrigNumFiles = Files.Count();
289   Записывает в Files значение Files.Where(x => SC.ConfigFilesAllowList.Contains(x.Key) || SC.ExtraFilesAllowList.Contains(x.Key) || SC.DirectoriesAllowList.Contains(x.Key.Directory) || !SC.RestrictedFolderNames.Any(y => DeploymentContext.ApplyDirectoryRemap(SC, x.Key).ContainsName(y))).ToDictionary(x => x.Key, x => x.Value)
290   Если OrigNumFiles != Files.Count()
292     Вызывает Log.TraceInformationOnce("Some files were not staged since they have restricted folder names in the remapped path.")
296 Иначе
297   Вызывает Log.TraceInformationOnce("Allowing restricted directories to be staged...")
```

<a id="sym-5206"></a>

## AddCookedUFSFilesToList

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 301 · method

```
AddCookedUFSFilesToList(List<FileReference> FileList, string Extension, DeploymentContext SC)
```

AST · строки 301–306

```
304 Вызывает FileList.AddRange(SC.FilesToStage.UFSFiles.Keys.Where(x => x.Name.EndsWith(Extension, StringComparison.OrdinalIgnoreCase)).Select(y => DeploymentContext.UnmakeRelativeStagedReference(SC, y)))
305 Вызывает FileList.AddRange(UFSFilesToStage.Where(x => x.FullName.EndsWith(Extension, StringComparison.OrdinalIgnoreCase)))
```

<a id="sym-5207"></a>

## AddUFSFilesToList

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 308 · method

```
AddUFSFilesToList(List<FileReference> FileList, string Extension, DeploymentContext SC)
```

AST · строки 308–319

```
311 Перебор — foreach (var Pair in SC.FilesToStage.UFSFiles)
313   Если Pair.Key.Name.EndsWith(Extension, StringComparison.OrdinalIgnoreCase)
315     Вызывает FileList.Add(Pair.Value)
318 Вызывает FileList.AddRange(UFSFilesToStage.Where(x => x.FullName.EndsWith(Extension, StringComparison.OrdinalIgnoreCase)))
```

<a id="sym-5208"></a>

## UncookMaps

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 321 · method

```
UncookMaps(DeploymentContext SC)
```

AST · строки 321–348

```
323 Объявляет — string CookedMapMode = ConfigHelper.GetString("MapMode").ToLower();
324 Если CookedMapMode == "cooked"
328 Иначе
328   Если CookedMapMode == "uncooked"
331     Вызывает AddCookedUFSFilesToList(FilesToUncook, ".umap", SC)
333   Иначе
333     Если CookedMapMode == "none"
337       Объявляет — HashSet<string> Maps = UFSFilesToStage.Where(x => x.HasExtension("umap")).Select(x => Path.ChangeExtension(x.FullName, null)).ToHashSet();
338       Записывает в UFSFilesToStage значение UFSFilesToStage.Where(x => !Maps.Contains(Path.ChangeExtension(x.FullName.Replace("_BuiltData", ""), null))).ToList()
340       Записывает в Maps значение FilesToUncook.Where(x => x.HasExtension("umap")).Select(x => Path.ChangeExtension(x.FullName, null)).ToHashSet()
341       Записывает в FilesToUncook значение FilesToUncook.Where(x => !Maps.Contains(Path.ChangeExtension(x.FullName.Replace("_BuiltData", ""), null))).ToList()
343       Записывает в Maps значение SC.FilesToStage.UFSFiles.Keys.Where(x => x.HasExtension("umap")).Select(x => Path.ChangeExtension(x.Name, null)).ToHashSet()
344       Вызывает Console.WriteLine($"Found {Maps.Count()} maps")
345       Записывает в SC.FilesToStage.UFSFiles значение SC.FilesToStage.UFSFiles.Where(x => !Maps.Contains(Path.ChangeExtension(x.Key.Name.Replace("_BuiltData", ""), null))).ToDictionary(x => x.Key, x => x.Value)
```

<a id="sym-5209"></a>

## UnUFSFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 350 · method

```
UnUFSFiles(DeploymentContext SC)
```

AST · строки 350–360

```
352 Если bStageUAT
355   Вызывает AddUFSFilesToList(NonUFSFilesToStage, ".uplugin", SC)
356   Вызывает AddUFSFilesToList(NonUFSFilesToStage, ".ini", SC)
357   Вызывает AddUFSFilesToList(NonUFSFilesToStage, "SDK.json", SC)
358   Записывает в NonUFSFilesToStage значение NonUFSFilesToStage.Where(x => x.GetFileName().IndexOf("BinaryConfig", StringComparison.OrdinalIgnoreCase) == -1).ToList()
```

<a id="sym-5210"></a>

## ExecuteBuild

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 381 · method

```
ExecuteBuild()
```

AST · строки 381–443

```
383 Вызывает Logger.LogInformation("************************* MakeCookedEditor")
385 Записывает в bIsCookedCooker значение ParseParam("cookedcooker")
386 Записывает в ProjectFile значение ParseProjectParam()
389 Записывает в ConfigHelper значение new ConfigHelper(BuildHostPlatform.Current.Platform, ProjectFile, bIsCookedCooker)
391 Объявляет — ProjectParams BuildParams = GetParams();
394 Вызывает Project.Build(this, BuildParams)
397 Объявляет — ProjectParams ReleaseParams = null;
399 Объявляет — string MakeReleaseOptions = ParseParamValue("makerelease", "");
400 Если MakeReleaseOptions != ""
402   Если string.IsNullOrEmpty(BuildParams.BasedOnReleaseVersion)
404     Выбрасывает исключение — throw new AutomationException("-makerelease was specified but the project doesn't have bBuildAgainstRelease set to true");
407   Записывает в ReleaseParams значение GetReleaseParams(BuildParams, MakeReleaseOptions.Split(','))
408   Вызывает Project.Build(this, ReleaseParams)
409   Вызывает Project.Cook(ReleaseParams)
410   Вызывает Project.CopyBuildToStagingDirectory(ReleaseParams)
412   Вызывает FinalizeRelease(ReleaseParams)
415 Вызывает Project.Cook(BuildParams)
416 Вызывает Project.CopyBuildToStagingDirectory(BuildParams)
419 Вызывает Project.Package(BuildParams)
421 Вызывает Project.Archive(BuildParams)
422 Вызывает PrintRunTime()
425 Если ReleaseParams != null
427   Объявляет — string CombinedPath = ParseParamValue("CombineBuilds", "");
428   Если CombinedPath != ""
430     Если CookedEditorStageDirectory == null || ReleaseStageDirectory == null
432       Вызывает Logger.LogError("Combining Release and CookedEditor together currently requires that both are staged this run (-stage -makerelease=stage)")
433       Завершает вызов без значения
436     Вызывает Logger.LogInformation("Combinging {ReleaseStageDirectory} + {CookedEditorStageDirectory} -> {CombinedPath}", ReleaseStageDirectory, CookedEditorStageDirectory, CombinedPath)
437     Объявляет — DirectoryReference Combined = new DirectoryReference(CombinedPath);
438     Вызывает CopyDirectory_NoExceptions(ReleaseStageDirectory.FullName, Combined.FullName, CopyDirectoryOptions.Default)
439     Вызывает CopyDirectory_NoExceptions(CookedEditorStageDirectory.FullName, Combined.FullName, CopyDirectoryOptions.Merge)
```

<a id="sym-5211"></a>

## StageEngineEditorFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 445 · method

```
StageEngineEditorFiles(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context)
```

AST · строки 445–483

```
447 Вызывает StagePlatformExtensionFiles(Params, SC, Context, Unreal.EngineDirectory)
448 Вызывает StagePluginFiles(Params, SC, Context, true)
451 Если Context.bStageShaderDirs
453   Объявляет — IEnumerable<FileReference> ShaderFiles = DirectoryReference.EnumerateFiles(DirectoryReference.Combine(Unreal.EngineDirectory, "Shaders"), "*", SearchOption.AllDirectories) .Where(x => !x.GetExtension().Equals(".cs", StringComparison.OrdinalIgnoreCase));
455   Вызывает Context.NonUFSFilesToStage.AddRange(ShaderFiles)
456   Вызывает GatherTargetDependencies(Params, SC, Context, "ShaderCompileWorker")
458 Если bIsCookedCooker
460   Вызывает GatherTargetDependencies(Params, SC, Context, "UnrealPak")
464 Если !bIsCookedCooker
466   Объявляет — List<string> CulturesToStage = Project.GetCulturesToStage(Params, ConfigHelper.GameConfig);
468   Объявляет — string[] EditorLocalizationTargetsToStage = { "Category", "Engine", "Editor", "Keywords", "PropertyNames", "ToolTips" };
469   Перебор — foreach (string EditorLocalizationTargetToStage in EditorLocalizationTargetsToStage)
474     Вызывает Project.StageLocalizationDataForTarget(SC, CulturesToStage, DirectoryReference.Combine(Unreal.EngineDirectory, "Content", "Localization", EditorLocalizationTargetToStage))
479 Вызывает StageIniPathArray(Params, SC, "EngineExtraStageFiles", Unreal.EngineDirectory, Context)
481 Вызывает Context.FilesToUncook.Add(FileReference.Combine(Context.EngineDirectory, "Content/EngineMaterials/DefaultMaterial.uasset"))
482 Вызывает Context.FilesToUncook.Add(FileReference.Combine(Context.EngineDirectory, "Content/EditorLandscapeResources/DefaultAlphaTexture.uasset"))
```

<a id="sym-5212"></a>

## StageProjectEditorFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 485 · method

```
StageProjectEditorFiles(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context)
```

AST · строки 485–581

```
488 Если SC.StageExecutables.Count > 0
490   Вызывает GatherTargetDependencies(Params, SC, Context, SC.StageExecutables[0])
494 Если Context.bStageShaderDirs
496   Объявляет — DirectoryReference ProjectShaders = DirectoryReference.Combine(Context.ProjectDirectory, "Shaders");
497   Если DirectoryReference.Exists(ProjectShaders)
499     Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(ProjectShaders, "*", SearchOption.AllDirectories))
504 Если !bIsCookedCooker && Context.bStageCollections
506   Объявляет — DirectoryReference ProjectCollectionsDirectory = DirectoryReference.Combine(Context.ProjectDirectory, "Content", "Collections");
507   Если DirectoryReference.Exists(ProjectCollectionsDirectory)
509     Вызывает Context.DebugNonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(ProjectCollectionsDirectory, "*.collection", SearchOption.TopDirectoryOnly))
512   Объявляет — DirectoryReference ProjectDevelopersDirectory = DirectoryReference.Combine(Context.ProjectDirectory, "Content", "Developers");
513   Если DirectoryReference.Exists(ProjectDevelopersDirectory)
515     Перебор — foreach (DirectoryReference DeveloperDirectory in DirectoryReference.EnumerateDirectories(ProjectDevelopersDirectory))
517       Объявляет — DirectoryReference DeveloperCollectionsDirectory = DirectoryReference.Combine(DeveloperDirectory, "Collections");
518       Если DirectoryReference.Exists(DeveloperCollectionsDirectory)
520         Вызывает Context.DebugNonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(DeveloperCollectionsDirectory, "*.collection", SearchOption.TopDirectoryOnly))
527 Если Context.bStagePython
529   Объявляет — DirectoryReference ProjectPythonDirectory = DirectoryReference.Combine(Context.ProjectDirectory, "Content", "Python");
530   Если DirectoryReference.Exists(ProjectPythonDirectory)
532     Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(ProjectPythonDirectory, "*", SearchOption.AllDirectories))
536 Вызывает StagePlatformExtensionFiles(Params, SC, Context, Context.ProjectDirectory)
537 Вызывает StagePluginFiles(Params, SC, Context, false)
540 Вызывает Context.UFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(DirectoryReference.Combine(Context.ProjectDirectory, "Config"), "*Editor*", SearchOption.AllDirectories))
542 Вызывает StageIniPathArray(Params, SC, "ProjectExtraStageFiles", Context.ProjectDirectory, Context)
544 Если !bIsCookedCooker
547   Объявляет — FileReference EditorAR = FileReference.Combine(Context.CachedEditorDataLocation, "EditorClientAssetRegistry.bin");
548   Если !FileReference.Exists(EditorAR)
550     Записывает в EditorAR значение FileReference.Combine(Context.CachedEditorDataLocation, "DevelopmentAssetRegistry.bin")
552   Вызывает SC.StageFile(StagedFileType.UFS, EditorAR, new StagedFileReference($"{Context.ProjectName}/EditorClientAssetRegistry.bin"))
555   Объявляет — FileReference EditorThumbnails = FileReference.Combine(Context.CachedEditorDataLocation, "CachedEditorThumbnails.bin");
556   Если FileReference.Exists(EditorThumbnails)
558     Вызывает SC.StageFile(StagedFileType.UFS, EditorThumbnails, new StagedFileReference($"{Context.ProjectName}/CachedEditorThumbnails.bin"))
563 Если ReleaseOptionalFileStageDirectory == null && !string.IsNullOrEmpty(Params.OptionalFileInputDirectory) && Directory.Exists(Params.OptionalFileInputDirectory)
566   Записывает в ReleaseOptionalFileStageDirectory значение new DirectoryReference(Params.OptionalFileInputDirectory)
569 Если ReleaseOptionalFileStageDirectory != null
573   Вызывает SC.StageFiles(StagedFileType.NonUFS, ReleaseOptionalFileStageDirectory, StageFilesSearch.AllDirectories, new StagedDirectoryReference($"{Context.ProjectName}/Content/Paks"))
575   Вызывает Logger.LogInformation("Staging optional files from {Arg0}:", ReleaseOptionalFileStageDirectory.FullName)
576   Перебор — foreach (var OptionalFile in DirectoryReference.EnumerateFiles(ReleaseOptionalFileStageDirectory, "*"))
578     Вызывает Logger.LogInformation("  '{Arg0}'", OptionalFile.FullName)
```

<a id="sym-5213"></a>

## StageUAT

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 583 · method

```
StageUAT(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context)
```

AST · строки 583–662

```
586 Объявляет — DirectoryReference AutomationToolBinaryDir = DirectoryReference.Combine(Context.EngineDirectory, "Binaries", "DotNET", "AutomationTool");
587 Объявляет — DirectoryReference UnrealBuildToolBinaryDir = DirectoryReference.Combine(Context.EngineDirectory, "Binaries", "DotNET", "UnrealBuildTool");
588 Объявляет — DirectoryReference ProjectAutomationToolBinaryDir = DirectoryReference.Combine(Context.ProjectDirectory, "Binaries", "DotNET", "AutomationTool");
591 Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(UnrealBuildToolBinaryDir, "*", SearchOption.AllDirectories))
592 Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(AutomationToolBinaryDir, "*", SearchOption.AllDirectories))
594 Объявляет — StagedDirectoryReference StagedBinariesDir = new StagedDirectoryReference("Engine/Binaries/DotNET/AutomationTool");
597 Объявляет — DirectoryReference EngineScriptModulesDir = DirectoryReference.Combine(Context.EngineDirectory, "Intermediate", "ScriptModules");
598 Объявляет — DirectoryReference ProjectScriptModulesDir = DirectoryReference.Combine(Context.ProjectDirectory, "Intermediate", "ScriptModules");
599 Объявляет — IEnumerable<FileReference> JsonFiles = DirectoryReference.EnumerateFiles(EngineScriptModulesDir);
600 Если DirectoryReference.Exists(ProjectScriptModulesDir)
602   Записывает в JsonFiles значение JsonFiles.Concat(DirectoryReference.EnumerateFiles(ProjectScriptModulesDir))
604 Перебор — foreach (FileReference JsonFile in JsonFiles)
606   Защищённый блок — try
609     Объявляет — CsProjBuildRecord BuildRecord = JsonSerializer.Deserialize<CsProjBuildRecord>(FileReference.ReadAllText(JsonFile));
611     Вызывает Context.NonUFSFilesToStage.Add(JsonFile)
614     Объявляет — DirectoryReference RecordRoot = FileReference.Combine(JsonFile.Directory, BuildRecord.ProjectPath).Directory;
615     Объявляет — string FullPath = RecordRoot.FullName;
618     Перебор — foreach (FileReference TargetDirFile in DirectoryReference.EnumerateFiles(FileReference.Combine(RecordRoot, BuildRecord.TargetPath).Directory, "*", SearchOption.AllDirectories))
620       Вызывает Context.NonUFSFilesToStage.Add(TargetDirFile)
624     Перебор — foreach (string Dep in BuildRecord.Dependencies)
626       Если Path.GetExtension(Dep).ToLower() == ".dll"
628         Объявляет — FileReference DepFile = FileReference.Combine(RecordRoot, Dep);
630         Если !DepFile.IsUnderDirectory(Context.EngineDirectory) && !DepFile.IsUnderDirectory(Context.ProjectDirectory)
632           Вызывает SC.StageFile(StagedFileType.NonUFS, DepFile, StagedFileReference.Combine(StagedBinariesDir, DepFile.GetFileName()))
635         Иначе
636           Вызывает Context.NonUFSFilesToStage.Add(DepFile)
641     Обработчик исключения — catch(Exception)
647 Если Context.IniPlatformName == "Linux"
650   Вызывает SC.StageFiles(StagedFileType.NonUFS, Unreal.FindDotnetDirectoryForPlatform(RuntimePlatform.Type.Linux), StageFilesSearch.AllDirectories)
```

<a id="sym-5214"></a>

## StagePluginDirectory

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 664 · method

```
StagePluginDirectory(DirectoryReference PluginDir, ModifyStageContext Context, bool bStageUncookedContent)
```

AST · строки 664–670

```
666 Перебор — foreach (DirectoryReference Subdir in DirectoryReference.EnumerateDirectories(PluginDir))
668   Вызывает StagePluginSubdirectory(Subdir, Context, bStageUncookedContent)
```

<a id="sym-5215"></a>

## StagePluginSubdirectory

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 672 · method

```
StagePluginSubdirectory(DirectoryReference PluginSubdir, ModifyStageContext Context, bool bStageUncookedContent)
```

AST · строки 672–699

```
674 Объявляет — string DirNameLower = PluginSubdir.GetDirectoryName().ToLower();
676 Если DirNameLower == "content"
678   Если bStageUncookedContent
680     Вызывает Context.FilesToUncook.AddRange(DirectoryReference.EnumerateFiles(PluginSubdir, "*", SearchOption.AllDirectories))
683   Иначе
684     Вызывает Context.UFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(PluginSubdir, "*", SearchOption.AllDirectories))
687 Иначе
687   Если DirNameLower == "resources" || DirNameLower == "config" || DirNameLower == "scripttemplates"
689     Вызывает Context.UFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(PluginSubdir, "*", SearchOption.AllDirectories))
691   Иначе
691     Если DirNameLower == "documentation" && Directory.Exists(PluginSubdir.FullName + "/Source/Shared")
693       Вызывает Context.UFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(PluginSubdir, "Source/Shared/*", SearchOption.AllDirectories))
695     Иначе
695       Если DirNameLower == "shaders" && Context.bStageShaderDirs
697         Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(PluginSubdir, "*", SearchOption.AllDirectories))
```

<a id="sym-5216"></a>

## CreateContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 701 · method

```
CreateContext(ProjectParams Params, DeploymentContext SC)
```

AST · строки 701–704

```
703 Возвращает new ModifyStageContext(ConfigHelper, Unreal.EngineDirectory, Params, SC, this)
```

<a id="sym-5217"></a>

## ModifyParams

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 706 · method

```
ModifyParams(ProjectParams BuildParams)
```

AST · строки 706–708

```
707 Пустое тело функции.
```

<a id="sym-5218"></a>

## ModifyReleaseParams

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 710 · method

```
ModifyReleaseParams(ProjectParams ReleaseParams)
```

AST · строки 710–712

```
711 Пустое тело функции.
```

<a id="sym-5219"></a>

## FinalizeRelease

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 714 · method

```
FinalizeRelease(ProjectParams ReleaseParams)
```

AST · строки 714–716

```
715 Пустое тело функции.
```

<a id="sym-5220"></a>

## PreModifyDeploymentContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 718 · method

```
PreModifyDeploymentContext(ProjectParams Params, DeploymentContext SC)
```

AST · строки 718–725

```
720 Объявляет — ModifyStageContext Context = CreateContext(Params, SC);
722 Вызывает DefaultPreModifyDeploymentContext(Params, SC, Context)
724 Вызывает Context.Apply(SC)
```

<a id="sym-5221"></a>

## ModifyDeploymentContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 727 · method

```
ModifyDeploymentContext(ProjectParams Params, DeploymentContext SC)
```

AST · строки 727–751

```
729 Объявляет — ModifyStageContext Context = CreateContext(Params, SC);
731 Вызывает DefaultModifyDeploymentContext(Params, SC, Context)
733 Вызывает Context.Apply(SC)
736 Если bIsCookedCooker
739   Объявляет — string MainCookedTarget = Params.ServerCookedTargets[0];
741   Вызывает SC.FilesToStage.NonUFSFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Win64", MainCookedTarget + ".exe")))
742   Вызывает SC.FilesToStage.NonUFSFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Linux", MainCookedTarget)))
743   Вызывает SC.FilesToStage.NonUFSDebugFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Win64", MainCookedTarget + ".pdb")))
744   Вызывает SC.FilesToStage.NonUFSDebugFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Linux", MainCookedTarget + ".sym")))
746   Вызывает SC.FilesToStage.NonUFSFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Win64", MainCookedTarget + ".pdb")))
747   Вызывает SC.FilesToStage.NonUFSFiles.Remove(new StagedFileReference(Path.Combine(Context.ProjectName, "Binaries", "Linux", MainCookedTarget + ".sym")))
750 Записывает в CookedEditorStageDirectory значение SC.StageDirectory
```

<a id="sym-5222"></a>

## FinalizeDeploymentContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 753 · method

```
FinalizeDeploymentContext(ProjectParams Params, DeploymentContext SC)
```

AST · строки 753–755

```
754 Пустое тело функции.
```

<a id="sym-5223"></a>

## SetupDLCMode

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 757 · method

```
SetupDLCMode(FileReference ProjectFile, out string DLCName, out string ReleaseVersion, out TargetType Type)
```

AST · строки 757–788

```
759 Объявляет — bool bBuildAgainstRelease = ConfigHelper.GetBool("bBuildAgainstRelease");
761 Если ParseParamValue("MakeRelease", null) != null && !bBuildAgainstRelease
763   Вызывает Logger.LogWarning("-makerelease is meant for projects that have bBuildAgainstRelease set. Will force it on, with default settings for [DLCPluginName, ReleaseName, ReleaseTargetType]")
764   Записывает в bBuildAgainstRelease значение true
767 Если bBuildAgainstRelease
769   Записывает в DLCName значение ConfigHelper.GetString("DLCPluginName")
770   Записывает в ReleaseVersion значение ConfigHelper.GetString("ReleaseName")
773   Если string.IsNullOrEmpty(ReleaseVersion)
775     Записывает в ReleaseVersion значение ProjectFile.GetFileNameWithoutAnyExtensions()
778   Объявляет — string TargetTypeString;
779   Записывает в TargetTypeString значение ConfigHelper.GetString("ReleaseTargetType")
780   Записывает в Type значение (TargetType)Enum.Parse(typeof(TargetType), TargetTypeString)
783 Иначе
784   Записывает в DLCName значение null
785   Записывает в ReleaseVersion значение null
786   Записывает в Type значение TargetType.Game
```

<a id="sym-5224"></a>

## StagePlatformExtensionFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 796 · method

```
StagePlatformExtensionFiles(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context, DirectoryReference RootDir)
```

AST · строки 796–855

```
798 Если !Context.bStagePlatformDirs
800   Завершает вызов без значения
805 Объявляет — List<string> RootFoldersToStrip = new List<string> { "source", "plugins" };
806 Объявляет — List<string> SubFoldersToStrip = new List<string> { "source", "intermediate", "tests", "binaries" + Path.DirectorySeparatorChar + HostPlatform.Current.HostEditorPlatform.ToString().ToLower() };
807 Объявляет — List<string> RootNonUFSFolders = new List<string> { "shaders", "binaries", "build", "extras" };
810 Если !Context.bStageShaderDirs
812   Вызывает RootFoldersToStrip.Add("shaders")
814 Если !Context.bStagePlatformBuildDirs
816   Вызывает RootFoldersToStrip.Add("build")
818 Если !Context.bStageExtrasDirs
820   Вызывает RootFoldersToStrip.Add("extras")
823 Перебор — foreach (DirectoryReference PlatformDir in Unreal.GetExtensionDirs(RootDir, true, false, false))
825   Перебор — foreach (DirectoryReference Subdir in DirectoryReference.EnumerateDirectories(PlatformDir, "*", SearchOption.TopDirectoryOnly))
827     Объявляет — string SubdirName = Subdir.GetDirectoryName().ToLower();
830     Объявляет — List<FileReference> ContextFileList = Context.UFSFilesToStage;
833     Если RootNonUFSFolders.Contains(SubdirName)
835       Записывает в ContextFileList значение Context.NonUFSFilesToStage
838     Объявляет — List<FileReference> FilesToStage = new List<FileReference>();
840     Если !RootFoldersToStrip.Contains(SubdirName)
842       Вызывает FilesToStage.AddRange(DirectoryReference.EnumerateFiles(Subdir, "*", SearchOption.AllDirectories))
845       Вызывает FilesToStage.RemoveAll(x => x.ContainsAnyNames(SubFoldersToStrip, Subdir))
846       Вызывает ContextFileList.AddRange(FilesToStage)
849     Если SubdirName == "config"
851       Вызывает Context.NonUFSFilesToStage.AddRange(DirectoryReference.EnumerateFiles(Subdir, "*SDK.json", SearchOption.AllDirectories))
```

<a id="sym-5225"></a>

## StagePluginFiles

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 857 · method

```
StagePluginFiles(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context, bool bEnginePlugins)
```

AST · строки 857–883

```
859 Объявляет — List<FileReference> ActivePlugins = new List<FileReference>();
860 Перебор — foreach (StageTarget Target in SC.StageTargets)
862   Если Target.Receipt.TargetType == TargetType.Editor
864     Объявляет — IEnumerable<RuntimeDependency> TargetPlugins = Target.Receipt.RuntimeDependencies.Where(x => x.Path.GetExtension().ToLower() == ".uplugin");
866     Записывает в TargetPlugins значение TargetPlugins.Where(x => (bEnginePlugins ? x.Path.IsUnderDirectory(Unreal.EngineDirectory) : !x.Path.IsUnderDirectory(Unreal.EngineDirectory)))
869     Вызывает ActivePlugins.AddRange(TargetPlugins.Select(x => x.Path))
873 Перебор — foreach (FileReference ActivePlugin in ActivePlugins)
875   Объявляет — PluginInfo Plugin = new PluginInfo(ActivePlugin, bEnginePlugins ? PluginType.Engine : PluginType.Project);
878   Объявляет — bool bStageUncookedContent = (!Plugin.Descriptor.SupportsTargetPlatform(SC.StageTargetPlatform.PlatformType));
880   Вызывает StagePluginDirectory(ActivePlugin.Directory, Context, bStageUncookedContent)
```

<a id="sym-5226"></a>

## StageIniPathArray

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 885 · method

```
StageIniPathArray(ProjectParams Params, DeploymentContext SC, string IniKey, DirectoryReference BaseDirectory, ModifyStageContext Context)
```

AST · строки 885–989

```
887 Объявляет — HashSet<string> Entries = new HashSet<string>();
890 Перебор — foreach (UnrealTargetPlatform Platform in UnrealTargetPlatform.GetValidPlatforms())
892   Объявляет — ConfigHelper PlatformHelper = new ConfigHelper(Platform, ProjectFile, bIsCookedCooker);
893   Вызывает Entries.UnionWith(ConfigHelper.GetArray(IniKey))
896 Перебор — foreach (string Entry in Entries)
898   Объявляет — Dictionary<string, string> Props = ConfigHierarchy.GetStructKeyValuePairs(Entry);
900   Объявляет — string SubPath = Props["Path"];
901   Объявляет — string FileWildcard = "*";
902   Объявляет — List<FileReference> FileList = Context.UFSFilesToStage;
903   Объявляет — SearchOption SearchMode = SearchOption.AllDirectories;
904   Если Props.ContainsKey("Files")
906     Записывает в FileWildcard значение Props["Files"]
908   Если Props.ContainsKey("NonUFS") && bool.Parse(Props["NonUFS"]) == true
910     Записывает в FileList значение Context.NonUFSFilesToStage
912   Если Props.ContainsKey("Recursive") && bool.Parse(Props["Recursive"]) == false
914     Записывает в SearchMode значение SearchOption.TopDirectoryOnly
917   Объявляет — bool bHasDest = Props.ContainsKey("Dest");
918   Объявляет — bool bHasIniSections = Props.ContainsKey("IniSections");
921   Если bHasDest || bHasIniSections
923     Объявляет — FileReference SourceFile = FileReference.Combine(BaseDirectory, SubPath, FileWildcard);
926     Если SubPath == ""
928       Записывает в SourceFile значение FileReference.Combine(Context.EngineDirectory, "Intermediate/blankfile.txt")
929       Вызывает FileReference.WriteAllText(SourceFile, "")
930       Записывает в FileWildcard значение ""
933     Если SearchMode == SearchOption.AllDirectories || FileWildcard.Contains("*")
935       Выбрасывает исключение — throw new AutomationException($"Unable to stage directories with \"Dest\" or \"IniSections\" setting for CookedEditor: '{Entry}'");
939     Объявляет — StagedFileReference DestFile;
940     Если bHasDest
942       Записывает в DestFile значение new StagedFileReference(Props["Dest"])
945     Иначе
946       Записывает в DestFile значение DeploymentContext.MakeRelativeStagedReference(SC, SourceFile)
949     Если bHasIniSections
951       Если !SourceFile.HasExtension(".ini")
953         Выбрасывает исключение — throw new AutomationException($"Unable to stage non-ini file '{Entry}' using \"IniSections\" setting for CookedEditor: ");
956       Объявляет — FileReference IntermediateFile = FileReference.Combine(Context.ProjectDirectory, "Intermediate", "StagedIniSections", DeploymentContext.MakeRelativeStagedReference(SC, SourceFile).ToString());
957       Вызывает InternalUtils.SafeCopyFile(SourceFile.ToString(), IntermediateFile.ToString(), IniSectionAllowList : Props["IniSections"].Split(',').ToList(), bSafeCreateDirectory : true)
958       Записывает в SourceFile значение IntermediateFile
962     Объявляет — StagedFileType FileType = (FileList == Context.NonUFSFilesToStage) ? StagedFileType.NonUFS : StagedFileType.UFS;
963     Если Props.ContainsKey("Force") && bool.Parse(Props["Force"]) == true
965       Вызывает SC.ExtraFilesAllowList.Add(DestFile)
967     Вызывает SC.StageFile(FileType, SourceFile, DestFile)
968     Переходит к следующей итерации — continue;
972   Объявляет — DirectoryReference Dir = DirectoryReference.Combine(BaseDirectory, SubPath);
973   Если DirectoryReference.Exists(Dir)
975     Если Props.ContainsKey("Force") && bool.Parse(Props["Force"]) == true
977       Перебор — foreach (FileReference File in DirectoryReference.EnumerateFiles(Dir, FileWildcard, SearchMode))
979         Вызывает SC.ExtraFilesAllowList.Add(DeploymentContext.MakeRelativeStagedReference(SC, File))
980         Вызывает FileList.Add(File)
984     Иначе
985       Вызывает FileList.AddRange(DirectoryReference.EnumerateFiles(Dir, FileWildcard, SearchMode))
```

<a id="sym-5227"></a>

## DefaultPreModifyDeploymentContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 992 · method

```
DefaultPreModifyDeploymentContext(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context)
```

AST · строки 992–995

```
993 Пустое тело функции.
```

<a id="sym-5228"></a>

## DefaultModifyDeploymentContext

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 996 · method

```
DefaultModifyDeploymentContext(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context)
```

AST · строки 996–1080

```
999 Записывает в SC.OnlyAllowPackagesFromStdCookPathInIoStore значение true
1002 Если !Context.bIsForExternalDistribution
1004   Вызывает SC.RestrictedFolderNames.Clear()
1006   Если SC.IniKeyDenyList != null
1008     Вызывает SC.IniKeyDenyList.Clear()
1010   Если SC.IniSectionDenyList != null
1012     Вызывает SC.IniSectionDenyList.Clear()
1016 Вызывает StageEngineEditorFiles(Params, SC, Context)
1017 Вызывает StageProjectEditorFiles(Params, SC, Context)
1020 Если Context.bStageUAT
1022   Вызывает StageUAT(Params, SC, Context)
1029 Вызывает Context.UFSFilesToStage.RemoveAll(x => x.GetExtension() == ".uasset")
1031 Если !Context.bStageTargetFiles
1034   Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.GetExtension() == ".target")
1037 Если !Context.bStageShaderDirs
1040   Вызывает Context.UFSFilesToStage.RemoveAll(x => x.GetExtension() == ".glsl")
1041   Вызывает Context.UFSFilesToStage.RemoveAll(x => x.GetExtension() == ".hlsl")
1045 Объявляет — List<string> UFSIncompatibleExtensions = new List<string> { ".py", ".pyc", ".pyd" };
1046 Вызывает Context.NonUFSFilesToStage.AddRange(Context.UFSFilesToStage.Where(x => UFSIncompatibleExtensions.Contains(x.GetExtension())))
1047 Вызывает Context.UFSFilesToStage.RemoveAll(x => UFSIncompatibleExtensions.Contains(x.GetExtension()))
1048 Вызывает Context.NonUFSFilesToStage.AddRange(Context.UFSFilesToStage.Where(x => x.ContainsName("Python", 0) || x.ContainsName("__pycache__", 0)))
1049 Вызывает Context.UFSFilesToStage.RemoveAll(x => x.ContainsName("Python", 0) || x.ContainsName("__pycache__", 0))
1052 Объявляет — bool bShouldStagePython = !bIsCookedCooker && Context.bStagePython;
1053 Если bShouldStagePython
1057   Объявляет — List<string> NonPythonFilesToRemove = new List<string> { ".lib", ".a", ".c", ".cpp", ".h", ".hpp", ".inl" };
1058   Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.ContainsName("Python", 0) && NonPythonFilesToRemove.Contains(x.GetExtension()))
1061 Иначе
1063   Объявляет — int PreviousCount = Context.NonUFSFilesToStage.Count;
1064   Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.ContainsName("Python", 0))
1065   Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.GetExtension() == ".py" || x.GetExtension() == ".pyd")
1066   Вызывает Logger.LogInformation("Removed {0} Python script file(s) from NonUFSFilesToStage", PreviousCount - Context.NonUFSFilesToStage.Count)
1070 Объявляет — int PreviousCount = Context.NonUFSFilesToStage.Count;
1071 Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.ContainsName("__pycache__", 0))
1072 Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.GetExtension() == ".pyc")
1073 Вызывает Logger.LogInformation("Removed {0} Python cache file(s) from NonUFSFilesToStage", PreviousCount - Context.NonUFSFilesToStage.Count)
1078 Вызывает Context.UFSFilesToStage.AddRange(Context.NonUFSFilesToStage.Where(x => x.GetExtension() == ".tps"))
1079 Вызывает Context.NonUFSFilesToStage.RemoveAll(x => x.GetExtension() == ".tps")
```

<a id="sym-5229"></a>

## GetReleaseTargetName

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1082 · method

```
GetReleaseTargetName(UnrealTargetPlatform Platform, TargetType ReleaseType)
```

AST · строки 1082–1089

```
1085 Объявляет — string IniPlatformName = ConfigHierarchy.GetIniPlatformName(Platform);
1086 Объявляет — string ReleaseTargetName = IniPlatformName + (ReleaseType == TargetType.Game ? "" : ReleaseType.ToString());
1088 Возвращает ReleaseTargetName
```

<a id="sym-5230"></a>

## GetReleaseVersionPath

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1091 · method

```
GetReleaseVersionPath(string ReleaseVersionName, string ReleaseTargetName)
```

AST · строки 1091–1094

```
1093 Возвращает CommandUtils.CombinePaths(ProjectFile.Directory.FullName, "Releases", ReleaseVersionName, ReleaseTargetName)
```

<a id="sym-5231"></a>

## MakeParams

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1096 · method

```
MakeParams(string DLCName, string BasedOnReleaseVersion)
```

AST · строки 1096–1109

```
1098 Возвращает new ProjectParams( Command: this , RawProjectPath: ProjectFile , NoBootstrapExe: true , DLCName: DLCName , BasedOnReleaseVersion: BasedOnReleaseVersion , DedicatedServer: bIsCookedCooker , NoClient: bIsCookedCooker , OptionalContent: true )
```

<a id="sym-5232"></a>

## GetParams

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1111 · method

```
GetParams()
```

AST · строки 1111–1226

```
1114 Объявляет — string DLCName;
1115 Объявляет — string BasedOnReleaseVersion;
1116 Объявляет — TargetType ReleaseType;
1117 Вызывает SetupDLCMode(ProjectFile, out DLCName, out BasedOnReleaseVersion, out ReleaseType)
1118 Объявляет — bool bIsDLC = DLCName != null;
1120 Объявляет — ProjectParams Params = MakeParams(DLCName, BasedOnReleaseVersion);
1125 Объявляет — string TargetPlatformType = bIsCookedCooker ? "CookedCooker" : "CookedEditor";
1126 Объявляет — string TargetName = ConfigHelper.GetString(bIsCookedCooker ? "CookedCookerTargetName" : "CookedEditorTargetName");
1127 Объявляет — UnrealTargetPlatform Platform = bIsCookedCooker ? Params.ServerTargetPlatforms[0].Type : Params.ClientTargetPlatforms[0].Type;
1131 Если string.IsNullOrEmpty(TargetName)
1134   Записывает в TargetName значение ProjectFile.GetFileNameWithoutAnyExtensions() + TargetPlatformType
1137 Объявляет — string OverrideBasedOnReleaseVersion = ParseParamValue("BasedOnReleaseVersion", null);
1138 Если !string.IsNullOrEmpty(OverrideBasedOnReleaseVersion)
1140   Записывает в Params.BasedOnReleaseVersion значение OverrideBasedOnReleaseVersion
1144 Вызывает Params.ServerCookedTargets.Clear()
1145 Вызывает Params.ClientCookedTargets.Clear()
1146 Объявляет — List<TargetPlatformDescriptor> TargetPlatformList = new List<TargetPlatformDescriptor>() { new TargetPlatformDescriptor(Platform, TargetPlatformType) };
1147 Если bIsCookedCooker
1149   Вызывает Params.EditorTargets.Add(TargetName)
1150   Вызывает Params.ServerCookedTargets.Add(TargetName)
1151   Записывает в Params.ServerTargetPlatforms значение TargetPlatformList
1154 Иначе
1155   Вызывает Params.ClientCookedTargets.Add(TargetName)
1156   Записывает в Params.ClientTargetPlatforms значение TargetPlatformList
1161 Обновляет Params.AdditionalCookerOptions операцией += с " -ini:Engine:[Core.System]:CanStripEditorOnlyExportsAndImports=False"
1164 Обновляет Params.AdditionalCookerOptions операцией += с " -ini:Engine:[AssetRegistry]:bSerializePackageData=True"
1169 Обновляет Params.AdditionalCookerOptions операцией += с " -AllowUnsafeBlueprintCalls"
1174 Обновляет Params.AdditionalCookerOptions операцией += с " -DlcReevaluateUncookedAssets"
1176 Объявляет — string AssetRegistryCacheRootFolder = ParseParamValue("AssetRegistryCacheRootFolder", "");
1177 Если !string.IsNullOrEmpty(AssetRegistryCacheRootFolder)
1179   Обновляет Params.AdditionalCookerOptions операцией += с string.Format(" -AssetRegistryCacheRootFolder={0}", AssetRegistryCacheRootFolder)
1183 Если bIsDLC
1186   Объявляет — DirectoryReference BaseOutputDirectory = DirectoryReference.Combine(ProjectFile.Directory, "Saved", "CookedEditor");
1187   Объявляет — string TargetPlatformName = ConfigHierarchy.GetIniPlatformName(Platform) + TargetPlatformList[0].CookFlavor;
1189   Если string.IsNullOrEmpty(Params.CookOutputDir)
1191     Записывает в Params.CookOutputDir значение DirectoryReference.Combine(BaseOutputDirectory, "Cooked", TargetPlatformName).FullName
1193   Если string.IsNullOrEmpty(Params.StageDirectoryParam)
1195     Записывает в Params.StageDirectoryParam значение DirectoryReference.Combine(BaseOutputDirectory, "Staged").FullName
1199   Объявляет — string ReleaseTargetName = GetReleaseTargetName(Platform, ReleaseType);
1201   Обновляет Params.AdditionalCookerOptions операцией += с " -CookAgainstFixedBase"
1203   Объявляет — string DevelopmentAssetRegistryPlatformOverride = ParseParamValue("DevelopmentAssetRegistryPlatformOverride", ReleaseTargetName);
1204   Обновляет Params.AdditionalCookerOptions операцией += с $" -DevelopmentAssetRegistryPlatformOverride={DevelopmentAssetRegistryPlatformOverride}"
1205   Обновляет Params.AdditionalIoStoreOptions операцией += с $" -DevelopmentAssetRegistryPlatformOverride={DevelopmentAssetRegistryPlatformOverride}"
1208   Записывает в Params.BasedOnReleaseVersionPathOverride значение GetReleaseVersionPath(BasedOnReleaseVersion, ReleaseTargetName)
1210   Записывает в Params.DLCOverrideStagedSubDir значение ""
1211   Записывает в Params.DLCIncludeEngineContent значение true
1215 Записывает в Params.PreModifyDeploymentContextCallback значение (P, SC) => PreModifyDeploymentContext(P, SC)
1216 Записывает в Params.ModifyDeploymentContextCallback значение (P, SC) => ModifyDeploymentContext(P, SC)
1217 Записывает в Params.FinalizeDeploymentContextCallback значение (P, SC) => FinalizeDeploymentContext(P, SC)
1221 Записывает в Params.CookerSupportFilesSubdirectory значение "SDK"
1223 Вызывает ModifyParams(Params)
1225 Возвращает Params
```

<a id="sym-5233"></a>

## GetReleaseParams

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1228 · method

```
GetReleaseParams(ProjectParams MainParams, string[] Options)
```

AST · строки 1228–1266

```
1230 Объявляет — ProjectParams ReleaseParams = new ProjectParams( Command: this , RawProjectPath: MainParams.RawProjectPath , Client: MainParams.Client , CreateReleaseVersion: MainParams.BasedOnReleaseVersion // tell the Params that we want cooked data , Build: true , Cook: true , Stage: true // MainParams already builds the editor , SkipBuildEditor: true , NoBootstrapExe: true // if the param to build/cook is specified, then actually build/cook, otherwise assume the Release is already built/cooked , SkipBuildClient: !Options.Contains("build", StringComparer.InvariantCultureIgnoreCase) , SkipCook: !Options.Contains("cook", StringComparer.InvariantCultureIgnoreCase) , SkipStage: !Options.Contains("stage", StringComparer.InvariantCultureIgnoreCase) );
1250 Записывает в ReleaseParams.BasedOnReleaseVersionPathOverride значение MainParams.BasedOnReleaseVersionPathOverride
1253 Записывает в ReleaseParams.CreateReleaseVersionBasePath значение MainParams.BasedOnReleaseVersionBasePath
1256 Записывает в ReleaseParams.PreModifyDeploymentContextCallback значение new Action<ProjectParams, DeploymentContext>((ProjectParams P, DeploymentContext SC) => { ReleaseStageDirectory = SC.StageDirectory; })
1259 Записывает в ReleaseOptionalFileStageDirectory значение DirectoryReference.Combine(MainParams.RawProjectPath.Directory, "Saved", "CookedEditor", "OptionalData")
1260 Записывает в ReleaseParams.OptionalContent значение true
1261 Записывает в ReleaseParams.OptionalFileStagingDirectory значение ReleaseOptionalFileStageDirectory.FullName
1263 Вызывает ModifyReleaseParams(ReleaseParams)
1265 Возвращает ReleaseParams
```

<a id="sym-5234"></a>

## GatherTargetDependencies

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1269 · method

```
GatherTargetDependencies(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context, string ReceiptName)
```

AST · строки 1269–1272

```
1271 Вызывает GatherTargetDependencies(Params, SC, Context, ReceiptName, UnrealTargetConfiguration.Development)
```

<a id="sym-5235"></a>

## GatherTargetDependencies

Source/Programs/AutomationTool/CookedEditor/CookedEditor.Automation.cs, строка 1274 · method

```
GatherTargetDependencies(ProjectParams Params, DeploymentContext SC, ModifyStageContext Context, string ReceiptName, UnrealTargetConfiguration Configuration)
```

AST · строки 1274–1321

```
1276 Объявляет — UnrealArchitectures Architecture = Params.EditorArchitecture;
1277 Если Architecture == null
1279   Если PlatformExports.IsPlatformAvailable(SC.StageTargetPlatform.IniPlatformType)
1281     Записывает в Architecture значение UnrealArchitectureConfig.ForPlatform(SC.StageTargetPlatform.IniPlatformType).ActiveArchitectures(Params.RawProjectPath, null)
1285 Объявляет — FileReference ReceiptFilename = TargetReceipt.GetDefaultPath(Params.RawProjectPath.Directory, ReceiptName, SC.StageTargetPlatform.IniPlatformType, Configuration, Architecture);
1286 Если !FileReference.Exists(ReceiptFilename)
1288   Записывает в ReceiptFilename значение TargetReceipt.GetDefaultPath(Unreal.EngineDirectory, ReceiptName, SC.StageTargetPlatform.IniPlatformType, Configuration, Architecture)
1291 Объявляет — TargetReceipt Receipt;
1292 Если !TargetReceipt.TryRead(ReceiptFilename, out Receipt)
1294   Выбрасывает исключение — throw new AutomationException("Missing or invalid target receipt ({0})", ReceiptFilename);
1297 Перебор — foreach (BuildProduct BuildProduct in Receipt.BuildProducts)
1299   Вызывает Context.NonUFSFilesToStage.Add(BuildProduct.Path)
1302 Перебор — foreach (RuntimeDependency RuntimeDependency in Receipt.RuntimeDependencies)
1304   Если RuntimeDependency.Type == StagedFileType.UFS
1306     Вызывает Context.UFSFilesToStage.Add(RuntimeDependency.Path)
1309   Иначе
1310     Вызывает Context.NonUFSFilesToStage.Add(RuntimeDependency.Path)
1320 Вызывает Context.NonUFSFilesToStage.Add(ReceiptFilename)
```

<a id="sym-5236"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 9 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 9–12

```
11 Возвращает "WindowsCookedEditor"
```

<a id="sym-5237"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 13 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 13–16

```
15 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedEditor")
```

<a id="sym-5238"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 21 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 21–24

```
23 Возвращает "LinuxCookedEditor"
```

<a id="sym-5239"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 25 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 25–28

```
27 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedEditor")
```

<a id="sym-5240"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 34 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 34–37

```
36 Возвращает "MacCookedEditor"
```

<a id="sym-5241"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 38 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 38–41

```
40 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedEditor")
```

<a id="sym-5242"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 48 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 48–51

```
50 Возвращает "WindowsCookedCooker"
```

<a id="sym-5243"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 52 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 52–55

```
54 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedCooker")
```

<a id="sym-5244"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 60 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 60–63

```
62 Возвращает "LinuxCookedCooker"
```

<a id="sym-5245"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 64 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 64–67

```
66 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedCooker")
```

<a id="sym-5246"></a>

## GetCookPlatform

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 73 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 73–76

```
75 Возвращает "MacCookedCooker"
```

<a id="sym-5247"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/CookedEditor/PlatformWrappers.cs, строка 77 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 77–80

```
79 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "CookedCooker")
```

<a id="sym-5248"></a>

## CrowdinLocalizationProvider

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 115 · method

```
CrowdinLocalizationProvider(LocalizationProviderArgs InArgs)
```

Границы Ctags · строки 115–127

```
118 Записывает в Config значение new CrowdinConfig()
119 Записывает в Client значение new HttpClient()
120 Записывает в MissingFiles значение new HashSet<string>()
122 Записывает в BranchId значение null
124 Записывает в JsonOptions значение new JsonSerializerOptions()
125 Записывает в JsonOptions.PropertyNameCaseInsensitive значение true
126 Записывает в JsonOptions.DefaultIgnoreCondition значение JsonIgnoreCondition.WhenWritingNull
```

<a id="sym-5249"></a>

## InitializeProjectWithLocalizationProvider

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 129 · method

```
InitializeProjectWithLocalizationProvider(string ProjectName, ProjectImportExportInfo ProjectImportInfo)
```

AST · строки 129–171

```
131 Объявляет — List<string> ProjectLanguages = new List<string>();
133 Перебор — foreach (var Culture in ProjectImportInfo.CulturesToGenerate)
136   Если Culture == ProjectImportInfo.NativeCulture
138     Переходит к следующей итерации — continue;
141   Объявляет — var LanguageId = ConvertEpicCultureToCowdinLanguageCode(Culture);
142   Вызывает ProjectLanguages.Add(LanguageId)
145 Объявляет — string UpdateProjectUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}";
146 Объявляет — string UpdateTargetLanguagesResult = await CrowdInRequest<string>(HttpMethod.Patch, UpdateProjectUrl, new[] { new { op = "replace", path = "/targetLanguageIds", value = ProjectLanguages.ToArray() } });
149 Вызывает Console.WriteLine(UpdateTargetLanguagesResult)
151 Если !String.IsNullOrEmpty(LocalizationBranchName)
153   Объявляет — string ListBranchesUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/branches";
154   Объявляет — PagedData<BranchInfo> BranchList = await CrowdInRequest<PagedData<BranchInfo>>(HttpMethod.Get, ListBranchesUrl, new { name = SlugBranchName(LocalizationBranchName) });
157   Объявляет — DataEnvelope<BranchInfo> ExistingBranch = BranchList.Data.FirstOrDefault();
158   Если ExistingBranch == null
160     Объявляет — string AddBranchUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/branches";
161     Объявляет — BranchInfo AddBranchResult = await CrowdInRequest<BranchInfo>(HttpMethod.Post, AddBranchUrl, new { name = SlugBranchName(LocalizationBranchName), title = LocalizationBranchName });
164     Записывает в BranchId значение AddBranchResult.id
167   Иначе
168     Записывает в BranchId значение ExistingBranch.Data.id
```

<a id="sym-5250"></a>

## DownloadProjectFromLocalizationProvider

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 173 · method

```
DownloadProjectFromLocalizationProvider(string ProjectName, ProjectImportExportInfo ProjectImportInfo)
```

AST · строки 173–190

```
176 Перебор — foreach (var Culture in ProjectImportInfo.CulturesToGenerate)
179   Если Culture == ProjectImportInfo.NativeCulture
181     Переходит к следующей итерации — continue;
184   Операция — await DownloadLatestPOFile(Culture, null, ProjectImportInfo)
185   Перебор — foreach (var Platform in ProjectImportInfo.SplitPlatformNames)
187     Операция — await DownloadLatestPOFile(Culture, Platform, ProjectImportInfo)
```

<a id="sym-5251"></a>

## DownloadLatestPOFile

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 192 · method

```
DownloadLatestPOFile(string Culture, string Platform, ProjectImportExportInfo ProjectImportInfo)
```

AST · строки 192–291

```
194 Объявляет — var DestinationDirectory = String.IsNullOrEmpty(Platform) ? new DirectoryInfo(CommandUtils.CombinePaths(RootWorkingDirectory, ProjectImportInfo.DestinationPath)) : new DirectoryInfo(CommandUtils.CombinePaths(RootWorkingDirectory, ProjectImportInfo.DestinationPath, ProjectImportExportInfo.PlatformLocalizationFolderName, Platform));
197 Объявляет — var CultureDirectory = (ProjectImportInfo.bUseCultureDirectory) ? new DirectoryInfo(Path.Combine(DestinationDirectory.FullName, Culture)) : DestinationDirectory;
199 Объявляет — var ExportFile = new FileInfo(Path.Combine(CultureDirectory.FullName, ProjectImportInfo.PortableObjectName));
200 Объявляет — var CrowdinFilename = GetCrowdinFilename(ProjectImportInfo.PortableObjectName, Platform);
202 Вызывает Console.WriteLine("Exporting: '{0}' as '{1}' ({2})", CrowdinFilename, ExportFile.FullName, Culture)
204 Защищённый блок — try
206   Объявляет — var LanguageId = ConvertEpicCultureToCowdinLanguageCode(Culture);
208   Объявляет — string Url = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/files";
209   Объявляет — PagedData<FileInfoData> FileList = await CrowdInRequest<PagedData<FileInfoData>>(HttpMethod.Get, Url, new { filter = CrowdinFilename, BranchId = BranchId });
212   Объявляет — int? fileId = GetFileId(FileList, CrowdinFilename);
214   Объявляет — DataEnvelope<CrowdInUrlData> DownloadUrl = null;
216   Объявляет — string RemoteUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/translations/builds/files/{fileId}";
218   Если fileId.HasValue
220     Записывает в DownloadUrl значение await CrowdInRequest<DataEnvelope<CrowdInUrlData>>(HttpMethod.Post, RemoteUrl, new { targetLanguageId = LanguageId })
224   Иначе
227     Вызывает MissingFiles.Add(CrowdinFilename)
228     Выбрасывает исключение — throw new Exception(String.Format("HTTP Request to '{0}' failed. 404 (Not Found)", RemoteUrl));
231   Если !CultureDirectory.Exists
233     Вызывает CultureDirectory.Create()
238   Объявляет — var ExportFileWasReadOnly = false;
239   Если ExportFile.Exists
242     Записывает в ExportFileWasReadOnly значение ExportFile.IsReadOnly
243     Записывает в ExportFile.IsReadOnly значение false
246   Область использования — using (var client = new WebClient())
248     Вызывает client.DownloadFile(DownloadUrl.Data.Url, ExportFile.FullName)
251   Вызывает Console.WriteLine("[SUCCESS] Exporting: '{0}' as '{1}' ({2})", CrowdinFilename, ExportFile.FullName, Culture)
253   Если ExportFileWasReadOnly
255     Записывает в ExportFile.IsReadOnly значение true
261   Объявляет — var ExportFileCopy = new FileInfo(Path.Combine(ExportFile.DirectoryName, String.Format("{0}_FromCrowdin{1}", Path.GetFileNameWithoutExtension(ExportFile.Name), ExportFile.Extension)));
263   Объявляет — var ExportFileCopyWasReadOnly = false;
264   Если ExportFileCopy.Exists
267     Записывает в ExportFileCopyWasReadOnly значение ExportFileCopy.IsReadOnly
268     Записывает в ExportFileCopy.IsReadOnly значение false
271   Вызывает ExportFile.CopyTo(ExportFileCopy.FullName, true)
273   Если ExportFileCopyWasReadOnly
275     Записывает в ExportFileCopy.IsReadOnly значение true
279   Если CommandUtils.P4Enabled
281     Вызывает UnrealBuild.AddBuildProductsToChangelist(PendingChangeList, new List<string>() { ExportFileCopy.FullName })
285   Обработчик исключения — catch (Exception Ex)
287     Вызывает Console.WriteLine("[FAILED] Exporting: '{0}' ({1}) - {2}", ExportFile.FullName, Culture, Ex)
290 Операция — await Task.CompletedTask
```

<a id="sym-5252"></a>

## GetFileId

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 293 · method

```
GetFileId(PagedData<FileInfoData> FileList, string File)
```

AST · строки 293–306

```
295 Объявляет — DataEnvelope<FileInfoData> Entry = FileList.Data.FirstOrDefault(Envelope => { return Envelope.Data.name == File && Envelope.Data.branchId == BranchId; });
300 Если Entry != null
302   Возвращает Entry.Data.Id
305 Возвращает null
```

<a id="sym-5253"></a>

## UploadProjectToLocalizationProvider

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 308 · method

```
UploadProjectToLocalizationProvider(string ProjectName, ProjectImportExportInfo ProjectExportInfo)
```

AST · строки 308–333

```
311 Операция — await UploadLatestPOFile(ProjectExportInfo.NativeCulture, null, ProjectExportInfo)
312 Перебор — foreach (var Platform in ProjectExportInfo.SplitPlatformNames)
314   Операция — await UploadLatestPOFile(ProjectExportInfo.NativeCulture, Platform, ProjectExportInfo)
317 Если bUploadAllCultures
320   Перебор — foreach (var Culture in ProjectExportInfo.CulturesToGenerate)
323     Если Culture != ProjectExportInfo.NativeCulture
325       Операция — await UploadLatestPOFile(Culture, null, ProjectExportInfo)
326       Перебор — foreach (var Platform in ProjectExportInfo.SplitPlatformNames)
328         Операция — await UploadLatestPOFile(Culture, Platform, ProjectExportInfo)
```

<a id="sym-5254"></a>

## UploadLatestPOFile

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 335 · method

```
UploadLatestPOFile(string Culture, string Platform, ProjectImportExportInfo ProjectExportInfo)
```

AST · строки 335–403

```
337 Объявляет — var SourceDirectory = String.IsNullOrEmpty(Platform) ? new DirectoryInfo(CommandUtils.CombinePaths(RootWorkingDirectory, ProjectExportInfo.DestinationPath)) : new DirectoryInfo(CommandUtils.CombinePaths(RootWorkingDirectory, ProjectExportInfo.DestinationPath, ProjectImportExportInfo.PlatformLocalizationFolderName, Platform));
340 Объявляет — var CultureDirectory = (ProjectExportInfo.bUseCultureDirectory) ? new DirectoryInfo(Path.Combine(SourceDirectory.FullName, Culture)) : SourceDirectory;
342 Объявляет — var FileToUpload = new FileInfo(Path.Combine(CultureDirectory.FullName, ProjectExportInfo.PortableObjectName));
343 Объявляет — var CrowdinFilename = GetCrowdinFilename(ProjectExportInfo.PortableObjectName, Platform);
345 Объявляет — bool bIsNative = Culture == ProjectExportInfo.NativeCulture;
347 Вызывает Console.WriteLine("Uploading: '{0}' as '{1}' ({2})", FileToUpload.FullName, CrowdinFilename, Culture)
349 Защищённый блок — try
351   Объявляет — string Url = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/files";
352   Объявляет — PagedData<FileInfoData> FileList = await CrowdInRequest<PagedData<FileInfoData>>(HttpMethod.Get, Url, new { branchId = BranchId, filter = CrowdinFilename });
355   Если bIsNative
357     Объявляет — string StorageUrl = $"https://api.crowdin.com/api/v2/storages";
358     Объявляет — StorageResponse StorageResponse = await CrowdInStorage(StorageUrl, CrowdinFilename, FileToUpload.FullName);
360     Объявляет — int? fileId = GetFileId(FileList, CrowdinFilename);
362     Если fileId.HasValue
364       Объявляет — string ReplaceFileUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/files/{fileId.Value}";
365       Объявляет — string AddFileResponse = await CrowdInRequest<string>(HttpMethod.Put, ReplaceFileUrl, new { storageId = StorageResponse.Id });
369     Иначе
370       Объявляет — string AddFileUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/files";
371       Объявляет — string AddFileResponse = await CrowdInRequest<string>(HttpMethod.Post, AddFileUrl, new { storageId = StorageResponse.Id, name = CrowdinFilename, branchId = BranchId });
375     Вызывает Console.WriteLine("[SUCCESS] Uploading: '{0}' ({1})", FileToUpload.FullName, Culture)
378   Иначе
379     Объявляет — var LanguageId = ConvertEpicCultureToCowdinLanguageCode(Culture);
381     Объявляет — int? fileId = GetFileId(FileList, CrowdinFilename);
382     Если fileId.HasValue
384       Объявляет — string StorageUrl = $"https://api.crowdin.com/api/v2/storages";
385       Объявляет — StorageResponse StorageResponse = await CrowdInStorage(StorageUrl, CrowdinFilename, FileToUpload.FullName);
387       Объявляет — string UploadTranslationUrl = $"https://api.crowdin.com/api/v2/projects/{Config.ProjectId}/translations/{LanguageId}";
388       Объявляет — DataEnvelope<TranslationUploadResponse> UploadResponse = await CrowdInRequest<DataEnvelope<TranslationUploadResponse>>(HttpMethod.Post, UploadTranslationUrl, new { storageId = StorageResponse.Id, fileId = fileId.Value });
391       Вызывает Console.WriteLine("[SUCCESS] Uploading: '{0}' ({1})", FileToUpload.FullName, Culture)
394     Иначе
395       Вызывает Console.WriteLine("Unable to upload: '{0}' ({1})", FileToUpload.FullName, Culture)
399   Обработчик исключения — catch (Exception Ex)
401     Вызывает Console.WriteLine("[FAILED] Uploading: '{0}' ({1}) - {2}", FileToUpload.FullName, Culture, Ex)
```

<a id="sym-5255"></a>

## GetCrowdinFilename

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 405 · method

```
GetCrowdinFilename(string BaseFilename, string Platform)
```

AST · строки 405–421

```
407 Объявляет — var CrowdinFilename = BaseFilename;
408 Если !String.IsNullOrEmpty(Platform)
411   Объявляет — var CrowdinFilenameWithSuffix = Path.GetFileNameWithoutExtension(CrowdinFilename) + "_" + Platform + Path.GetExtension(CrowdinFilename);
412   Записывает в CrowdinFilename значение CrowdinFilenameWithSuffix
414 Если !String.IsNullOrEmpty(RemoteFilenamePrefix)
417   Записывает в CrowdinFilename значение RemoteFilenamePrefix + "_" + CrowdinFilename
420 Возвращает CrowdinFilename
```

<a id="sym-5256"></a>

## CrowdInStorage

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 461 · method

```
CrowdInStorage(string Url, string CrowdinFilename, string LocalFilePath)
```

AST · строки 461–488

```
463 Область использования — using (var Request = new HttpRequestMessage(HttpMethod.Post, Url))
465   Вызывает Request.Headers.Add("Authorization", "Bearer " + Config.AccessToken)
466   Вызывает Request.Headers.Add("Crowdin-API-FileName", CrowdinFilename)
468   Записывает в Request.Content значение new StreamContent(new FileStream(LocalFilePath, FileMode.Open))
469   Записывает в Request.Content.Headers.ContentType значение new MediaTypeHeaderValue("application/octet-stream")
472   Объявляет — var Response = Client.SendAsync(Request).Result;
473   Если !Response.IsSuccessStatusCode
475     Объявляет — var errorJsonString = await Response.Content.ReadAsStringAsync();
476     Объявляет — var ErrorResult = JsonSerializer.Deserialize<RequestErrors>(errorJsonString, JsonOptions);
478     Вызывает Console.WriteLine(ErrorResult.ToString())
480     Выбрасывает исключение — throw new Exception(errorJsonString);
483   Объявляет — var jsonString = await Response.Content.ReadAsStringAsync();
484   Объявляет — var Result = JsonSerializer.Deserialize<DataEnvelope<StorageResponse>>(jsonString, JsonOptions);
486   Возвращает Result.Data
```

<a id="sym-5257"></a>

## ConvertEpicCultureToCowdinLanguageCode

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 490 · method

```
ConvertEpicCultureToCowdinLanguageCode(string Culture)
```

AST · строки 490–499

```
493 Объявляет — string MappedCulture = null;
494 Если CultureMappings.TryGetValue(Culture, out MappedCulture)
496   Записывает в Culture значение MappedCulture
498 Возвращает Culture
```

<a id="sym-5258"></a>

## SlugBranchName

Source/Programs/AutomationTool/CrowdinLocalization/CrowdinLocalizationProvider.cs, строка 501 · method

```
SlugBranchName(string BranchName)
```

AST · строки 501–510

```
503 Объявляет — var charsToRemove = new string[] { "\\", "/", ":", "*", "?", "\"", "<", ">", "|" };
504 Перебор — foreach (var c in charsToRemove)
506   Записывает в BranchName значение BranchName.Replace(c, string.Empty)
509 Возвращает BranchName
```

<a id="sym-5259"></a>

## BootTest

Source/Programs/AutomationTool/Gauntlet/Editor/EditorTest.BootTest.cs, строка 14 · method

```
BootTest(Gauntlet.UnrealTestContext InContext)
```

Границы Ctags · строки 14–17

```
16 Пустое тело функции.
```

<a id="sym-5260"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Editor/EditorTest.BootTest.cs, строка 19 · method

```
GetConfiguration()
```

AST · строки 19–26

```
21 Объявляет — UnrealGame.UnrealTestConfig Config = base.GetConfiguration();
23 Вызывает Config.RequireRole(UnrealTargetRole.Editor)
25 Возвращает Config
```

<a id="sym-5261"></a>

## ParametersWereApplied

Source/Programs/AutomationTool/Gauntlet/Editor/RunEditorTests.cs, строка 37 · method

```
ParametersWereApplied(string[] Params)
```

AST · строки 37–43

```
39 Если string.IsNullOrEmpty(TestName)
41   Выбрасывает исключение — throw new Exception("No testname was specified. Use -testname=<EngineTest>");
```

<a id="sym-5262"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Editor/RunEditorTests.cs, строка 51 · method

```
ApplyToConfig(UnrealAppConfig AppConfig, UnrealSessionRole ConfigRole, IEnumerable<UnrealSessionRole> OtherRoles)
```

AST · строки 51–64

```
53 Вызывает base.ApplyToConfig(AppConfig, ConfigRole, OtherRoles)
55 Если AppConfig.ProcessType.IsEditor()
57   Обновляет AppConfig.CommandLine операцией += с string.Format(" -ExecCmds=\"Automation RunTests Project.Functional Tests.{0}\"", TestName)
59   Если Report
61     Обновляет AppConfig.CommandLine операцией += с "-DeveloperReportOutputPath=\"\\rdu-automation-01\\reports\\\" -DeveloperReportUrl=\"http://automation.epicgames.net/reports/\""
```

<a id="sym-5263"></a>

## EditorTestNode

Source/Programs/AutomationTool/Gauntlet/Editor/RunEditorTests.cs, строка 72 · method

```
EditorTestNode(UnrealTestContext InContext)
```

Границы Ctags · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-5264"></a>

## GetConfiguration

Source/Programs/AutomationTool/Gauntlet/Editor/RunEditorTests.cs, строка 80 · method

```
GetConfiguration()
```

AST · строки 80–88

```
82 Объявляет — var Config = base.GetConfiguration();
85 Объявляет — var EditorRole = Config.RequireRole(UnrealTargetRole.Editor);
87 Возвращает Config
```

<a id="sym-5265"></a>

## Execute

Source/Programs/AutomationTool/Gauntlet/Editor/RunEditorTests.cs, строка 93 · method

```
Execute()
```

AST · строки 93–114

```
97 Объявляет — List<string> ExpandedParams = new List<string>(this.Params);
98 Вызывает ExpandedParams.Add("test=EditorTestNode")
101 Записывает в Globals.Params значение new Gauntlet.Params(ExpandedParams.ToArray())
104 Объявляет — UnrealTestOptions ContextOptions = new UnrealTestOptions();
105 Вызывает AutoParam.ApplyParamsAndDefaults(ContextOptions, Globals.Params.AllArguments)
108 Записывает в ContextOptions.Project значение "EngineTest"
109 Записывает в ContextOptions.Namespaces значение "EditorTest"
110 Записывает в ContextOptions.Build значение "Editor"
111 Записывает в ContextOptions.UsesSharedBuildType значение true
113 Возвращает RunTests(ContextOptions)
```

<a id="sym-5266"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.Account.cs, строка 18 · method

```
ApplyToConfig(UnrealAppConfig AppConfig)
```

Явное объявление · строки 18–18

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5267"></a>

## EpicAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.Account.cs, строка 38 · method

```
EpicAccount(string InUsername, string InPassword)
```

Границы Ctags · строки 38–42

```
40 Записывает в Username значение InUsername
41 Записывает в Password значение InPassword
```

<a id="sym-5268"></a>

## EpicAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.Account.cs, строка 44 · method

```
EpicAccount(string InUserName, string InPassword, string InAccountId)
```

Границы Ctags · строки 44–47

```
46 Записывает в EpicAccountId значение InAccountId
```

<a id="sym-5269"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.Account.cs, строка 49 · method

```
ApplyToConfig(UnrealAppConfig AppConfig)
```

AST · строки 49–53

```
52 Обновляет AppConfig.CommandLine операцией += с string.Format(" -AUTH_TYPE=Epic -AUTH_LOGIN={0} -AUTH_PASSWORD={1}", Username, Password)
```

<a id="sym-5270"></a>

## Initialize

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 19 · method

```
Initialize()
```

AST · строки 19–22

```
21 Вызывает Initialize <ManagedAccountPool> ()
```

<a id="sym-5271"></a>

## ~AccountPool

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 24 · method

```
~AccountPool()
```

Границы Ctags · строки 24–30

```
26 Если _Instance != null
28   Вызывает _Instance.Dispose()
```

<a id="sym-5272"></a>

## Initialize

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 32 · method

```
Initialize()
```

AST · строки 32–43

```
34 Объявляет — object PossiblePool = Activator.CreateInstance(typeof(T));
35 Если PossiblePool is IManagedAccountPool
37   Если _Instance != null
39     Вызывает _Instance.Dispose()
41   Записывает в _Instance значение (IManagedAccountPool)PossiblePool
```

<a id="sym-5273"></a>

## Shutdown

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 57 · method

```
Shutdown()
```

AST · строки 57–64

```
59 Если _Instance != null
61   Вызывает _Instance.Dispose()
62   Записывает в _Instance значение null
```

<a id="sym-5274"></a>

## RegisterAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 70 · method

```
RegisterAccount(Account InAccount)
```

Явное объявление · строки 70–70

```
70 Объявляет член интерфейса IManagedAccountPool. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5275"></a>

## ReleaseAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 72 · method

```
ReleaseAccount(Account InAccount)
```

Явное объявление · строки 72–72

```
72 Объявляет член интерфейса IManagedAccountPool. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5276"></a>

## ReserveAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 74 · method

```
ReserveAccount()
```

Явное объявление · строки 74–74

```
74 Объявляет член интерфейса IManagedAccountPool. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5277"></a>

## ~ManagedAccountPool

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 105 · method

```
~ManagedAccountPool()
```

Границы Ctags · строки 105–108

```
107 Вызывает Dispose(false)
```

<a id="sym-5278"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 112 · method

```
Dispose()
```

AST · строки 112–116

```
114 Вызывает Dispose(true)
115 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-5279"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 123 · method

```
Dispose(bool disposing)
```

AST · строки 123–138

```
125 Под блокировкой — lock (LockObject)
127   Если disposing
129     Объявляет — IEnumerable<Account> StillReserved = ReservedAccounts.Keys.Where(K => ReservedAccounts[K] == true);
131     Вызывает StillReserved.ToList().ForEach(A => Log.Warning("Account {0} was still reserved on dispose!", A))
133     Вызывает ReservedAccounts.Clear()
134     Вызывает RandomlyOrderedList.Clear()
135     Вызывает ReservedAccounts.Clear()
```

<a id="sym-5280"></a>

## RegisterAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 140 · method

```
RegisterAccount(Account InAccount)
```

AST · строки 140–143

```
142 Вызывает AllAccounts.Add(InAccount)
```

<a id="sym-5281"></a>

## ClearReservatios

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 145 · method

```
ClearReservatios()
```

AST · строки 145–152

```
147 Под блокировкой — lock (LockObject)
149   Вызывает RandomlyOrderedList.Clear()
150   Вызывает ReservedAccounts.Clear()
```

<a id="sym-5282"></a>

## ReleaseAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 154 · method

```
ReleaseAccount(Account InAccount)
```

AST · строки 154–160

```
156 Под блокировкой — lock (LockObject)
158   Записывает в ReservedAccounts[InAccount] значение false
```

<a id="sym-5283"></a>

## ReserveAccount

Source/Programs/AutomationTool/Gauntlet/Framework/Account/Gauntlet.AccountPool.cs, строка 162 · method

```
ReserveAccount()
```

AST · строки 162–196

```
164 Под блокировкой — lock (LockObject)
167   Если RandomlyOrderedList.Count + ReservedAccounts.Keys.Count != AllAccounts.Count
170     Объявляет — List<Account> SelectionList = AllAccounts.Where(A => ReservedAccounts.ContainsKey(A) == false).ToList();
172     Объявляет — Random Rand = new Random();
174     Цикл с условием — while (SelectionList.Count > 0)
176       Объявляет — int Index = Rand.Next(SelectionList.Count);
178       Вызывает RandomlyOrderedList.Add(SelectionList[Index])
180       Вызывает SelectionList.RemoveAt(Index)
184   Если RandomlyOrderedList.Count == 0
186     Выбрасывает исключение — throw new Exception("Unable to find free account!");
189   Объявляет — Account SelectedAccount = RandomlyOrderedList.First();
190   Вызывает RandomlyOrderedList.RemoveAt(0)
192   Записывает в ReservedAccounts[SelectedAccount] значение true
194   Возвращает SelectedAccount
```

<a id="sym-5284"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstall.cs, строка 23 · method

```
Run()
```

Комментарий исходника

```
<summary>
Create a running instance of the app
</summary>
<returns></returns>
```

<a id="sym-5285"></a>

## AppendCommandline

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstall.cs, строка 42 · method

```
AppendCommandline(string AdditionalCommandLine)
```

Комментарий исходника

```
<summary>
Appends the given string to the installed application's command line
</summary>
<param name="AdditionalCommandLine"></param>
```

<a id="sym-5286"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 28 · method

```
GetLogReader()
```

Комментарий исходника

```
<summary>
Return a new log reader with an internal cursor
</summary>
```

<a id="sym-5287"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 35 · method

```
GetLogBufferReader()
```

Комментарий исходника

```
<summary>
Return a new log buffer reader with an internal cursor. Might not give access to the full log content (usually the last 1024 lines).
Use GetLogReader() if you need the log from the beginning.
</summary>
<returns></returns>
```

<a id="sym-5288"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 42 · method

```
WriteOutputToFile(string FilePath)
```

Комментарий исходника

```
<summary>
Write output to file. Return true if there was output data to write.
</summary>
<param name="FilePath"></param>
<returns></returns>
```

<a id="sym-5289"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 72 · method

```
Kill(bool GenerateDumpOnKill = false)
```

Комментарий исходника

```
<summary>
Kills the process if its running (no need to call WaitForExit)
</summary>
```

<a id="sym-5290"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 78 · method

```
WaitForExit()
```

Комментарий исходника

```
<summary>
Waits for the process to exit normally
</summary>
<returns></returns>
```

<a id="sym-5291"></a>

## Suspend

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 90 · method

```
Suspend()
```

Комментарий исходника

```
<summary>
Attempt to suspend the running application. Correlates to FCoreDelegates::ApplicationWillEnterBackgroundDelegate
</summary>
```

<a id="sym-5292"></a>

## Resume

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 95 · method

```
Resume()
```

Комментарий исходника

```
<summary>
Attempts to resume a suspended application. Correlates to FCoreDelegates::ApplicationHasEnteredForegroundDelegate
</summary>
```

<a id="sym-5293"></a>

## Constrain

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 106 · method

```
Constrain()
```

Комментарий исходника

```
<summary>
Attempts to contrain the running application. Correlates to FCoreDelegates::ApplicationWillDeactivateDelegate
</summary>
```

<a id="sym-5294"></a>

## Unconstrain

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.AppInstance.cs, строка 111 · method

```
Unconstrain()
```

Комментарий исходника

```
<summary>
Attempts to unconstained a constrained application. Correlates to FCoreDelegates::ApplicationHasReactivatedDelegate
</summary>
```

<a id="sym-5295"></a>

## BaseTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 61 · method

```
BaseTest()
```

Границы Ctags · строки 61–64

```
63 Вызывает SetTestStatus(TestStatus.NotStarted)
```

<a id="sym-5296"></a>

## GetTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 70 · method

```
GetTestResult()
```

Явное объявление · строки 70–70

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5297"></a>

## SetTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 76 · method

```
SetTestResult(TestResult InTestResult)
```

Явное объявление · строки 76–76

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5298"></a>

## AddTestEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 81 · method

```
AddTestEvent(UnrealTestEvent InEvent)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-5299"></a>

## GetTestSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 89 · method

```
GetTestSummary()
```

AST · строки 89–92

```
91 Возвращает string.Format("{0}: {1}", Name, GetTestResult())
```

<a id="sym-5300"></a>

## GetWarnings

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 98 · method

```
GetWarnings()
```

AST · строки 98–101

```
100 Возвращает System.Array.Empty<string>()
```

<a id="sym-5301"></a>

## GetErrors

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 107 · method

```
GetErrors()
```

AST · строки 107–110

```
109 Возвращает System.Array.Empty<string>()
```

<a id="sym-5302"></a>

## GetRunLocalCommand

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 112 · method

```
GetRunLocalCommand(string LaunchingBuildCommand)
```

AST · строки 112–117

```
114 Объявляет — string CommandToRunLocally = string.Format("RunUAT {0} -Test={1} ", LaunchingBuildCommand, GetType());
116 Возвращает CommandToRunLocally
```

<a id="sym-5303"></a>

## SetTestStatus

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 123 · method

```
SetTestStatus(TestStatus InStatus)
```

AST · строки 123–126

```
125 Записывает в InnerStatus значение InStatus
```

<a id="sym-5304"></a>

## MarkTestStarted

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 132 · method

```
MarkTestStarted()
```

AST · строки 132–136

```
134 Вызывает SetTestStatus(TestStatus.InProgress)
135 Вызывает SetTestResult(TestResult.Invalid)
```

<a id="sym-5305"></a>

## MarkTestComplete

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 142 · method

```
MarkTestComplete()
```

AST · строки 142–145

```
144 Вызывает SetTestStatus(TestStatus.Complete)
```

<a id="sym-5306"></a>

## GetTestStatus

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 151 · method

```
GetTestStatus()
```

AST · строки 151–154

```
153 Возвращает InnerStatus
```

<a id="sym-5307"></a>

## IsReadyToStart

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 156 · method

```
IsReadyToStart()
```

AST · строки 156–159

```
158 Возвращает true
```

<a id="sym-5308"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 165 · method

```
StartTest(int Pass, int NumPasses)
```

Явное объявление · строки 165–165

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5309"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 171 · method

```
CleanupTest()
```

Явное объявление · строки 171–171

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5310"></a>

## RestartTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 178 · method

```
RestartTest()
```

AST · строки 178–182

```
180 Вызывает CleanupTest()
181 Возвращает StartTest(0, 1)
```

<a id="sym-5311"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 189 · method

```
TickTest()
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-5312"></a>

## SetCancellationReason

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 198 · method

```
SetCancellationReason(string InReason)
```

AST · строки 198–201

```
200 Записывает в CancellationReason значение InReason
```

<a id="sym-5313"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 208 · method

```
StopTest(StopReason InReason)
```

AST · строки 208–211

```
210 Записывает в WasCancelled значение InReason != StopReason.Completed
```

<a id="sym-5314"></a>

## SetContext

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 218 · method

```
SetContext(ITestContext InContext)
```

AST · строки 218–220

```
219 Пустое тело функции.
```

<a id="sym-5315"></a>

## DisplayCommandlineHelp

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BaseTestNode.cs, строка 225 · method

```
DisplayCommandlineHelp()
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-5316"></a>

## CanSupportRole

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BuildSource.cs, строка 67 · method

```
CanSupportRole(UnrealTargetRole Role)
```

Комментарий исходника

```
<summary>
Check if this buld is able to support the provided role
</summary>
<param name="Role"></param>
<returns></returns>
```

<a id="sym-5317"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BuildSource.cs, строка 78 · method

```
CanSupportPlatform(UnrealTargetPlatform Platform)
```

Явное объявление · строки 78–78

```
78 Объявляет член интерфейса IBuildSource. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5318"></a>

## GetBuildsAtPath

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BuildSource.cs, строка 86 · method

```
GetBuildsAtPath(string InProjectName, string InPath, int MaxRecursion = 3)
```

Явное объявление · строки 86–86

```
86 Объявляет член интерфейса IFolderBuildSource. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5319"></a>

## CanSupportProject

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BuildValidator.cs, строка 16 · method

```
CanSupportProject(string InProjectName)
```

Явное объявление · строки 16–16

```
16 Объявляет член интерфейса IBuildValidator. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5320"></a>

## GetLatestGoodBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.BuildValidator.cs, строка 17 · method

```
GetLatestGoodBuild()
```

Явное объявление · строки 17–17

```
17 Объявляет член интерфейса IBuildValidator. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5321"></a>

## ApplyToConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.ConfigOption.cs, строка 16 · method

```
ApplyToConfig(ConfigType AppConfig)
```

Явное объявление · строки 16–16

```
16 Объявляет член интерфейса IConfigOption. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5322"></a>

## GetProperty

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 21 · method

```
GetProperty(string Name)
```

Явное объявление · строки 21–21

```
21 Объявляет член интерфейса ITelemetryContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5323"></a>

## SubmitDataItems

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 35 · method

```
SubmitDataItems(IEnumerable<Data> DataItems, ITelemetryContext Context)
```

Комментарий исходника

```
<summary>
Submit collection of object to target Database, use TestContext to complete data modeling.
</summary>
<param name="DataItems"></param>
<param name="Context"></param>
<returns></returns>
```

<a id="sym-5324"></a>

## ExecuteQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 41 · method

```
ExecuteQuery(string Query)
```

Комментарий исходника

```
<summary>
Execute a Query through the database driver
</summary>
<param name="Query"></param>
<returns></returns>
```

<a id="sym-5325"></a>

## FetchData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 47 · method

```
FetchData(ITelemetryContext Conditions)
```

Комментарий исходника

```
<summary>
Fetch collection of object from target Database, uses Conditions to narrow down pool of data.
</summary>
<param name="Conditions"></param>
<returns></returns>
```

<a id="sym-5326"></a>

## LoadConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 55 · method

```
LoadConfig(string ConfigFilePath)
```

Явное объявление · строки 55–55

```
55 Объявляет член интерфейса IDatabaseConfig. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5327"></a>

## GetDriver

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 56 · method

```
GetDriver()
```

Явное объявление · строки 56–56

```
56 Объявляет член интерфейса IDatabaseConfig. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5328"></a>

## GetTableName

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 67 · method

```
GetTableName()
```

Комментарий исходника

```
<summary>
Get Target Table name based on data type
</summary>
```

<a id="sym-5329"></a>

## GetTableColumns

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 72 · method

```
GetTableColumns()
```

Комментарий исходника

```
<summary>
Get Target Table columns based on data type
</summary>
```

<a id="sym-5330"></a>

## FormatDataForTable

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 80 · method

```
FormatDataForTable(Data InData, ITelemetryContext InContext)
```

Комментарий исходника

```
<summary>
Format the data for target table based on data type
</summary>
<param name="InData">Data to format</param>
<param name="InContext">ITelemetryContext of the telemetry data</param>
<returns></returns>
```

<a id="sym-5331"></a>

## MySQLDriver

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 87 · method

```
MySQLDriver(MySQLConfig<Data> InConfig)
```

Границы Ctags · строки 87–98

```
89 Записывает в Config значение InConfig
90 Если string.IsNullOrEmpty(Config.ConfigString)
92   Выбрасывает исключение — throw new AutomationException(string.Format("Database Driver '{0}' not configured.", this.GetType().FullName));
94 Если string.IsNullOrEmpty(Config.DatabaseName)
96   Выбрасывает исключение — throw new AutomationException(string.Format("Database Driver '{0}' not configured properly, missing Database name.", this.GetType().FullName));
```

<a id="sym-5332"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 100 · method

```
ToString()
```

AST · строки 100–103

```
102 Возвращает string.Format("{0} with config '{1}'", Config.GetConfigValue("Server"), Config.GetType().FullName)
```

<a id="sym-5333"></a>

## ExecuteQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 105 · method

```
ExecuteQuery(string SqlQuery)
```

AST · строки 105–108

```
107 Возвращает MySqlHelper.ExecuteDataset(Config.ConfigString, SqlQuery)
```

<a id="sym-5334"></a>

## Insert

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 110 · method

```
Insert(string Table, IEnumerable<string> Columns, IEnumerable<IEnumerable<string>> Rows)
```

AST · строки 110–125

```
112 Перебор — foreach (var Chunk in ChunkIt(Rows))
114   Объявляет — string SqlQuery = string.Format( "INSERT INTO `{0}`.{1} ({2}) VALUES {3};SELECT LAST_INSERT_ID()", Config.DatabaseName, Table, string.Join(", ", Columns), string.Join(", ", Chunk.Select(R => string.Format("({0})", string.Join(", ", R.Select(V => string.Format("'{0}'", V)))))) );
119   Если MySqlHelper.ExecuteScalar(Config.ConfigString, SqlQuery) == null
121     Возвращает false
124 Возвращает true
```

<a id="sym-5335"></a>

## ChunkIt

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 127 · method

```
ChunkIt(IEnumerable<T> ToChunk, int ChunkSize = 1000)
```

AST · строки 127–130

```
129 Возвращает ToChunk.Select((v, i) => new { Value = v, Index = i }).GroupBy(x => x.Index / ChunkSize).Select(g => g.Select(x => x.Value))
```

<a id="sym-5336"></a>

## SubmitDataItems

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 132 · method

```
SubmitDataItems(IEnumerable<Data> DataRows, ITelemetryContext Context)
```

AST · строки 132–162

```
134 Если Config is IMySQLConfig<Data> DataConfig
136   Если !PreSubmitQuery(DataRows, Context)
138     Вызывает Log.Error("Fail MySQL '{0}' pre-submit query.", Config.GetType().FullName)
139     Возвращает false
142   Объявляет — bool Success = Insert( DataConfig.GetTableName(), DataConfig.GetTableColumns(), DataRows.Select(D => DataConfig.FormatDataForTable(D, Context)) );
148   Если Success && !PostSubmitQuery(DataRows, Context)
150     Вызывает Log.Error("Fail MySQL '{0}' post-submit query.", Config.GetType().FullName)
151     Возвращает false
154   Возвращает Success
157 Иначе
158   Вызывает Log.Error("MySQL configuration '{0}' does not known how to handle {1}.", Config.GetType().FullName, typeof(Data).FullName)
161 Возвращает false
```

<a id="sym-5337"></a>

## PreSubmitQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 164 · method

```
PreSubmitQuery(IEnumerable<Data> DataRows, ITelemetryContext Context)
```

AST · строки 164–167

```
166 Возвращает Config.PreSubmitQuery(this, DataRows, Context)
```

<a id="sym-5338"></a>

## PostSubmitQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 168 · method

```
PostSubmitQuery(IEnumerable<Data> DataRows, ITelemetryContext Context)
```

AST · строки 168–171

```
170 Возвращает Config.PostSubmitQuery(this, DataRows, Context)
```

<a id="sym-5339"></a>

## FetchData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 173 · method

```
FetchData(ITelemetryContext Context)
```

AST · строки 173–176

```
175 Возвращает MySqlHelper.ExecuteDataset(Config.ConfigString, Config.GetFetchDataQuery(Context))
```

<a id="sym-5340"></a>

## LoadConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 186 · method

```
LoadConfig(string ConfigFilePath)
```

AST · строки 186–221

```
188 Записывает в ConfigString значение string.Empty
189 Записывает в DatabaseName значение string.Empty
190 Записывает в KeyValuePairs значение null
192 Если File.Exists(ConfigFilePath)
194   Область использования — using (StreamReader ConnectionReader = new StreamReader(ConfigFilePath))
196     Записывает в ConfigString значение ConnectionReader.ReadLine()
199   Если string.IsNullOrEmpty(ConfigString)
201     Вызывает Log.Warning("Properly found config file, but couldn't read a valid connection string.")
202     Завершает вызов без значения
205   Иначе
206     Вызывает Log.Info("Found MySQL connection string from config file.")
210 Иначе
211   Вызывает Log.Error("Could not find connection string config file at '{0}'.", ConfigFilePath)
212   Завершает вызов без значения
215 Записывает в DatabaseName значение GetConfigValue("database")
216 Если string.IsNullOrEmpty(DatabaseName)
218   Вызывает Log.Warning("Missing MySQL Database name in config file '{0}'.", ConfigFilePath)
219   Завершает вызов без значения
```

<a id="sym-5341"></a>

## GetConfigValue

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 223 · method

```
GetConfigValue(string Key)
```

AST · строки 223–245

```
225 Если string.IsNullOrEmpty(ConfigString)
227   Возвращает null
229 Если KeyValuePairs == null
231   Записывает в KeyValuePairs значение ConfigString.Split(';').Where(KeyValue => KeyValue.Contains('=')) .Select(KeyValue => KeyValue.Split('=', 2)) .ToDictionary( KeyValue => KeyValue[0].Trim(), KeyValue => KeyValue[1].Trim(), StringComparer.InvariantCultureIgnoreCase )
239 Объявляет — string FoundValue;
240 Если KeyValuePairs.TryGetValue(Key, out FoundValue)
242   Возвращает FoundValue
244 Возвращает string.Empty
```

<a id="sym-5342"></a>

## GetDriver

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 247 · method

```
GetDriver()
```

AST · строки 247–250

```
249 Возвращает new MySQLDriver<Data>(this)
```

<a id="sym-5343"></a>

## PreSubmitQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 259 · method

```
PreSubmitQuery(IDatabaseDriver<Data> Driver, IEnumerable<Data> DataRows, ITelemetryContext Context)
```

AST · строки 259–262

```
261 Возвращает true
```

<a id="sym-5344"></a>

## PostSubmitQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 270 · method

```
PostSubmitQuery(IDatabaseDriver<Data> Driver, IEnumerable<Data> DataRows, ITelemetryContext Context)
```

AST · строки 270–273

```
272 Возвращает true
```

<a id="sym-5345"></a>

## GetTableName

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 277 · method

```
GetTableName()
```

Явное объявление · строки 277–277

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5346"></a>

## GetTableColumns

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 281 · method

```
GetTableColumns()
```

Явное объявление · строки 281–281

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5347"></a>

## FormatDataForTable

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 286 · method

```
FormatDataForTable(Data InData, ITelemetryContext InContext)
```

Явное объявление · строки 286–286

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5348"></a>

## GetFetchDataQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 292 · method

```
GetFetchDataQuery(ITelemetryContext InContext)
```

AST · строки 292–295

```
294 Возвращает null
```

<a id="sym-5349"></a>

## JsonHttpRequestDriver

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 301 · method

```
JsonHttpRequestDriver(JsonHttpRequestConfig<Data> InConfig)
```

Границы Ctags · строки 301–312

```
303 Записывает в Config значение InConfig
304 Если string.IsNullOrEmpty(Config.Host)
306   Выбрасывает исключение — throw new AutomationException(string.Format("Database Driver '{0}' host not configured.", this.GetType().FullName));
308 Если Config.Auth == null
310   Выбрасывает исключение — throw new AutomationException(string.Format("Database Driver '{0}' authorization header not configured.", this.GetType().FullName));
```

<a id="sym-5350"></a>

## SubmitDataItems

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 313 · method

```
SubmitDataItems(IEnumerable<Data> DataItems, ITelemetryContext Context)
```

AST · строки 313–327

```
315 Объявляет — var Rows = Config.FormatData(DataItems, Context);
316 Перебор — foreach (var Chunk in ChunkIt(Rows))
318   Объявляет — string JsonString = JsonSerializer.Serialize(Chunk);
319   Объявляет — var Result = ExecuteQuery(JsonString);
320   Если Result == null
322     Возвращает false
326 Возвращает true
```

<a id="sym-5351"></a>

## ChunkIt

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 328 · method

```
ChunkIt(IEnumerable<T> ToChunk, int ChunkSize = 1000)
```

AST · строки 328–331

```
330 Возвращает ToChunk.Select((v, i) => new { Value = v, Index = i }).GroupBy(x => x.Index / ChunkSize).Select(g => g.Select(x => x.Value))
```

<a id="sym-5352"></a>

## ExecuteQuery

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 332 · method

```
ExecuteQuery(string Query)
```

AST · строки 332–352

```
335 Объявляет — var Auth = HttpRequest.Authentication(Config.Auth.target, Config.Auth.token);
336 Объявляет — var Connection = new HttpRequest.Connection(Config.Host, Auth);
337 Объявляет — var Response = Connection.PostJson(Config.Path, Query);
338 Если !Response.IsSuccessStatusCode
340   Вызывает Log.Error("Error sending data to host. Status={0}.\n{1}", Response.StatusCode, Response.Content)
341   Возвращает null
344 Объявляет — var Data = new DataSet();
345 Объявляет — DataTable Table = new DataTable();
346 Вызывает Table.Columns.Add("Status", typeof(int))
347 Вызывает Table.Columns.Add("Content", typeof(string))
348 Вызывает Table.Rows.Add(new object[] { Response.StatusCode, Response.Content })
349 Вызывает Table.AcceptChanges()
350 Вызывает Data.Tables.Add(Table)
351 Возвращает Data
```

<a id="sym-5353"></a>

## FetchData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 353 · method

```
FetchData(ITelemetryContext Conditions)
```

AST · строки 353–356

```
355 Возвращает new DataSet()
```

<a id="sym-5354"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 357 · method

```
ToString()
```

AST · строки 357–360

```
359 Возвращает string.Format("{0}/{1} with config '{2}'", Config.Host, Config.Path ?? "", Config.GetType().FullName)
```

<a id="sym-5355"></a>

## LoadConfig

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 368 · method

```
LoadConfig(string ConfigFilePath)
```

AST · строки 368–406

```
370 Объявляет — JsonHttpRequestConfig Config = null;
371 Записывает в Host значение string.Empty
372 Записывает в Path значение string.Empty
373 Записывает в Auth значение null
375 Если File.Exists(ConfigFilePath)
377   Защищённый блок — try
379     Записывает в Config значение JsonHttpRequestConfig.LoadFromFile(ConfigFilePath)
380     Вызывает Log.Info("Found Http Request connection config from file.")
382     Обработчик исключения — catch (Exception Ex)
384       Вызывает Log.Warning("Properly found config file, but couldn't read a valid json schema.\n{0}", Ex)
385       Завершает вызов без значения
389 Иначе
390   Вызывает Log.Error("Could not find Http Request connection config file at '{0}'.", ConfigFilePath)
391   Завершает вызов без значения
394 Объявляет — var Url = new Regex(@"^(https?://[^/]+/?)(.+)?$");
395 Объявляет — var Match = Url.Match(Config.endpoint);
396 Объявляет — var Success = Match.Success;
397 Если !Success
399   Вызывает Log.Warning("Properly found config file, but couldn't parse http endpoint.")
400   Завершает вызов без значения
403 Записывает в Host значение Match.Groups[1].Value
404 Записывает в Path значение Match.Groups[2].Value
405 Записывает в Auth значение Config.authorization
```

<a id="sym-5356"></a>

## FormatData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 412 · method

```
FormatData(IEnumerable<Data> DataItems, ITelemetryContext Context)
```

Явное объявление · строки 412–412

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5357"></a>

## GetDriver

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 414 · method

```
GetDriver()
```

AST · строки 414–418

```
416 Объявляет — JsonHttpRequestDriver<Data> Driver = new JsonHttpRequestDriver<Data>(this);
417 Возвращает Driver
```

<a id="sym-5358"></a>

## LoadFromFile

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 432 · method

```
LoadFromFile(string FilePath)
```

AST · строки 432–440

```
434 Объявляет — JsonSerializerOptions Options = new JsonSerializerOptions { PropertyNameCaseInsensitive = true };
438 Объявляет — string JsonString = File.ReadAllText(FilePath);
439 Возвращает JsonSerializer.Deserialize<JsonHttpRequestConfig>(JsonString, Options)
```

<a id="sym-5359"></a>

## DatabaseConfigManager

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 446 · method

```
DatabaseConfigManager()
```

Границы Ctags · строки 446–449

```
448 Записывает в Configs значение Gauntlet.Utils.InterfaceHelpers.FindImplementations<IDatabaseConfig<Data>>(true)
```

<a id="sym-5360"></a>

## GetConfigByName

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Database.cs, строка 450 · method

```
GetConfigByName(string Name)
```

AST · строки 450–453

```
452 Возвращает Configs.Where(C => string.Equals(C.GetType().Name, Name, StringComparison.OrdinalIgnoreCase)).FirstOrDefault()
```

<a id="sym-5361"></a>

## DenylistEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Denylist.cs, строка 23 · method

```
DenylistEntry()
```

Границы Ctags · строки 23–28

```
25 Записывает в TestName значение "None"
26 Записывает в Platforms значение new string [] { }
27 Записывает в BranchName значение "None"
```

<a id="sym-5362"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Denylist.cs, строка 30 · method

```
ToString()
```

AST · строки 30–33

```
32 Возвращает string.Format("{0} Platforms={1} Branch={2}", TestName, string.Join(",",Platforms.ToList()), BranchName)
```

<a id="sym-5363"></a>

## Denylist

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Denylist.cs, строка 49 · method

```
Denylist()
```

Границы Ctags · строки 49–60

```
51 Если _Instance == null
53   Записывает в _Instance значение this
56 Записывает в DenylistEntries значение new DenylistEntry[0] { }
59 Вызывает LoadDenylist(@"P:\Builds\Automation\Fortnite\Config\denylist.json")
```

<a id="sym-5364"></a>

## LoadDenylist

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Denylist.cs, строка 77 · method

```
LoadDenylist(string InFilePath)
```

AST · строки 77–104

```
79 Если File.Exists(InFilePath)
81   Защищённый блок — try
83     Вызывает Gauntlet.Log.Info("Loading denylist from {0}", InFilePath)
84     Объявляет — List<DenylistEntry> NewEntries = JsonConvert.DeserializeObject<List<DenylistEntry>>(File.ReadAllText(InFilePath));
86     Если NewEntries != null
88       Записывает в DenylistEntries значение NewEntries
92     Записывает в DenylistEntries значение DenylistEntries.Select(E => { E.BranchName = E.BranchName.Replace("/", "+"); return E; })
98     Обработчик исключения — catch (Exception Ex)
100       Вызывает Log.Warning("Failed to load denylist file {0}. {1}", InFilePath, Ex.Message)
```

<a id="sym-5365"></a>

## IsTestDenylisted

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.Denylist.cs, строка 105 · method

```
IsTestDenylisted(string InNodeName, UnrealTargetPlatform InPlatform, string InBranchName)
```

AST · строки 105–119

```
108 Объявляет — IEnumerable<DenylistEntry> Entries = DenylistEntries.Where(E => E.TestName == InNodeName);
110 Объявляет — string NormalizedBranchName = InBranchName.Replace("/", "+");
113 Записывает в Entries значение Entries.Where(E => E.BranchName == "*" || string.Equals(E.BranchName, NormalizedBranchName, StringComparison.OrdinalIgnoreCase))
116 Записывает в Entries значение Entries.Where(E => E.Platforms.Length == 0 || E.Platforms.Contains(InPlatform.ToString()))
118 Возвращает Entries.Count() > 0
```

<a id="sym-5366"></a>

## VerifyLogin

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.OnlineServiceLogin.cs, строка 15 · method

```
VerifyLogin()
```

Комментарий исходника

```
<summary>
Verifies the device has connected to its relevant platform network.
</summary>
<returns>True if the device is logged into a platform network account</returns>
```

<a id="sym-5367"></a>

## OverlayExecutable

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.OverlayExecutable.cs, строка 28 · method

```
OverlayExecutable(UnrealSessionRole SessionRole, string ProjectName, FileReference ProjectFile)
```

Границы Ctags · строки 28–30

```
30 Пустое тело функции.
```

<a id="sym-5368"></a>

## OverlayExecutable

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.OverlayExecutable.cs, строка 32 · method

```
OverlayExecutable(UnrealTargetPlatform Platform, UnrealTargetConfiguration Configuration, UnrealTargetRole RoleType, string ProjectName, FileReference ProjectFile, string Flavor = "")
```

Границы Ctags · строки 32–41

```
35 Записывает в this.ProjectName значение ProjectName
36 Записывает в this.Configuration значение Configuration
37 Записывает в this.Role значение RoleType
38 Записывает в this.Platform значение Platform
39 Записывает в this.Flavor значение Flavor
40 Записывает в this.ProjectFile значение ProjectFile
```

<a id="sym-5369"></a>

## GetOverlay

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.OverlayExecutable.cs, строка 51 · method

```
GetOverlay(string BaseExecutable, out string OverlayExecutable, string ExtensionOverride = null)
```

AST · строки 51–119

```
53 Записывает в OverlayExecutable значение null
56 Если string.IsNullOrEmpty(BaseExecutable)
58   Выбрасывает исключение — throw new AutomationException("Overlay Error: No base executable was specified.");
61 Если !File.Exists(BaseExecutable) && !Directory.Exists(BaseExecutable)
63   Выбрасывает исключение — throw new AutomationException("Overlay Error: Could not find base executable {0}.", BaseExecutable);
67 Объявляет — string ModuleName = ProjectName;
68 Объявляет — string ExecutableModule = Path.GetFileNameWithoutExtension(BaseExecutable);
69 Если UnrealHelpers.CustomModules.TryGetValue(ExecutableModule, out _)
71   Записывает в ModuleName значение ExecutableModule
75 Объявляет — string PlatformBinariesDirectory = Path.Combine(ProjectFile.Directory.FullName, "Binaries", Platform.ToString());
76 Объявляет — string ExecutableExtension = string.IsNullOrEmpty(ExtensionOverride) ? Path.GetExtension(BaseExecutable) : ExtensionOverride;
78 Объявляет — string ExecutableName = UnrealHelpers.GetExecutableName(ModuleName, Platform, Configuration, Role, Flavor, string.Empty);
79 Объявляет — string PreflightExecutableName = ExecutableName + "-Preflight";
81 Объявляет — string LocalExecutable = Path.Combine(PlatformBinariesDirectory, ExecutableName + ExecutableExtension);
82 Объявляет — string LocalPreflightExecutable = Path.Combine(PlatformBinariesDirectory, PreflightExecutableName + ExecutableExtension);
84 Объявляет — bool bIsNewer = File.GetLastWriteTime(LocalPreflightExecutable) > File.GetLastWriteTime(BaseExecutable);
87 Если (File.Exists(LocalPreflightExecutable) || Directory.Exists(LocalPreflightExecutable)) && (bIsNewer || CommandUtils.IsBuildMachine)
89   Вызывает Log.Info("Applying newer preflight executable as overlay {PreflightExecutable}", LocalPreflightExecutable)
90   Записывает в OverlayExecutable значение LocalPreflightExecutable
91   Возвращает true
94 Если !File.Exists(LocalExecutable) && !Directory.Exists(LocalExecutable)
96   Если CommandUtils.IsBuildMachine
98     Выбрасывает исключение — throw new AutomationException("Overlay Error: No local executable for {0} exists. Skipping overlay for this role", Platform);
101   Иначе
102     Вызывает Log.Verbose("No local executable for {Platform} exists. Skipping overlay for this role", Platform)
104   Возвращает false
107 Записывает в bIsNewer значение File.GetLastWriteTime(LocalExecutable) > File.GetLastWriteTime(BaseExecutable)
109 Если !bIsNewer && !CommandUtils.IsBuildMachine
111   Вызывает Log.Verbose("Local executable for {Platform} is not newer than base executable. Skipping overlay for this role", Platform)
112   Возвращает false
115 Вызывает Log.Info("Applying newer local executable as overlay {LocalExecutable}", LocalExecutable)
117 Записывает в OverlayExecutable значение LocalExecutable
118 Возвращает true
```

<a id="sym-5370"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 50 · method

```
Connect()
```

Комментарий исходника

```
<summary>
Connect and reserve the device
</summary>
<returns></returns>
```

<a id="sym-5371"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 57 · method

```
Disconnect(bool bForce=false)
```

Комментарий исходника

```
<summary>
Disconnect the device.
</summary>
<param name="bForce">If supported force the device into a disconnected state (e.g. kick other users) </param>
<returns></returns>
```

<a id="sym-5372"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 69 · method

```
PowerOn()
```

Комментарий исходника

```
<summary>
Request the device power on. Should block until the change succeeds (or fails)
</summary>
<returns></returns>
```

<a id="sym-5373"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 75 · method

```
PowerOff()
```

Комментарий исходника

```
<summary>
Request the device power on. Should block until the change succeeds (or fails)
</summary>
<returns></returns>
```

<a id="sym-5374"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 81 · method

```
Reboot()
```

Комментарий исходника

```
<summary>
Request the device power on. Should block until the change succeeds (or fails)
</summary>
<returns></returns>
```

<a id="sym-5375"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 88 · method

```
GetPlatformDirectoryMappings()
```

Комментарий исходника

```
<summary>
Returns a Dictionary of EIntendedBaseCopyDirectory keys and their corresponding file path string values.
If a platform has not set up these mappings, returns an empty Dictionary and warns.
</summary>
<returns></returns>
```

<a id="sym-5376"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 90 · method

```
InstallApplication(UnrealAppConfig AppConfiguration)
```

Явное объявление · строки 90–90

```
90 Объявляет член интерфейса ITargetDevice. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5377"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 92 · method

```
Run(IAppInstall App)
```

Явное объявление · строки 92–92

```
92 Объявляет член интерфейса ITargetDevice. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5378"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 101 · method

```
FullClean()
```

Комментарий исходника

```
<summary>
Fully cleans the device by deleting
- Artifacts and other loose files associated with UE processes
- Staged/Packaged builds
</summary>
```

<a id="sym-5379"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 106 · method

```
CleanArtifacts(UnrealAppConfig AppConfiguration = null)
```

Комментарий исходника

```
<summary>
Deletes artifacts and other loose files associated with UE processes
</summary>
```

<a id="sym-5380"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 117 · method

```
InstallBuild(UnrealAppConfig AppConfiguration)
```

Комментарий исходника

```
<summary>
Installs a build to the device
</summary>
<param name="AppConfiguration">The configuration containing the build to install</param>
```

<a id="sym-5381"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 124 · method

```
CreateAppInstall(UnrealAppConfig AppConfiguration)
```

Комментарий исходника

```
<summary>
Create an IAppInstall that is configured by the provided AppConfiguration
</summary>
<param name="AppConfiguration">The configuration used to create the IAppInstall</param>
<returns>An AppInstall handle which can be used to run the process</returns>
```

<a id="sym-5382"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 130 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

Комментарий исходника

```
<summary>
Copies any additional files to the device
</summary>
<param name="FilesToCopy">The collection of files to copy</param>
```

<a id="sym-5383"></a>

## TakeScreenshot

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 136 · method

```
TakeScreenshot(string ScreenshotName)
```

AST · строки 136–139

```
138 Вызывает Log.Warning(KnownLogEvents.Gauntlet_TestEvent, "Screenshot capture is not implemented")
```

<a id="sym-5384"></a>

## GetDefaultDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 178 · method

```
GetDefaultDevices()
```

Явное объявление · строки 178–178

```
178 Объявляет член интерфейса IDefaultDeviceSource. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5385"></a>

## CreateDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 186 · method

```
CreateDevice(string InRef, string InLocalCache, string InParam=null)
```

Явное объявление · строки 186–186

```
186 Объявляет член интерфейса IDeviceFactory. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5386"></a>

## CleanupDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 194 · method

```
CleanupDevices()
```

Явное объявление · строки 194–194

```
194 Объявляет член интерфейса IDeviceService. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5387"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 203 · method

```
GetPlatform()
```

Явное объявление · строки 203–203

```
203 Объявляет член интерфейса IVirtualLocalDevice. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5388"></a>

## CanSupportBuildType

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 211 · method

```
CanSupportBuildType(BuildFlags Flag)
```

Явное объявление · строки 211–211

```
211 Объявляет член интерфейса IDeviceBuildSupport. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5389"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 212 · method

```
GetPlatform()
```

Явное объявление · строки 212–212

```
212 Объявляет член интерфейса IDeviceBuildSupport. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5390"></a>

## NeedBuildDeployed

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 213 · method

```
NeedBuildDeployed()
```

Явное объявление · строки 213–213

```
213 Объявляет член интерфейса IDeviceBuildSupport. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5391"></a>

## CanSupportBuildType

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 220 · method

```
CanSupportBuildType(BuildFlags Flag)
```

AST · строки 220–223

```
222 Возвращает (SupportedBuildTypes & Flag) == Flag
```

<a id="sym-5392"></a>

## GetPlatform

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 230 · method

```
GetPlatform()
```

AST · строки 230–233

```
232 Возвращает Platform
```

<a id="sym-5393"></a>

## NeedBuildDeployed

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 235 · method

```
NeedBuildDeployed()
```

AST · строки 235–235

```
235 Результат выражения — true
```

<a id="sym-5394"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 251 · method

```
GetHostMountedPath(string Path)
```

Комментарий исходника

```
<summary>
If host mounting is supported, return the equivalent
host mounted path for given platform.
</summary>
<param name="Path">Input path</param>
<returns></returns>
```

<a id="sym-5395"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 258 · method

```
IsHostMountingSupported()
```

Комментарий исходника

```
<summary>
Returns true if host mounting is supported on given
platform.
</summary>
<returns></returns>
```

<a id="sym-5396"></a>

## Get

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 271 · method

```
Get(UnrealTargetPlatform Platform)
```

AST · строки 271–281

```
273 Если PlatformSupportInstances == null || PlatformSupportInstances.Count == 0
275   Записывает в PlatformSupportInstances значение Utils.InterfaceHelpers.FindImplementations<IPlatformTargetSupport>().ToList()
278 Возвращает PlatformSupportInstances .Where(x => x.Platform == Platform) .FirstOrDefault()
```

<a id="sym-5397"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 283 · method

```
GetHostMountedPath(UnrealTargetPlatform Platform, string Path)
```

AST · строки 283–283

```
283 Результат выражения — Get(Platform).GetHostMountedPath(Path)
```

<a id="sym-5398"></a>

## GetHostMountedPath

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 295 · method

```
GetHostMountedPath(string Path)
```

AST · строки 295–295

```
295 Результат выражения — Path
```

<a id="sym-5399"></a>

## IsHostMountingSupported

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDevice.cs, строка 296 · method

```
IsHostMountingSupported()
```

AST · строки 296–296

```
296 Результат выражения — false
```

<a id="sym-5400"></a>

## Connect

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 27 · method

```
Connect()
```

AST · строки 27–27

```
27 Результат выражения — true
```

<a id="sym-5401"></a>

## Disconnect

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 28 · method

```
Disconnect(bool bForce = false)
```

AST · строки 28–28

```
28 Результат выражения — true
```

<a id="sym-5402"></a>

## PowerOn

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 29 · method

```
PowerOn()
```

AST · строки 29–29

```
29 Результат выражения — true
```

<a id="sym-5403"></a>

## PowerOff

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 30 · method

```
PowerOff()
```

AST · строки 30–30

```
30 Результат выражения — true
```

<a id="sym-5404"></a>

## Reboot

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 31 · method

```
Reboot()
```

AST · строки 31–31

```
31 Результат выражения — true
```

<a id="sym-5405"></a>

## GetPlatformDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 32 · method

```
GetPlatformDirectoryMappings()
```

AST · строки 32–32

```
32 Результат выражения — LocalDirectoryMappings
```

<a id="sym-5406"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 33 · method

```
ToString()
```

AST · строки 33–33

```
33 Результат выражения — Name
```

<a id="sym-5407"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 39 · method

```
Dispose(bool Disposing)
```

AST · строки 39–53

```
41 Если !DisposedValue
43   Если Disposing
51   Записывает в DisposedValue значение true
```

<a id="sym-5408"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 56 · method

```
Dispose()
```

AST · строки 56–62

```
59 Вызывает Dispose(true)
```

<a id="sym-5409"></a>

## TargetDeviceDesktopCommon

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 82 · method

```
TargetDeviceDesktopCommon(string InName, string InCacheDir)
```

Границы Ctags · строки 82–96

```
84 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
86 Записывает в Name значение InName
87 Записывает в LocalCachePath значение InCacheDir
88 Записывает в UserDir значение Path.Combine(InCacheDir, "UserDir")
90 Если string.IsNullOrEmpty(InstallRoot)
92   Записывает в InstallRoot значение InCacheDir
95 Записывает в LocalDirectoryMappings значение new Dictionary<EIntendedBaseCopyDirectory, string>()
```

<a id="sym-5410"></a>

## FullClean

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 98 · method

```
FullClean()
```

AST · строки 98–101

```
100 Вызывает CleanArtifacts()
```

<a id="sym-5411"></a>

## CleanArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 103 · method

```
CleanArtifacts(UnrealAppConfig AppConfig = null)
```

AST · строки 103–137

```
105 Если Directory.Exists(UserDir)
108   Защищённый блок — try
110     Вызывает CleanArtifactDirectory(Path.Combine(UserDir, "Saved"))
112     Обработчик исключения — catch (IOException)
115       Объявляет — int Incr = 0;
116       Цикл с условием — while (Directory.Exists(UserDir))
118         Записывает в UserDir значение Path.Combine(LocalCachePath, $"UserDir_{++Incr}")
123 Если AppConfig == null
125   Вызывает Log.Info("{Platform} expects an non-null AppConfig value to reliably determine which artifact path to clear! Skipping clean of build's saved folder", Platform)
126   Завершает вызов без значения
129 Если AppConfig.Build is not StagedBuild Build
131   Завершает вызов без значения
134 Объявляет — string BuildDirectory = GetStagedBuildDirectory(AppConfig, Build);
135 Объявляет — string ArtifactDirectory = Path.Combine(BuildDirectory, AppConfig.ProjectName, "Saved");
136 Вызывает CleanArtifactDirectory(ArtifactDirectory)
```

<a id="sym-5412"></a>

## InstallBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 139 · method

```
InstallBuild(UnrealAppConfig AppConfig)
```

AST · строки 139–173

```
141 Объявляет — IBuild Build = AppConfig.Build;
142 Выбор ветви — switch (Build)
143   Операция — { case NativeStagedBuild: case EditorBuild: { Log.Info("Skipping installation of {BuildType}", Build.GetType().Name); break; } case StagedBuild: { StagedBuild Staged = Build as StagedBuild; if (SystemHelpers.IsNetworkPath(Staged.BuildPath)) { string SubDir = string.IsNullOrEmpty(AppConfig.Sandbox) ? AppConfig.ProjectName : AppConfig.Sandbox; string InstallDir = Path.Combine(InstallRoot, SubDir, AppConfig.ProcessType.ToString()); InstallDir = StagedBuild.InstallBuildParallel(AppConfig, Staged, Staged.BuildPath, InstallDir, ToString()); SystemHelpers.MarkDirectoryForCleanup(InstallDir); } else { Log.Info("Build exists on local drive, skipping installation."); } break; } default: throw new AutomationException("{0} is not a valid build type for {1}", Build.GetType().Name, Platform); }
```

<a id="sym-5413"></a>

## CreateAppInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 175 · method

```
CreateAppInstall(UnrealAppConfig AppConfig)
```

AST · строки 175–196

```
177 Объявляет — IAppInstall Install;
178 Объявляет — IBuild Build = AppConfig.Build;
180 Выбор ветви — switch (AppConfig.Build)
181   Операция — { case NativeStagedBuild: Install = CreateNativeStagedInstall(AppConfig, Build as NativeStagedBuild); break; case StagedBuild: Install = CreateStagedInstall(AppConfig, Build as StagedBuild); break; case EditorBuild: Install = CreateEditorInstall(AppConfig, Build as EditorBuild); break; default: throw new AutomationException("{0} is an invalid build type for {1}!", Build.GetType().Name, Platform); }
195 Возвращает Install
```

<a id="sym-5414"></a>

## CopyAdditionalFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 198 · method

```
CopyAdditionalFiles(IEnumerable<UnrealFileToCopy> FilesToCopy)
```

AST · строки 198–237

```
200 Если FilesToCopy == null || !FilesToCopy.Any()
202   Завершает вызов без значения
205 Если !LocalDirectoryMappings.Any()
207   Выбрасывает исключение — throw new AutomationException("Attempted to copy additional files before LocalDirectoryMappings were populated." + "{0} must call PopulateDirectoryMappings before attempting to call CopyAdditionalFiles", this.GetType());
211 Перебор — foreach (UnrealFileToCopy FileToCopy in FilesToCopy)
213   Объявляет — string PathToCopyTo = Path.Combine(LocalDirectoryMappings[FileToCopy.TargetBaseDirectory], FileToCopy.TargetRelativeLocation);
214   Если File.Exists(FileToCopy.SourceFileLocation)
216     Объявляет — FileInfo SrcInfo = new FileInfo(FileToCopy.SourceFileLocation);
217     Записывает в SrcInfo.IsReadOnly значение false
218     Объявляет — string DirectoryToCopyTo = Path.GetDirectoryName(PathToCopyTo);
219     Если !Directory.Exists(DirectoryToCopyTo)
221       Вызывает Directory.CreateDirectory(DirectoryToCopyTo)
223     Если File.Exists(PathToCopyTo)
225       Объявляет — FileInfo ExistingFile = new FileInfo(PathToCopyTo);
226       Записывает в ExistingFile.IsReadOnly значение false
229     Вызывает Log.Info("Copying {SourceFile} to {DestinationFile}", FileToCopy.SourceFileLocation, PathToCopyTo)
230     Вызывает SrcInfo.CopyTo(PathToCopyTo, true)
233   Иначе
234     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "File to copy {File} not found", FileToCopy)
```

<a id="sym-5415"></a>

## PopulateDirectoryMappings

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 239 · method

```
PopulateDirectoryMappings(string BaseDirectory)
```

AST · строки 239–252

```
241 Вызывает LocalDirectoryMappings.Clear()
243 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Build, Path.Combine(BaseDirectory, "Build"))
244 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Binaries, Path.Combine(BaseDirectory, "Binaries"))
245 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Config, Path.Combine(BaseDirectory, "Saved", "Config"))
246 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Content, Path.Combine(BaseDirectory, "Content"))
247 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.PersistentDownloadDir, Path.Combine(BaseDirectory, "Saved", "PersistentDownloadDir"))
248 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Profiling, Path.Combine(BaseDirectory, "Saved", "Profiling"))
249 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Saved, Path.Combine(BaseDirectory, "Saved"))
251 Вызывает LocalDirectoryMappings.Add(EIntendedBaseCopyDirectory.Demos, Path.Combine(UserDir, "Saved", "Demos"))
```

<a id="sym-5416"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 254 · method

```
Run(IAppInstall Install)
```

Явное объявление · строки 254–254

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5417"></a>

## CreateNativeStagedInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 256 · method

```
CreateNativeStagedInstall(UnrealAppConfig AppConfig, NativeStagedBuild Build)
```

Явное объявление · строки 256–256

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5418"></a>

## CreateStagedInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 258 · method

```
CreateStagedInstall(UnrealAppConfig AppConfig, StagedBuild Build)
```

Явное объявление · строки 258–258

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5419"></a>

## CreateEditorInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 260 · method

```
CreateEditorInstall(UnrealAppConfig AppConfig, EditorBuild Build)
```

Явное объявление · строки 260–260

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5420"></a>

## GetStagedBuildDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 262 · method

```
GetStagedBuildDirectory(UnrealAppConfig AppConfig, StagedBuild Build)
```

AST · строки 262–273

```
264 Объявляет — string BuildDir = Build.BuildPath;
265 Если SystemHelpers.IsNetworkPath(BuildDir)
267   Объявляет — string SubDir = string.IsNullOrEmpty(AppConfig.Sandbox) ? AppConfig.ProjectName : AppConfig.Sandbox;
268   Объявляет — string InstallDir = Path.Combine(InstallRoot, SubDir, AppConfig.ProcessType.ToString());
269   Записывает в BuildDir значение InstallDir
272 Возвращает BuildDir
```

<a id="sym-5421"></a>

## CleanArtifactDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 275 · method

```
CleanArtifactDirectory(string ArtifactDirectory)
```

AST · строки 275–283

```
277 Если !string.IsNullOrEmpty(ArtifactDirectory) && Directory.Exists(ArtifactDirectory)
279   Вызывает Log.Info("Cleaning device artifacts path {ArtifactDirectory}", ArtifactDirectory)
280   Объявляет — DirectoryInfo Info = new(ArtifactDirectory);
281   Вызывает SystemHelpers.Delete(Info, true, true)
```

<a id="sym-5422"></a>

## InstallApplication

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 286 · method

```
InstallApplication(UnrealAppConfig AppConfig)
```

AST · строки 286–302

```
288 Выбор ветви — switch (AppConfig.Build)
289   Операция — { case NativeStagedBuild: return InstallNativeStagedBuild(AppConfig, AppConfig.Build as NativeStagedBuild); case StagedBuild: return InstallStagedBuild(AppConfig, AppConfig.Build as StagedBuild); case EditorBuild: return InstallEditorBuild(AppConfig, AppConfig.Build as EditorBuild); default: throw new AutomationException("{0} is an invalid build type!", AppConfig.Build.ToString()); }
```

<a id="sym-5423"></a>

## InstallNativeStagedBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 304 · method

```
InstallNativeStagedBuild(UnrealAppConfig AppConfig, NativeStagedBuild Build)
```

Явное объявление · строки 304–304

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5424"></a>

## InstallStagedBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 305 · method

```
InstallStagedBuild(UnrealAppConfig AppConfig, StagedBuild Build)
```

Явное объявление · строки 305–305

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5425"></a>

## InstallEditorBuild

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 306 · method

```
InstallEditorBuild(UnrealAppConfig AppConfig, EditorBuild Build)
```

Явное объявление · строки 306–306

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5426"></a>

## AppendCommandline

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 348 · method

```
AppendCommandline(string AdditionalCommandline)
```

AST · строки 348–351

```
350 Обновляет CommandArguments операцией += с AdditionalCommandline
```

<a id="sym-5427"></a>

## DesktopCommonAppInstall

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 357 · method

```
DesktopCommonAppInstall(string InName, string InProjectName, DesktopTargetDevice InDevice)
```

Границы Ctags · строки 357–365

```
359 Записывает в Name значение InName
360 Записывает в ProjectName значение InProjectName
361 Записывает в DesktopDevice значение InDevice
362 Записывает в CommandArguments значение string.Empty
363 Записывает в RunOptions значение CommandUtils.ERunOptions.NoWaitForExit
364 Записывает в CanAlterCommandArgs значение true
```

<a id="sym-5428"></a>

## Run

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 367 · method

```
Run()
```

AST · строки 367–370

```
369 Возвращает Device.Run(this)
```

<a id="sym-5429"></a>

## CleanDeviceArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 376 · method

```
CleanDeviceArtifacts()
```

AST · строки 376–379

```
378 Вызывает Device.CleanArtifacts()
```

<a id="sym-5430"></a>

## ForceCleanDeviceArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 385 · method

```
ForceCleanDeviceArtifacts()
```

AST · строки 385–396

```
387 Защищённый блок — try
389   Вызывает Device.CleanArtifacts()
390   Возвращает true
392   Обработчик исключения — catch
394     Возвращает false
```

<a id="sym-5431"></a>

## SetDefaultCommandLineArguments

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 398 · method

```
SetDefaultCommandLineArguments(UnrealAppConfig AppConfig, CommandUtils.ERunOptions InRunOptions, string BuildDir)
```

AST · строки 398–466

```
400 Записывает в RunOptions значение InRunOptions
401 Если Log.IsVeryVerbose
403   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.AllowSpew
406 Объявляет — string UserDir = DesktopDevice.UserDir;
408 Записывает в CommandArguments значение Regex.Replace(AppConfig.CommandLine, @"\$\(InstallPath\)", BuildDir, RegexOptions.IgnoreCase)
409 Записывает в CanAlterCommandArgs значение AppConfig.CanAlterCommandArgs
410 Записывает в FilterLoggingDelegate значение AppConfig.FilterLoggingDelegate
412 Если CanAlterCommandArgs
415   Если string.IsNullOrEmpty(UserDir) == false
417     Обновляет CommandArguments операцией += с $" -userdir=\"{UserDir}\""
418     Записывает в ArtifactPath значение Path.Combine(UserDir, "Saved")
420     Вызывает Utils.SystemHelpers.MarkDirectoryForCleanup(UserDir)
423   Иначе
425     Записывает в ArtifactPath значение Path.Combine(BuildDir, ProjectName, "Saved")
430   Объявляет — Regex LogRegex = new Regex(@"-abslog[:\s=](?:""([^""]*)""|([^-][^\s]*))?");
431   Объявляет — Match M = LogRegex.Match(CommandArguments);
432   Если M.Success
434     Записывает в LogFile значение !string.IsNullOrEmpty(M.Groups[1].Value) ? M.Groups[1].Value : M.Groups[2].Value
439   Если AppConfig.DisableStdoutProcessing || !CommandUtils.IsBuildMachine && (!string.IsNullOrEmpty(LogFile) || AppConfig.CommandLine.Contains("-log"))
442     Объявляет — string LogFolder = string.IsNullOrEmpty(LogFile) ? (string.IsNullOrEmpty(UserDir) ? Path.Combine(Device.LocalCachePath, "Logs") : Path.Combine(UserDir, "Saved", "Logs")) : Path.GetDirectoryName(LogFile);
446     Если !Directory.Exists(LogFolder)
448       Вызывает Directory.CreateDirectory(LogFolder)
451     Если string.IsNullOrEmpty(LogFile)
453       Записывает в LogFile значение Path.Combine(LogFolder, $"{ProjectName}_{AppConfig.ProcessType.ToString()}.log")
454       Обновляет CommandArguments операцией += с string.Format(" -abslog=\"{0}\"", LogFile)
457     Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.NoStdOutRedirect
461 Если Globals.IsRunningDev && AppConfig.OverlayExecutable.GetOverlay(ExecutablePath, out string OverlayExecutable)
463   Обновляет CommandArguments операцией += с string.Format(" -basedir=\"{0}\"", Path.GetDirectoryName(ExecutablePath))
464   Записывает в ExecutablePath значение OverlayExecutable
```

<a id="sym-5432"></a>

## DesktopCommonAppInstance

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 479 · method

```
DesktopCommonAppInstance(DesktopAppInstall InInstall, ILongProcessResult InProcess, string InProcessLogFile = null)
```

Границы Ctags · строки 479–483

```
482 Записывает в Install значение InInstall
```

<a id="sym-5433"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 515 · method

```
GetLogReader()
```

AST · строки 515–530

```
517 Если string.IsNullOrEmpty(ProcessLogFile)
519   Возвращает ProcessResult.GetLogReader()
522 Если File.Exists(ProcessLogFile)
524   Возвращает new LogFileReader(ProcessLogFile)
527 Вызывает Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Log file '{filepath}' is missing. The buffer will be used instead but will most likely lack the beginning of the file.", ProcessLogFile)
529 Возвращает ProcessLogOutput.GetReader()
```

<a id="sym-5434"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 532 · method

```
GetLogBufferReader()
```

AST · строки 532–540

```
534 Если string.IsNullOrEmpty(ProcessLogFile)
536   Возвращает ProcessResult.GetLogBufferReader()
539 Возвращает ProcessLogOutput.GetReader()
```

<a id="sym-5435"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 542 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 542–572

```
544 Если string.IsNullOrEmpty(ProcessLogFile)
546   Возвращает ProcessResult.WriteOutputToFile(FilePath) != null
549 Если File.Exists(ProcessLogFile)
551   Вызывает ProcessUtils.CheckProcessLogReachedSizeLimit(new FileReference(ProcessLogFile))
552   Вызывает File.Copy(ProcessLogFile, FilePath, true)
553   Если HasExited
557     Записывает в ProcessLogFile значение FilePath
561 Иначе
562   Вызывает Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Log file '{filepath}' is missing at the time of making a copy. The buffer will be used instead but will most likely lack the beginning of the file.", ProcessLogFile)
563   Объявляет — StreamWriter Writer = ProcessUtils.CreateWriterForProcessLog(FilePath, CommandLine);
564   Перебор — foreach(string Line in ProcessLogOutput)
566     Вызывает Writer.WriteLine(Line)
568   Вызывает Writer.Close()
571 Возвращает true
```

<a id="sym-5436"></a>

## LocalAppProcess

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 578 · method

```
LocalAppProcess(ILongProcessResult InProcess, string InCommandLine, string InProcessLogFile = null)
```

Границы Ctags · строки 578–590

```
580 Записывает в this.CommandLine значение InCommandLine
581 Записывает в this.ProcessResult значение InProcess
582 Записывает в this.ProcessLogFile значение InProcessLogFile
585 Если !string.IsNullOrEmpty(InProcessLogFile)
587   Записывает в ProcessLogOutput значение ProcessUtils.CreateLogBuffer()
588   Вызывает new Thread(LogFileReaderThread).Start()
```

<a id="sym-5437"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 592 · method

```
WaitForExit()
```

AST · строки 592–600

```
594 Если !HasExited
596   Вызывает ProcessResult.WaitForExit()
599 Возвращает ExitCode
```

<a id="sym-5438"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 602 · method

```
Kill(bool bGenerateDump)
```

AST · строки 602–613

```
604 Если !HasExited
606   Если bGenerateDump
608     Вызывает GenerateDump()
610   Записывает в WasKilled значение true
611   Вызывает ProcessResult.ProcessObject.Kill(true)
```

<a id="sym-5439"></a>

## GenerateDump

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 615 · method

```
GenerateDump()
```

AST · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-5440"></a>

## LogFileReaderThread

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TargetDeviceDesktopCommon.cs, строка 620 · method

```
LogFileReaderThread()
```

AST · строки 620–664

```
623 Цикл с условием — while (!File.Exists(ProcessLogFile) && !HasExited)
625   Вызывает Thread.Sleep(2000)
629 Если !File.Exists(ProcessLogFile)
631   Вызывает ProcessLogOutput.AppendLine("Process exited before log file created")
632   Завершает вызов без значения
635 Вызывает Thread.Sleep(1000)
637 Область использования — using (FileStream ProcessLog = File.Open(ProcessLogFile, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
639   Объявляет — StreamReader LogReader = new StreamReader(ProcessLog);
641   Тело цикла — do
643     Вызывает Thread.Sleep(250)
645     Цикл с условием — while (!LogReader.EndOfStream)
647       Объявляет — string Output = LogReader.ReadToEnd();
649       Если !string.IsNullOrEmpty(Output)
651         Перебор — foreach(string Line in Output.Split('\n'))
653           Вызывает ProcessLogOutput.AppendLine(Line.TrimEnd('\r'))
641   Условие продолжения — !HasExited
660   Вызывает LogReader.Close()
661   Вызывает ProcessLog.Close()
662   Вызывает ProcessLog.Dispose()
```

<a id="sym-5441"></a>

## SetContext

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 144 · method

```
SetContext(ITestContext InContext)
```

Комментарий исходника

```
<summary>
Sets the context that this test will run under. TODO - make this more of a contract that happens before CheckRequirements / LaunchTest
</summary>
<param name="InContext"></param>
<returns></returns>
```

<a id="sym-5442"></a>

## IsReadyToStart

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 151 · method

```
IsReadyToStart()
```

Комментарий исходника

```
<summary>
Checks if the test is ready to be started. If the test is not ready to run (e.g. resources not available) then it should return false.
If it determines that it will never be ready it should throw an exception.
</summary>
<returns></returns>
```

<a id="sym-5443"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 160 · method

```
StartTest(int Pass, int NumPasses)
```

Комментарий исходника

```
<summary>
Begin executing the provided test. At this point .Status should return InProgress and the test will eventually receive
OnComplete and ShutdownTest calls
</summary>
<param name="Pass"></param>
<param name="NumPasses"></param>
<returns>true/false based on whether the test successfully launched</returns>
```

<a id="sym-5444"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 165 · method

```
TickTest()
```

Комментарий исходника

```
<summary>
Called regularly to allow the test to check and report status
</summary>
```

<a id="sym-5445"></a>

## SetCancellationReason

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 172 · method

```
SetCancellationReason(string Reason)
```

Комментарий исходника

```
<summary>
Sets Cancellation Reason.
</summary>
<param name="Reason"></param>
<returns></returns>
```

<a id="sym-5446"></a>

## StopTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 179 · method

```
StopTest(StopReason InReason)
```

Комментарий исходника

```
<summary>
Called to request that the test stop, either because it's reported that its complete or due to external factors.
Tests should consider whether they passed or succeeded (even a terminated test may have gotten all the data it needs)
and set their result appropriately.
</summary>
```

<a id="sym-5447"></a>

## RestartTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 186 · method

```
RestartTest()
```

Комментарий исходника

```
<summary>
Allows the node to restart with the same assigned devices. Only called if the expresses
a .Result of TestResult.WantRetry while running.
</summary>
<returns></returns>
```

<a id="sym-5448"></a>

## GetTestStatus

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 191 · method

```
GetTestStatus()
```

Комментарий исходника

```
<summary>
Return an enum, that describes the state of the test
</summary>
```

<a id="sym-5449"></a>

## GetTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 197 · method

```
GetTestResult()
```

Комментарий исходника

```
<summary>
The result of the test. Only called once GetTestStatus() returns complete, but may be called multiple
times.
</summary>
```

<a id="sym-5450"></a>

## SetTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 202 · method

```
SetTestResult(TestResult testResult)
```

Комментарий исходника

```
<summary>
Set the Test Result value
</summary>
```

<a id="sym-5451"></a>

## AddTestEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 207 · method

```
AddTestEvent(UnrealTestEvent InEvent)
```

Комментарий исходника

```
<summary>
Add a new Test Event to be rolled up and summarized at the end of this test.
</summary>
```

<a id="sym-5452"></a>

## GetTestSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 213 · method

```
GetTestSummary()
```

Комментарий исходника

```
<summary>
Summary of the test. Only called once GetTestStatus() returns complete, but may be called multiple
times.
</summary>
```

<a id="sym-5453"></a>

## GetWarnings

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 218 · method

```
GetWarnings()
```

Комментарий исходника

```
<summary>
Return a list of all warnings that should be reported. May be different than Summary contents
</summary>
```

<a id="sym-5454"></a>

## GetErrors

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 223 · method

```
GetErrors()
```

Комментарий исходника

```
<summary>
Return a list of all errors that should be reported. May be different than Summary contents
</summary>
```

<a id="sym-5455"></a>

## GetRunLocalCommand

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 228 · method

```
GetRunLocalCommand(string LaunchingBuildCommand)
```

Комментарий исходника

```
<summary>
returns a string that will be how to run this test locally with RunUAT.bat
</summary>
```

<a id="sym-5456"></a>

## CleanupTest

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 235 · method

```
CleanupTest()
```

Комментарий исходника

```
<summary>
Called to request any that any necessary cleanup be performed. After CleanupTest is called no further calls will be
made to this test and thus all resources should be released.
</summary>
<returns></returns>
```

<a id="sym-5457"></a>

## DisplayCommandlineHelp

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestNode.cs, строка 240 · method

```
DisplayCommandlineHelp()
```

Комментарий исходника

```
<summary>
Output all defined commandline information for this test to the gauntlet window and exit test early.
</summary>
```

<a id="sym-5458"></a>

## SetProperty

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 80 · method

```
SetProperty(string Property, object Value)
```

Комментарий исходника

```
<summary>
Set a property of the test report
</summary>
<param name="Property"></param>
<param name="Value"></param>
<returns></returns>
```

<a id="sym-5459"></a>

## SetMetadata

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 88 · method

```
SetMetadata(string Key, string Value)
```

Комментарий исходника

```
<summary>
Set a metadata key/value to the test report
</summary>
<param name="Key"></param>
<param name="Value"></param>
<returns></returns>
```

<a id="sym-5460"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 97 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

Комментарий исходника

```
<summary>
Add event to the test report
</summary>
<param name="Type"></param>
<param name="Message"></param>
<param name="Args"></param>
<returns></returns>
```

<a id="sym-5461"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 105 · method

```
AttachArtifact(string ArtifactPath, string Name = null)
```

Комментарий исходника

```
<summary>
Attach an Artifact to the ITestReport
</summary>
<param name="ArtifactPath"></param>
<param name="Name"></param>
<returns></returns>
```

<a id="sym-5462"></a>

## GetReportDependencies

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 111 · method

```
GetReportDependencies()
```

Комментарий исходника

```
<summary>
Return a dictionary of key/object intended to be a data collection of dependencies that comes with the report but not part of the report. ie: an artifact manifest
</summary>
<returns></returns>
```

<a id="sym-5463"></a>

## FinalizeReport

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 116 · method

```
FinalizeReport()
```

Комментарий исходника

```
<summary>
Call to finalize report
</summary>
```

<a id="sym-5464"></a>

## TelemetryData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 130 · method

```
TelemetryData(string InTestName, string InDataPoint, double InMeasurement, string InContext = "", string InUnit = "", double InBaseline = 0)
```

Границы Ctags · строки 130–138

```
132 Записывает в TestName значение InTestName
133 Записывает в DataPoint значение InDataPoint
134 Записывает в Measurement значение InMeasurement
135 Записывает в Context значение InContext
136 Записывает в Unit значение InUnit
137 Записывает в Baseline значение InBaseline
```

<a id="sym-5465"></a>

## AddTelemetry

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 156 · method

```
AddTelemetry(string TestName, string DataPoint, double Measurement, string Context = "", string Unit = "", double Baseline = 0)
```

Комментарий исходника

```
<summary>
Attach Telemetry data to the ITestReport
</summary>
<param name="TestName"></param>
<param name="DataPoint"></param>
<param name="Measurement"></param>
<param name="Context"></param>
<param name="Unit"></param>
<param name="Baseline"></param>
<returns></returns>
```

<a id="sym-5466"></a>

## GetAllTelemetryData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 162 · method

```
GetAllTelemetryData()
```

Комментарий исходника

```
<summary>
Return the telemetry data accumulated
</summary>
<returns></returns>
```

<a id="sym-5467"></a>

## BaseTestReport

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 170 · method

```
BaseTestReport()
```

Границы Ctags · строки 170–173

```
172 Записывает в Metadata значение new Dictionary<string, string>()
```

<a id="sym-5468"></a>

## SetProperty

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 201 · method

```
SetProperty(string Property, object Value)
```

AST · строки 201–205

```
203 Объявляет — PropertyInfo PropertyInstance = GetType().GetProperty(Property);
204 Вызывает PropertyInstance.SetValue(this, Convert.ChangeType(Value, PropertyInstance.PropertyType))
```

<a id="sym-5469"></a>

## SetMetadata

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 213 · method

```
SetMetadata(string Key, string Value)
```

AST · строки 213–216

```
215 Записывает в Metadata[Key] значение Value
```

<a id="sym-5470"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 225 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

Явное объявление · строки 225–225

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5471"></a>

## AddError

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 232 · method

```
AddError(string Message, params object[] Args)
```

AST · строки 232–235

```
234 Вызывает AddEvent(EventType.Error, Message, Args)
```

<a id="sym-5472"></a>

## AddWarning

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 242 · method

```
AddWarning(string Message, params object[] Args)
```

AST · строки 242–245

```
244 Вызывает AddEvent(EventType.Warning, Message, Args)
```

<a id="sym-5473"></a>

## AddInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 252 · method

```
AddInfo(string Message, params object[] Args)
```

AST · строки 252–255

```
254 Вызывает AddEvent(EventType.Info, Message, Args)
```

<a id="sym-5474"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 263 · method

```
AttachArtifact(string ArtifactPath, string Name = null)
```

Явное объявление · строки 263–263

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5475"></a>

## AddTelemetry

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 275 · method

```
AddTelemetry(string TestName, string DataPoint, double Measurement, string Context = "", string Unit = "", double Baseline = 0)
```

AST · строки 275–283

```
277 Если TelemetryDataList is null
279   Записывает в TelemetryDataList значение new List<TelemetryData>()
282 Вызывает TelemetryDataList.Add(new TelemetryData(TestName, DataPoint, Measurement, Context, Unit, Baseline))
```

<a id="sym-5476"></a>

## GetAllTelemetryData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 289 · method

```
GetAllTelemetryData()
```

AST · строки 289–292

```
291 Возвращает TelemetryDataList
```

<a id="sym-5477"></a>

## GetReportDependencies

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 298 · method

```
GetReportDependencies()
```

AST · строки 298–301

```
300 Возвращает new Dictionary<string, object>()
```

<a id="sym-5478"></a>

## FinalizeReport

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 304 · method

```
FinalizeReport()
```

AST · строки 304–305

```
305 Пустое тело функции.
```

<a id="sym-5479"></a>

## CanConvert

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 310 · method

```
CanConvert(Type TypeToConvert)
```

AST · строки 310–313

```
312 Возвращает TypeToConvert.IsEnum
```

<a id="sym-5480"></a>

## CreateConverter

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 315 · method

```
CreateConverter(Type EnumType, JsonSerializerOptions Options)
```

AST · строки 315–320

```
317 Объявляет — JsonConverter Converter = (JsonConverter)Activator.CreateInstance(typeof(DefaultToFirstEnumConverterInner<>).MakeGenericType(EnumType));
319 Возвращает Converter
```

<a id="sym-5481"></a>

## Read

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 325 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 325–353

```
327 Если Reader.TokenType == JsonTokenType.String
329   Объявляет — string PropertyName = Reader.GetString();
331   Объявляет — TEnum EnumValue;
332   Вызывает Enum.TryParse(PropertyName, true, out EnumValue)
334   Возвращает EnumValue
336 Иначе
336   Если Reader.TokenType == JsonTokenType.Number
338     Объявляет — int Value = Reader.GetInt32();
339     Объявляет — TEnum EnumValue;
341     Если Enum.IsDefined(TypeToConvert, Value)
343       Записывает в EnumValue значение (TEnum)Enum.ToObject(TypeToConvert, Value)
346     Иначе
347       Записывает в EnumValue значение default(TEnum)
349     Возвращает EnumValue
352 Выбрасывает исключение — throw new JsonException();
```

<a id="sym-5482"></a>

## Write

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 355 · method

```
Write(Utf8JsonWriter Writer, TEnum EnumValue, JsonSerializerOptions Options)
```

AST · строки 355–359

```
357 Объявляет — var PropertyName = EnumValue.ToString();
358 Вызывает Writer.WriteStringValue(Options.PropertyNamingPolicy?.ConvertName(PropertyName) ?? PropertyName)
```

<a id="sym-5483"></a>

## ReportProperty

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 414 · method

```
ReportProperty(string InKey)
```

Границы Ctags · строки 414–417

```
416 Записывает в Key значение InKey
```

<a id="sym-5484"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 419 · method

```
ToString()
```

AST · строки 419–422

```
421 Возвращает Key
```

<a id="sym-5485"></a>

## TestProfile

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 430 · method

```
TestProfile(string Key)
```

Границы Ctags · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-5486"></a>

## TestHarness

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 438 · method

```
TestHarness(string Key)
```

Границы Ctags · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-5487"></a>

## TestTeam

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 446 · method

```
TestTeam(string Key)
```

Границы Ctags · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-5488"></a>

## TestTag

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestReport.cs, строка 454 · method

```
TestTag(string Key)
```

Границы Ctags · строки 454–454

```
454 Пустое тело функции.
```

<a id="sym-5489"></a>

## OnAddToReport

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 32 · method

```
OnAddToReport(TestPhase ReportedPhase)
```

Комментарий исходника

```
<summary>
Called when test phase is added to report
</summary>
<param name="ReportedPhase"></param>
```

<a id="sym-5490"></a>

## Phase

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 54 · method

```
Phase(string InName, DateTime? InDateTime = null, object? InData = null)
```

Границы Ctags · строки 54–62

```
56 Записывает в Name значение InName
57 Записывает в ElapseTimeInSeconds значение 0
58 Записывает в StartedAt значение InDateTime
59 Записывает в Outcome значение TestPhaseOutcome.Unknown
60 Записывает в Events значение new ConcurrentQueue<LogEvent>()
61 Записывает в Data значение InData
```

<a id="sym-5491"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 106 · method

```
AddEvent(Logging.LogLevel Level, string Message, params object[] Args)
```

AST · строки 106–121

```
108 Объявляет — string? Format = null;
109 Объявляет — Dictionary<string, object?>? Properties = null;
110 Если Args.Any()
112   Записывает в Format значение Message
113   Записывает в Properties значение new Dictionary<string, object?>()
114   Вызывает MessageTemplate.ParsePropertyValues(Format, Args, Properties)
115   Записывает в Message значение MessageTemplate.Render(Format, Properties)
117 Объявляет — EventId EventId = Level == Logging.LogLevel.Critical ? KnownLogEvents.Gauntlet_FatalEvent : KnownLogEvents.Gauntlet_TestEvent;
118 Объявляет — LogEvent Event = new LogEvent(DateTime.UtcNow, Level, EventId, Message, Format, Properties, null);
120 Вызывает Events.Enqueue(Event)
```

<a id="sym-5492"></a>

## GetData

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 128 · method

```
GetData()
```

AST · строки 128–136

```
130 Если Data is T Value
132   Возвращает Value
135 Возвращает default(T)
```

<a id="sym-5493"></a>

## AddToReport

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 143 · method

```
AddToReport(AutomatedTestSessionData Report)
```

AST · строки 143–175

```
145 Если Outcome == TestPhaseOutcome.Unknown
147   Если StartedAt == null
149     Записывает в Outcome значение TestPhaseOutcome.NotRun
152   Иначе
153     Вызывает End(TestPhaseOutcome.Interrupted)
157 Объявляет — TestPhase ReportedPhase = Report.AddPhase(Name);
158 Если StartedAt != null
160   Вызывает ReportedPhase.SetTiming(StartedAt.Value, (float)ElapseTimeInSeconds)
162 Вызывает ReportedPhase.SetOutcome(Outcome)
163 Объявляет — TestEventStream Stream = ReportedPhase.GetStream();
164 Перебор — foreach (LogEvent Event in Events)
166   Вызывает Stream.AddEvent(Event)
169 Если Data is IPhaseDataHandler DataHandler
171   Вызывает DataHandler.OnAddToReport(ReportedPhase)
174 Возвращает ReportedPhase
```

<a id="sym-5494"></a>

## PhaseQueue

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 183 · method

```
PhaseQueue()
```

Границы Ctags · строки 183–189

```
185 Записывает в _manifest значение new()
186 Записывает в _queuedPhases значение new()
187 Записывает в _last значение null
188 Записывает в _current значение null
```

<a id="sym-5495"></a>

## Start

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 215 · method

```
Start(string Name, object? Data = null)
```

AST · строки 215–237

```
217 Объявляет — bool bAlreadyAdded = false;
218 Объявляет — Phase StartedPhase = _manifest.AddOrUpdate(Name, (Name) => new Phase(Name, DateTime.UtcNow, Data), (Name, ExistingPhase) => { bAlreadyAdded = true; ExistingPhase.Start(Data); return ExistingPhase; } );
228 Если !bAlreadyAdded
230   Вызывает _queuedPhases.Enqueue(StartedPhase)
231   Записывает в _last значение StartedPhase
234 Записывает в _current значение StartedPhase
236 Возвращает StartedPhase
```

<a id="sym-5496"></a>

## Add

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 246 · method

```
Add(string Name, object? Data = null)
```

AST · строки 246–258

```
248 Объявляет — Phase NewPhase = new Phase(Name, null, Data);
249 Если !_manifest.TryAdd(Name, NewPhase)
251   Выбрасывает исключение — throw new AutomationException($"Phase '{Name}' already added. Make sure to use unique phase name.");
254 Вызывает _queuedPhases.Enqueue(NewPhase)
255 Записывает в _last значение NewPhase
257 Возвращает NewPhase
```

<a id="sym-5497"></a>

## Get

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 265 · method

```
Get(string Name)
```

AST · строки 265–271

```
267 Объявляет — Phase? FetchedPhase = null;
268 Вызывает _manifest.TryGetValue(Name, out FetchedPhase)
270 Возвращает FetchedPhase
```

<a id="sym-5498"></a>

## SetCurrent

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 278 · method

```
SetCurrent(string Name)
```

AST · строки 278–285

```
280 Объявляет — Phase? FetchedPhase = null;
281 Вызывает _manifest.TryGetValue(Name, out FetchedPhase)
282 Записывает в _current значение FetchedPhase
284 Возвращает FetchedPhase != null
```

<a id="sym-5499"></a>

## IEnumerable.GetEnumerator

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 287 · method

```
IEnumerable.GetEnumerator()
```

Границы Ctags · строки 287–290

```
289 Возвращает (IEnumerator)GetEnumerator()
```

<a id="sym-5500"></a>

## GetEnumerator

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 293 · method

```
GetEnumerator()
```

AST · строки 293–301

```
295 Если _orderByCompletion
297   Возвращает _queuedPhases.OrderBy(P => !P.StartedAt.HasValue).ThenBy(P => P.Outcome == TestPhaseOutcome.Unknown).ThenBy(P => P.StartedAt?.AddSeconds(P.ElapseTimeInSeconds)).GetEnumerator()
300 Возвращает _queuedPhases.GetEnumerator()
```

<a id="sym-5501"></a>

## SetOrderByCompletion

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 306 · method

```
SetOrderByCompletion(bool Value)
```

AST · строки 306–309

```
308 Записывает в _orderByCompletion значение Value
```

<a id="sym-5502"></a>

## Clear

Source/Programs/AutomationTool/Gauntlet/Framework/Base/Gauntlet.TestTracking.cs, строка 314 · method

```
Clear()
```

AST · строки 314–320

```
316 Вызывает _queuedPhases.Clear()
317 Вызывает _manifest.Clear()
318 Записывает в _last значение null
319 Записывает в _current значение null
```

<a id="sym-5503"></a>

## GetCurrentConfigurationSnapshot

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 21 · method

```
GetCurrentConfigurationSnapshot()
```

Комментарий исходника

```
<summary>
Returns a configuration profile with the current device settings
</summary>
<returns></returns>
```

<a id="sym-5504"></a>

## ApplyConfiguration

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 28 · method

```
ApplyConfiguration(PlatformConfigurationBase Configuration)
```

Комментарий исходника

```
<summary>
Applies a configuration profile to the device. If required it will reboot the device
</summary>
<param name="Configuration"></param>
<returns>false if applying the config profile fails</returns>
```

<a id="sym-5505"></a>

## ConfigFileExtension

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 42 · method

```
ConfigFileExtension()
```

Комментарий исходника

```
<summary>
Returns the supported platform config file extension
</summary>
<returns></returns>
```

<a id="sym-5506"></a>

## ReadConfiguration

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 49 · method

```
ReadConfiguration(FileReference Location)
```

Комментарий исходника

```
<summary>
Reads the configuration from the passed in file location
</summary>
<param name="Location">An absolute path the to a file with platform configuration</param>
<returns></returns>
```

<a id="sym-5507"></a>

## DeviceConfigurationCache

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 85 · method

```
DeviceConfigurationCache()
```

Границы Ctags · строки 85–88

```
87 Записывает в Instance значение this
```

<a id="sym-5508"></a>

## ConfigurationCacheKey

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 99 · method

```
ConfigurationCacheKey(UnrealTargetPlatform Platform, string ProjectName, string ProfileName)
```

Границы Ctags · строки 99–104

```
101 Записывает в this.Platform значение Platform
102 Записывает в this.Namespace значение ProjectName
103 Записывает в this.ProfileName значение ProfileName
```

<a id="sym-5509"></a>

## ConfigurationCacheKey

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 106 · method

```
ConfigurationCacheKey(PlatformConfigurationBase Configuration)
```

Границы Ctags · строки 106–111

```
108 Записывает в this.Platform значение Configuration.Platform
109 Записывает в this.Namespace значение Configuration.Namespace
110 Записывает в this.ProfileName значение Configuration.ProfileName
```

<a id="sym-5510"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 113 · method

```
Equals(object Other)
```

AST · строки 113–121

```
115 Объявляет — ConfigurationCacheKey OtherKey = Other as ConfigurationCacheKey;
116 Возвращает OtherKey != null && OtherKey.Platform == Platform && OtherKey.ProfileName == ProfileName && OtherKey.Namespace == Namespace
```

<a id="sym-5511"></a>

## GetHashCode

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 123 · method

```
GetHashCode()
```

AST · строки 123–126

```
125 Возвращает (Platform, Namespace, ProfileName).GetHashCode()
```

<a id="sym-5512"></a>

## CacheConfigurationSnapshot

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 180 · method

```
CacheConfigurationSnapshot(PlatformConfigurationBase Configuration, bool Overwrite = false)
```

AST · строки 180–197

```
182 Под блокировкой — lock (LockObject)
184   Объявляет — ConfigurationCacheKey Key = new ConfigurationCacheKey(Configuration.Platform, "Snapshot", Configuration.ProfileName);
185   Если ConfigurationCache.ContainsKey(Key)
187     Если Overwrite
189       Записывает в ConfigurationCache[Key] значение Configuration
193   Иначе
194     Вызывает ConfigurationCache.Add(Key, Configuration)
```

<a id="sym-5513"></a>

## ClearSnapshot

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 204 · method

```
ClearSnapshot(PlatformConfigurationBase Snapshot)
```

AST · строки 204–211

```
206 Под блокировкой — lock (LockObject)
208   Объявляет — ConfigurationCacheKey Key = new ConfigurationCacheKey(Snapshot);
209   Вызывает ConfigurationCache.Remove(Key)
```

<a id="sym-5514"></a>

## RevertDeviceConfiguration

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.ConfigurableDevice.cs, строка 213 · method

```
RevertDeviceConfiguration(ITargetDevice Device)
```

AST · строки 213–242

```
215 Если Device is IConfigurableDevice ConfigurableDevice
217   Объявляет — var Snapshot = GetConfigurationSnapshot(Device.Platform, Device.Name);
218   Если Snapshot == null
220     Завершает вызов без значения
225   Объявляет — bool bNeedsDisconnect = false;
226   Если !Device.IsConnected
228     Вызывает Device.Connect()
229     Записывает в bNeedsDisconnect значение true
232   Если ConfigurableDevice.ApplyConfiguration(Snapshot)
234     Вызывает ClearSnapshot(Snapshot)
237   Если bNeedsDisconnect
239     Вызывает Device.Disconnect()
```

<a id="sym-5515"></a>

## CanSupportPlatform

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 12 · method

```
CanSupportPlatform(UnrealTargetPlatform Platform)
```

Явное объявление · строки 12–12

```
12 Объявляет член интерфейса IPlatformFirmwareHandler. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5516"></a>

## CanSupportProject

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 14 · method

```
CanSupportProject(string ProjectName)
```

Явное объявление · строки 14–14

```
14 Объявляет член интерфейса IPlatformFirmwareHandler. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5517"></a>

## GetDesiredVersion

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 16 · method

```
GetDesiredVersion(UnrealTargetPlatform Platform, string ProjectName, out string Version)
```

Явное объявление · строки 16–16

```
16 Объявляет член интерфейса IPlatformFirmwareHandler. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5518"></a>

## GetCurrentVersion

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 18 · method

```
GetCurrentVersion(ITargetDevice Device, out string Version)
```

Явное объявление · строки 18–18

```
18 Объявляет член интерфейса IPlatformFirmwareHandler. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5519"></a>

## UpdateDeviceFirmware

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 20 · method

```
UpdateDeviceFirmware(ITargetDevice Device, string Version)
```

Явное объявление · строки 20–20

```
20 Объявляет член интерфейса IPlatformFirmwareHandler. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5520"></a>

## FirmwareValidator

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 34 · method

```
FirmwareValidator()
```

Границы Ctags · строки 34–40

```
36 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
39 Записывает в bEnabled значение bEnabled && (!string.IsNullOrEmpty(FirmwareVersion) || !string.IsNullOrEmpty(ProjectName))
```

<a id="sym-5521"></a>

## TryValidateDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 42 · method

```
TryValidateDevice(ITargetDevice Device, ref string Message)
```

AST · строки 42–56

```
44 Если !string.IsNullOrEmpty(FirmwareVersion)
47   Возвращает TryUpdateFirmware(Device, FirmwareVersion, ref Message)
49 Иначе
49   Если !string.IsNullOrEmpty(ProjectName)
52     Возвращает TryUpdateFirmwareForProject(Device, ProjectName, ref Message)
55 Возвращает true
```

<a id="sym-5522"></a>

## TryUpdateFirmware

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 65 · method

```
TryUpdateFirmware(ITargetDevice Device, string DesiredVersion, ref string Message)
```

AST · строки 65–137

```
67 Защищённый блок — try
69   Если !IDeviceValidator.EnsureConnection(Device, ref Message)
71     Возвращает false
74   Если Device.Platform == null
76     Вызывает Log.Warning("Cannot update firmware for device because the platform value is null. Was the device mocked?")
77     Возвращает false
80   Если string.IsNullOrEmpty(DesiredVersion)
82     Вызывает Log.Warning("Cannot apply a null or empty firmware version to the device")
83     Возвращает false
86   Объявляет — UnrealTargetPlatform Platform = Device.Platform.Value;
88   Объявляет — IPlatformFirmwareHandler Handler = GetRequiredPlatformFirmwareHandler(Platform);
89   Если Handler == null
91     Вызывает Log.Info("Cannot find an IPlatformFirmwareHandler that supports {Platform}. Has one been implemented? Skipping firmware update", Platform)
92     Возвращает true
95   Объявляет — string CurrentVersion;
96   Если !Handler.GetCurrentVersion(Device, out CurrentVersion)
98     Вызывает Log.Warning("Failed to retrieve current firmware version")
99     Возвращает false
102   Если !CurrentVersion.Equals(DesiredVersion, StringComparison.OrdinalIgnoreCase)
104     Если !Handler.UpdateDeviceFirmware(Device, DesiredVersion)
106       Записывает в Message значение $"Failed to update device's firmware to version {DesiredVersion}"
107       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
108       Возвращает false
111     Иначе
112       Вызывает Log.Info("Successfully updated {DeviceName} to new firmware version {DesiredVersion}", Device.Name, DesiredVersion)
116   Иначе
117     Вызывает Log.Info("Current firmware version {CurrentVersion} matches desired version {DesiredVersion}. Skipping firmware update", CurrentVersion, DesiredVersion)
120   Возвращает true
122   Обработчик исключения — catch(Exception Ex)
124     Объявляет — string ErrorMessage = $"Encountered an {Ex.GetType()} while attempting to update firmware. {Ex}";
125     Если Ex is DeviceException
127       Записывает в Message значение ErrorMessage
128       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
131     Иначе
132       Вызывает Log.Warning(ErrorMessage)
135     Возвращает false
```

<a id="sym-5523"></a>

## TryUpdateFirmwareForProject

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 146 · method

```
TryUpdateFirmwareForProject(ITargetDevice Device, string ProjectName, ref string Message)
```

AST · строки 146–201

```
148 Защищённый блок — try
150   Если !IDeviceValidator.EnsureConnection(Device, ref Message)
152     Возвращает false
155   Если Device.Platform == null
157     Вызывает Log.Warning("Cannot update firmware for device {Device} because the platform value is null. Was the device mocked?")
158     Возвращает false
161   Если string.IsNullOrEmpty(ProjectName)
163     Вызывает Log.Warning("Cannot use a null or empty project to determine desired firmware version")
164     Возвращает false
167   Объявляет — UnrealTargetPlatform Platform = Device.Platform.Value;
169   Объявляет — IPlatformFirmwareHandler Handler = GetRequiredPlatformFirmwareHandler(Platform, ProjectName);
171   Если Handler == null
173     Вызывает Log.Info("Cannot find an IPlatformFirmwareHandler that supports {Platform} and {Project}. Has one been implemented? Skipping firmware update", Platform, ProjectName)
174     Возвращает true
177   Объявляет — string DesiredVersion;
178   Если !Handler.GetDesiredVersion(Platform, ProjectName, out DesiredVersion)
180     Вызывает Log.Warning("{Handler} failed to find a desired firmware version for {Platform} and {Project}", Handler.GetType(), Platform, ProjectName)
181     Возвращает false
184   Возвращает TryUpdateFirmware(Device, DesiredVersion, ref Message)
186   Обработчик исключения — catch (Exception Ex)
188     Объявляет — string ErrorMessage = $"Encountered an {Ex.GetType()} while attempting to update firmware. {Ex}";
189     Если Ex is DeviceException
191       Записывает в Message значение ErrorMessage
192       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
195     Иначе
196       Вызывает Log.Warning(ErrorMessage)
199     Возвращает false
```

<a id="sym-5524"></a>

## GetRequiredPlatformFirmwareHandler

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 204 · method

```
GetRequiredPlatformFirmwareHandler(UnrealTargetPlatform Platform)
```

AST · строки 204–209

```
206 Возвращает Utils.InterfaceHelpers.FindImplementations<IPlatformFirmwareHandler>(true) .Where(Handler => Handler.CanSupportPlatform(Platform)) .FirstOrDefault()
```

<a id="sym-5525"></a>

## GetRequiredPlatformFirmwareHandler

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceFirmwareValidator.cs, строка 212 · method

```
GetRequiredPlatformFirmwareHandler(UnrealTargetPlatform Platform, string ProjectName)
```

AST · строки 212–217

```
214 Возвращает Utils.InterfaceHelpers.FindImplementations<IPlatformFirmwareHandler>(true) .Where(Handler => Handler.CanSupportPlatform(Platform) && Handler.CanSupportProject(ProjectName)) .FirstOrDefault()
```

<a id="sym-5526"></a>

## DeviceLoginValidator

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceLoginValidator.cs, строка 16 · method

```
DeviceLoginValidator()
```

Границы Ctags · строки 16–19

```
18 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
```

<a id="sym-5527"></a>

## TryValidateDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceLoginValidator.cs, строка 21 · method

```
TryValidateDevice(ITargetDevice Device, ref string Message)
```

AST · строки 21–48

```
23 Если !IDeviceValidator.EnsureConnection(Device, ref Message)
25   Возвращает false
28 Если Device is IOnlineServiceLogin DeviceLogin
30   Вызывает Log.Info("Verifying device login...")
31   Если DeviceLogin.VerifyLogin()
33     Вызывает Log.Info("User signed-in")
34     Возвращает true
37   Иначе
38     Записывает в Message значение "Unable to secure login to an online platform account on device!"
39     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
40     Возвращает false
44 Иначе
45   Вызывает Log.Verbose("{Platform} does not implement IOnlineServiceLogin, skipping login validation.", Device.Platform.Value)
46   Возвращает true
```

<a id="sym-5528"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 60 · method

```
ToString()
```

AST · строки 60–63

```
62 Возвращает string.Format("{0} @ {1}. Platform={2} Model={3}", Name, Address, Platform, string.IsNullOrEmpty(Model) ? "Unspecified" : Model)
```

<a id="sym-5529"></a>

## IsIdentity

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 89 · method

```
IsIdentity()
```

AST · строки 89–95

```
91 Возвращает (PerfSpec == EPerfSpec.Unspecified) && (Model == string.Empty) && (DeviceName == string.Empty) && (Tags == null || !Tags.Any())
```

<a id="sym-5530"></a>

## Check

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 101 · method

```
Check(ITargetDevice Device)
```

AST · строки 101–104

```
103 Возвращает Platform == Device.Platform && (IsIdentity() || this == DevicePool.Instance.GetConstraint(Device))
```

<a id="sym-5531"></a>

## Check

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 106 · method

```
Check(DeviceDefinition DeviceDef)
```

AST · строки 106–136

```
108 Если Platform != DeviceDef.Platform
110   Возвращает false
113 Если IsIdentity()
115   Возвращает true
118 Объявляет — bool ModelMatch = Model == string.Empty ? true : Model.Equals(DeviceDef.Model, StringComparison.InvariantCultureIgnoreCase);
119 Объявляет — bool PerfMatch = (PerfSpec == EPerfSpec.Unspecified) ? true : PerfSpec == DeviceDef.PerfSpec;
120 Объявляет — bool NameMatch = DeviceName == string.Empty ? true : DeviceName.Equals(DeviceDef.Name, StringComparison.InvariantCultureIgnoreCase);
123 Объявляет — bool TagMatch = Tags == null || ((Tags.RequiredTags == null || Tags.RequiredTags.Count == 0) && (Tags.BlockedTags == null || Tags.BlockedTags.Count == 0));
127 Если !TagMatch
130   Объявляет — bool bHasRequiredTags = Tags.RequiredTags == null || Tags.RequiredTags.All(Tag => DeviceDef.Tags.Contains(Tag, StringComparer.OrdinalIgnoreCase));
131   Объявляет — bool bHasNoBlockedTags = Tags.BlockedTags == null || !DeviceDef.Tags.Any(Tag => Tags.BlockedTags.Contains(Tag, StringComparer.OrdinalIgnoreCase));
132   Записывает в TagMatch значение bHasRequiredTags && bHasNoBlockedTags
135 Возвращает ModelMatch && PerfMatch && NameMatch && TagMatch
```

<a id="sym-5532"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 138 · method

```
Equals(UnrealDeviceTargetConstraint Other)
```

AST · строки 138–159

```
140 Если ReferenceEquals(Other, null)
142   Выбрасывает исключение — throw new AutomationException("Comparing null target constraint");
145 Если ReferenceEquals(this, Other)
147   Возвращает true
150 Объявляет — bool bNullTags = Other.Tags == null && Tags == null;
151 Объявляет — bool bMatchingTags = Other.Tags != null && Other.Tags.Equals(Tags);
152 Объявляет — bool bNullEmptyTags = (Other.Tags == null && Tags != null && !Tags.Any()) || (Other.Tags != null && !Other.Tags.Any() && Tags == null);
154 Возвращает Other.Platform == Platform && Other.Model.Equals(Model, StringComparison.InvariantCultureIgnoreCase) && Other.DeviceName.Equals(DeviceName, StringComparison.InvariantCultureIgnoreCase) && Other.PerfSpec == PerfSpec && (bNullTags || bMatchingTags || bNullEmptyTags)
```

<a id="sym-5533"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 161 · method

```
Equals(object Obj)
```

AST · строки 161–179

```
163 Если ReferenceEquals(Obj, null)
165   Выбрасывает исключение — throw new AutomationException("Comparing null target constraint");
168 Если ReferenceEquals(this, Obj)
170   Возвращает true
173 Если Obj.GetType() != typeof(UnrealDeviceTargetConstraint)
175   Возвращает false
178 Возвращает Equals((UnrealDeviceTargetConstraint)Obj)
```

<a id="sym-5534"></a>

## operator ==

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 181 · method

```
operator ==(UnrealDeviceTargetConstraint C1, UnrealDeviceTargetConstraint C2)
```

Границы Ctags · строки 181–189

```
183 Если ReferenceEquals(C1, null) || ReferenceEquals(C2, null)
185   Выбрасывает исключение — throw new AutomationException("Comparing null target constraint");
188 Возвращает C1.Equals(C2)
```

<a id="sym-5535"></a>

## operator !=

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 191 · method

```
operator !=(UnrealDeviceTargetConstraint C1, UnrealDeviceTargetConstraint C2)
```

Границы Ctags · строки 191–194

```
193 Возвращает !(C1 == C2)
```

<a id="sym-5536"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 196 · method

```
ToString()
```

AST · строки 196–216

```
198 Объявляет — string Value = Platform.ToString();
199 Если PerfSpec != EPerfSpec.Unspecified
201   Записывает в Value значение string.Format("{0}:{1}", Value, PerfSpec.ToString())
203 Если Model != string.Empty
205   Записывает в Value значение string.Format("{0}:{1}", Value, Model)
207 Если DeviceName != string.Empty
209   Записывает в Value значение string.Format("{0}:{1}", Value, DeviceName)
211 Если Tags != null && Tags.Any()
213   Записывает в Value значение string.Format("{0}:{1}", Value, Tags.ToString())
215 Возвращает Value
```

<a id="sym-5537"></a>

## FormatWithIdentifier

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 222 · method

```
FormatWithIdentifier()
```

AST · строки 222–225

```
224 Возвращает string.Format("{0}:{1}", Platform, Model == string.Empty ? PerfSpec.ToString() : Model)
```

<a id="sym-5538"></a>

## GetHashCode

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 227 · method

```
GetHashCode()
```

AST · строки 227–230

```
229 Возвращает ToString().GetHashCode()
```

<a id="sym-5539"></a>

## ProblemDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 238 · method

```
ProblemDevice(string Name, UnrealTargetPlatform Platform)
```

Границы Ctags · строки 238–242

```
240 Записывает в this.Name значение Name
241 Записывает в this.Platform значение Platform
```

<a id="sym-5540"></a>

## DevicePool

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 389 · method

```
DevicePool()
```

Границы Ctags · строки 389–402

```
391 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
393 Под блокировкой — lock (LockObject)
396   Вызывает AddLocalDevices(2)
397   Вызывает InitializeReservationServices()
400 Обновляет SkipInstall операцией |= с Globals.Params.ParseParams("SkipInstall", "SkipCopy", "SkipDeploy")
401 Обновляет FullClean операцией |= с Globals.Params.ParseParam("FullClean")
```

<a id="sym-5541"></a>

## ~DevicePool

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 406 · method

```
~DevicePool()
```

Границы Ctags · строки 406–409

```
408 Вызывает Dispose(false)
```

<a id="sym-5542"></a>

## Shutdown

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 414 · method

```
Shutdown()
```

AST · строки 414–418

```
416 Вызывает Instance?.Dispose()
417 Записывает в Instance значение null
```

<a id="sym-5543"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 420 · method

```
Dispose()
```

AST · строки 420–424

```
422 Вызывает Dispose(true)
423 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-5544"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 430 · method

```
Dispose(bool disposing)
```

AST · строки 430–465

```
432 Если bDisposed
434   Завершает вызов без значения
437 Под блокировкой — lock (LockObject)
439   Если disposing
442     Перебор — foreach (ITargetDevice LocalDevice in LocalDevices)
444       Вызывает DeviceConfigurationCache.Instance.RevertDeviceConfiguration(LocalDevice)
445       Вызывает LocalDevice.Dispose()
449     Перебор — foreach (IDeviceReservationService Service in ReservationServices)
451       Вызывает Service.Dispose()
455     Вызывает CleanupDevices(UsedPlatforms)
457     Вызывает AvailableDevices.Clear()
458     Вызывает ClaimedDevices.Clear()
459     Вызывает ReservationServices.Clear()
460     Вызывает UnprovisionedDevices.Clear()
464 Записывает в bDisposed значение true
```

<a id="sym-5545"></a>

## GetAvailableDeviceCount

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 472 · method

```
GetAvailableDeviceCount(UnrealDeviceTargetConstraint Constraint, Func<ITargetDevice, bool> Validate = null)
```

AST · строки 472–479

```
474 Под блокировкой — lock (LockObject)
476   Возвращает AvailableDevices.Where(D => Validate == null ? Constraint.Check(D) : Validate(D)).Count() + UnprovisionedDevices.Where(D => Constraint.Check(D)).Count()
```

<a id="sym-5546"></a>

## GetTotalDeviceCount

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 485 · method

```
GetTotalDeviceCount(UnrealDeviceTargetConstraint Constraint, Func<ITargetDevice, bool> Validate = null)
```

AST · строки 485–492

```
487 Под блокировкой — lock (LockObject)
489   Возвращает AvailableDevices.Union(ClaimedDevices).Where(D => Validate == null ? Constraint.Check(D) : Validate(D)).Count() + UnprovisionedDevices.Where(D => Constraint.Check(D)).Count()
```

<a id="sym-5547"></a>

## GetConstraint

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 494 · method

```
GetConstraint(ITargetDevice Device)
```

AST · строки 494–502

```
496 Если !Constraints.ContainsKey(Device)
498   Выбрасывает исключение — throw new AutomationException("Device pool has no contstaint for {0} (device was likely released)", Device);
501 Возвращает Constraints[Device]
```

<a id="sym-5548"></a>

## SetLocalOptions

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 504 · method

```
SetLocalOptions(string InLocalTemp, bool InUniqueTemps = false, string InDeviceURL = "")
```

AST · строки 504–508

```
506 Записывает в LocalTempDir значение InLocalTemp
507 Записывает в Legacy_DeviceURL значение InDeviceURL
```

<a id="sym-5549"></a>

## AddLocalDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 510 · method

```
AddLocalDevices(int MaxCount)
```

AST · строки 510–513

```
512 Вызывает AddLocalDevices(MaxCount, BuildHostPlatform.Current.Platform)
```

<a id="sym-5550"></a>

## AddLocalDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 515 · method

```
AddLocalDevices(int MaxCount, UnrealTargetPlatform LocalPlatform)
```

AST · строки 515–526

```
517 Объявляет — int NumDevices = GetAvailableDeviceCount(new UnrealDeviceTargetConstraint(LocalPlatform));
519 Цикл — for (int i = NumDevices; i < MaxCount; i++)
521   Объявляет — DeviceDefinition Def = new DeviceDefinition();
522   Записывает в Def.Name значение string.Format("LocalDevice{0}", i + LocalDeviceIndex)
523   Записывает в Def.Platform значение LocalPlatform
524   Вызывает UnprovisionedDevices.Add(Def)
```

<a id="sym-5551"></a>

## AddVirtualDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 528 · method

```
AddVirtualDevices(int MaxCount)
```

AST · строки 528–550

```
530 Объявляет — UnrealTargetPlatform LocalPlat = BuildHostPlatform.Current.Platform;
532 Объявляет — IEnumerable<IVirtualLocalDevice> VirtualDevices = Gauntlet.Utils.InterfaceHelpers.FindImplementations<IVirtualLocalDevice>() .Where(F => F.CanRunVirtualFromPlatform(LocalPlat));
535 Перебор — foreach (IVirtualLocalDevice Device in VirtualDevices)
537   Объявляет — UnrealTargetPlatform? DevicePlatform = Device.GetPlatform();
538   Если DevicePlatform != null
540     Объявляет — int NumDevices = GetAvailableDeviceCount(new UnrealDeviceTargetConstraint(DevicePlatform));
541     Цикл — for (int i = NumDevices; i < MaxCount; i++)
543       Объявляет — DeviceDefinition Def = new DeviceDefinition();
544       Записывает в Def.Name значение string.Format("Virtual{0}{1}", DevicePlatform.ToString(), i)
545       Записывает в Def.Platform значение DevicePlatform ?? BuildHostPlatform.Current.Platform
546       Вызывает UnprovisionedDevices.Add(Def)
```

<a id="sym-5552"></a>

## AddDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 558 · method

```
AddDevices(UnrealTargetPlatform DefaultPlatform, string InputReference, bool ObeyConstraints = true)
```

AST · строки 558–714

```
560 Под блокировкой — lock (LockObject)
562   Объявляет — List<ITargetDevice> NewDevices = new List<ITargetDevice>();
564   Объявляет — int SlashIndex = InputReference.IndexOf("\\") >= 0 ? InputReference.IndexOf("\\") : InputReference.IndexOf("/");
566   Объявляет — bool PossibleFileName = InputReference.IndexOfAny(Path.GetInvalidPathChars()) < 0 && (InputReference.IndexOf(":") == -1 || (InputReference.IndexOf(":") == SlashIndex - 1));
569   Если PossibleFileName && File.Exists(InputReference)
571     Вызывает Log.Info("Adding devices from {Reference}", InputReference)
572     Объявляет — List<DeviceDefinition> DeviceDefinitions = JsonSerializer.Deserialize<List<DeviceDefinition>>( File.ReadAllText(InputReference), new JsonSerializerOptions { PropertyNameCaseInsensitive = true } );
577     Перебор — foreach (DeviceDefinition Def in DeviceDefinitions)
579       Вызывает Log.Info("Adding {DeviceDetails}", Def)
582       Если Def.Platform == null
584         Записывает в Def.Platform значение Def.Type
588       Если string.IsNullOrEmpty(Def.Available) == false && ObeyConstraints
591         Если String.Compare(Def.Available, "disabled", true) == 0
593           Вызывает Log.Info("Skipping {DeviceName} due to being disabled", Def.Name)
594           Переходит к следующей итерации — continue;
598         Объявляет — Match M = Regex.Match(Def.Available, @"(\d{1,2}:\d\d)\s*-\s*(\d{1,2}:\d\d)");
600         Если M.Success
602           Объявляет — DateTime From, To;
604           Если DateTime.TryParse(M.Groups[1].Value, out From) && DateTime.TryParse(M.Groups[2].Value, out To)
608             Если To < From
610               Записывает в To значение To.AddDays(1)
615             Если From > DateTime.Now
617               Записывает в From значение From.AddDays(-1)
618               Записывает в To значение To.AddDays(-1)
621             Если DateTime.Now < From || DateTime.Now > To
623               Вызывает Log.Info("Skipping {DeviceName} due to availability constraint {Constraint}", Def.Name, Def.Available)
624               Переходит к следующей итерации — continue;
628           Иначе
629             Вызывает Log.Warning("Failed to parse availability {Constraint} for {DeviceName}", Def.Available, Def.Name)
634       Записывает в Def.RemoveOnShutdown значение true
636       Если Def.Platform == null
638         Записывает в Def.Platform значение DefaultPlatform
641       Вызывает UnprovisionedDevices.Add(Def)
645     Записывает в UnprovisionedDevices значение UnprovisionedDevices.OrderBy(D => Guid.NewGuid()).ToList()
648   Иначе
649     Если string.IsNullOrEmpty(InputReference) == false
651       Объявляет — string[] DevicesList = InputReference.Split(',');
653       Объявляет — int UserDeviceIndex = 0;
654       Перебор — foreach (string DeviceRef in DevicesList)
658         Объявляет — Match M = Regex.Match(DeviceRef, @"(.+?):(.+)");
660         Объявляет — UnrealTargetPlatform DevicePlatform = DefaultPlatform;
661         Объявляет — string DeviceAddress = DeviceRef;
662         Объявляет — string Model = string.Empty;
665         Объявляет — bool IsDesktop = DevicePlatform.IsInGroup(UnrealPlatformGroup.Desktop);
666         Объявляет — bool ReservationsEnabled = ReservationServices.Count > 0;
667         Объявляет — bool ServicesCanSupportThisPlatform = ReservationsEnabled && ReservationServices.Where(Service => Service.CanSupportDeviceConstraint(new UnrealDeviceTargetConstraint(DevicePlatform))).Any();
669         Объявляет — bool DeviceServiceEnabled = ServicesCanSupportThisPlatform;
671         Если !IsDesktop && DeviceRef.Equals("default", StringComparison.OrdinalIgnoreCase) && DeviceServiceEnabled
673           Переходит к следующей итерации — continue;
676         Если M.Success
678           Если !UnrealTargetPlatform.TryParse(M.Groups[1].ToString(), out DevicePlatform)
680             Выбрасывает исключение — throw new AutomationException("platform {0} is not a recognized device type", M.Groups[1].ToString());
683           Записывает в DeviceAddress значение M.Groups[2].ToString()
686           Если DeviceAddress.Contains("|")
688             Объявляет — string[] Components = DeviceAddress.Split(new char[] { '|' });
689             Записывает в DeviceAddress значение Components[0]
690             Записывает в Model значение Components[1]
695         Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Added device {Platform}:{Address} to pool", DevicePlatform, DeviceAddress)
696         Объявляет — DeviceDefinition Def = new DeviceDefinition();
697         Записывает в Def.Address значение DeviceAddress
698         Записывает в Def.Name значение DeviceAddress
699         Записывает в Def.Platform значение DevicePlatform
700         Записывает в Def.Model значение Model
701         Если Def.Name.Equals("default", StringComparison.OrdinalIgnoreCase)
703           Вызывает UnprovisionedDevices.Add(Def)
706         Иначе
708           Вызывает UnprovisionedDevices.Insert(UserDeviceIndex++, Def)
```

<a id="sym-5553"></a>

## RegisterDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 720 · method

```
RegisterDevices(IEnumerable<ITargetDevice> InDevices)
```

AST · строки 720–726

```
722 Под блокировкой — lock (LockObject)
724   Записывает в AvailableDevices значение AvailableDevices.Union(InDevices).ToList()
```

<a id="sym-5554"></a>

## RegisterDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 733 · method

```
RegisterDevice(ITargetDevice Device, UnrealDeviceTargetConstraint Constraint = null)
```

AST · строки 733–751

```
735 Под блокировкой — lock (LockObject)
737   Если AvailableDevices.Contains(Device)
739     Выбрасывает исключение — throw new Exception("Device already registered!");
742   Записывает в Constraints[Device] значение Constraint ?? new UnrealDeviceTargetConstraint(Device.Platform.Value)
743   Вызывает UsedPlatforms.Add(Device.Platform)
744   Вызывает AvailableDevices.Add(Device)
746   Если Log.IsVerbose
748     Записывает в Device.RunOptions значение Device.RunOptions & ~CommandUtils.ERunOptions.NoLoggingOfRunCommand
```

<a id="sym-5555"></a>

## EnumerateDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 756 · method

```
EnumerateDevices(UnrealTargetPlatform Platform, Func<ITargetDevice, bool> Predicate)
```

AST · строки 756–759

```
758 Вызывает EnumerateDevices(new UnrealDeviceTargetConstraint(Platform), Predicate)
```

<a id="sym-5556"></a>

## EnumerateDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 761 · method

```
EnumerateDevices(UnrealDeviceTargetConstraint Constraint, Func<ITargetDevice, bool> Predicate)
```

AST · строки 761–839

```
763 Под блокировкой — lock (LockObject)
765   Объявляет — List<ITargetDevice> Selection = new List<ITargetDevice>();
767   Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, $"Enumerating devices for constraint {Constraint}")
769   Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, $"   Available devices:")
770   Вызывает AvailableDevices.ForEach(D => Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, $"      {D.Platform}:{D.Name}"))
772   Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, $"   Unprovisioned devices:")
773   Вызывает UnprovisionedDevices.ForEach(D => Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, $"      {D}"))
776   Объявляет — var MatchingProvisionedDevices = AvailableDevices.Where(D => Constraint.Check(D)).ToList();
777   Объявляет — var MatchingUnprovisionedDevices = UnprovisionedDevices.Where(D => Constraint.Check(D)).ToList();
779   Объявляет — bool OutOfDevices = false;
780   Объявляет — bool ContinuePredicate = true;
782   Тело цикла — do
787     Объявляет — ITargetDevice NextDevice = MatchingProvisionedDevices.FirstOrDefault();
789     Цикл с условием — while (NextDevice != null && ContinuePredicate)
791       Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, "Checking {DeviceName} against predicate", NextDevice.Name)
792       Вызывает MatchingProvisionedDevices.Remove(NextDevice)
793       Записывает в ContinuePredicate значение Predicate(NextDevice)
795       Записывает в NextDevice значение MatchingProvisionedDevices.FirstOrDefault()
798     Если ContinuePredicate
801       Записывает в OutOfDevices значение MatchingUnprovisionedDevices.Count() == 0
803       Объявляет — DeviceDefinition NextDeviceDef = MatchingUnprovisionedDevices.FirstOrDefault();
805       Если NextDeviceDef != null
807         Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, "Provisioning device {DeviceName} for the pool", NextDeviceDef.Name)
811         Объявляет — ITargetDevice NewDevice = CreateAndRegisterDeviceFromDefinition(NextDeviceDef, Constraint);
813         Вызывает MatchingUnprovisionedDevices.Remove(NextDeviceDef)
814         Вызывает UnprovisionedDevices.Remove(NextDeviceDef)
816         Если NewDevice != null
818           Вызывает MatchingProvisionedDevices.Add(NewDevice)
819           Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, "Added device {DeviceName} to pool", NewDevice.Name)
822         Иначе
823           Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to provision {DeviceName}", NextDeviceDef.Name)
825           Если FailedProvisions.Contains(NextDeviceDef) == false
827             Вызывает FailedProvisions.Add(NextDeviceDef)
832       Иначе
833         Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Pool ran out of devices of type {Constraint}!", Constraint)
834         Записывает в OutOfDevices значение true
782   Условие продолжения — OutOfDevices == false && ContinuePredicate
```

<a id="sym-5557"></a>

## ClaimDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 847 · method

```
ClaimDevices(IEnumerable<ITargetDevice> DeviceList)
```

AST · строки 847–864

```
849 Под блокировкой — lock (LockObject)
852   Если ClaimedDevices.Intersect(DeviceList).Count() > 0
854     Возвращает false
858   Записывает в AvailableDevices значение AvailableDevices.Where(D => DeviceList.Contains(D) == false).ToList()
860   Вызывает ClaimedDevices.AddRange(DeviceList)
861   Вызывает DeviceList.All(D => UsedPlatforms.Add(D.Platform))
863 Возвращает true
```

<a id="sym-5558"></a>

## ReserveDevicesFromService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 866 · method

```
ReserveDevicesFromService(Dictionary<UnrealDeviceTargetConstraint, int> DeviceTypes, IDeviceReservationService.Options Options = null)
```

AST · строки 866–917

```
869 Объявляет — List<UnrealDeviceTargetConstraint> RequiredDeviceConstraints = DeviceTypes .SelectMany(KVP => Enumerable.Repeat(KVP.Key, KVP.Value)) .ToList();
874 Объявляет — Dictionary<IDeviceReservationService, List<UnrealDeviceTargetConstraint>> ServiceMapping = new();
875 Перебор — foreach (UnrealDeviceTargetConstraint Constraint in RequiredDeviceConstraints)
877   Перебор — foreach (IDeviceReservationService Service in ReservationServices)
879     Если Service.CanSupportDeviceConstraint(Constraint)
881       Если ServiceMapping.ContainsKey(Service)
883         Вызывает ServiceMapping[Service].Add(Constraint)
886       Иначе
887         Вызывает ServiceMapping.Add(Service, new List<UnrealDeviceTargetConstraint> { Constraint })
894 Объявляет — List<UnrealDeviceTargetConstraint> DevicesWithService = ServiceMapping.Values.SelectMany(Constraint => Constraint).ToList();
895 Объявляет — List<UnrealDeviceTargetConstraint> DevicesLackingService = RequiredDeviceConstraints.Except(DevicesWithService).ToList();
897 Если DevicesLackingService.Any()
899   Объявляет — string Message = "No enabled reservation services were capable of supporting the following constraints:\n";
900   Обновляет Message операцией += с string.Join("\n\t", DevicesLackingService)
901   Обновляет Message операцией += с "\nThe following reservation services were available:\n"
902   Обновляет Message операцией += с string.Join("\n\t", ReservationServices.Select(Service => Service.GetType().Name))
903   Обновляет Message операцией += с "\nEnsure your environment is configured to enable any necessary services."
904   Выбрасывает исключение — throw new AutomationException(Message);
907 Перебор — foreach (var ReservationPair in ServiceMapping)
909   Если !ReservationPair.Key.ReserveDevicesFromService(ReservationPair.Value, Options)
911     Вызывает Log.Info("Failed to reserve all devices from service. See above log for details")
912     Возвращает false
916 Возвращает true
```

<a id="sym-5559"></a>

## ReportDeviceError

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 922 · method

```
ReportDeviceError(ITargetDevice Device, string ErrorMessage)
```

AST · строки 922–932

```
924 Если TryGetDevicesReservationService(Device, out IDeviceReservationService Service)
926   Вызывает Service.ReportDeviceError(Device.Name, ErrorMessage)
929 Иначе
930   Вызывает Log.Verbose("{Device} was not reserved by a service! Ignoring error report.")
```

<a id="sym-5560"></a>

## ReleaseDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 939 · method

```
ReleaseDevices(IEnumerable<ITargetDevice> DeviceList, IDeviceReservationService.Options ServiceOptions = null)
```

AST · строки 939–973

```
941 Если DeviceList == null || !DeviceList.Any()
943   Завершает вызов без значения
946 Под блокировкой — lock (LockObject)
948   Объявляет — List<ITargetDevice> KeepList = new List<ITargetDevice>();
949   Перебор — foreach (ITargetDevice Device in DeviceList)
951     Если LocalDevices.Contains(Device)
953       Вызывает DeviceConfigurationCache.Instance.RevertDeviceConfiguration(Device)
954       Вызывает KeepList.Add(Device)
956     Иначе
956       Если TryGetDevicesReservationService(Device, out IDeviceReservationService Service)
958         Вызывает Service.ReleaseDevices([Device], ServiceOptions)
961       Иначе
962         Вызывает Log.Info("Attempted to release an unregistered device. Ensure the device is registered with DevicePool.Instance.RegisterDevice first.")
967   Записывает в AvailableDevices значение AvailableDevices.Where(Device => !DeviceList.Contains(Device)).ToList()
968   Записывает в ClaimedDevices значение ClaimedDevices.Where(Device => !DeviceList.Contains(Device)).ToList()
971   Вызывает KeepList.ForEach(D => { AvailableDevices.Remove(D); AvailableDevices.Insert(0, D); })
```

<a id="sym-5561"></a>

## CheckAvailableDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 978 · method

```
CheckAvailableDevices(Dictionary<UnrealDeviceTargetConstraint, int> RequiredDevices, IReadOnlyCollection<ProblemDevice> ProblemDevices = null, bool UseServiceDevices = true)
```

AST · строки 978–1061

```
980 Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> AvailableDeviceTypes = new Dictionary<UnrealDeviceTargetConstraint, int>();
981 Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> TotalDeviceTypes = new Dictionary<UnrealDeviceTargetConstraint, int>();
988 Перебор — foreach (var PlatformRequirement in RequiredDevices)
990   Объявляет — UnrealDeviceTargetConstraint Constraint = PlatformRequirement.Key;
992   Объявляет — Func<ITargetDevice, bool> Validate = (ITargetDevice Device) => { if (!Constraint.Check(Device)) { return false; } if (ProblemDevices == null) { return true; } foreach (ProblemDevice PDevice in ProblemDevices) { if (PDevice.Platform == Device.Platform && PDevice.Name == Device.Name) { return false; } } return true; };
1015   Записывает в AvailableDeviceTypes[Constraint] значение DevicePool.Instance.GetAvailableDeviceCount(Constraint, Validate)
1016   Записывает в TotalDeviceTypes[Constraint] значение DevicePool.Instance.GetTotalDeviceCount(Constraint, Validate)
1019   Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, "{Constraint}: {Platform} devices required. Total:{Total}, Available:{Available}", Constraint, PlatformRequirement.Value, TotalDeviceTypes[PlatformRequirement.Key], AvailableDeviceTypes[PlatformRequirement.Key])
1025 Объявляет — var TooFewTotalDevices = RequiredDevices.Where(KP => TotalDeviceTypes[KP.Key] < RequiredDevices[KP.Key]).Select(KP => KP.Key);
1026 Объявляет — var TooFewCurrentDevices = RequiredDevices.Where(KP => AvailableDeviceTypes[KP.Key] < RequiredDevices[KP.Key]).Select(KP => KP.Key);
1028 Объявляет — var Devices = TooFewTotalDevices.Concat(TooFewCurrentDevices);
1031 Если UseServiceDevices && (TooFewTotalDevices.Count() > 0 || TooFewCurrentDevices.Count() > 0)
1033   Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> DeviceCounts = new Dictionary<UnrealDeviceTargetConstraint, int>();
1034   Вызывает Devices.ToList().ForEach(Platform => DeviceCounts[Platform] = RequiredDevices[Platform])
1036   Если !ReserveDevicesFromService(DeviceCounts)
1038     Возвращает false
1042 Иначе
1044   Если TooFewTotalDevices.Count() > 0
1046     Объявляет — var MissingDeviceStrings = TooFewTotalDevices.Select(D => string.Format("Not enough devices of type {0} exist for test. ({1} required, {2} available)", D, RequiredDevices[D], AvailableDeviceTypes[D]));
1047     Вызывает Log.Error(KnownLogEvents.Gauntlet_DeviceEvent, string.Join("\n", MissingDeviceStrings))
1048     Выбрасывает исключение — throw new AutomationException("Not enough devices available");
1052   Если TooFewCurrentDevices.Count() > 0
1054     Объявляет — var MissingDeviceStrings = TooFewCurrentDevices.Select(D => string.Format("Not enough devices of type {0} available for test. ({1} required, {2} available)", D, RequiredDevices[D], AvailableDeviceTypes[D]));
1055     Вызывает Log.Verbose(KnownLogEvents.Gauntlet_DeviceEvent, string.Join("\n", MissingDeviceStrings))
1056     Возвращает false
1060 Возвращает true
```

<a id="sym-5562"></a>

## CreateAndRegisterDeviceFromDefinition

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1068 · method

```
CreateAndRegisterDeviceFromDefinition(DeviceDefinition Def, UnrealDeviceTargetConstraint Constraint, IDeviceReservationService Service = null, IDeviceFactory Factory = null)
```

AST · строки 1068–1158

```
1071 Объявляет — ITargetDevice NewDevice = null;
1073 Если Factory == null
1075   Записывает в Factory значение InterfaceHelpers.FindImplementations<IDeviceFactory>() .Where(F => F.CanSupportPlatform(Def.Platform)) .FirstOrDefault()
1080 Если Factory == null
1082   Выбрасывает исключение — throw new AutomationException("No IDeviceFactory implementation that supports {0}", Def.Platform);
1085 Защищённый блок — try
1087   Объявляет — bool IsDesktop = Def.Platform != null && UnrealBuildTool.Utils.GetPlatformsInClass(UnrealPlatformClass.Desktop).Contains(Def.Platform!.Value);
1089   Объявляет — string ClientTempDir = GetCleanCachePath(Def);
1091   Если IsDesktop
1093     Записывает в NewDevice значение Factory.CreateDevice(Def.Name, ClientTempDir)
1096   Иначе
1097     Записывает в NewDevice значение Factory.CreateDevice(Def.Address, ClientTempDir, Def.DeviceData)
1100   Если NewDevice == null
1102     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Failed to create device {DeviceName}. Device could not be connected.", Def.Name)
1103     Возвращает null
1106   Если NewDevice.IsAvailable == false
1108     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Assigned device {DeviceName} reports unavailable. Requesting a forced disconnect", NewDevice.Name)
1109     Вызывает NewDevice.Disconnect(true)
1111     Если NewDevice.IsAvailable == false
1113       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Assigned device {DeviceName} still unavailable. Requesting a reboot", NewDevice.Name)
1114       Вызывает NewDevice.Reboot()
1119   Объявляет — string Message = string.Empty;
1120   Если !TryValidateDeviceRequirements(NewDevice, ref Message)
1122     Если !string.IsNullOrEmpty(Message)
1124       Если Service != null
1126         Вызывает Service.ReportDeviceError(Def.Name, Message)
1129     Вызывает Log.Info("\nSkipping device.")
1130     Возвращает null
1133   Под блокировкой — lock (LockObject)
1135     Если NewDevice != null
1137       Вызывает RegisterDevice(NewDevice, Constraint)
1141   Обработчик исключения — catch (Exception Ex)
1143     Объявляет — string WarningMessage = $"Failed to create device {Def.Name}. {Ex.Message}\n{Ex.StackTrace}";
1144     Если Ex is DeviceException
1146       Если Service != null
1148         Вызывает Service.ReportDeviceError(Def.Name, WarningMessage)
1152     Иначе
1153       Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, WarningMessage)
1157 Возвращает NewDevice
```

<a id="sym-5563"></a>

## InitializeReservationServices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1160 · method

```
InitializeReservationServices()
```

AST · строки 1160–1174

```
1163 Перебор — foreach (Type ServiceType in InterfaceHelpers.FindTypes<IDeviceReservationService>(true, true))
1165   Объявляет — MethodInfo Function = typeof(DevicePool).GetMethod("IsServiceEnabled", BindingFlags.Instance | BindingFlags.NonPublic);
1166   Объявляет — MethodInfo Generic = Function.MakeGenericMethod(ServiceType);
1167   Объявляет — object ReturnValue = Generic.Invoke(this, null);
1168   Объявляет — bool IsEnabled = (bool)ReturnValue;
1169   Если IsEnabled
1171     Вызывает ReservationServices.Add(Activator.CreateInstance(ServiceType) as IDeviceReservationService)
```

<a id="sym-5564"></a>

## TryValidateDeviceRequirements

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1187 · method

```
TryValidateDeviceRequirements(ITargetDevice Device, ref string Message)
```

AST · строки 1187–1239

```
1189 Объявляет — IEnumerable<IDeviceValidator> Validators = InterfaceHelpers.FindImplementations<IDeviceValidator>(true).Where(Validator => Validator.bEnabled);
1190 Если !Validators.Any()
1192   Возвращает true
1195 Объявляет — bool bInitiallyConnected = Device.IsConnected;
1197 Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "\nValidating requirements for {DeviceName}...", Device.Name)
1198 Объявляет — bool bSucceeded = true;
1199 Объявляет — List<string> MessageAggregate = new();
1201 Перебор — foreach (IDeviceValidator Validator in Validators)
1203   Вызывает Log.Info("\nStarting validation for {Validator}", Validator)
1205   Объявляет — string ValidationMessage = string.Empty;
1206   Если !Validator.TryValidateDevice(Device, ref ValidationMessage)
1208     Вызывает Log.Info("Failed!")
1209     Записывает в bSucceeded значение false
1210     Если !string.IsNullOrEmpty(ValidationMessage)
1212       Вызывает MessageAggregate.Add(ValidationMessage)
1216   Иначе
1217     Вызывает Log.Info("Success!")
1221 Если !bSucceeded
1223   Записывает в Message значение string.Join("\n", MessageAggregate.Where(M => !string.IsNullOrEmpty(M)))
1224   Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "\nFailed to validate requirements on device {DeviceName}", Device.Name)
1227 Иначе
1228   Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "\nAll validators passed, selecting device {DeviceName}\n", Device.Name)
1233 Если !bInitiallyConnected && Device.IsConnected
1235   Вызывает Device.Disconnect()
1238 Возвращает bSucceeded
```

<a id="sym-5565"></a>

## ReleaseReservations

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1244 · method

```
ReleaseReservations()
```

AST · строки 1244–1256

```
1246 Перебор — foreach (IDeviceReservationService ReservationService in ReservationServices)
1248   Перебор — foreach (ITargetDevice Device in ReservationService.ReservedDevices)
1250     Вызывает AvailableDevices.Remove(Device)
1251     Вызывает ClaimedDevices.Remove(Device)
1254   Вызывает ReservationService.ReleaseDevices(ReservationService.ReservedDevices)
```

<a id="sym-5566"></a>

## CleanupDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1258 · method

```
CleanupDevices(IEnumerable<UnrealTargetPlatform?> Platforms)
```

AST · строки 1258–1272

```
1260 Объявляет — IEnumerable<IDeviceService> DeviceServices = InterfaceHelpers.FindImplementations<IDeviceService>();
1261 Если DeviceServices.Any()
1263   Перебор — foreach (UnrealTargetPlatform? Platform in Platforms)
1265     Объявляет — IDeviceService DeviceService = DeviceServices.Where(D => D.CanSupportPlatform(Platform)).FirstOrDefault();
1266     Если DeviceService != null
1268       Вызывает DeviceService.CleanupDevices()
```

<a id="sym-5567"></a>

## TryGetDevicesReservationService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1274 · method

```
TryGetDevicesReservationService(ITargetDevice Device, out IDeviceReservationService OutService)
```

AST · строки 1274–1288

```
1276 Записывает в OutService значение null
1278 Перебор — foreach (IDeviceReservationService Service in ReservationServices)
1280   Если Service.ReservedDevices.Contains(Device)
1282     Записывает в OutService значение Service
1283     Возвращает true
1287 Возвращает false
```

<a id="sym-5568"></a>

## GetCleanCachePath

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1293 · method

```
GetCleanCachePath(DeviceDefinition InDeviceDefiniton)
```

AST · строки 1293–1375

```
1295 Если !string.IsNullOrEmpty(UniformCache)
1297   Возвращает UniformCache
1301 Объявляет — string SanitizedDeviceName = FileUtils.SanitizeFilename(InDeviceDefiniton.Name);
1302 Объявляет — string DeviceCache = Path.Combine(LocalTempDir, "DeviceCache");
1303 Объявляет — string PlatformCache = Path.Combine(DeviceCache, InDeviceDefiniton.Platform.ToString());
1304 Объявляет — string ClientCache = Path.Combine(PlatformCache, SanitizedDeviceName);
1310 Объявляет — bool bRetainCache = Globals.Params.ParseParam("RetainCache");
1311 Объявляет — bool bRetainBuilds = SkipInstall && !FullClean;
1313 Если bRetainBuilds || bRetainCache
1315   Вызывает Log.Info("Retaining build cache for device reservation block")
1317   Объявляет — DirectoryInfo UserDirectory = new(Path.Combine(ClientCache, "UserDir"));
1318   Если UserDirectory.Exists
1320     Защищённый блок — try
1322       Вызывает Log.Info("Cleaning stale user directory...")
1323       Вызывает SystemHelpers.Delete(UserDirectory, true, true)
1325       Обработчик исключения — catch(Exception Ex)
1327         Выбрасывает исключение — throw new AutomationException("Failed to clean user directory {0}. This could result in improper artifact reporting. {1}", UserDirectory, Ex);
1332 Иначе
1333   Объявляет — int CleanAttempts = 0;
1335   Цикл с условием — while (Directory.Exists(ClientCache))
1337     Объявляет — DirectoryInfo ClientCacheDirectory = new(ClientCache);
1339     Защищённый блок — try
1341       Вызывает Log.Info("Cleaning stale client device cache...")
1342       Вызывает SystemHelpers.Delete(ClientCacheDirectory, true, true)
1344       Обработчик исключения — catch (Exception Ex)
1348         Если DeviceReservationBlock
1350           Выбрасывает исключение — throw new AutomationException("Failed to clean default client device cache {0}. {1}", ClientCache, Ex);
1355         Иначе
1356           Объявляет — string Warning = "Failed to clean client device cache {Folder}. A newly indexed directory will be created instead. {Message}";
1357           Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, Warning, ClientCache, Ex.Message)
1359           Записывает в ClientCache значение Path.Combine(PlatformCache, $"{SanitizedDeviceName}_{++CleanAttempts}")
1365   Вызывает Log.Info("Client device cache set to {Directory}", ClientCache)
1366   Вызывает Directory.CreateDirectory(ClientCache)
1369 Если Globals.Params.ParseParam("UniformCache")
1371   Записывает в UniformCache значение ClientCache
1374 Возвращает ClientCache
```

<a id="sym-5569"></a>

## ReserveDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1392 · method

```
ReserveDevices(IEnumerable<ITargetDevice> Devices)
```

AST · строки 1392–1395

```
1394 Вызывает ClaimDevices(Devices)
```

<a id="sym-5570"></a>

## ReserveDevicesFromService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DevicePool.cs, строка 1398 · method

```
ReserveDevicesFromService(string DeviceURL, Dictionary<UnrealDeviceTargetConstraint, int> DeviceTypes)
```

AST · строки 1398–1401

```
1400 Возвращает ReserveDevicesFromService(DeviceTypes)
```

<a id="sym-5571"></a>

## DeviceProfileValidator

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceProfileValidator.cs, строка 17 · method

```
DeviceProfileValidator()
```

Границы Ctags · строки 17–21

```
19 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
20 Записывает в bEnabled значение !string.IsNullOrEmpty(DeviceProfile)
```

<a id="sym-5572"></a>

## TryValidateDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceProfileValidator.cs, строка 23 · method

```
TryValidateDevice(ITargetDevice Device, ref string Message)
```

AST · строки 23–93

```
25 Если !IDeviceValidator.EnsureConnection(Device, ref Message)
27   Возвращает false
31 Объявляет — string Namespace;
32 Объявляет — string Profile;
33 Если DeviceProfile.Contains('.')
35   Объявляет — int DotIndex = DeviceProfile.IndexOf('.');
36   Записывает в Namespace значение DeviceProfile.Substring(0, DotIndex)
37   Записывает в Profile значение DeviceProfile.Substring(DotIndex + 1)
40 Иначе
41   Записывает в Namespace значение DefaultNamespace
42   Записывает в Profile значение DeviceProfile
45 Если Device is IConfigurableDevice ConfigurableDevice
47   Защищённый блок — try
50     Объявляет — PlatformConfigurationBase DesiredConfiguration = DeviceConfigurationCache.Instance.GetConfiguration(Device.Platform, Namespace, Profile);
51     Если DesiredConfiguration == null
53       Вызывает Log.Warning("Failed to locate device profile '{Namespace}.{Profile}' for {Platform} doesn't exist", Namespace, Profile, Device.Platform)
54       Возвращает false
58     Объявляет — PlatformConfigurationBase CurrentConfiguration = ConfigurableDevice.GetCurrentConfigurationSnapshot();
59     Если CurrentConfiguration == null
61       Записывает в Message значение "Failed to snapshot existing device configuration on device"
62       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
63       Возвращает false
67     Вызывает DeviceConfigurationCache.Instance.CacheConfigurationSnapshot(CurrentConfiguration)
70     Возвращает ConfigurableDevice.ApplyConfiguration(DesiredConfiguration)
72     Обработчик исключения — catch(Exception Ex)
74       Объявляет — string ErrorMessage = $"Encountered an {Ex.GetType()} while while trying to configure device. {Ex}\n\t{Ex.StackTrace}";
75       Если Ex is DeviceException
77         Записывает в Message значение ErrorMessage
78         Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
81       Иначе
82         Вызывает Log.Warning(ErrorMessage)
85       Возвращает false
89 Иначе
90   Вызывает Log.Verbose("{Platform} does not implement IConfigurableDevice, skipping device configuration.", Device.Platform.Value)
91   Возвращает true
```

<a id="sym-5573"></a>

## CanSupportDeviceConstraint

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 29 · method

```
CanSupportDeviceConstraint(UnrealDeviceTargetConstraint Constraint)
```

Явное объявление · строки 29–29

```
29 Объявляет член интерфейса IDeviceReservationService. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5574"></a>

## ReserveDevicesFromService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 31 · method

```
ReserveDevicesFromService(IEnumerable<UnrealDeviceTargetConstraint> RequestedDevices, Options? Options)
```

Явное объявление · строки 31–31

```
31 Объявляет член интерфейса IDeviceReservationService. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5575"></a>

## ReleaseDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 33 · method

```
ReleaseDevices(IEnumerable<ITargetDevice> Devices, Options? Options)
```

Явное объявление · строки 33–33

```
33 Объявляет член интерфейса IDeviceReservationService. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5576"></a>

## ReportDeviceError

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 34 · method

```
ReportDeviceError(string DeviceName, string ErrorMessage)
```

Явное объявление · строки 34–34

```
34 Объявляет член интерфейса IDeviceReservationService. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5577"></a>

## HordeDeviceReservationService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 127 · method

```
HordeDeviceReservationService()
```

Границы Ctags · строки 127–212

```
129 Если Enabled
131   Записывает в HordeClient значение CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>().CreateHttpClient()
133   Защищённый блок — try
136     Объявляет — string JobIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_JOBID")!;
137     Записывает в HordeJobId значение JobId.Parse(JobIdEnvVar)
139     Объявляет — string StepIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_STEPID")!;
140     Записывает в HordeStepId значение JobStepId.Parse(StepIdEnvVar)
142     Обработчик исключения — catch
144       Вызывает Log.Verbose("Failed to parse Job or Step Id environment variable - some device reservation blocks may not be considered.")
145       Завершает вызов без значения
148   Защищённый блок — try
150     Объявляет — GetJobBatchResponse Batch = GetBatchInfo(GetJobInfo());
151     Объявляет — GetJobStepResponse Step = GetStepInfo(Batch);
152     Если Step.Annotations != null && Step.Annotations.TryGetValue("DeviceReserve", out string? Value)
154       Объявляет — bool InstallStep = false;
155       Если Value.Equals("Begin", StringComparison.InvariantCultureIgnoreCase)
157         Вызывает Log.Verbose("Detected running step as the beginning of a reservation block. Any devices used will be cleaned")
158         Записывает в InstallStep значение true
160       Иначе
160         Если Value.Equals("Install", StringComparison.InvariantCultureIgnoreCase)
162           Вызывает Log.Verbose("Detected running step as an explicit install step within a reservation block. Any devices used will be cleaned")
163           Записывает в InstallStep значение true
165         Иначе
165           Если Value.Equals("End", StringComparison.OrdinalIgnoreCase)
167             Вызывает Log.Verbose("Detected running step as the final step within a reservation block.")
168             Записывает в DevicePool.DeviceReservationBlockFinalStep значение true
171       Если InstallStep
173         Записывает в DevicePool.IsInstallStep значение true
174         Записывает в DevicePool.DeviceReservationBlock значение true
175         Записывает в DevicePool.SkipInstall значение false
176         Записывает в DevicePool.FullClean значение true
180     Иначе
181       Перебор — foreach (GetJobStepResponse PreviousStep in Batch.Steps)
183         Если PreviousStep.Id == Step.Id
186           Выходит из ближайшего цикла или switch — break;
188         Иначе
188           Если PreviousStep.Annotations != null && PreviousStep.Annotations.TryGetValue("DeviceReserve", out Value) && Value.Equals("Begin", StringComparison.InvariantCultureIgnoreCase)
190             Вызывает Log.Verbose("Detected running step is within a reservation block. Any devices used will skip installations")
191             Записывает в DevicePool.IsInstallStep значение false
192             Записывает в DevicePool.DeviceReservationBlock значение true
193             Записывает в DevicePool.SkipInstall значение true
194             Записывает в DevicePool.FullClean значение false
195             Выходит из ближайшего цикла или switch — break;
199       Если Step.Id == Batch.Steps.Last().Id
201         Записывает в DevicePool.DeviceReservationBlockFinalStep значение true
205     Обработчик исключения — catch (Exception Ex)
207       Вызывает Log.Info("Encountered an {ExceptionType} when trying to determine if a Horde device reservation block is active. - some device reservation blocks may not be considered", Ex.GetType().Name)
208       Вызывает Log.Verbose("{Exception}", Ex.Message)
209       Завершает вызов без значения
```

<a id="sym-5578"></a>

## HordeDeviceReservationService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 214 · method

```
HordeDeviceReservationService()
```

Границы Ctags · строки 214–222

```
216 Вызывает AutoParam.ApplyParamsAndDefaults(this, Globals.Params.AllArguments)
218 Если !Uri.TryCreate(DeviceURL, UriKind.Absolute, out ReservationServerUri!)
220   Выбрасывает исключение — throw new AutomationException("Failed to resolve \"{0}\" as a valid URI", DeviceURL);
```

<a id="sym-5579"></a>

## ~HordeDeviceReservationService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 226 · method

```
~HordeDeviceReservationService()
```

Границы Ctags · строки 226–229

```
228 Вызывает Dispose(false)
```

<a id="sym-5580"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 231 · method

```
Dispose()
```

AST · строки 231–234

```
233 Вызывает Dispose(true)
```

<a id="sym-5581"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 236 · method

```
Dispose(bool bDisposing)
```

AST · строки 236–250

```
238 Если bDisposed
240   Завершает вызов без значения
243 Если bDisposing
245   Вызывает ReleaseDevices(ReservedDevices)
248 Записывает в bDisposed значение true
249 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-5582"></a>

## CanSupportDeviceConstraint

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 253 · method

```
CanSupportDeviceConstraint(UnrealDeviceTargetConstraint Constraint)
```

AST · строки 253–278

```
256 Объявляет — UnrealTargetPlatform[] SupportedPlatforms = UnrealTargetPlatform.GetValidPlatforms() .Where(Platform => !Platform.IsInGroup(UnrealPlatformGroup.Desktop)) .ToArray();
260 Если Constraint.Platform == null || !SupportedPlatforms.Contains(Constraint.Platform.Value)
263   Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to reserve service device of type: {Type}", Constraint.Platform)
264   Возвращает false
267 Если !string.IsNullOrEmpty(Constraint.Model)
270   Если DeviceURL.ToLower().Contains("deviceservice.epicgames.net")
272     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to reserve service device of model: {Model} on legacy service", Constraint.Model)
273     Возвращает false
277 Возвращает true
```

<a id="sym-5583"></a>

## IDeviceReservationService.ReserveDevicesFromService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 280 · method

```
IDeviceReservationService.ReserveDevicesFromService(IEnumerable<UnrealDeviceTargetConstraint> RequestedConstraints, IDeviceReservationService.Options? Options)
```

AST C# · строки 280–281

```
281 Результат выражения — ReserveDevicesFromService(RequestedConstraints, Options as Options)
```

<a id="sym-5584"></a>

## ReserveDevicesFromService

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 283 · method

```
ReserveDevicesFromService(IEnumerable<UnrealDeviceTargetConstraint> RequestedConstraints, Options? Options = null)
```

AST · строки 283–387

```
286 Объявляет — HashSet<string> DeviceNames = new HashSet<string>();
287 Перебор — foreach (UnrealDeviceTargetConstraint Constraint in RequestedConstraints)
289   Если !string.IsNullOrEmpty(Constraint.DeviceName)
291     Если DeviceNames.Contains(Constraint.DeviceName)
293       Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Attempted to make a reservation for multiple devices using the same device name {DeviceName}. This is not supported.", Constraint.DeviceName)
294       Возвращает false
297     Вызывает DeviceNames.Add(Constraint.DeviceName)
301 Объявляет — List<ITargetDevice> ScopeReservedDevices = new List<ITargetDevice>();
302 Перебор — foreach (UnrealDeviceTargetConstraint Constraint in RequestedConstraints)
304   Объявляет — Reservation.Tags Tags = Tags = Constraint.Tags;
305   Если UseAgentTag
309     Объявляет — string? AgentName = GetBatchInfo(GetJobInfo()).AgentId;
310     Если !string.IsNullOrEmpty(AgentName)
312       Записывает в Tags значение Tags.Clone()
313       Вызывает Tags.AddTag(AgentName, Reservation.Tags.Type.Required)
317   Объявляет — Reservation NewReservation = Reservation.Create(ReservationServerUri, [Constraint.FormatWithIdentifier()], TimeSpan.FromMinutes(10), RetryMax: 0, PoolID: DevicePoolID, DeviceName: Constraint.DeviceName, Tags);
318   Объявляет — DeviceReservationAutoRenew DeviceReservation = new DeviceReservationAutoRenew(DeviceURL, NewReservation);
320   Если DeviceReservation == null || DeviceReservation.Devices.Count != 1
322     Вызывает Log.Warning(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to make device registration with constraint {Constraint}", Constraint)
323     Возвращает false
326   Если DevicePool.DeviceReservationBlock = DeviceReservation.InstallRequired != null
329     Записывает в IsInstallStep значение IsInstallStep != null ? IsInstallStep : DeviceReservation.InstallRequired == true
330     Записывает в DevicePool.SkipInstall значение DeviceReservation.InstallRequired == false && IsInstallStep == false
331     Записывает в DevicePool.FullClean значение !DevicePool.SkipInstall
335   Объявляет — Device Device = DeviceReservation.Devices[0];
336   Объявляет — DeviceDefinition DeviceDefinition = new DeviceDefinition() { Address = Device.IPOrHostName, Name = Device.Name, Platform = UnrealTargetPlatform.Parse(UnrealTargetPlatform.GetValidPlatformNames().First(Entry => Entry == Device.Type.Replace("-DevKit", "", StringComparison.OrdinalIgnoreCase))), DeviceData = Device.DeviceData, Model = Device.Model, Tags = Device.Tags };
346   Объявляет — EPerfSpec PerfSpec = EPerfSpec.Unspecified;
347   Если !string.IsNullOrEmpty(Device.PerfSpec) && !Enum.TryParse(Device.PerfSpec, true, out PerfSpec)
349     Выбрасывает исключение — throw new AutomationException("Unable to convert perfspec '{0}' into an EPerfSpec", Device.PerfSpec);
351   Записывает в DeviceDefinition.PerfSpec значение PerfSpec
353   Объявляет — ITargetDevice TargetDevice = DevicePool.Instance.CreateAndRegisterDeviceFromDefinition(DeviceDefinition, Constraint, this);
356   Если TargetDevice == null
359     Если ScopeReservedDevices.Count > 0
361       Вызывает ReleaseDevices(ScopeReservedDevices)
365     Вызывает DeviceReservation.Dispose()
367     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to make device registration: device registration failed for {Platform}:{DeviceName}", DeviceDefinition.Platform, DeviceDefinition.Name)
368     Возвращает false
371   Иначе
372     Вызывает ScopeReservedDevices.Add(TargetDevice)
373     Вызывает ReservedDevices.Add(TargetDevice)
374     Вызывает ServiceDeviceInfo.Add(TargetDevice, DeviceDefinition)
375     Вызывает ServiceReservations.Add(TargetDevice, DeviceReservation)
376     Вызывает InitialConnectionState.Add(TargetDevice, TargetDevice.IsConnected)
380 Если ScopeReservedDevices.Count == RequestedConstraints.Count()
382   Возвращает true
385 Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, "Unable to reserve all devices from service.")
386 Возвращает false
```

<a id="sym-5585"></a>

## IDeviceReservationService.ReleaseDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 389 · method

```
IDeviceReservationService.ReleaseDevices(IEnumerable<ITargetDevice> Devices, IDeviceReservationService.Options? Options)
```

AST C# · строки 389–390

```
390 Результат выражения — ReleaseDevices(Devices, Options as Options)
```

<a id="sym-5586"></a>

## ReleaseDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 396 · method

```
ReleaseDevices(IEnumerable<ITargetDevice> DeviceList, Options? Options = null)
```

AST · строки 396–450

```
398 Если !DeviceList.Any()
400   Завершает вызов без значения
404 Записывает в ReservedDevices значение ReservedDevices.Except(DeviceList).ToList()
406 Объявляет — List<ITargetDevice> ThrowDevices = new List<ITargetDevice>();
407 Перебор — foreach (ITargetDevice Device in DeviceList)
410   Вызывает DeviceConfigurationCache.Instance.RevertDeviceConfiguration(Device)
412   Если Device.IsConnected && !InitialConnectionState[Device]
414     Вызывает Device.Disconnect()
418   Если ServiceReservations.TryGetValue(Device, out DeviceReservationAutoRenew? Reservation)
420     Объявляет — bool DisposeReservation = ServiceReservations.Count(Entry => Entry.Value == Reservation) == 1;
424     Вызывает ServiceReservations.Remove(Device)
425     Вызывает ServiceDeviceInfo.Remove(Device)
426     Вызывает InitialConnectionState.Remove(Device)
428     Если Options != null && Options.bForceDelete
430       Записывает в Reservation.ForceDelete значение true
433     Вызывает Device.Dispose()
434     Вызывает Reservation.Dispose()
437   Иначе
438     Вызывает ThrowDevices.Add(Device)
442 Если ThrowDevices.Any()
445   Объявляет — string ExceptionMessage = "Attempted to release the following devices from a service that did not reserve them!";
446   Обновляет ExceptionMessage операцией += с "\n\t" + string.Join("\n\t", ThrowDevices.Select(Device => Device.Name))
447   Обновляет ExceptionMessage операцией += с "\nUse DevicePool.Instance.ReleaseDevices to avoid mistakingly releasing devices reserved from a different service"
448   Выбрасывает исключение — throw new AutomationException(ExceptionMessage);
```

<a id="sym-5587"></a>

## ReportDeviceError

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 455 · method

```
ReportDeviceError(string DeviceName, string ErrorMessage)
```

AST · строки 455–477

```
458 Объявляет — ITargetDevice? MatchingDevice = null;
459 Перебор — foreach (ITargetDevice Device in ReservedDevices)
461   Если Device.Name.Equals(DeviceName, StringComparison.OrdinalIgnoreCase)
463     Записывает в MatchingDevice значение Device
464     Выходит из ближайшего цикла или switch — break;
468 Если MatchingDevice == null
471   Вызывает Reservation.ReportDeviceError(DeviceURL, DeviceName, ErrorMessage)
474 Иначе
475   Вызывает Reservation.ReportDeviceError(DeviceURL, ServiceDeviceInfo[MatchingDevice].Name, ErrorMessage)
```

<a id="sym-5588"></a>

## GetDeviceTags

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 484 · method

```
GetDeviceTags(ITargetDevice Device)
```

AST · строки 484–492

```
486 Если ServiceDeviceInfo.TryGetValue(Device, out DeviceDefinition? Definition)
488   Возвращает Definition.Tags ?? []
491 Возвращает []
```

<a id="sym-5589"></a>

## DeviceHasTag

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 500 · method

```
DeviceHasTag(ITargetDevice Device, string Tag)
```

AST · строки 500–503

```
502 Возвращает GetDeviceTags(Device).Contains(Tag, StringComparer.OrdinalIgnoreCase)
```

<a id="sym-5590"></a>

## GetJobInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 510 · method

```
GetJobInfo()
```

AST · строки 510–519

```
512 Если HordeClient == null
514   Выбрасывает исключение — throw new AutomationException("Failed to retrieve Job info because the horde client was not initialized." + "Ensure you're running in a horde environment before calling this function.");
518 Возвращает HordeClient.GetJobAsync(HordeJobId).Result
```

<a id="sym-5591"></a>

## GetBatchInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 527 · method

```
GetBatchInfo(GetJobResponse Job)
```

AST · строки 527–540

```
529 Если Job.Batches == null
531   Выбрасывает исключение — throw new AutomationException("Failed to retrieve the job's batch info because the batch info was null." + "Ensure the UE_HORDE_JOBID is set to an existing job's id that contains relevant batch info");
535 Возвращает Job.Batches .Where(Batch => Batch.Steps .Where(Step => Step.Id == HordeStepId) .FirstOrDefault()?.Id == HordeStepId) .First()
```

<a id="sym-5592"></a>

## GetStepInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceReservationService.cs, строка 547 · method

```
GetStepInfo(GetJobBatchResponse Batch)
```

AST · строки 547–550

```
549 Возвращает Batch.Steps.Where(Step => Step.Id == HordeStepId).First()
```

<a id="sym-5593"></a>

## TryValidateDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceValidator.cs, строка 31 · method

```
TryValidateDevice(ITargetDevice Device, ref string Message)
```

Комментарий исходника

```
<summary>
Verifies if the device is valid in the context of the running program
</summary>
<param name="Device">The device to validate</param>
<param name="Message">The output message when failing to validate</param>
<returns>True if the device succeeded validation</returns>
```

<a id="sym-5594"></a>

## EnsureConnection

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.DeviceValidator.cs, строка 40 · method

```
EnsureConnection(ITargetDevice Device, ref string Message)
```

AST · строки 40–84

```
42 Если Device == null
44   Вызывает Log.Warning("Cannot ensure connection for null device")
45   Возвращает false
48 Если !Device.IsOn
50   Если !Device.PowerOn()
52     Записывает в Message значение "Failed to power on device"
53     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
54     Возвращает false
57   Иначе
58     Вызывает Log.VeryVerbose(KnownLogEvents.Gauntlet_DeviceEvent, "Powered on device {DeviceName} while ensuring connection", Device.Name)
62 Если !Device.IsConnected
64   Если !Device.Connect()
66     Записывает в Message значение "Failed to connect to device"
67     Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
68     Возвращает false
71   Иначе
72     Вызывает Log.VeryVerbose(KnownLogEvents.Gauntlet_DeviceEvent, "Connected to device {DeviceName} while ensuring connection", Device.Name)
76 Если !Device.IsAvailable
78   Записывает в Message значение "Device not available"
79   Вызывает Log.Info(KnownLogEvents.Gauntlet_DeviceEvent, Message)
80   Возвращает false
83 Возвращает true
```

<a id="sym-5595"></a>

## TryReserveDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 23 · method

```
TryReserveDevices(Dictionary<UnrealDeviceTargetConstraint, int> RequiredDeviceTypes, int ExpectedNumberOfDevices, bool bAllowPartialReservations = false)
```

AST · строки 23–148

```
27 Если bAllowPartialReservations && ReservedDevices.Count > 0
29   Записывает в RequiredDeviceTypes значение GetPartialReservationTypes(RequiredDeviceTypes)
30   Если RequiredDeviceTypes.Count == 0
33     Возвращает true
36   Объявляет — int NewExpectedCount = 0;
37   Перебор — foreach (var Pair in RequiredDeviceTypes)
39     Обновляет NewExpectedCount операцией += с Pair.Value
41   Записывает в ExpectedNumberOfDevices значение NewExpectedCount
44 Иначе
45   Вызывает ReleaseDevices()
46   Вызывает ProblemDevices.Clear()
49 Под блокировкой — lock (LockObject)
52   Если !DevicePool.Instance.CheckAvailableDevices(RequiredDeviceTypes, ProblemDevices)
54     Возвращает false
57   Объявляет — List<ITargetDevice> AcquiredDevices = new List<ITargetDevice>();
58   Объявляет — List<ITargetDevice> SkippedDevices = new List<ITargetDevice>();
63   Перебор — foreach (var PlatformReqKP in RequiredDeviceTypes)
65     Объявляет — UnrealDeviceTargetConstraint Constraint = PlatformReqKP.Key;
66     Объявляет — UnrealTargetPlatform? Platform = Constraint.Platform;
68     Объявляет — int NeedOfThisType = RequiredDeviceTypes[Constraint];
69     Вызывает DevicePool.Instance.EnumerateDevices(Constraint, Device => { int HaveOfThisType = AcquiredDevices.Where(D => D.Platform == Device.Platform && Constraint.Check(Device)).Count(); bool WeWant = NeedOfThisType > HaveOfThisType; if (WeWant) { bool Available = Device.IsAvailable; bool Have = AcquiredDevices.Contains(Device); bool Problem = ProblemDevices.Where(D => D.Name == Device.Name && D.Platform == Device.Platform).Count() > 0; Log.Verbose("Device {0}: Available:{1}, Have:{2}, HasProblem:{3}", Device.Name, Available, Have, Problem); if (Available && Have == false && Problem == false) { Log.Info("Acquiring device {0}", Device.Name); AcquiredDevices.Add(Device); HaveOfThisType++; } else { Log.Info("Skipping device {0}", Device.Name); SkippedDevices.Add(Device); } } // continue if we need more of this platform type return HaveOfThisType < NeedOfThisType; })
105   Вызывает DevicePool.Instance.ReleaseDevices(SkippedDevices, ForceReleaseOption)
108   Вызывает EstablishDeviceConnections(AcquiredDevices)
112   Объявляет — List<ITargetDevice> LostDevices = AcquiredDevices.Where(Device => !Device.IsConnected).ToList();
113   Если LostDevices.Count > 0
115     Вызывает LostDevices.ForEach(Device => MarkProblemDevice(Device, "Agent lost connection to device."))
116     Записывает в AcquiredDevices значение AcquiredDevices.Except(LostDevices).ToList()
117     Вызывает ReleaseProblemDevices()
121   Если AcquiredDevices.Count < ExpectedNumberOfDevices && AcquiredDevices.Count > 0
123     Если bAllowPartialReservations
125       Если ClaimDevices(AcquiredDevices)
127         Вызывает ReservedDevices.AddRange(AcquiredDevices)
131     Иначе
132       Вызывает DevicePool.Instance.ReleaseDevices(AcquiredDevices, ForceReleaseOption)
135     Возвращает false
139   Если !ClaimDevices(AcquiredDevices)
141     Возвращает false
144   Вызывает ReservedDevices.AddRange(AcquiredDevices)
147 Возвращает true
```

<a id="sym-5596"></a>

## ReleaseDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 150 · method

```
ReleaseDevices(bool bForceClearServiceReservations = false)
```

AST · строки 150–166

```
152 Если (ReservedDevices != null) && (ReservedDevices.Count() > 0)
154   Перебор — foreach (ITargetDevice Device in ReservedDevices)
156     Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Device)
159   Объявляет — IDeviceReservationService.Options ServiceOptions = bForceClearServiceReservations && HordeDeviceReservationService.Enabled ? ForceReleaseOption : null;
162   Вызывает DevicePool.Instance.ReleaseDevices(ReservedDevices, ServiceOptions)
164   Вызывает ReservedDevices.Clear()
```

<a id="sym-5597"></a>

## ReleaseProblemDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 168 · method

```
ReleaseProblemDevices()
```

AST · строки 168–197

```
170 Объявляет — List<ITargetDevice> Devices = new();
171 Объявляет — bool bReservedDevices = ReservedDevices != null && ReservedDevices.Any();
172 Объявляет — bool bProblemDevices = ProblemDevices != null && ProblemDevices.Any();
174 Если bReservedDevices && bProblemDevices
176   Перебор — foreach(ProblemDevice Problem in ProblemDevices)
178     Перебор — foreach(ITargetDevice Device in ReservedDevices)
180       Если Problem.Name == Device.Name && Problem.Platform == Device.Platform
182         Вызывает Devices.Add(Device)
187   Вызывает DevicePool.Instance.ReleaseDevices(Devices)
188   Вызывает ProblemDevices.Clear()
190   Перебор — foreach (ITargetDevice Device in Devices)
192     Вызывает ReservedDevices.Remove(Device)
193     Вызывает IDeviceUsageReporter.RecordEnd(Device.Name, Device.Platform, IDeviceUsageReporter.EventType.Device)
196 Возвращает Devices
```

<a id="sym-5598"></a>

## MarkProblemDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 199 · method

```
MarkProblemDevice(ITargetDevice Device, string ErrorMessage)
```

AST · строки 199–213

```
201 Если ProblemDevices.Where(D => D.Name == Device.Name && D.Platform == Device.Platform).Count() > 0
203   Завершает вызов без значения
207 Вызывает DevicePool.Instance.ReportDeviceError(Device, ErrorMessage)
209 Если Device.Platform != null
211   Вызывает ProblemDevices.Add(new ProblemDevice(Device.Name, Device.Platform.Value))
```

<a id="sym-5599"></a>

## GetPartialReservationTypes

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 220 · method

```
GetPartialReservationTypes(Dictionary<UnrealDeviceTargetConstraint, int> DeviceTypes)
```

AST · строки 220–256

```
222 Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> CurrentlyAvailableTypes = new();
223 Перебор — foreach (ITargetDevice Device in ReservedDevices)
225   Объявляет — UnrealDeviceTargetConstraint Constraint = DevicePool.Instance.GetConstraint(Device);
226   Если CurrentlyAvailableTypes.ContainsKey(Constraint)
228     Операция — ++CurrentlyAvailableTypes[Constraint]
231   Иначе
232     Вызывает CurrentlyAvailableTypes.Add(Constraint, 1)
236 Объявляет — Dictionary<UnrealDeviceTargetConstraint, int> NewSet = new();
237 Перебор — foreach (var Pair in DeviceTypes)
239   Если CurrentlyAvailableTypes.ContainsKey(Pair.Key)
242     Если CurrentlyAvailableTypes[Pair.Key] < Pair.Value
245       Вызывает NewSet.Add(Pair.Key, Pair.Value - CurrentlyAvailableTypes[Pair.Key])
249   Иначе
251     Вызывает NewSet.Add(Pair.Key, Pair.Value)
255 Возвращает NewSet
```

<a id="sym-5600"></a>

## EstablishDeviceConnections

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 258 · method

```
EstablishDeviceConnections(IEnumerable<ITargetDevice> Devices)
```

AST · строки 258–285

```
260 Перебор — foreach (ITargetDevice Device in Devices)
262   Если Device.IsOn == false
264     Вызывает Log.Info("Powering on {0}", Device)
265     Вызывает Device.PowerOn()
267   Иначе
267     Если Globals.Params.ParseParam("reboot")
269       Вызывает Log.Info("Rebooting {0}", Device)
270       Вызывает Device.Reboot()
272       Если Globals.Params.ParseParam("VerifyLogin") && Device is IOnlineServiceLogin DeviceLogin
274         Вызывает Log.Info("Revalidate device login after reboot...")
275         Вызывает DeviceLogin.VerifyLogin()
279   Если Device.IsConnected == false
281     Вызывает Log.Verbose("Connecting to {0}", Device)
282     Вызывает Device.Connect()
```

<a id="sym-5601"></a>

## ClaimDevices

Source/Programs/AutomationTool/Gauntlet/Framework/Devices/Gauntlet.UnrealDeviceReservation.cs, строка 287 · method

```
ClaimDevices(IEnumerable<ITargetDevice> Devices)
```

AST · строки 287–296

```
289 Объявляет — bool bSuccess = DevicePool.Instance.ClaimDevices(Devices);
290 Если !bSuccess
292   Вызывает Log.Warning("Attempted to claim the following devices which are already marked as claimed:\n{Devices}", string.Join("\n\t", Devices.Select(Device => Device.Name)))
295 Возвращает bSuccess
```

<a id="sym-5602"></a>

## GetCommandLine

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 14 · method

```
GetCommandLine(Process process)
```

AST · строки 14–32

```
16 Защищённый блок — try
18   Если OperatingSystem.IsWindows()
20     Область использования — using (ManagementObjectSearcher searcher = new ManagementObjectSearcher("SELECT CommandLine FROM Win32_Process WHERE ProcessId = " + process.Id))
21       Область использования — using (ManagementObjectCollection objects = searcher.Get())
23         Возвращает objects.Cast<ManagementBaseObject>().SingleOrDefault()?["CommandLine"]?.ToString()
26   Возвращает string.Format("<error retrieving commandline: non-windows platform>")
28   Обработчик исключения — catch (Exception Ex)
30     Возвращает string.Format("<error retrieving commandline: {0}>", Ex.Message)
```

<a id="sym-5603"></a>

## GetProcessesLockingFile

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 43 · method

```
GetProcessesLockingFile(string path)
```

AST · строки 43–47

```
45 Объявляет — string[] resources = { path };
46 Возвращает GetProcessesLockingFiles(resources)
```

<a id="sym-5604"></a>

## GetProcessesLockingFiles

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 49 · method

```
GetProcessesLockingFiles(string[] FilePaths)
```

AST · строки 49–83

```
51 Объявляет — uint handle;
52 Объявляет — string key = Guid.NewGuid().ToString();
53 Объявляет — int res = RmStartSession(out handle, 0, key);
55 Если res != 0
55   Выбрасывает исключение — throw new Exception("Could not begin restart session.  Unable to determine file locker.");
57 Защищённый блок — try
59   Объявляет — const int MORE_DATA = 234;
60   Объявляет — uint pnProcInfoNeeded, pnProcInfo = 0, lpdwRebootReasons = RmRebootReasonNone;
62   Записывает в res значение RmRegisterResources(handle, (uint)FilePaths.Length, FilePaths, 0, null, 0, null)
64   Если res != 0
64     Выбрасывает исключение — throw new Exception("Could not register resource.");
69   Записывает в res значение RmGetList(handle, out pnProcInfoNeeded, ref pnProcInfo, null, ref lpdwRebootReasons)
71   Если res == MORE_DATA
73     Возвращает EnumerateProcesses(pnProcInfoNeeded, handle, lpdwRebootReasons)
75   Иначе
75     Если res != 0
75       Выбрасывает исключение — throw new Exception("Could not list processes locking resource. Failed to get size of result.");
77 finally
79   Вызывает RmEndSession(handle)
82 Возвращает new List<Process>()
```

<a id="sym-5605"></a>

## RmRegisterResources

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 124 · method

```
RmRegisterResources(uint pSessionHandle, uint nFiles, string[] rgsFilenames, uint nApplications, [In] RM_UNIQUE_PROCESS[] rgApplications, uint nServices, string[] rgsServiceNames)
```

Явное объявление · строки 124–124

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-5606"></a>

## RmStartSession

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 129 · method

```
RmStartSession(out uint pSessionHandle, int dwSessionFlags, string strSessionKey)
```

Явное объявление · строки 129–129

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-5607"></a>

## RmEndSession

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 132 · method

```
RmEndSession(uint pSessionHandle)
```

Явное объявление · строки 132–132

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-5608"></a>

## RmGetList

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 135 · method

```
RmGetList(uint dwSessionHandle, out uint pnProcInfoNeeded, ref uint pnProcInfo, [In, Out] RM_PROCESS_INFO[] rgAffectedApps, ref uint lpdwRebootReasons)
```

Явное объявление · строки 135–135

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-5609"></a>

## EnumerateProcesses

Source/Programs/AutomationTool/Gauntlet/Framework/FileLockInfo.cs, строка 139 · method

```
EnumerateProcesses(uint pnProcInfoNeeded, uint handle, uint lpdwRebootReasons)
```

AST · строки 139–159

```
141 Объявляет — var processes = new List<Process>(10);
143 Объявляет — var processInfo = new RM_PROCESS_INFO[pnProcInfoNeeded];
144 Объявляет — var pnProcInfo = pnProcInfoNeeded;
147 Объявляет — var res = RmGetList(handle, out pnProcInfoNeeded, ref pnProcInfo, processInfo, ref lpdwRebootReasons);
149 Если res != 0
149   Выбрасывает исключение — throw new Exception("Could not list processes locking resource.");
150 Цикл — for (int i = 0; i < pnProcInfo; i++)
152   Защищённый блок — try
154     Вызывает processes.Add(Process.GetProcessById(processInfo[i].Process.dwProcessId))
156     Обработчик исключения — catch (ArgumentException)
158 Возвращает processes
```

<a id="sym-5610"></a>

## ParametersWereApplied

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 14 · method

```
ParametersWereApplied(string[] Params)
```

Явное объявление · строки 14–14

```
14 Объявляет член интерфейса IAutoParamNotifiable. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5611"></a>

## AutoParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 44 · method

```
AutoParam()
```

Границы Ctags · строки 44–48

```
46 Записывает в this.OptionNames значение null
47 Записывает в this.Default значение null
```

<a id="sym-5612"></a>

## AutoParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 55 · method

```
AutoParam(params string[] OptionNames)
```

Границы Ctags · строки 55–59

```
57 Записывает в this.OptionNames значение OptionNames
58 Записывает в this.Default значение null
```

<a id="sym-5613"></a>

## AutoParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 68 · method

```
AutoParam(object Default)
```

Границы Ctags · строки 68–72

```
70 Записывает в this.OptionNames значение null
71 Записывает в this.Default значение Default
```

<a id="sym-5614"></a>

## AutoParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 80 · method

```
AutoParam(object Default, params string[] OptionNames)
```

Границы Ctags · строки 80–84

```
82 Записывает в this.OptionNames значение OptionNames
83 Записывает в this.Default значение Default
```

<a id="sym-5615"></a>

## CoerceToBool

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 95 · method

```
CoerceToBool(string Param, string[] Args)
```

AST · строки 95–118

```
97 Перебор — foreach (string Arg in Args)
99   Объявляет — string StringArg = Arg;
101   Если StringArg.StartsWith("-")
103     Записывает в StringArg значение Arg.Substring(1)
106   Если StringArg.ToString().Equals(Param, StringComparison.InvariantCultureIgnoreCase)
108     Возвращает true
111   Если StringArg.StartsWith($"{Param}=")
113     Записывает в StringArg значение StringArg.Substring(Param.Length + 1)
114     Возвращает !StringArg.Equals("false", StringComparison.InvariantCultureIgnoreCase) && !StringArg.Equals("0")
117 Возвращает null
```

<a id="sym-5616"></a>

## ParseAndCoerceParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 128 · method

```
ParseAndCoerceParam(string Param, Type ParamType, string[] Args)
```

AST · строки 128–167

```
130 Если !Param.EndsWith("=")
132   Обновляет Param операцией += с "="
134 Перебор — foreach (string Arg in Args)
136   Объявляет — string StringArg = Arg;
138   Если StringArg.StartsWith("-")
140     Записывает в StringArg значение Arg.Substring(1)
143   Если StringArg.StartsWith(Param, StringComparison.InvariantCultureIgnoreCase)
145     Объявляет — string StringVal = StringArg.Substring(Param.Length);
147     Если ParamType.IsEnum
149       Объявляет — var AllValues = Enum.GetValues(ParamType).Cast<object>();
150       Объявляет — var Enums = AllValues.Where(P => string.Equals(StringVal, P.ToString(), StringComparison.OrdinalIgnoreCase));
152       Если Enums.Count() == 0
154         Выбрасывает исключение — throw new AutomationException("AutoParam could not convert param {0} to enum of type {1}", StringVal, ParamType);
157       Возвращает Enums.First()
160     Иначе
161       Возвращает Convert.ChangeType(StringVal, ParamType)
166 Возвращает null
```

<a id="sym-5617"></a>

## IsSimple

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 174 · method

```
IsSimple(Type type)
```

AST · строки 174–180

```
176 Возвращает type.IsPrimitive || type.IsEnum || type.Equals(typeof(string)) || type.Equals(typeof(decimal))
```

<a id="sym-5618"></a>

## IsEnumerableType

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 188 · method

```
IsEnumerableType(Type Type, out Type ElementType)
```

AST · строки 188–212

```
190 Записывает в ElementType значение null
192 Если Type.IsArray
194   Записывает в ElementType значение Type.GetElementType()
195   Возвращает true
197 Иначе
197   Если Type.IsGenericType
199     Объявляет — Type[] GenericArgs = Type.GetGenericArguments();
200     Если GenericArgs.Length == 1
202       Объявляет — Type EnumerableType = typeof(IEnumerable<>).MakeGenericType(GenericArgs[0]);
203       Если EnumerableType.IsAssignableFrom(Type)
205         Записывает в ElementType значение GenericArgs[0]
206         Возвращает true
211 Возвращает false
```

<a id="sym-5619"></a>

## ApplyParamsAndDefaultsInternal

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 221 · method

```
ApplyParamsAndDefaultsInternal(object Obj, string[] Args, bool ApplyDefaults, char EnumerableSeparator = ',')
```

AST · строки 221–315

```
224 Объявляет — var Fields = Obj.GetType().GetFields(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance);
225 Объявляет — var Properties = Obj.GetType().GetProperties(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance);
227 Объявляет — var AllMembers = Fields.Cast<MemberInfo>().Concat(Properties);
229 Перебор — foreach (var Member in AllMembers)
231   Объявляет — Type MemberType = null;
234   Если Member is PropertyInfo
236     Записывает в MemberType значение ((PropertyInfo)Member).PropertyType
238   Иначе
238     Если Member is FieldInfo
240       Записывает в MemberType значение ((FieldInfo)Member).FieldType
244   Перебор — foreach (object Attrib in Member.GetCustomAttributes(true))
247     Если Attrib is AutoParam
249       Объявляет — AutoParam Opt = Attrib as AutoParam;
252       Объявляет — string[] ParamNames = (Opt.OptionNames != null && Opt.OptionNames.Length > 0) ? Opt.OptionNames : [Member.Name];
255       Объявляет — object DefaultValue = Opt.Default;
256       Объявляет — object NewValue = null;
259       Перебор — foreach (string Name in ParamNames)
261         Если IsSimple(MemberType)
263           Если MemberType == typeof(bool)
266             Записывает в NewValue значение CoerceToBool(Name, Args)
269           Иначе
271             Записывает в NewValue значение ParseAndCoerceParam(Name, MemberType, Args)
274         Иначе
274           Если IsEnumerableType(MemberType, out Type ElementType)
276             Объявляет — string StringValue = ParseAndCoerceParam(Name, typeof(string), Args) as string;
277             Если !string.IsNullOrEmpty(StringValue)
279               Записывает в NewValue значение ConstructEnumerableFromString(Member, MemberType, ElementType, StringValue, EnumerableSeparator)
283           Иначе
284             Записывает в NewValue значение ConstructComplexObject(Args, Member, MemberType, Obj, ApplyDefaults, EnumerableSeparator)
289         Если NewValue != null
291           Выходит из ближайшего цикла или switch — break;
295       Если NewValue == null && ApplyDefaults
298         Вызывает ApplyDefaultValue(Opt, Member, MemberType, Obj, EnumerableSeparator)
300       Иначе
300         Если NewValue != null
303           Вызывает SetMemberValue(Member, Obj, NewValue)
309 Объявляет — IAutoParamNotifiable ParamNotifable = Obj as IAutoParamNotifiable;
311 Если ParamNotifable != null
313   Вызывает ParamNotifable.ParametersWereApplied(Args)
```

<a id="sym-5620"></a>

## ApplyDefaults

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 317 · method

```
ApplyDefaults(object Obj, char EnumerableSeparator = ',')
```

AST · строки 317–320

```
319 Вызывает ApplyParamsAndDefaultsInternal(Obj, new string[0], true, EnumerableSeparator)
```

<a id="sym-5621"></a>

## ApplyParams

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 322 · method

```
ApplyParams(object Obj, string[] Args, char EnumerableSeparator = ',')
```

AST · строки 322–325

```
324 Вызывает ApplyParamsAndDefaultsInternal(Obj, Args, false, EnumerableSeparator)
```

<a id="sym-5622"></a>

## ApplyParamsAndDefaults

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 327 · method

```
ApplyParamsAndDefaults(object Obj, string[] Args, char EnumerableSeparator = ',')
```

AST · строки 327–330

```
329 Вызывает ApplyParamsAndDefaultsInternal(Obj, Args, true, EnumerableSeparator)
```

<a id="sym-5623"></a>

## SetMemberValue

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 332 · method

```
SetMemberValue(MemberInfo Member, object Obj, object Value)
```

AST · строки 332–342

```
334 Если Member is PropertyInfo
336   Вызывает ((PropertyInfo)Member).SetValue(Obj, Value)
338 Иначе
338   Если Member is FieldInfo
340     Вызывает ((FieldInfo)Member).SetValue(Obj, Value)
```

<a id="sym-5624"></a>

## ApplyDefaultValue

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 344 · method

```
ApplyDefaultValue(AutoParam Param, MemberInfo Member, Type MemberType, object Obj, char EnumerableSeparator = ',')
```

AST · строки 344–362

```
346 Объявляет — object DefaultValue = Param.Default;
348 Если IsEnumerableType(MemberType, out Type ElementType) && DefaultValue is string DefaultString
350   Записывает в DefaultValue значение ConstructEnumerableFromString(Member, MemberType, ElementType, DefaultString, EnumerableSeparator)
353 Если DefaultValue != null && DefaultValue.GetType() != MemberType
355   Выбрасывает исключение — throw new AutomationException("AutoParam Default Value for member {0} is type {1}, not {2}", Member.Name, DefaultValue.GetType(), MemberType);
358 Если DefaultValue != null
360   Вызывает SetMemberValue(Member, Obj, DefaultValue)
```

<a id="sym-5625"></a>

## ConstructComplexObject

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 364 · method

```
ConstructComplexObject(string[] Args, MemberInfo Member, Type MemberType, object Obj, bool bApplyDefaults, char EnumerableSeparator = ',')
```

AST · строки 364–395

```
366 Объявляет — object ComplexObject = null;
369 Если Member is PropertyInfo
371   Записывает в ComplexObject значение ((PropertyInfo)Member).GetValue(Obj)
373 Иначе
373   Если Member is FieldInfo
375     Записывает в ComplexObject значение ((FieldInfo)Member).GetValue(Obj)
379 Если ComplexObject == null
381   Защищённый блок — try
383     Записывает в ComplexObject значение Activator.CreateInstance(MemberType)
385     Обработчик исключения — catch
387       Выбрасывает исключение — throw new AutomationException("AutoParam was unable to construct an instance of {0}. Add a default constructor to the class {0}!", MemberType);
392 Вызывает ApplyParamsAndDefaultsInternal(ComplexObject, Args, bApplyDefaults, EnumerableSeparator)
394 Возвращает ComplexObject
```

<a id="sym-5626"></a>

## ConstructEnumerableFromString

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 397 · method

```
ConstructEnumerableFromString(MemberInfo Member, Type MemberType, Type ElementType, string Value, char EnumerableSeparator = ',')
```

AST · строки 397–465

```
399 Если string.IsNullOrEmpty(Value)
401   Возвращает null
404 Иначе
406   Объявляет — string[] SplitValues = Value.Split(EnumerableSeparator, StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
409   Объявляет — Array ConvertedArray = Array.CreateInstance(ElementType, SplitValues.Length);
410   Цикл — for (int Index = 0; Index < SplitValues.Length; Index++)
412     Если IsSimple(ElementType)
414       Если ElementType.IsEnum
416         Вызывает ConvertedArray.SetValue(Enum.Parse(ElementType, SplitValues[Index], true), Index)
419       Иначе
420         Вызывает ConvertedArray.SetValue(Convert.ChangeType(SplitValues[Index], ElementType), Index)
424     Иначе
425       Выбрасывает исключение — throw new AutomationException("Member {0} of type {1} uses an invalid element type {2}. AutoParam only supports enumerables of simple types (int, string, etc)", Member.Name, MemberType, ElementType);
429   Объявляет — object ConstructedEnumerable = null;
432   Если MemberType.IsArray
434     Записывает в ConstructedEnumerable значение ConvertedArray
436   Иначе
436     Если MemberType.IsGenericType
438       Объявляет — Type GenericTypeDef = MemberType.GetGenericTypeDefinition();
441       Если GenericTypeDef == typeof(List<>) || MemberType == typeof(IList<>).MakeGenericType(ElementType) || MemberType == typeof(ICollection<>).MakeGenericType(ElementType) || MemberType == typeof(IEnumerable<>).MakeGenericType(ElementType)
446         Объявляет — Type EnumerableType = typeof(List<>).MakeGenericType(ElementType);
447         Записывает в ConstructedEnumerable значение Activator.CreateInstance(EnumerableType, [ConvertedArray])
450       Иначе
452         Защищённый блок — try
454           Записывает в ConstructedEnumerable значение Activator.CreateInstance(MemberType, [ConvertedArray])
456           Обработчик исключения — catch
458             Выбрасывает исключение — throw new AutomationException("AutoParam is unable to create an instance of {0} from an array. Ensure it has a constructor accepting IEnumerable<{1}> if you wish to use AutoParam.", MemberType, ElementType);
463   Возвращает ConstructedEnumerable
```

<a id="sym-5627"></a>

## AutoParamWithNames

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 520 · method

```
AutoParamWithNames(object Default, params string[] OptionNames)
```

Границы Ctags · строки 520–523

```
522 Пустое тело функции.
```

<a id="sym-5628"></a>

## AutoParamWithNames

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.AutoParam.cs, строка 525 · method

```
AutoParamWithNames(params string[] OptionNames)
```

Границы Ctags · строки 525–528

```
527 Пустое тело функции.
```

<a id="sym-5629"></a>

## TestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 7 · method

```
TestException(string Msg)
```

Границы Ctags · строки 7–10

```
9 Пустое тело функции.
```

<a id="sym-5630"></a>

## TestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 12 · method

```
TestException(string Message, System.Exception InnerException)
```

Границы Ctags · строки 12–15

```
14 Пустое тело функции.
```

<a id="sym-5631"></a>

## TestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 17 · method

```
TestException(string Format, params object[] Args)
```

Границы Ctags · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-5632"></a>

## NonCriticalTestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 25 · method

```
NonCriticalTestException(string Msg)
```

Границы Ctags · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-5633"></a>

## NonCriticalTestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 29 · method

```
NonCriticalTestException(string Message, System.Exception InnerException)
```

Границы Ctags · строки 29–32

```
31 Пустое тело функции.
```

<a id="sym-5634"></a>

## NonCriticalTestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 34 · method

```
NonCriticalTestException(string Format, params object[] Args)
```

Границы Ctags · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-5635"></a>

## DeviceException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 42 · method

```
DeviceException(string Msg)
```

Границы Ctags · строки 42–45

```
44 Пустое тело функции.
```

<a id="sym-5636"></a>

## DeviceException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 47 · method

```
DeviceException(string Message, System.Exception InnerException)
```

Границы Ctags · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-5637"></a>

## DeviceException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 52 · method

```
DeviceException(string Format, params object[] Args)
```

Границы Ctags · строки 52–55

```
54 Пустое тело функции.
```

<a id="sym-5638"></a>

## InterruptTestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 64 · method

```
InterruptTestException(string Msg)
```

Границы Ctags · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-5639"></a>

## InterruptTestException

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Exception.cs, строка 68 · method

```
InterruptTestException(string Message, System.Exception InnerException)
```

Границы Ctags · строки 68–71

```
70 Пустое тело функции.
```

<a id="sym-5640"></a>

## Params

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 18 · method

```
Params(IEnumerable<string>InArgs)
```

Границы Ctags · строки 18–22

```
21 Записывает в AllArguments значение InArgs.Select(S => S.StartsWith("-") ? S.Substring(1) : S).ToArray()
```

<a id="sym-5641"></a>

## ParseParam

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 29 · method

```
ParseParam(string Param)
```

AST · строки 29–41

```
31 Перебор — foreach (string Arg in AllArguments)
33   Объявляет — string StringArg = Arg;
35   Если StringArg.ToString().Equals(Param, StringComparison.InvariantCultureIgnoreCase)
37     Возвращает true
40 Возвращает false
```

<a id="sym-5642"></a>

## ParseParams

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 49 · method

```
ParseParams(params string[] Params)
```

AST · строки 49–60

```
51 Перебор — foreach(string Param in Params)
53   Если ParseParam(Param)
55     Возвращает true
59 Возвращает false
```

<a id="sym-5643"></a>

## ParseValues

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 71 · method

```
ParseValues(string Param, bool CommaSeparated=false, List<string> Default = default)
```

AST · строки 71–136

```
73 Объявляет — List<string> FoundValues = new List<string>();
75 Если !Param.EndsWith("=")
77   Обновляет Param операцией += с "="
79 Перебор — foreach (string Arg in AllArguments)
81   Объявляет — string StringArg = Arg;
83   Если StringArg.StartsWith(Param, StringComparison.InvariantCultureIgnoreCase)
85     Объявляет — string Value = StringArg.Substring(Param.Length);
87     Если CommaSeparated == false
89       Вызывает FoundValues.Add(Value)
92     Иначе
94       Вызывает FoundValues.AddRange(Value.Split(new char[] { ',' }, StringSplitOptions.RemoveEmptyEntries).Select(S => S.Trim()))
130 Если (FoundValues.Count == 0) && (Default != default)
132   Возвращает Default
135 Возвращает FoundValues
```

<a id="sym-5644"></a>

## ParseValue

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 145 · method

```
ParseValue(string Param, string Default = null)
```

AST · строки 145–150

```
147 Объявляет — var Values = ParseValues(Param);
149 Возвращает Values.Count > 0 ? Values.First() : Default
```

<a id="sym-5645"></a>

## ParseValue

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 159 · method

```
ParseValue(string Param, int Default = 0)
```

AST · строки 159–169

```
161 Объявляет — string Value = ParseValue(Param, Convert.ToString(Default));
163 Если Value == null
165   Возвращает Default
168 Возвращает Convert.ToInt32(Value)
```

<a id="sym-5646"></a>

## ParseValue

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 178 · method

```
ParseValue(string Param, float Default = 0)
```

AST · строки 178–188

```
180 Объявляет — string Value = ParseValue(Param, Convert.ToString(Default));
182 Если Value == null
184   Возвращает Default
187 Возвращает Convert.ToSingle(Value)
```

<a id="sym-5647"></a>

## ArgumentWithParams

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 195 · method

```
ArgumentWithParams(string InArgument, IEnumerable<string> InArgs)
```

Границы Ctags · строки 195–199

```
198 Записывает в Argument значение InArgument
```

<a id="sym-5648"></a>

## CreateFromString

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Params.cs, строка 203 · method

```
CreateFromString(string Input)
```

AST · строки 203–262

```
205 Объявляет — List<ArgumentWithParams> TestsWithParams = new List<ArgumentWithParams>();
208 Объявляет — MatchCollection Matches = Regex.Matches(Input, @"([^,]+?)(?:\((.+?)\))?(?:,|\z)");
210 Перебор — foreach (Match M in Matches)
212   Объявляет — string Name = M.Groups[1].ToString().Trim();
214   Объявляет — string Params = M.Groups[2].ToString();
217   Объявляет — List<string> TestArgs = new List<string>();
218   Объявляет — string CurrentArg = "";
220   Объявляет — bool InQuote = false;
222   Цикл — for (int i = 0; i < Params.Length; i++)
224     Объявляет — char C = Params[i];
226     Объявляет — bool LastChar = i == Params.Length - 1;
228     Объявляет — bool IsQuote = C == '\'';
231     Объявляет — bool IsComma = C == ',' && !InQuote;
234     Если IsQuote
236       Записывает в InQuote значение !InQuote
237       Переходит к следующей итерации — continue;
241     Если IsComma
243       Вызывает TestArgs.Add(CurrentArg.Trim())
244       Записывает в CurrentArg значение ""
247     Иначе
248       Обновляет CurrentArg операцией += с C
253   Если CurrentArg.Length > 0
255     Вызывает TestArgs.Add(CurrentArg.Trim())
258   Вызывает TestsWithParams.Add(new ArgumentWithParams(Name, TestArgs.ToArray()))
261 Возвращает TestsWithParams
```

<a id="sym-5649"></a>

## TestExecutionInfo

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 102 · method

```
TestExecutionInfo(ITestNode InNode)
```

Границы Ctags · строки 102–107

```
104 Записывает в FirstReadyCheckTime значение TimeSetupBegan = TimeSetupEnded = TimeTestEnded = DateTime.MinValue
105 Записывает в TestNode значение InNode
106 Записывает в CancellationReason значение string.Empty
```

<a id="sym-5650"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 109 · method

```
ToString()
```

AST · строки 109–112

```
111 Возвращает TestNode.ToString()
```

<a id="sym-5651"></a>

## TestExecutor

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 134 · method

```
TestExecutor(string InBuildCommand)
```

Границы Ctags · строки 134–138

```
136 Записывает в BuildCommandThatLaunchedExecutor значение InBuildCommand.Split(".").Last()
137 Записывает в RunningTests значение new List<TestExecutionInfo>()
```

<a id="sym-5652"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 140 · method

```
Dispose()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-5653"></a>

## ExecuteTests

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 149 · method

```
ExecuteTests(TestExecutorOptions InOptions, IEnumerable<ITestNode> RequiredTests)
```

AST · строки 149–639

```
151 Записывает в Options значение InOptions
153 Вызывает Log.Info("Preparing to start {Number} automation test(s)", RequiredTests.Count())
156 Объявляет — Action CancelHandler = delegate () { Log.Info("Cancelling Tests"); IsCancelled = true; };
162 Объявляет — Action PostCancelHandler = delegate () { HaveReceivedPostAbort = true; };
167 Вызывает Globals.AbortHandlers.Add(CancelHandler)
168 Вызывает Globals.PostAbortHandlers.Add(PostCancelHandler)
170 Записывает в CurrentTestPass значение 0
172 Записывает в IsRunning значение true
174 Объявляет — int MaxParallelTasks = 0;
175 Объявляет — int MaxStartingTasks = 0;
178 Если Options.Parallel > 1
180   Записывает в RequiredTests значение RequiredTests.OrderBy(Node => Node.Priority)
183 Объявляет — Dictionary<string, int> TestIterationsPassed = new Dictionary<string, int>();
184 Объявляет — Dictionary<string, int> TestIterationsInterrupted = new Dictionary<string, int>();
185 Объявляет — Dictionary<string, int> TestIterationsFailed = new Dictionary<string, int>();
186 Объявляет — Dictionary<string, int> TestIterationsPassedWithWarnings = new Dictionary<string, int>();
189 Если Directory.Exists(ProcessUtils.LocalLogsPath)
191   Вызывает SystemHelpers.Delete(new DirectoryInfo(ProcessUtils.LocalLogsPath), true, true)
194 Цикл — for (CurrentTestPass = 0; CurrentTestPass < Options.TestIterations; CurrentTestPass++)
197   Если IsCancelled
199     Выходит из ближайшего цикла или switch — break;
202   Если CurrentTestPass > 0
206     Объявляет — const int CrashProcessingDelayTimeMs = 10000;
211     Объявляет — const int MaxCooldownSeconds = 9999;
212     Объявляет — int CooldownSeconds = Math.Clamp(Options.TestIterationCooldownSeconds, 0, MaxCooldownSeconds);
213     Объявляет — int TestIterationCooldownMs = CooldownSeconds * 1000;
214     Если CooldownSeconds > 0
216       Вызывает Log.Info("Cooling down for {CooldownSeconds} seconds", CooldownSeconds)
219     Вызывает Thread.Sleep(Math.Max(CrashProcessingDelayTimeMs, TestIterationCooldownMs))
222   Объявляет — DateTime StartPassTime = DateTime.Now;
224   Вызывает Log.Info("Starting test iteration {Index} of {Total}", CurrentTestPass + 1, Options.TestIterations)
227   Объявляет — List<TestExecutionInfo> PendingTests = RequiredTests.Select(N => new TestExecutionInfo(N)).ToList();
230   Объявляет — List<TestExecutionInfo> StartingTests = new List<TestExecutionInfo>();
232   Объявляет — List<Thread> StartingTestThreads = new List<Thread>();
235   Объявляет — List<TestExecutionInfo> RunningTests = new List<TestExecutionInfo>();
238   Объявляет — List<TestExecutionInfo> CompletedTests = new List<TestExecutionInfo>();
240   Объявляет — DateTime LastUpdateMsg = DateTime.MinValue;
241   Объявляет — DateTime LastReadyCheck = DateTime.MinValue;
242   Объявляет — DateTime LastStatusUpdateTime = DateTime.MinValue;
244   Объявляет — const double ReadyCheckPeriod = 30.0;
245   Объявляет — const double StatusUpdatePeriod = 60.0;
247   Цикл с условием — while (CompletedTests.Count() < RequiredTests.Count() && IsCancelled == false)
249     Вызывает Monitor.Enter(Globals.MainLock)
251     Объявляет — int SecondsRunning = (int)(DateTime.Now - StartPassTime).TotalSeconds;
253     Объявляет — int InProgressCount = RunningTests.Count() + StartingTests.Count();
255     Объявляет — double TimeSinceLastReadyCheck = (DateTime.Now - LastReadyCheck).TotalSeconds;
258     Если InProgressCount < Options.Parallel && PendingTests.Count() > 0 && TimeSinceLastReadyCheck >= ReadyCheckPeriod
262       Объявляет — TestExecutionInfo TestToStart = null;
264       Объявляет — List<ITestNode> TestsFailingToStart = new List<ITestNode>();
268       Цикл — for (int i = 0; i < PendingTests.Count(); i++)
270         Объявляет — TestExecutionInfo NodeInfo = PendingTests[i];
271         Объявляет — ITestNode Node = NodeInfo.TestNode;
273         Объявляет — bool IsTestReady = false;
275         Защищённый блок — try
277           Записывает в IsTestReady значение Node.IsReadyToStart()
279           Обработчик исключения — catch (System.Exception ex)
281             Если ex.InnerException != null && ex.InnerException is WebException && (ex.InnerException as WebException).Response != null && ((ex.InnerException as WebException).Response as HttpWebResponse).StatusCode == HttpStatusCode.Conflict
285               Вызывает Log.Info(ex.ToString())
289             Иначе
290               Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Test {Name} threw an exception during ready check. Ex: {Exception}", Node, ex)
291               Вызывает Node.AddTestEvent(new UnrealTestEvent(EventSeverity.Error, "Test Failed to Start", new List<string> { ex.Message }))
292               Записывает в PendingTests[i] значение null
293               Записывает в NodeInfo.TimeSetupBegan значение NodeInfo.TimeSetupEnded = NodeInfo.TimeTestEnded = DateTime.Now
294               Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.FailedToStart, "The test encountered a failure on startup.")
295               Записывает в NodeInfo.Result значение TestExecutionInfo.ExecutionResult.Interrupted
296               Вызывает CompletedTests.Add(NodeInfo)
300         Если IsTestReady
303           Записывает в TestToStart значение NodeInfo
305           Если NodeInfo.FirstReadyCheckTime == DateTime.MinValue
307             Записывает в NodeInfo.FirstReadyCheckTime значение DateTime.Now
309           Выходит из ближайшего цикла или switch — break;
312         Иначе
317           Если RunningTests.Count() == 0 && StartingTests.Count() == 0
319             Если NodeInfo.FirstReadyCheckTime == DateTime.MinValue
321               Записывает в NodeInfo.FirstReadyCheckTime значение DateTime.Now
324             Объявляет — double TimeWaiting = (DateTime.Now - NodeInfo.FirstReadyCheckTime).TotalSeconds;
325             Если TimeWaiting >= Options.Wait
327               Объявляет — string Pool = string.IsNullOrEmpty(Globals.DevicePoolId)? string.Empty : $" from {Globals.DevicePoolId} pool";
328               Вызывает Log.Error(KnownLogEvents.Gauntlet_DeviceEvent, "Test {TestName} has been waiting to run resource-free for {Time:00} seconds{Pool}. Removing from wait list", Node, TimeWaiting, Pool)
329               Вызывает Node.AddTestEvent(new UnrealTestEvent(EventSeverity.Error, "Insufficient devices found", new List<string> {string.Format("Test {0} was unable to find enough devices after trying for {1:00} seconds.", Node, TimeWaiting), "This is not a test-related failure."}))
330               Записывает в PendingTests[i] значение null
331               Записывает в NodeInfo.TimeSetupBegan значение NodeInfo.TimeSetupEnded = NodeInfo.TimeTestEnded = DateTime.Now
332               Записывает в NodeInfo.Result значение TestExecutionInfo.ExecutionResult.NotStarted
333               Вызывает Horde.ReportInvalidatingIssue(Horde.GauntletHordeStepMessage.NotEnoughDevices, "The test was unable to secure enough devices to run.")
334               Вызывает CompletedTests.Add(NodeInfo)
341       Записывает в PendingTests значение PendingTests.Where(T => T != null).ToList()
343       Если TestToStart != null
345         Вызывает Log.Info("Test {Name} is ready to run", TestToStart)
347         Вызывает PendingTests.Remove(TestToStart)
348         Вызывает StartingTests.Add(TestToStart)
352         Объявляет — Thread StartThread = new Thread(() => { Thread.CurrentThread.IsBackground = true; // start the test, this also fills in the pre/post start times bool Started = StartTest(TestToStart, CurrentTestPass, Options.TestIterations); lock (Globals.MainLock) { if (Started == false) { TestToStart.TimeSetupEnded = TestToStart.TimeTestEnded = DateTime.Now; TestToStart.Result = TestExecutionInfo.ExecutionResult.Interrupted; CompletedTests.Add(TestToStart); Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Test {Name} failed to start", TestToStart); } else { RunningTests.Add(TestToStart); } StartingTests.Remove(TestToStart); StartingTestThreads.Remove(Thread.CurrentThread); } });
378         Если StartingTests.Count > MaxStartingTasks
380           Записывает в MaxStartingTasks значение StartingTests.Count
384         Вызывает StartingTestThreads.Add(StartThread)
385         Вызывает StartThread.Start()
388       Иначе
390         Записывает в LastReadyCheck значение DateTime.Now
395     Перебор — foreach (TestExecutionInfo TestInfo in RunningTests)
399       Объявляет — TestResult Result = TickTest(TestInfo);
402       Если Result == TestResult.Invalid
404         Объявляет — TimeSpan RunningTime = DateTime.Now - CurrentTestStartTime;
406         Если (SecondsRunning % 60) == 0
408           Вызывает Log.Verbose("Test {Name} is still running. {Elapsed:00} seconds elapsed, will timeout in {Max:00} seconds", TestInfo, RunningTime.TotalSeconds, TestInfo.TestNode.MaxDuration - RunningTime.TotalSeconds)
413           Записывает в LastUpdateMsg значение DateTime.Now
417       Иначе
418         Записывает в TestInfo.TimeTestEnded значение DateTime.Now
419         Выбор ветви — switch (Result)
420           Операция — { case TestResult.Passed: { TestInfo.Result = TestExecutionInfo.ExecutionResult.Passed; break; } case TestResult.Failed: { TestInfo.Result = TestExecutionInfo.ExecutionResult.Failed; break; } default: { // Default to "Interrupt"... if the test actually Failed, then the test case should explicitly say so TestInfo.Result = TestExecutionInfo.ExecutionResult.Interrupted; break; } }
438         Вызывает CompletedTests.Add(TestInfo)
443     Записывает в RunningTests значение RunningTests.Where(R => CompletedTests.Contains(R) == false).ToList()
445     Если (DateTime.Now - LastStatusUpdateTime).TotalSeconds >= StatusUpdatePeriod
447       Записывает в LastStatusUpdateTime значение DateTime.Now
448       Вызывает Log.Info("Status: Completed:{Completed}, Running:{Running}, Starting: {Starting}, Waiting:{Waiting}", CompletedTests.Count(), RunningTests.Count(), StartingTests.Count(), PendingTests.Count())
452     Если InProgressCount > MaxParallelTasks
454       Записывает в MaxParallelTasks значение RunningTests.Count()
458     Вызывает Monitor.Exit(Globals.MainLock)
461     Вызывает Thread.Sleep(500)
464   Если IsCancelled
466     Объявляет — DateTime StartTime = DateTime.Now;
467     Вызывает Log.Info("Cleaning up pending and running tests.")
468     Цикл с условием — while (HaveReceivedPostAbort == false)
470       Вызывает Thread.Sleep(500)
471       Объявляет — double Elapsed = (DateTime.Now - StartTime).TotalSeconds;
473       Если Elapsed >= 5
475         Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Giving up waiting for tests after {Elapsed:00} seconds", Elapsed)
476         Выходит из ближайшего цикла или switch — break;
480     Объявляет — TimeSpan ThreadTimeout = TimeSpan.FromSeconds(Options.StartingThreadShutdownLimitSeconds);
481     Вызывает Parallel.ForEach(StartingTestThreads, Thread => { Log.Info("Attempting to join test start thread: {ThreadName} | {ThreadId}", Thread.Name, Thread.ManagedThreadId); if (!Thread.Join(ThreadTimeout)) { Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Failed to join the thread {Thread} | {ThreadId} after {Timeout} seconds.", Thread.Name, Thread.ManagedThreadId, ThreadTimeout.TotalSeconds); } })
491     Перебор — foreach (TestExecutionInfo TestInfo in StartingTests)
493       Вызывает Log.Info("Forcing pending test {Name} to run CleanupTest", TestInfo.TestNode.Name)
494       Вызывает TestInfo.TestNode.CleanupTest()
495       Вызывает CompletedTests.Add(TestInfo)
498     Перебор — foreach (TestExecutionInfo TestInfo in RunningTests)
500       Вызывает Log.Info("Ticking test {Name} to cancel", TestInfo.TestNode.Name)
501       Объявляет — TestResult Res = TickTest(TestInfo);
502       Вызывает CompletedTests.Add(TestInfo)
504       Если Res != TestResult.Failed
506         Вызывает Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Ticking of cancelled test {Name} returned {Result}", TestInfo.TestNode.Name, Res)
511   Иначе
512     Объявляет — TimeSpan PassDuration = DateTime.Now - StartPassTime;
514     Объявляет — int InterruptCount = 0;
515     Объявляет — int FailedCount = 0;
516     Объявляет — int TestCount = CompletedTests.Count;
518     Вызывает CompletedTests.ForEach(T => { TimeSpan TimeWaiting = T.FirstReadyCheckTime - T.TimeSetupBegan; TimeSpan SetupTime = T.TimeSetupEnded - T.TimeSetupBegan; TimeSpan TestDuration = T.TimeTestEnded - T.TimeSetupEnded; // status msg, kept uniform to avoid spam on notifiers (ie. don't include timestamps, etc) string Msg = string.Format("Test {0} {1}", T.TestNode, T.Result); bool TestHadFailures = T.Result == TestExecutionInfo.ExecutionResult.Failed; bool TestHadInterrupts = !TestHadFailures && T.Result != TestExecutionInfo.ExecutionResult.Passed && T.Result != TestExecutionInfo.ExecutionResult.Skipped; bool TestHadWarnings = T.TestNode.GetWarnings().Any(); if (TestHadFailures) { FailedCount++; } if (TestHadInterrupts) { InterruptCount++; } // increment counts for each test if (!TestIterationsPassed.ContainsKey(T.TestNode.Name)) { TestIterationsPassed[T.TestNode.Name] = 0; TestIterationsInterrupted[T.TestNode.Name] = 0; TestIterationsFailed[T.TestNode.Name] = 0; TestIterationsPassedWithWarnings[T.TestNode.Name] = 0; } if (TestHadInterrupts) { TestIterationsInterrupted[T.TestNode.Name]++; } else if (TestHadFailures) { TestIterationsFailed[T.TestNode.Name]++; } else if (TestHadWarnings) { TestIterationsPassedWithWarnings[T.TestNode.Name]++; } else { TestIterationsPassed[T.TestNode.Name]++; } Log.Info(Msg); // log test timing to info Log.Info("Test Time: {Duration:mm\\:ss} (Waited:{Waited:mm\\:ss}, Setup:{Setup:mm\\:ss})", TestDuration, TimeWaiting, SetupTime); })
573     Если Options.Parallel > 1
575       Вызывает Log.Info("MaxParallelTasks: {Count}", MaxParallelTasks)
576       Вызывает Log.Info("MaxStartingTasks: {Count}", MaxStartingTasks)
580     Вызывает ReportMainSummary(CurrentTestPass + 1, Options.TestIterations, PassDuration, CompletedTests)
582     Если (FailedCount > 0 || InterruptCount > 0) && Options.StopOnError
584       Выходит из ближайшего цикла или switch — break;
589 Объявляет — int TotalTests = RequiredTests.Count() * Options.TestIterations;
590 Объявляет — int InterruptTestCount = TestIterationsInterrupted.Values.Sum();
591 Объявляет — int FailedTestCount = TestIterationsFailed.Values.Sum();
594 Если Options.TestIterations > 1
596   Объявляет — MarkdownBuilder MB = new MarkdownBuilder();
598   Вызывает MB.HorizontalLine()
600   Вызывает MB.Paragraph(string.Format("All iterations completed. {0} of {1} executed tests completed without error", TotalTests - (FailedTestCount + InterruptTestCount), TotalTests))
602   Объявляет — List<string> Lines = new List<string>();
603   Перебор — foreach (ITestNode Test in RequiredTests)
605     Объявляет — int IterationsWithInterrupts = TestIterationsInterrupted[Test.Name];
606     Объявляет — int IterationsWithFailures = TestIterationsFailed[Test.Name];
607     Объявляет — int IterationsWithWarnings = TestIterationsPassedWithWarnings[Test.Name];
608     Объявляет — int IterationsWithPasses = TestIterationsPassed[Test.Name];
610     Вызывает Lines.Add(string.Format("{0}: {1} Iterations, {2} Passed, {3} Passed with Warnings, {4} Failed, {5} Interrupts", Test.Name, Options.TestIterations, IterationsWithPasses, IterationsWithWarnings, IterationsWithFailures, IterationsWithInterrupts))
614   Вызывает MB.UnorderedList(Lines)
616   Если InterruptTestCount > 0
618     Вызывает MB.Paragraph(string.Format("Error: {0} of {1} executed tests had Interrupts.", InterruptTestCount, TotalTests))
620   Если FailedTestCount > 0
622     Вызывает MB.Paragraph(string.Format("Error: {0} of {1} executed tests failed.", FailedTestCount, TotalTests))
626   Вызывает MB.Paragraph(string.Format("{0} total tests passed.", TotalTests - (InterruptTestCount + FailedTestCount)))
628   Вызывает MB.HorizontalLine()
630   Вызывает Log.Info(MB.ToString())
633 Записывает в IsRunning значение false
635 Вызывает Globals.AbortHandlers.Remove(CancelHandler)
636 Вызывает Globals.PostAbortHandlers.Remove(PostCancelHandler)
638 Возвращает InterruptTestCount == 0 && FailedTestCount == 0 && !IsCancelled
```

<a id="sym-5654"></a>

## StartTest

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 648 · method

```
StartTest(TestExecutionInfo TestInfo, int Pass, int NumPasses)
```

AST · строки 648–670

```
650 Объявляет — string Name = TestInfo.TestNode.Name;
652 Вызывает Log.Info("Starting Test {TestName}", TestInfo)
654 Защищённый блок — try
656   Записывает в TestInfo.TimeSetupBegan значение DateTime.Now
657   Если TestInfo.TestNode.StartTest(Pass, NumPasses)
659     Записывает в CurrentTestStartTime значение TestInfo.TimeSetupEnded = DateTime.Now
660     Вызывает Log.Info("Launched test {TestName} at {StartTime}", Name, TestInfo.TimeSetupEnded.ToString("h:mm:ss"))
661     Возвращает true
664   Обработчик исключения — catch (Exception Ex)
666     Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Test {Name} threw an exception during launch. Skipping test. Ex: {Exception}", Name, Ex)
669 Возвращает false
```

<a id="sym-5655"></a>

## ReportTestSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 677 · method

```
ReportTestSummary(TestExecutionInfo TestInfo)
```

AST · строки 677–737

```
679 Вызывает Log.SuspendSanitization()
681 Объявляет — string Summary = TestInfo.TestNode.GetTestSummary();
684 Вызывает Summary.Split('\n').ToList().ForEach(L => { if (L.Contains("Error: ")) { Log.Error(KnownLogEvents.Gauntlet_TestEvent, " " + L); } else if (L.Contains("Warning: ")) { Log.Warning(KnownLogEvents.Gauntlet_TestEvent, " " + L); } else { Log.Info(" " + L); } })
699 Вызывает Log.ResumeSanitization()
702 Если TestInfo.TestNode.LogWarningsAndErrorsAfterSummary
704   Вызывает TestInfo.TestNode.GetErrors().ToList().ForEach(E => Log.Error(KnownLogEvents.Gauntlet_TestEvent, E))
706   Вызывает TestInfo.TestNode.GetWarnings().ToList().ForEach(E => Log.Warning(KnownLogEvents.Gauntlet_TestEvent, E))
710 Если TestInfo.FinalResult != TestResult.Passed
712   Вызывает Log.Info("{TestInfo} result={Result}", TestInfo, TestInfo.FinalResult)
713   Если string.IsNullOrEmpty(TestInfo.CancellationReason) == false
715     Вызывает Log.Info("\tReason: {Reason}", TestInfo.CancellationReason)
719 Иначе
720   Если TestInfo.TestNode.GetWarnings().Any()
722     Вызывает Log.Info("{TestInfo} result={Result} with warnings", TestInfo, TestInfo.FinalResult)
725   Иначе
726     Вызывает Log.Info("{TestInfo} result={Result}", TestInfo, TestInfo.FinalResult)
731 Объявляет — string RunLocalString = TestInfo.TestNode.GetRunLocalCommand(BuildCommandThatLaunchedExecutor);
732 Вызывает Log.Info("How to run locally: ({0})", RunLocalString)
735 Объявляет — string FormattedArgs = Regex.Replace(RunLocalString, @" (?=[^-]*(-|$))", "\n\t");
736 Вызывает Log.Info("Arguments used:\n\t{0}", FormattedArgs)
```

<a id="sym-5656"></a>

## ReportMainSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 747 · method

```
ReportMainSummary(int CurrentPass, int NumPasses, TimeSpan Duration, IEnumerable<TestExecutionInfo> AllInfo)
```

AST · строки 747–813

```
750 Объявляет — MarkdownBuilder MB = new MarkdownBuilder();
752 Объявляет — int TestCount = AllInfo.Count();
753 Объявляет — int FailedCount = AllInfo.Where(T => T.FinalResult != TestResult.Passed).Count();
754 Объявляет — int WarningCount = AllInfo.Where(T => T.TestNode.GetWarnings().Any()).Count();
756 Объявляет — var SortedInfo = AllInfo;
759 Если FailedCount > 0 || WarningCount > 0
761   Записывает в SortedInfo значение AllInfo.OrderByDescending(T => { if (T.FinalResult != TestResult.Passed) { return 10; } if (T.TestNode.GetWarnings().Any()) { return 5; } return 0; })
778 Если Options.DeferReports
781   Перебор — foreach (TestExecutionInfo Info in SortedInfo)
783     Вызывает ReportTestSummary(Info)
788 Если NumPasses > 1
790   Вызывает Log.Info("Completed test pass {Index} of {Total}.", CurrentPass, NumPasses)
794 Если TestCount > 1
796   Вызывает MB.H2(string.Format("{0} of {1} Tests Passed in {2:mm\\:ss}. ({3} Failed, {4} Passed with Warnings)", TestCount - FailedCount, TestCount, Duration, FailedCount, WarningCount))
799   Объявляет — List<string> TestResults = new List<string>();
800   Перебор — foreach (TestExecutionInfo Info in SortedInfo)
802     Объявляет — string WarningString = Info.TestNode.GetWarnings().Any() ? " With Warnings" : "";
803     Вызывает TestResults.Add(string.Format("\t{0} result={1}{2} (Waited={3:mm\\:ss}, Duration={4:mm\\:ss})", Info, Info.FinalResult, WarningString, Info.WaitDuration, Info.TestDuration))
808   Вызывает MB.UnorderedList(TestResults)
812 Вызывает MB.ToString().Split('\n').ToList().ForEach(L => Log.Info("  " + L))
```

<a id="sym-5657"></a>

## TickTest

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 815 · method

```
TickTest(TestExecutionInfo TestInfo)
```

AST · строки 815–958

```
818 Защищённый блок — try
820   Вызывает TestInfo.TestNode.TickTest()
822   Обработчик исключения — catch (Exception Ex)
824     Записывает в TestInfo.CancellationReason значение string.Format("Test {0} threw an exception. Cancelling. Ex: {1}", TestInfo.TestNode.Name, Ex)
825     Записывает в TestInfo.FinalResult значение TestResult.Cancelled
829 Объявляет — bool TestIsRunning = TestInfo.TestNode.GetTestStatus() == TestStatus.InProgress;
831 Объявляет — TimeSpan RunningTime = DateTime.Now - CurrentTestStartTime;
833 Если TestIsRunning && RunningTime.TotalSeconds > TestInfo.TestNode.MaxDuration && !Options.NoTimeout
835   Если TestInfo.TestNode.MaxDurationReachedResult == EMaxDurationReachedResult.Failure
837     Записывает в TestInfo.CancellationReason значение string.Format("Terminating Test {0} due to maximum duration of {1} seconds. ", TestInfo.TestNode, TestInfo.TestNode.MaxDuration)
838     Записывает в TestInfo.FinalResult значение TestResult.TimedOut
839     Вызывает Log.Verbose("Terminating current test pass {TestName} due to maximum duration of {TestMaxDuration} seconds.", TestInfo.TestNode, TestInfo.TestNode.MaxDuration)
840     Вызывает Horde.UpdateStepMessage(Horde.GauntletHordeStepMessage.TestTimeoutExceeded)
842   Иначе
842     Если TestInfo.TestNode.MaxDurationReachedResult == EMaxDurationReachedResult.Success
844       Записывает в TestInfo.FinalResult значение TestResult.Passed
845       Записывает в TestIsRunning значение false
846       Вызывает Log.Info("Test {Name} successfully reached maximum duration of {Time} seconds. ", TestInfo.TestNode, TestInfo.TestNode.MaxDuration)
850 Если IsCancelled
852   Записывает в TestInfo.CancellationReason значение string.Format("Cancelling Test {0} on request", TestInfo.TestNode)
853   Записывает в TestInfo.FinalResult значение TestResult.Cancelled
854   Вызывает Log.Info(TestInfo.CancellationReason)
857 Если !string.IsNullOrEmpty(TestInfo.CancellationReason)
859   Вызывает TestInfo.TestNode.SetCancellationReason(TestInfo.CancellationReason)
863 Если TestIsRunning == false || TestInfo.FinalResult != TestResult.Invalid
866   Защищённый блок — try
870     Вызывает Log.Info("*")
871     Вызывает Log.Info("****************************************************************")
872     Вызывает Log.Info("Finished Test: {Name} in {Time:mm\\:ss}", TestInfo, DateTime.Now - TestInfo.TimeSetupEnded)
875     Вызывает TestInfo.TestNode.StopTest(TestIsRunning && TestInfo.FinalResult != TestResult.Cancelled ? StopReason.MaxDuration : StopReason.Completed)
876     Записывает в TestInfo.TimeTestEnded значение DateTime.Now
878     Объявляет — TestResult NodeResult = TestInfo.TestNode.GetTestResult();
879     Если NodeResult == TestResult.WantRetry
881       Записывает в TestInfo.FinalResult значение TestResult.WantRetry
884     Иначе
885       Записывает в TestInfo.FinalResult значение (TestInfo.FinalResult != TestResult.Invalid) ? TestInfo.FinalResult : NodeResult
888     Объявляет — bool bCanFinalizeTest = true;
889     Если TestInfo.FinalResult == TestResult.WantRetry
891       Вызывает Log.Info("Test {TestName} requested retry. Cleaning up old test and relaunching", TestInfo)
893       Объявляет — bool bIsRestarted = TestInfo.TestNode.RestartTest();
894       Если bIsRestarted
897         Записывает в CurrentTestStartTime значение DateTime.Now
898         Записывает в TestInfo.CancellationReason значение ""
899         Вызывает TestInfo.TestNode.SetCancellationReason("")
900         Записывает в TestInfo.FinalResult значение TestResult.Invalid
901         Записывает в bCanFinalizeTest значение false
902         Вызывает Log.Info("Restarted test {TestName} for requested retry at {StartTime}", TestInfo, CurrentTestStartTime.ToString("h:mm:ss"))
905       Иначе
906         Записывает в TestInfo.CancellationReason значение !string.IsNullOrEmpty(TestInfo.CancellationReason) ? $"Failed to restart during retry. Cancellation reason before retrying: {TestInfo.CancellationReason}" : "Failed to restart during retry."
908         Записывает в TestInfo.FinalResult значение TestResult.Failed
912     Если bCanFinalizeTest
914       Вызывает Log.Info("{Name} result={Result}", TestInfo, TestInfo.FinalResult)
915       Если !string.IsNullOrEmpty(TestInfo.CancellationReason) && TestInfo.FinalResult != TestResult.Cancelled
917         Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "{CancellationReason}", TestInfo.CancellationReason)
920       Если !Options.DeferReports
922         Вызывает ReportTestSummary(TestInfo)
924       Вызывает TestInfo.TestNode.SetTestResult(TestInfo.FinalResult)
926       Защищённый блок — try
928         Вызывает TestInfo.TestNode.CleanupTest()
930         Обработчик исключения — catch (System.Exception ex)
932           Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Test {Name} threw an exception while cleaning up. Ex: {Exception}", TestInfo.TestNode.Name, ex)
937     Вызывает Log.Info("****************************************************************")
938     Вызывает Log.Info("*")
940     Обработчик исключения — catch (System.Exception ex)
942       Если TestIsRunning
944         Вызывает Log.Warning(KnownLogEvents.Horde_BuildHealth_Ignore, "Cancelled Test {Name} threw an exception while stopping. Ex: {Exception}", TestInfo.TestNode.Name, ex)
948       Иначе
949         Вызывает Log.Error(KnownLogEvents.Horde_BuildHealth_Ignore, "Test {Name} threw an exception while stopping. Ex: {Exception}", TestInfo.TestNode.Name, ex)
953       Записывает в TestInfo.FinalResult значение TestResult.Failed
957 Возвращает TestInfo.FinalResult
```

<a id="sym-5658"></a>

## WaitForTests

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestExecutor.cs, строка 964 · method

```
WaitForTests()
```

AST · строки 964–1014

```
966 Вызывает Log.Info("Waiting for {Count} tests to complete", RunningTests.Count)
968 Объявляет — DateTime LastUpdateMsg = DateTime.Now;
970 Объявляет — bool AllTestsPassed = true;
972 Цикл с условием — while (RunningTests.Count > 0)
974   Объявляет — List<TestExecutionInfo > RemainingTests = new List<TestExecutionInfo>();
976   Перебор — foreach (TestExecutionInfo Process in RunningTests)
979     Объявляет — TestResult Result = TickTest(Process);
982     Если Result == TestResult.Invalid
984       Вызывает RemainingTests.Add(Process)
986       Объявляет — TimeSpan RunningTime = DateTime.Now - Process.TimeSetupEnded;
988       Если (DateTime.Now - LastUpdateMsg).TotalSeconds > 60.0f
990         Вызывает Log.Verbose("Test {Name} is still running. {Elapsed:00} seconds elapsed, will timeout in {Max:00} seconds", Process.TestNode.Name, RunningTime.TotalSeconds, Process.TestNode.MaxDuration - RunningTime.TotalSeconds)
995         Записывает в LastUpdateMsg значение DateTime.Now
999     Иначе
1000       Если Result != TestResult.Passed
1002         Записывает в AllTestsPassed значение false
1004       Вызывает Log.Info("Test {Name} Result: {Result}", Process.TestNode.Name, Result)
1008   Записывает в RunningTests значение RemainingTests
1010   Вызывает Thread.Sleep(1000)
1013 Возвращает AllTestsPassed
```

<a id="sym-5659"></a>

## TestGroup

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.TestGroup.cs, строка 23 · method

```
TestGroup(string InGroupName, int InPriority=5)
```

Границы Ctags · строки 23–27

```
25 Записывает в this.GroupName значение InGroupName
26 Записывает в this.Priority значение InPriority
```

<a id="sym-5660"></a>

## AddCallback

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 226 · method

```
AddCallback(Action<string> CB)
```

AST · строки 226–234

```
228 Если Callbacks == null
230   Записывает в Callbacks значение new List<Action<string>>()
233 Вызывает Callbacks.Add(CB)
```

<a id="sym-5661"></a>

## SaveToFile

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 236 · method

```
SaveToFile(string InPath)
```

AST · строки 236–269

```
238 Объявляет — int Attempts = 0;
240 Если LogFile != null
242   Вызывает Console.WriteLine("Logfile already open for writing")
243   Завершает вызов без значения
246 Тело цикла — do
248   Объявляет — string Outpath = InPath;
250   Если Attempts > 0
252     Объявляет — string Ext = Path.GetExtension(InPath);
253     Объявляет — string BaseName = Path.GetFileNameWithoutExtension(InPath);
255     Записывает в Outpath значение Path.Combine(Path.GetDirectoryName(InPath), string.Format("{0}_{1}.{2}", BaseName, Attempts, Ext))
258   Защищённый блок — try
260     Записывает в LogFile значение TextWriter.Synchronized(new StreamWriter(Outpath))
262     Обработчик исключения — catch (UnauthorizedAccessException Ex)
264       Вызывает Console.WriteLine("Could not open {0} for writing. {1}", Outpath, Ex)
265       Операция — Attempts++
246 Условие продолжения — LogFile == null && Attempts < 10
```

<a id="sym-5662"></a>

## Flush

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 271 · method

```
Flush()
```

AST · строки 271–277

```
273 Если LogFile != null
275   Вызывает LogFile.Flush()
```

<a id="sym-5663"></a>

## SuspendECErrorParsing

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 279 · method

```
SuspendECErrorParsing()
```

AST · строки 279–288

```
281 Если ECSuspendCount++ == 0
283   Если CommandUtils.IsBuildMachine
285     Вызывает Logger.LogInformation("<-- Suspend Log Parsing -->")
```

<a id="sym-5664"></a>

## ResumeECErrorParsing

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 290 · method

```
ResumeECErrorParsing()
```

AST · строки 290–299

```
292 Если --ECSuspendCount == 0
294   Если CommandUtils.IsBuildMachine
296     Вызывает Logger.LogInformation("<-- Resume Log Parsing -->")
```

<a id="sym-5665"></a>

## SuspendSanitization

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 301 · method

```
SuspendSanitization()
```

AST · строки 301–304

```
303 Операция — SanitizationSuspendCount++
```

<a id="sym-5666"></a>

## ResumeSanitization

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 306 · method

```
ResumeSanitization()
```

AST · строки 306–309

```
308 Операция — --SanitizationSuspendCount
```

<a id="sym-5667"></a>

## SanitizeInput

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 319 · method

```
SanitizeInput(string Input, string[] Sanitize)
```

AST · строки 319–332

```
321 Перебор — foreach (string San in Sanitize)
323   Объявляет — string CleanSan = San;
324   Если San.Length > 1
326     Вызывает CleanSan.Insert(San.Length - 1, "-")
328   Записывает в Input значение Regex.Replace(Input, "Warning", CleanSan, RegexOptions.IgnoreCase)
331 Возвращает Input
```

<a id="sym-5668"></a>

## OutputMessage

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 344 · method

```
OutputMessage(string Message, Logging.EventId EventId, Logging.LogLevel Level = Logging.LogLevel.Information, bool Sanitize=true, params object[] Args)
```

AST · строки 344–408

```
349 Если Sanitize && SanitizationSuspendCount == 0
351   Объявляет — string[] Triggers = { "Warning:", "Error:", "Exception:" };
353   Перебор — foreach (string Trigger in Triggers)
355     Если Message.IndexOf(Trigger, StringComparison.OrdinalIgnoreCase) != -1
357       Объявляет — string SafeTrigger = Regex.Replace(Trigger, "i", "1", RegexOptions.IgnoreCase);
358       Записывает в SafeTrigger значение Regex.Replace(SafeTrigger, "o", "0", RegexOptions.IgnoreCase)
360       Записывает в Message значение Regex.Replace(Message, Trigger, SafeTrigger, RegexOptions.IgnoreCase)
365 Если Globals.Params.ParseParam("timestamp")
367   Объявляет — TimeSpan ElapsedTime = DateTime.UtcNow - Globals.ProgramStartTime;
368   Записывает в Message значение "[" + ElapsedTime.ToString() + "] " + Message
371 Вызывает Logger.Log(Level, EventId, Message, Args)
373 Если LogFile != null || Callbacks != null
375   Защищённый блок — try
377     Если Args.Length > 0
380       Объявляет — int Index = 0;
381       Объявляет — string SequenceMessage = Regex.Replace(Message, @"\{[^{}:]+(:[^{}]+)?\}", M => "{" + Index++.ToString() + M.Groups[1].Value + "}", RegexOptions.IgnoreCase);
382       Если Index > Args.Length
384         Записывает в Args значение Args.Concat(Enumerable.Repeat("null", Index - Args.Length)).ToArray()
386       Иначе
386         Если Index < Args.Length
388           Записывает в Args значение Args.Take(Index).ToArray()
390       Записывает в Message значение string.Format(SequenceMessage, Args)
393     Если LogFile != null
395       Вызывает LogFile.WriteLine(Message)
398     Если Callbacks != null
400       Вызывает Callbacks.ForEach(A => A(Message))
403     Обработчик исключения — catch (Exception Ex)
405       Вызывает Logger.LogWarning(KnownLogEvents.Gauntlet, "Exception logging '{Message}'. {Exception}", Message, Ex.ToString())
```

<a id="sym-5669"></a>

## Verbose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 410 · method

```
Verbose(string Format, params object[] Args)
```

AST · строки 410–416

```
412 Если IsVerbose
414   Вызывает Verbose(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5670"></a>

## Verbose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 418 · method

```
Verbose(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 418–424

```
420 Если IsVerbose
422   Вызывает OutputMessage(Format, EventId, Args: Args)
```

<a id="sym-5671"></a>

## VeryVerbose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 426 · method

```
VeryVerbose(string Format, params object[] Args)
```

AST · строки 426–432

```
428 Если IsVeryVerbose
430   Вызывает VeryVerbose(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5672"></a>

## VeryVerbose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 434 · method

```
VeryVerbose(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 434–440

```
436 Если IsVeryVerbose
438   Вызывает OutputMessage(Format, EventId, Args: Args)
```

<a id="sym-5673"></a>

## Info

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 442 · method

```
Info(string Format, params object[] Args)
```

AST · строки 442–445

```
444 Вызывает Info(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5674"></a>

## Info

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 447 · method

```
Info(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 447–450

```
449 Вызывает OutputMessage(Format, EventId, Args: Args)
```

<a id="sym-5675"></a>

## Warning

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 452 · method

```
Warning(string Format, params object[] Args)
```

AST · строки 452–455

```
454 Вызывает Warning(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5676"></a>

## Warning

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 457 · method

```
Warning(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 457–460

```
459 Вызывает OutputMessage(Format, EventId, Logging.LogLevel.Warning, Args: Args)
```

<a id="sym-5677"></a>

## Error

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 462 · method

```
Error(string Format, params object[] Args)
```

AST · строки 462–465

```
464 Вызывает Error(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5678"></a>

## Error

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 466 · method

```
Error(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 466–469

```
468 Вызывает OutputMessage(Format, EventId, Logging.LogLevel.Error, false, Args)
```

<a id="sym-5679"></a>

## Critical

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 471 · method

```
Critical(string Format, params object[] Args)
```

AST · строки 471–474

```
473 Вызывает Critical(KnownLogEvents.Gauntlet, Format, Args)
```

<a id="sym-5680"></a>

## Critical

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 475 · method

```
Critical(Logging.EventId EventId, string Format, params object[] Args)
```

AST · строки 475–478

```
477 Вызывает OutputMessage(Format, EventId, Logging.LogLevel.Critical, false, Args)
```

<a id="sym-5681"></a>

## Reporter

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 491 · method

```
Reporter()
```

Границы Ctags · строки 491–494

```
493 Операция — ;
```

<a id="sym-5682"></a>

## UpdateReferences

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 525 · method

```
UpdateReferences(PhaseQueue Phases, Action<TestResult> SetUnrealTestResult, BaseTest TestNode)
```

AST · строки 525–530

```
527 Записывает в this._Phases значение Phases
528 Записывает в this._SetUnrealTestResult значение SetUnrealTestResult
529 Записывает в this._TestNode значение TestNode
```

<a id="sym-5683"></a>

## Interrupt

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 537 · method

```
Interrupt(string Message, params object[] Args)
```

AST · строки 537–551

```
539 Вызывает Instance?._Phases?.Current?.AddEvent(Logging.LogLevel.Critical, Message, Args)
540 Вызывает Instance?._TestNode?.AddTestEvent(new UnrealTestEvent(EventSeverity.Fatal, Message, Args))
542 Если _TestNode == null || !_TestNode.LogWarningsAndErrorsAfterSummary
544   Вызывает Log.Critical(KnownLogEvents.Gauntlet_FatalEvent, Message, Args)
547 Если Instance?._TestNode?.GetTestStatus() == TestStatus.Complete && Instance._TestNode.GetTestResult() == TestResult.Passed
549   Вызывает Instance?._SetUnrealTestResult?.Invoke(TestResult.OperationalException)
```

<a id="sym-5684"></a>

## Failure

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 558 · method

```
Failure(string Message, params object[] Args)
```

AST · строки 558–572

```
560 Вызывает Instance?._Phases?.Current?.AddEvent(Logging.LogLevel.Error, Message, Args)
561 Вызывает Instance?._TestNode?.AddTestEvent(new UnrealTestEvent(EventSeverity.Error, Message, Args))
563 Если _TestNode == null || !_TestNode.LogWarningsAndErrorsAfterSummary
565   Вызывает Log.Error(KnownLogEvents.Gauntlet_TestEvent, Message, Args)
568 Если Instance?._TestNode?.GetTestStatus() == TestStatus.Complete && Instance._TestNode.GetTestResult() == TestResult.Passed
570   Вызывает Instance?._SetUnrealTestResult?.Invoke(TestResult.Failed)
```

<a id="sym-5685"></a>

## Warning

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 579 · method

```
Warning(string Message, params object[] Args)
```

AST · строки 579–582

```
581 Вызывает Warning(KnownLogEvents.Gauntlet_TestEvent, Message, Args)
```

<a id="sym-5686"></a>

## Warning

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 590 · method

```
Warning(EventId EventId, string Message, params object[] Args)
```

AST · строки 590–599

```
592 Вызывает Instance?._Phases?.Current?.AddEvent(Logging.LogLevel.Warning, Message, Args)
593 Вызывает Instance?._TestNode?.AddTestEvent(new UnrealTestEvent(EventSeverity.Warning, Message, Args))
595 Если _TestNode == null || !_TestNode.LogWarningsAndErrorsAfterSummary
597   Вызывает Log.Warning(EventId, Message, Args)
```

<a id="sym-5687"></a>

## Info

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 606 · method

```
Info(string Message, params object[] Args)
```

AST · строки 606–611

```
608 Вызывает Instance?._Phases?.Current?.AddEvent(Logging.LogLevel.Information, Message, Args)
609 Вызывает Instance?._TestNode?.AddTestEvent(new UnrealTestEvent(EventSeverity.Info, Message, Args))
610 Вызывает Log.Info(KnownLogEvents.Gauntlet_TestEvent, Message, Args)
```

<a id="sym-5688"></a>

## ComputeHash

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 617 · method

```
ComputeHash(string Input)
```

AST · строки 617–636

```
619 Если string.IsNullOrEmpty(Input)
621   Возвращает "0"
624 Объявляет — HashAlgorithm Hasher = MD5.Create();
626 Объявляет — byte[] Hash = Hasher.ComputeHash(Encoding.UTF8.GetBytes(Input));
628 Объявляет — string HashString = "";
630 Перебор — foreach (byte b in Hash)
632   Обновляет HashString операцией += с (b.ToString("X2"))
635 Возвращает HashString
```

<a id="sym-5689"></a>

## ComputeHash

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 638 · method

```
ComputeHash(string Input, HashAlgorithm Algo, int MaxLength = 0)
```

AST · строки 638–659

```
640 Если string.IsNullOrEmpty(Input)
642   Возвращает "0"
645 Объявляет — byte[] Hash = Algo.ComputeHash(Encoding.UTF8.GetBytes(Input));
646 Объявляет — var SBuilder = new StringBuilder();
648 Цикл — for (int i = 0; i < Hash.Length; i++)
650   Вызывает SBuilder.Append(Hash[i].ToString("x2"))
651   Если MaxLength > 0 && SBuilder.Length >= MaxLength
653     Если SBuilder.Length > MaxLength
653       Вызывает SBuilder.Remove(MaxLength, 1)
654     Выходит из ближайшего цикла или switch — break;
658 Возвращает SBuilder.ToString()
```

<a id="sym-5690"></a>

## ScopedSuspendECErrorParsing

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 669 · method

```
ScopedSuspendECErrorParsing()
```

Границы Ctags · строки 669–672

```
671 Вызывает Log.SuspendECErrorParsing()
```

<a id="sym-5691"></a>

## ~ScopedSuspendECErrorParsing

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 674 · method

```
~ScopedSuspendECErrorParsing()
```

Границы Ctags · строки 674–677

```
676 Вызывает Dispose(false)
```

<a id="sym-5692"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 682 · method

```
Dispose(bool disposing)
```

AST · строки 682–690

```
684 Если !disposedValue
686   Вызывает Log.ResumeECErrorParsing()
688   Записывает в disposedValue значение true
```

<a id="sym-5693"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 693 · method

```
Dispose()
```

AST · строки 693–696

```
695 Вызывает Dispose(true)
```

<a id="sym-5694"></a>

## GetTypeForTest

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 710 · method

```
GetTypeForTest(string TestName, IEnumerable<string> Namespaces)
```

AST · строки 710–812

```
712 Объявляет — var SearchAssemblies = AppDomain.CurrentDomain.GetAssemblies();
715 Объявляет — IEnumerable<string> FullNames = new[] { TestName };
717 Если Namespaces != null
719   Записывает в FullNames значение FullNames.Concat(Namespaces.Select(N => N + "." + TestName))
722 Вызывает Log.VeryVerbose("Will search {0} for test {1}", string.Join(" ", FullNames), TestName)
725 Объявляет — List<Type> CandidateTypes = new List<Type>();
726 Перебор — foreach (Assembly Assembly in ScriptManager.AllScriptAssemblies)
728   Перебор — foreach (var Type in Assembly.GetTypes())
730     Если typeof(ITestNode).IsAssignableFrom(Type)
733       Если Type.FullName == TestName
735         Возвращает Type
737       Вызывает CandidateTypes.Add(Type)
742 Вызывает Log.VeryVerbose("Possible candidates for {0}: {1}", TestName, string.Join(" ", CandidateTypes))
745 Объявляет — IList<Type> MatchingTypes = new List<Type>();
746 Перебор — foreach (string UserTypeName in FullNames)
750   Перебор — foreach (Type Candidate in CandidateTypes)
752     Объявляет — string[] UserNameComponents = UserTypeName.Split('.');
753     Объявляет — string[] TypeNameComponents = Candidate.FullName.Split('.');
755     Объявляет — int MissingUserComponents = TypeNameComponents.Length - UserNameComponents.Length;
757     Если MissingUserComponents > 0
759       Записывает в TypeNameComponents значение TypeNameComponents.Skip(MissingUserComponents).ToArray()
762     Объявляет — IEnumerable<string> Difference = TypeNameComponents.Except(UserNameComponents, StringComparer.OrdinalIgnoreCase);
764     Если Difference.Count() == 0
766       Вызывает Log.VeryVerbose("Found match {0} for user type {1}", Candidate.FullName, UserTypeName)
769       Если Namespaces.Count() > 0
771         Вызывает MatchingTypes.Add(Candidate)
776       Иначе
777         Возвращает Candidate
790 Перебор — foreach(string Namespace in Namespaces)
792   Перебор — foreach(Type Match in MatchingTypes)
795     Объявляет — string TypeNamespace = Match.FullName.Replace(Match.Name, string.Empty);
798     Если TypeNamespace.Contains(Namespace)
800       Возвращает Match
806 Если MatchingTypes.Count() > 0
808   Возвращает MatchingTypes.OrderBy(M => M.FullName.Split('.').Length).First()
811 Выбрасывает исключение — throw new AutomationException("Unable to find type {0} in assemblies. Namespaces={1}.", TestName, string.Join(", ", Namespaces));
```

<a id="sym-5695"></a>

## HasOverriddenMethod

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1029 · method

```
HasOverriddenMethod(Type ClassType, string MethodName, Type[] Signature)
```

AST · строки 1029–1038

```
1031 Объявляет — MethodInfo Method = ClassType.GetMethod(MethodName, Signature);
1032 Если Method == null
1034   Выбрасывает исключение — throw new Exception(string.Format("Unknown method {0} from {1} with signature {2}.", MethodName, ClassType.Name, Signature.ToString()));
1036 Объявляет — bool IsOverridden = Method.GetBaseDefinition().DeclaringType != Method.DeclaringType;
1037 Возвращает Method.GetBaseDefinition().DeclaringType != Method.DeclaringType
```

<a id="sym-5696"></a>

## CopyDirectoryOptions

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1074 · method

```
CopyDirectoryOptions()
```

Границы Ctags · строки 1074–1086

```
1076 Записывает в Mode значение CopyOptions.Copy
1077 Записывает в Retries значение 10
1078 Записывает в Transform значение delegate (string s) { return s; }
1082 Записывает в Pattern значение "*"
1083 Записывает в Recursive значение true
1084 Записывает в Regex значение null
1085 Записывает в Verbose значение false
```

<a id="sym-5697"></a>

## CopyDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1114 · method

```
CopyDirectory(string SourceDirPath, string DestDirPath, CopyOptions Mode = CopyOptions.Default, int RetryCount = 5)
```

AST · строки 1114–1117

```
1116 Вызывает CopyDirectory(SourceDirPath, DestDirPath, Mode, delegate (string s) { return s; }, RetryCount)
```

<a id="sym-5698"></a>

## CopyDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1127 · method

```
CopyDirectory(string SourceDirPath, string DestDirPath, CopyOptions Mode, Func<string, string> Transform, int RetryCount = 5)
```

AST · строки 1127–1135

```
1129 Объявляет — CopyDirectoryOptions Options = new CopyDirectoryOptions();
1130 Записывает в Options.Retries значение RetryCount
1131 Записывает в Options.Mode значение Mode
1132 Записывает в Options.Transform значение Transform
1134 Вызывает CopyDirectory(SourceDirPath, DestDirPath, Options)
```

<a id="sym-5699"></a>

## CopyDirectory

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1144 · method

```
CopyDirectory(string SourceDirPath, string DestDirPath, CopyDirectoryOptions Options)
```

AST · строки 1144–1453

```
1146 Объявляет — DateTime StartTime = DateTime.Now;
1148 Объявляет — DirectoryInfo SourceDir = new DirectoryInfo(SourceDirPath);
1149 Объявляет — DirectoryInfo DestDir = new DirectoryInfo(DestDirPath);
1151 Если DestDir.Exists == false
1153   Записывает в DestDir значение Directory.CreateDirectory(DestDir.FullName)
1156 Объявляет — bool IsMirroring = (Options.Mode & CopyOptions.Mirror) == CopyOptions.Mirror;
1158 Если IsMirroring && !Options.IsDirectoryPattern
1160   Вызывает Log.Warning("Can only use mirror with pattern that includes whole directories (e.g. '*')")
1161   Записывает в IsMirroring значение false
1164 Объявляет — IEnumerable<FileInfo> SourceFiles = null;
1165 Объявляет — FileInfo[] DestFiles = null;
1168 Если Options.IsDirectoryPattern
1170   Записывает в SourceFiles значение GetFiles(SourceDir, "*", Options.Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly)
1173 Иначе
1174   Если Options.Regex == null
1176     Записывает в SourceFiles значение GetFiles(SourceDir, Options.Pattern, Options.Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly)
1179   Иначе
1180     Записывает в SourceFiles значение GetFiles(SourceDir, "*", Options.Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly)
1182     Записывает в SourceFiles значение SourceFiles.Where(F => Options.Regex.IsMatch(F.Name))
1187 Объявляет — Dictionary<string, System.IO.FileInfo> DestStructure = new Dictionary<string, System.IO.FileInfo>();
1189 Если IsMirroring
1191   Записывает в DestFiles значение GetFiles(DestDir, "*", SearchOption.AllDirectories)
1193   Перебор — foreach (FileInfo Info in DestFiles)
1195     Объявляет — string RelativePath = Info.FullName.Replace(DestDir.FullName, "");
1198     Если RelativePath.First() == Path.DirectorySeparatorChar
1200       Записывает в RelativePath значение RelativePath.Substring(1)
1203     Записывает в DestStructure[RelativePath] значение Info
1209 Объявляет — List<Tuple<FileInfo, FileInfo>> CopyList = new List<Tuple<FileInfo, FileInfo>>();
1212 Объявляет — List<string> DeletionList = new List<string>();
1214 Перебор — foreach (FileInfo SourceInfo in SourceFiles)
1216   Объявляет — string RelativeSourceFilePath = SourceInfo.FullName.Replace(SourceDir.FullName, "");
1219   Если RelativeSourceFilePath.First() == Path.DirectorySeparatorChar
1221     Записывает в RelativeSourceFilePath значение RelativeSourceFilePath.Substring(1)
1224   Объявляет — string RelativeDestFilePath = Options.Transform(RelativeSourceFilePath);
1226   Объявляет — FileInfo DestInfo = null;
1230   Если DestStructure.ContainsKey(RelativeDestFilePath)
1232     Записывает в DestInfo значение DestStructure[RelativeDestFilePath]
1235   Иначе
1236     Объявляет — string FullDestPath = Path.Combine(DestDir.FullName, RelativeDestFilePath);
1237     Записывает в DestInfo значение new FileInfo(FullDestPath)
1240   Если DestInfo.Exists == false
1243     Вызывает CopyList.Add(new Tuple<FileInfo, FileInfo>(DestInfo, SourceInfo))
1246   Иначе
1251     Объявляет — Int64 TimeDelta = Math.Abs(DestInfo.LastWriteTime.Ticks - SourceInfo.LastWriteTime.Ticks);
1252     Объявляет — Int64 Threshhold = 100000;
1254     Если DestInfo.Length != SourceInfo.Length || TimeDelta > Threshhold
1257       Вызывает CopyList.Add(new Tuple<FileInfo, FileInfo>(DestInfo, SourceInfo))
1260     Иначе
1261       Если Options.Verbose
1263         Вызывает Log.Info("Will skip copy to {0}. File up to date.", DestInfo.FullName)
1266       Иначе
1267         Вызывает Log.Verbose("Will skip copy to {0}. File up to date.", DestInfo.FullName)
1272     Вызывает DestStructure.Remove(RelativeDestFilePath)
1277 Если IsMirroring
1280   Перебор — foreach (var Pair in DestStructure)
1282     Вызывает DeletionList.Add(Pair.Key)
1285   Перебор — foreach (string RelativePath in DeletionList)
1287     Объявляет — FileInfo DestInfo = new FileInfo(Path.Combine(DestDir.FullName, RelativePath));
1289     Если !DestInfo.Exists
1291       Переходит к следующей итерации — continue;
1294     Если Options.Verbose
1296       Вызывает Log.Info("Deleting extra file {0}", DestInfo.FullName)
1299     Иначе
1300       Вызывает Log.Verbose("Deleting extra file {0}", DestInfo.FullName)
1303     Защищённый блок — try
1306       Записывает в DestInfo.IsReadOnly значение false
1307       Вызывает Delete(DestInfo)
1309       Обработчик исключения — catch (Exception Ex)
1311         Вызывает Log.Warning("Failed to delete file {0}. {1}", DestInfo.FullName, Ex)
1316   Объявляет — DirectoryInfo DestDirInfo = new DirectoryInfo(DestDirPath);
1318   Объявляет — DirectoryInfo[] AllSubDirs = GetDirectories(DestDirInfo, "*", SearchOption.AllDirectories);
1320   Перебор — foreach (DirectoryInfo SubDir in AllSubDirs)
1322     Защищённый блок — try
1324       Если GetFiles(SubDir).Length == 0 && GetDirectories(SubDir).Length == 0
1326         Если Options.Verbose
1328           Вызывает Log.Info("Deleting empty dir {0}", SubDir.FullName)
1331         Иначе
1332           Вызывает Log.Verbose("Deleting empty dir {0}", SubDir.FullName)
1335         Вызывает Delete(SubDir, true)
1338       Обработчик исключения — catch (Exception Ex)
1341         Вызывает Log.Info("Failed to delete directory {0}. {1}", SubDir.FullName, Ex)
1346 Объявляет — CancellationTokenSource CTS = new CancellationTokenSource();
1349 Объявляет — var POptions = new ParallelOptions { MaxDegreeOfParallelism = 1, CancellationToken = CTS.Token };
1352 Объявляет — Action CancelHandler = delegate() { CTS.Cancel(); };
1357 Вызывает Globals.AbortHandlers.Add(CancelHandler)
1360 Вызывает Parallel.ForEach(CopyList, POptions, FilePair => { // ensure path exists FileInfo DestInfo = FilePair.Item1; FileInfo SrcInfo = FilePair.Item2; // ensure directory exists DestInfo.Directory.Create(); int Tries = 0; bool Copied = false; do { try { if (Options.Verbose) { Log.Info("Copying to {0}", DestInfo.FullName); } else { Log.Verbose("Copying to {0}", DestInfo.FullName); } DestInfo = SrcInfo.CopyTo(DestInfo.FullName, true); // Clear attributes and set last write time DestInfo.Attributes = FileAttributes.Normal; DestInfo.LastWriteTime = SrcInfo.LastWriteTime; Copied = true; } catch (Exception ex) { if (Tries++ < Options.Retries) { Log.Info("Copy to {0} failed, retrying {1} of {2} in 30 secs..", DestInfo.FullName, Tries, Options.Retries); Log.Verbose("\t{0}", ex); Thread.Sleep(30000); } else { Log.Info("File Copy failed with {0}.", ex.Message); // Warn with message if we're exceeding long path, otherwise throw an exception
								const int MAX_PATH = 260;
								bool LongPath = BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64 && (SrcInfo.FullName.Length >= MAX_PATH || DestInfo.FullName.Length >= MAX_PATH);

								if (!LongPath)
								{
									throw new Exception(string.Format("File Copy failed with {0}.", ex.Message));
								}
								else
								{
									string LongPathMessage = (Environment.OSVersion.Version.Major > 6) ?
										"Long path detected, check that long paths are enabled." :
										"Long path detected, OS version doesn't support long paths.";

									// Break out of loop with warning
									Copied = true;

									// Filter out some known unneeded files which can cause this warning, and log the message instead
									string[] Denylist = new string[]{ "UECC-", "PersistentDownloadDir" };
									string Message = string.Format("Long path file copy failed with {0}. Please verify that this file is not required.", ex.Message); if (Denylist.FirstOrDefault(B => { return SrcInfo.FullName.IndexOf(B, StringComparison.OrdinalIgnoreCase) >= 0; }) == null) { Log.Warning(Message); } else { Log.Info(Message); } } } } } while (Copied == false); })
1438 Объявляет — TimeSpan Duration = DateTime.Now - StartTime;
1439 Если Duration.TotalSeconds > 10
1441   Если Options.Verbose
1443     Вызывает Log.Info("Copied Directory in {0}", Duration.ToString(@"mm\m\:ss\s"))
1446   Иначе
1447     Вызывает Log.Verbose("Copied Directory in {0}", Duration.ToString(@"mm\m\:ss\s"))
1452 Вызывает Globals.AbortHandlers.Remove(CancelHandler)
```

<a id="sym-5700"></a>

## MakePathRelative

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1455 · method

```
MakePathRelative(string FullPath, string BasePath)
```

AST · строки 1455–1467

```
1458 Если BasePath.Last() != Path.DirectorySeparatorChar
1460   Обновляет BasePath операцией += с Path.DirectorySeparatorChar
1463 Объявляет — var ReferenceUri = new Uri(BasePath);
1464 Объявляет — var FullUri = new Uri(FullPath);
1466 Возвращает ReferenceUri.MakeRelativeUri(FullUri).ToString()
```

<a id="sym-5701"></a>

## CorrectDirectorySeparators

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1469 · method

```
CorrectDirectorySeparators(string InPath)
```

AST · строки 1469–1479

```
1471 Если Path.DirectorySeparatorChar == '/'
1473   Возвращает InPath.Replace('\\', Path.DirectorySeparatorChar)
1476 Иначе
1477   Возвращает InPath.Replace('/', Path.DirectorySeparatorChar)
```

<a id="sym-5702"></a>

## ApplicationExists

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1481 · method

```
ApplicationExists(string InPath)
```

AST · строки 1481–1497

```
1483 Если File.Exists(InPath)
1485   Возвращает true
1488 Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
1490   Если InPath.EndsWith(".app", StringComparison.OrdinalIgnoreCase)
1492     Возвращает Directory.Exists(InPath)
1496 Возвращает false
```

<a id="sym-5703"></a>

## IsNetworkPath

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1499 · method

```
IsNetworkPath(string InPath)
```

AST · строки 1499–1515

```
1501 Если InPath.StartsWith("//") || InPath.StartsWith(@"\\")
1503   Возвращает true
1506 Объявляет — string RootPath = Path.GetPathRoot(InPath);
1508 Если string.IsNullOrEmpty(RootPath)
1510   Возвращает false
1513 Объявляет — DriveInfo driveInfo = new System.IO.DriveInfo(RootPath);
1514 Возвращает driveInfo.DriveType == DriveType.Network
```

<a id="sym-5704"></a>

## MarkDirectoryForCleanup

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1521 · method

```
MarkDirectoryForCleanup(string InPath)
```

AST · строки 1521–1531

```
1523 Если Directory.Exists(InPath) == false
1525   Вызывает Directory.CreateDirectory(InPath)
1529 Объявляет — string TokenPath = Path.Combine(InPath, "gauntlet.tempdir");
1530 Вызывает File.WriteAllText(TokenPath, "Created by Gauntlet")
```

<a id="sym-5705"></a>

## CleanupMarkedDirectories

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1540 · method

```
CleanupMarkedDirectories(string InPath, int Days)
```

AST · строки 1540–1582

```
1542 Объявляет — DirectoryInfo Di = new DirectoryInfo(InPath);
1544 Если Di.Exists == false
1546   Завершает вызов без значения
1549 Перебор — foreach (DirectoryInfo SubDir in GetDirectories(Di))
1551   Объявляет — bool HasFile = GetFiles(SubDir).Where(F => { int DaysOld = (DateTime.Now - F.LastWriteTime).Days; if (DaysOld >= Days) { // use the old and new tokennames return string.Equals(F.Name, "gauntlet.tempdir", StringComparison.OrdinalIgnoreCase) || string.Equals(F.Name, "gauntlet.token", StringComparison.OrdinalIgnoreCase); } return false; }).Count() > 0;
1565   Если HasFile
1567     Вызывает Log.Info("Removing old directory {0}", SubDir.Name)
1568     Защищённый блок — try
1570       Вызывает Delete(SubDir, true)
1572       Обработчик исключения — catch (Exception Ex)
1574         Вызывает Log.Warning("Failed to remove old directory {0}. {1}", SubDir.FullName, Ex.Message)
1578   Иначе
1579     Вызывает CleanupMarkedDirectories(SubDir.FullName, Days)
```

<a id="sym-5706"></a>

## GetFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1587 · method

```
GetFiles(DirectoryInfo Directory)
```

AST · строки 1587–1607

```
1589 Объявляет — FileInfo[] Files = null;
1590 Защищённый блок — try
1592   Записывает в Files значение Directory.GetFiles()
1594   Обработчик исключения — catch (Exception ex)
1596     Если ex.ToString().Contains("A retry should be performed")
1598       Вызывает Log.Info("Retrying Directory.GetFiles() once.")
1599       Записывает в Files значение Directory.GetFiles()
1602     Иначе
1603       Выбрасывает исключение — throw;
1606 Возвращает Files
```

<a id="sym-5707"></a>

## GetFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1612 · method

```
GetFiles(DirectoryInfo Directory, string Pattern, SearchOption SearchOption)
```

AST · строки 1612–1632

```
1614 Объявляет — FileInfo[] Files = null;
1615 Защищённый блок — try
1617   Записывает в Files значение Directory.GetFiles(Pattern, SearchOption)
1619   Обработчик исключения — catch (Exception ex)
1621     Если ex.ToString().Contains("A retry should be performed")
1623       Вызывает Log.Info("Retrying Directory.GetFiles(Pattern, SearchOption) once.")
1624       Записывает в Files значение Directory.GetFiles(Pattern, SearchOption)
1627     Иначе
1628       Выбрасывает исключение — throw;
1631 Возвращает Files
```

<a id="sym-5708"></a>

## GetDirectories

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1637 · method

```
GetDirectories(DirectoryInfo Directory)
```

AST · строки 1637–1657

```
1639 Объявляет — DirectoryInfo[] Directories = null;
1640 Защищённый блок — try
1642   Записывает в Directories значение Directory.GetDirectories()
1644   Обработчик исключения — catch (Exception ex)
1646     Если ex.ToString().Contains("A retry should be performed")
1648       Вызывает Log.Info("Retrying Directory.GetDirectories() once.")
1649       Записывает в Directories значение Directory.GetDirectories()
1652     Иначе
1653       Выбрасывает исключение — throw;
1656 Возвращает Directories
```

<a id="sym-5709"></a>

## GetDirectories

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1662 · method

```
GetDirectories(DirectoryInfo Directory, string Pattern, SearchOption SearchOption)
```

AST · строки 1662–1682

```
1664 Объявляет — DirectoryInfo[] Directories = null;
1665 Защищённый блок — try
1667   Записывает в Directories значение Directory.GetDirectories(Pattern, SearchOption)
1669   Обработчик исключения — catch (Exception ex)
1671     Если ex.ToString().Contains("A retry should be performed")
1673       Вызывает Log.Info("Retrying Directory.GetDirectories(Pattern, SearchOption) once.")
1674       Записывает в Directories значение Directory.GetDirectories(Pattern, SearchOption)
1677     Иначе
1678       Выбрасывает исключение — throw;
1681 Возвращает Directories
```

<a id="sym-5710"></a>

## GetFileSystemInfos

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1692 · method

```
GetFileSystemInfos(DirectoryInfo Directory, string Pattern, SearchOption SearchOption)
```

AST · строки 1692–1712

```
1694 Объявляет — FileSystemInfo[] FileInfos = null;
1695 Защищённый блок — try
1697   Записывает в FileInfos значение Directory.GetFileSystemInfos(Pattern, SearchOption)
1699   Обработчик исключения — catch (Exception ex)
1701     Если ex.ToString().Contains("A retry should be performed")
1703       Вызывает Log.Info("Retrying Directory.GetFileSystemInfos(Pattern, SearchOption) once.")
1704       Записывает в FileInfos значение Directory.GetFileSystemInfos(Pattern, SearchOption)
1707     Иначе
1708       Выбрасывает исключение — throw;
1711 Возвращает FileInfos
```

<a id="sym-5711"></a>

## Delete

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1720 · method

```
Delete(DirectoryInfo Directory, bool bRecursive, bool bForce = false)
```

AST · строки 1720–1803

```
1722 Защищённый блок — try
1724   Вызывает Log.Info("Deleting directory {Directory}.", Directory)
1725   Вызывает Directory.Delete(bRecursive)
1727   Обработчик исключения — catch (Exception Ex)
1729     Если Ex.ToString().Contains("A retry should be performed")
1731       Вызывает Log.Info("Retrying deletion once.")
1732       Вызывает Directory.Delete(bRecursive)
1734     Иначе
1734       Если bForce
1736         Вызывает Log.Info("Setting files in {Directory} to have normal attributes (no longer read-only) and retrying deletion.", Directory)
1737         Записывает в Directory.Attributes значение FileAttributes.Normal
1739         Перебор — foreach(FileSystemInfo Info in Directory.EnumerateFiles("*", SearchOption.AllDirectories))
1741           Вызывает Log.Info("Deleting file after attributes change: {FileName}", Info.FullName)
1743           Защищённый блок — try
1745             Записывает в Info.Attributes значение FileAttributes.Normal
1747             Обработчик исключения — catch (ArgumentException ArgEx)
1749               Вызывает Log.Warning("Could not set attributes for {File}. Error: {Error}", Info.FullName, ArgEx.Message)
1754           Объявляет — bool bDeleted = false;
1755           Цикл — for (int Attempt = 0; Attempt < 3 && !bDeleted; Attempt++)
1757             Защищённый блок — try
1760               Вызывает Info.Delete()
1761               Записывает в bDeleted значение true
1763               Обработчик исключения — catch (System.IO.IOException IoEx) when (IoEx.Message.Contains("because it is being used by another process"))
1766                 Если Attempt < 2
1768                   Вызывает Log.Info("File {File} is locked. Forcing garbage collection and retrying... (Attempt {Attempt}/3)", Info.FullName, Attempt + 1)
1770                   Вызывает System.GC.Collect()
1771                   Вызывает System.GC.WaitForPendingFinalizers()
1772                   Вызывает System.GC.Collect()
1774                   Вызывает System.Threading.Thread.Sleep(500)
1777                 Иначе
1779                   Выбрасывает исключение — throw;
1782               Обработчик исключения — catch (Exception)
1785                 Вызывает Log.Warning("Attempting deletion with extended-length path: {File}", Info.FullName)
1786                 Если Info.FullName.StartsWith(@"\\")
1789                   Выбрасывает исключение — throw;
1791                 Объявляет — string ExtendedPath = @"\\?\" + Info.FullName;
1792                 Вызывает System.IO.File.Delete(ExtendedPath)
1793                 Записывает в bDeleted значение true
1799       Иначе
1800         Вызывает Log.Warning("Failed to delete directory {Directory}!", Directory)
```

<a id="sym-5712"></a>

## Delete

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1810 · method

```
Delete(FileInfo File, bool bForce = false)
```

AST · строки 1810–1834

```
1812 Защищённый блок — try
1814   Вызывает File.Delete()
1816   Обработчик исключения — catch (Exception Ex)
1818     Если Ex.ToString().Contains("A retry should be performed")
1820       Вызывает Log.Info("Retrying deletion once.")
1821       Вызывает File.Delete()
1823     Иначе
1823       Если bForce
1825         Вызывает Log.Info("Setting files {File} to have normal attributes (no longer read-only) and retrying deletion.", File)
1826         Записывает в File.Attributes значение FileAttributes.Normal
1827         Вызывает File.Delete()
1830       Иначе
1831         Вызывает Log.Warning("Failed to delete directory {Directory}!", File)
```

<a id="sym-5713"></a>

## GetFullyQualifiedPath

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1841 · method

```
GetFullyQualifiedPath(string FilePath)
```

AST · строки 1841–1849

```
1843 Записывает в FilePath значение Path.GetFullPath(FilePath)
1844 Если !FilePath.StartsWith(@"\\") && FilePath.Length > 260
1846   Возвращает Globals.LongPathPrefix + FilePath
1848 Возвращает FilePath
```

<a id="sym-5714"></a>

## GetSupportedFilesAtPath

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1854 · method

```
GetSupportedFilesAtPath(string InPath)
```

AST · строки 1854–1863

```
1856 Объявляет — string[] Extensions = new[] { ".jpg", ".jpeg", ".png", ".bmp" };
1858 Объявляет — DirectoryInfo Di = new DirectoryInfo(InPath);
1860 Объявляет — var Files = SystemHelpers.GetFiles(Di).Where(f => Extensions.Contains(f.Extension.ToLower()));
1862 Возвращает Files
```

<a id="sym-5715"></a>

## SaveImagesAsGif

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1866 · method

```
SaveImagesAsGif(IEnumerable<string> FilePaths, string OutPath, uint Delay=100)
```

AST · строки 1866–1906

```
1868 Вызывает Log.Verbose("Turning {0} files into {1}", FilePaths.Count(), OutPath)
1869 Защищённый блок — try
1871   Область использования — using (MagickImageCollection Collection = new MagickImageCollection())
1873     Перебор — foreach (string File in FilePaths)
1875       Объявляет — int Index = Collection.Count();
1876       Вызывает Collection.Add(File)
1877       Записывает в Collection[Index].AnimationDelay значение Delay
1885     Перебор — foreach (MagickImage image in Collection)
1887       Вызывает image.Resize(640, 0)
1891     Вызывает Collection.Optimize()
1894     Вызывает Collection.Write(OutPath)
1896     Вызывает Log.Verbose("Saved {0}", OutPath)
1899   Обработчик исключения — catch (System.Exception Ex)
1901     Вызывает Log.Warning("SaveAsGif failed: {0}", Ex)
1902     Возвращает false
1905 Возвращает true
```

<a id="sym-5716"></a>

## SaveImagesAsGif

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1908 · method

```
SaveImagesAsGif(string InDirectory, string OutPath)
```

AST · строки 1908–1926

```
1910 Объявляет — string[] Extensions = new[] { ".jpg", ".jpeg", ".png", ".bmp" };
1912 Объявляет — DirectoryInfo Di = new DirectoryInfo(InDirectory);
1914 Объявляет — var Files = GetSupportedFilesAtPath(InDirectory);
1917 Записывает в Files значение Files.OrderBy(F => F.CreationTimeUtc)
1919 Если Files.Count() == 0
1921   Вызывает Log.Info("Could not find files at {0} to Gif-ify", InDirectory)
1922   Возвращает false
1925 Возвращает SaveImagesAsGif(Files.Select(F => F.FullName), OutPath)
```

<a id="sym-5717"></a>

## ResizeImages

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1928 · method

```
ResizeImages(string InDirectory, uint MaxWidth)
```

AST · строки 1928–1961

```
1930 Объявляет — var Files = GetSupportedFilesAtPath(InDirectory);
1932 Если Files.Count() == 0
1934   Вызывает Log.Verbose("Could not find files at {0} to resize", InDirectory)
1935   Возвращает false
1938 Вызывает Log.Verbose("Reizing {0} files at {1} to have a max width of {2}", Files.Count(), InDirectory, MaxWidth)
1940 Защищённый блок — try
1942   Перебор — foreach (FileInfo File in Files)
1944     Область использования — using (MagickImage Image = new MagickImage(File.FullName))
1946       Если Image.Width > MaxWidth
1948         Вызывает Image.Resize(MaxWidth, 0)
1949         Вызывает Image.Write(File)
1954   Обработчик исключения — catch (System.Exception Ex)
1956     Вызывает Log.Warning("ResizeImages failed: {0}", Ex)
1957     Возвращает false
1960 Возвращает true
```

<a id="sym-5718"></a>

## ConvertImages

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 1964 · method

```
ConvertImages(string InDirectory, string OutDirectory, string OutExtension, bool DeleteOriginals)
```

AST · строки 1964–2020

```
1966 Объявляет — var Files = GetSupportedFilesAtPath(InDirectory);
1968 Если Files.Count() == 0
1970   Вызывает Log.Verbose("Could not find files at {0} to convert", InDirectory)
1971   Возвращает false
1974 Вызывает Log.Verbose("Converting {0} files to {1}", Files.Count(), OutExtension)
1976 Защищённый блок — try
1978   Объявляет — List<FileInfo> FilesToCleanUp = new List<FileInfo>();
1979   Перебор — foreach (FileInfo File in Files)
1981     Область использования — using (MagickImage Image = new MagickImage(File.FullName))
1983       Объявляет — string OutFile = Path.Combine(OutDirectory, File.Name);
1984       Записывает в OutFile значение Path.ChangeExtension(OutFile, OutExtension)
1986       Если OutFile != File.FullName
1988         Вызывает Image.Write(OutFile)
1989         Если DeleteOriginals
1991           Вызывает FilesToCleanUp.Add(File)
1997   Перебор — foreach (FileInfo File in FilesToCleanUp)
1999     Вызывает SystemHelpers.Delete(File)
2002   Обработчик исключения — catch (Exception Ex)
2004     Вызывает Log.Warning("ConvertImages failed: {0}", Ex)
2005     Защищённый блок — try
2007       Если DeleteOriginals
2009         Вызывает Files.ToList().ForEach(F => SystemHelpers.Delete(F))
2012       Обработчик исключения — catch (Exception e)
2014         Вызывает Log.Warning("Cleaning up original files failed: {0}", e)
2016     Возвращает false
2019 Возвращает true
```

<a id="sym-5719"></a>

## MatchAndApplyGroups

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2026 · method

```
MatchAndApplyGroups(string InContent, string RegEx, Action<string[]> InFunc)
```

AST · строки 2026–2029

```
2028 Возвращает MatchAndApplyGroups(InContent, RegEx, RegexOptions.IgnoreCase, InFunc)
```

<a id="sym-5720"></a>

## MatchAndApplyGroups

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2031 · method

```
MatchAndApplyGroups(string InContent, string RegEx, RegexOptions Options, Action<string[]> InFunc)
```

AST · строки 2031–2044

```
2033 Объявляет — Match M = Regex.Match(InContent, RegEx, Options);
2035 Объявляет — IEnumerable<string> StringMatches = null;
2037 Если M.Success
2039   Записывает в StringMatches значение M.Groups.Cast<Capture>().Select(G => G.ToString())
2040   Вызывает InFunc(StringMatches.ToArray())
2043 Возвращает M.Success
```

<a id="sym-5721"></a>

## FindFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2055 · method

```
FindFiles(string BaseDir, Regex Pattern)
```

AST · строки 2055–2062

```
2057 Объявляет — IEnumerable<string> Files = System.IO.Directory.EnumerateFiles(BaseDir, "*");
2059 Записывает в Files значение Files.Where(F => Pattern.IsMatch(F))
2061 Возвращает Files.ToArray()
```

<a id="sym-5722"></a>

## PathContainsComponent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2071 · method

```
PathContainsComponent(string InPath, string InComponent, bool InPartialMatch=false)
```

AST · строки 2071–2079

```
2074 Объявляет — var Components = new DirectoryInfo(InPath).FullName.Split(Path.DirectorySeparatorChar);
2076 Возвращает InPartialMatch ? Components.Any(S => S.Contains(InComponent, StringComparison.OrdinalIgnoreCase)) : Components.Any(S => S.Equals(InComponent, StringComparison.OrdinalIgnoreCase))
```

<a id="sym-5723"></a>

## FindMatchingDirectories

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2088 · method

```
FindMatchingDirectories(string BaseDir, string RegexPattern, int RecursionDepth=0)
```

AST · строки 2088–2110

```
2090 Объявляет — List<DirectoryInfo> Found = new List<DirectoryInfo>();
2092 Объявляет — List<DirectoryInfo> Candidates = new List<DirectoryInfo>(Utils.SystemHelpers.GetDirectories(new DirectoryInfo(BaseDir)));
2094 Объявляет — Regex Pattern = new Regex(RegexPattern, RegexOptions.IgnoreCase);
2096 Объявляет — int CurrentDepth = 0;
2098 Тело цикла — do
2100   Объявляет — IEnumerable<DirectoryInfo> MatchingDirs = Candidates.Where(D => Pattern.IsMatch(D.Name));
2102   Вызывает Found.AddRange(MatchingDirs)
2105   Записывает в Candidates значение Candidates.SelectMany(D => Utils.SystemHelpers.GetDirectories(D)).ToList()
2098 Условие продолжения — Candidates.Any() && (CurrentDepth++ < RecursionDepth || RecursionDepth == -1)
2107 Операция — ;
2109 Возвращает Found
```

<a id="sym-5724"></a>

## FindMatchingFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2120 · method

```
FindMatchingFiles(string BaseDir, string RegexPattern, int RecursionDepth = 0)
```

AST · строки 2120–2125

```
2122 Объявляет — Regex RegExObj = new Regex(RegexPattern, RegexOptions.IgnoreCase);
2124 Возвращает MatchFiles(BaseDir, RegExObj, RecursionDepth)
```

<a id="sym-5725"></a>

## FindMatchingFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2134 · method

```
FindMatchingFiles(string BaseDir, Regex RegExObj, int RecursionDepth = 0)
```

AST · строки 2134–2137

```
2136 Возвращает MatchFiles(BaseDir, RegExObj, RecursionDepth)
```

<a id="sym-5726"></a>

## MatchFiles

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2146 · method

```
MatchFiles(string BaseDir, Regex RegExObj, int RecursionDepth)
```

AST · строки 2146–2167

```
2148 Объявляет — List<FileInfo> Found = new List<FileInfo>();
2150 Объявляет — IEnumerable<DirectoryInfo> CandidateDirs = new DirectoryInfo[] { new DirectoryInfo(BaseDir) };
2152 Объявляет — int CurrentDepth = 0;
2154 Тело цикла — do
2157   Объявляет — IEnumerable<FileInfo> MatchingFiles = CandidateDirs.SelectMany(D => Utils.SystemHelpers.GetFiles(D)).Where(F => RegExObj.IsMatch(F.Name));
2159   Вызывает Found.AddRange(MatchingFiles)
2162   Записывает в CandidateDirs значение CandidateDirs.SelectMany(D => Utils.SystemHelpers.GetDirectories(D)).ToList()
2154 Условие продолжения — CandidateDirs.Any() && (CurrentDepth++ < RecursionDepth || RecursionDepth == -1)
2164 Операция — ;
2166 Возвращает Found
```

<a id="sym-5727"></a>

## SanitizeFilename

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2177 · method

```
SanitizeFilename(string Name)
```

AST · строки 2177–2180

```
2179 Возвращает Regex.Replace(Name, @"[^a-z0-9_\-.]+", "_", RegexOptions.IgnoreCase)
```

<a id="sym-5728"></a>

## ConvertPathToUnix

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2187 · method

```
ConvertPathToUnix(string Path)
```

AST · строки 2187–2190

```
2189 Возвращает Path.Replace("\\", "/")
```

<a id="sym-5729"></a>

## CreateWriterForProcessLog

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2203 · method

```
CreateWriterForProcessLog(string FilePath, string Commandline)
```

AST · строки 2203–2211

```
2205 Объявляет — StreamWriter Writer = File.CreateText(FilePath);
2206 Вызывает Writer.WriteLine("------ Gauntlet Test ------")
2207 Вызывает Writer.WriteLine($"Command Line: {Commandline}")
2208 Вызывает Writer.WriteLine("---------------------------")
2210 Возвращает Writer
```

<a id="sym-5730"></a>

## WriteOutputLog

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2220 · method

```
WriteOutputLog(IAppInstance AppInstance, string FilePath, string Commandline)
```

AST · строки 2220–2227

```
2222 Вызывает CheckProcessLogReachedSizeLimit(AppInstance)
2223 Объявляет — StreamWriter Writer = CreateWriterForProcessLog(FilePath, Commandline);
2224 Вызывает Writer.Write(AppInstance.StdOut)
2225 Вызывает Writer.Close()
2226 Возвращает true
```

<a id="sym-5731"></a>

## GetProcessLogSizeLimit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2233 · method

```
GetProcessLogSizeLimit()
```

AST · строки 2233–2236

```
2235 Возвращает Globals.Params.ParseParam("NoMaxLogSize") ? 0 : 1024 * 1024 * 1024
```

<a id="sym-5732"></a>

## CheckProcessLogReachedSizeLimit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2238 · method

```
CheckProcessLogReachedSizeLimit(IAppInstance AppInstance)
```

AST · строки 2238–2249

```
2240 Объявляет — long MaxLogSize = GetProcessLogSizeLimit();
2241 Если MaxLogSize > 0
2243   Объявляет — long LogSize = AppInstance.StdOut.Length * sizeof(char);
2244   Если LogSize > MaxLogSize
2246     Выбрасывает исключение — throw new AutomationException("Log reached 1Gb size limit.");
```

<a id="sym-5733"></a>

## CheckProcessLogReachedSizeLimit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2256 · method

```
CheckProcessLogReachedSizeLimit(FileReference LogFile)
```

AST · строки 2256–2267

```
2258 Объявляет — long MaxLogSize = GetProcessLogSizeLimit();
2259 Если MaxLogSize > 0
2261   Объявляет — long LogSize = LogFile.ToFileInfo().Length;
2262   Если LogSize > MaxLogSize
2264     Выбрасывает исключение — throw new AutomationException("Log reached 1Gb size limit.");
```

<a id="sym-5734"></a>

## GetCircularLogBufferCapacityLimit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2273 · method

```
GetCircularLogBufferCapacityLimit()
```

AST · строки 2273–2276

```
2275 Возвращает Globals.Params.ParseValue("Gauntlet.LogBufferLineCapacity", 1024)
```

<a id="sym-5735"></a>

## CreateLogBuffer

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2282 · method

```
CreateLogBuffer()
```

AST · строки 2282–2285

```
2284 Возвращает new CircularLogBuffer(GetCircularLogBufferCapacityLimit())
```

<a id="sym-5736"></a>

## GetLogFilePath

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2293 · method

```
GetLogFilePath(string AppName, string LocalCache)
```

AST · строки 2293–2318

```
2295 Объявляет — string LogFilenameBase = String.Format("{0}_{1}", AppName, DateTime.Now.ToString("yyyy.MM.dd-HH.mm.ss"));
2296 Цикл — for (int Attempt = 1; Attempt < 100; ++Attempt)
2298   Если !Directory.Exists(LocalCache) && !Directory.CreateDirectory(LocalCache).Exists
2300     Выходит из ближайшего цикла или switch — break;
2302   Объявляет — string LogFilenameBaseToCreate = LogFilenameBase;
2303   Если Attempt > 1
2305     Обновляет LogFilenameBaseToCreate операцией += с "_" + Attempt
2307   Обновляет LogFilenameBaseToCreate операцией += с ".log"
2308   Объявляет — string LogFilenameToCreate = Path.Combine(LocalCache, LogFilenameBaseToCreate);
2309   Если File.Exists(LogFilenameToCreate)
2311     Переходит к следующей итерации — continue;
2314   Возвращает LogFilenameToCreate
2317 Возвращает string.Empty
```

<a id="sym-5737"></a>

## SetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2335 · method

```
SetLineIndex(int LineIndex)
```

Комментарий исходника

```
<summary>
Set desired line index to start reading line
</summary>
<param name="LineIndex"></param>
```

<a id="sym-5738"></a>

## GetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2341 · method

```
GetLineIndex()
```

Комментарий исходника

```
<summary>
Get line index used to read next line
</summary>
<returns></returns>
```

<a id="sym-5739"></a>

## GetNextLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2348 · method

```
GetNextLine()
```

Комментарий исходника

```
<summary>
Get next line at line index and increment line index by one.
Return null if no line is available.
</summary>
<returns></returns>
```

<a id="sym-5740"></a>

## GetContent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2355 · method

```
GetContent()
```

Комментарий исходника

```
<summary>
Return full content of available underlying stream.
This is for backward compatibility. It is not efficient and defy the purpose of using a stream reader.
</summary>
<returns></returns>
```

<a id="sym-5741"></a>

## EnumerateNextLines

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2361 · method

```
EnumerateNextLines()
```

Комментарий исходника

```
<summary>
Generate an enumerator that iterates all available lines from last line index (and update it).
</summary>
<returns></returns>
```

<a id="sym-5742"></a>

## GetAvailableLineCount

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2367 · method

```
GetAvailableLineCount()
```

Комментарий исходника

```
<summary>
Get available line count from the underlying stream
</summary>
<returns></returns>
```

<a id="sym-5743"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2373 · method

```
Clone()
```

Комментарий исходника

```
<summary>
Clone the stream reader including current line index
</summary>
<returns></returns>
```

<a id="sym-5744"></a>

## DynamicStringReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2387 · method

```
DynamicStringReader(Func<string> Callback)
```

Границы Ctags · строки 2387–2393

```
2389 Записывает в _lineIndex значение 0
2390 Записывает в _targetLineIndex значение 0
2391 Записывает в _contentCharIndex значение 0
2392 Записывает в _getLog значение Callback
```

<a id="sym-5745"></a>

## SetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2395 · method

```
SetLineIndex(int LineIndex)
```

AST · строки 2395–2403

```
2397 Если LineIndex < 0
2399   Выбрасывает исключение — throw new AutomationException("DynamicStringReader does not support negative indexing.");
2402 Записывает в _targetLineIndex значение LineIndex
```

<a id="sym-5746"></a>

## GetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2405 · method

```
GetLineIndex()
```

AST · строки 2405–2405

```
2405 Результат выражения — _targetLineIndex
```

<a id="sym-5747"></a>

## GetNextLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2407 · method

```
GetNextLine()
```

AST · строки 2407–2429

```
2409 Объявляет — string StdOut = _getLog();
2410 Если _targetLineIndex != _lineIndex
2412   Вызывает SkipToTargetIndex(StdOut)
2415 Если _contentCharIndex >= StdOut.Length
2417   Возвращает null
2420 Объявляет — int EndIdx = StdOut.IndexOf('\n', _contentCharIndex);
2421 Если EndIdx == -1
2423   Записывает в EndIdx значение StdOut.Length
2425 Объявляет — string Line = StdOut.Substring(_contentCharIndex, EndIdx - _contentCharIndex).TrimEnd('\r');
2426 Записывает в _contentCharIndex значение EndIdx + 1
2427 Записывает в _targetLineIndex значение ++_lineIndex
2428 Возвращает Line
```

<a id="sym-5748"></a>

## SkipToTargetIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2431 · method

```
SkipToTargetIndex(string StdOut)
```

AST · строки 2431–2451

```
2434 Если _targetLineIndex < _lineIndex
2436   Записывает в _lineIndex значение 0
2437   Записывает в _contentCharIndex значение 0
2440 Цикл с условием — while (_contentCharIndex < StdOut.Length && _lineIndex < _targetLineIndex)
2442   Объявляет — int NextIdx = StdOut.IndexOf('\n', _contentCharIndex);
2443   Если NextIdx == -1
2445     Записывает в NextIdx значение StdOut.Length
2447   Записывает в _contentCharIndex значение NextIdx + 1
2448   Операция — _lineIndex++
2450 Записывает в _targetLineIndex значение _lineIndex
```

<a id="sym-5749"></a>

## EnumerateNextLines

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2453 · method

```
EnumerateNextLines()
```

AST · строки 2453–2461

```
2455 Объявляет — string Line = GetNextLine();
2456 Цикл с условием — while (Line != null)
2458   Передаёт управление итератору — yield return Line;
2459   Записывает в Line значение GetNextLine()
```

<a id="sym-5750"></a>

## GetContent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2463 · method

```
GetContent()
```

AST · строки 2463–2463

```
2463 Результат выражения — _getLog()
```

<a id="sym-5751"></a>

## GetAvailableLineCount

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2465 · method

```
GetAvailableLineCount()
```

AST · строки 2465–2465

```
2465 Результат выражения — _getLog().Count(C => C == '\n')
```

<a id="sym-5752"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2467 · method

```
Clone()
```

AST · строки 2467–2472

```
2469 Объявляет — DynamicStringReader Clone = new DynamicStringReader(_getLog);
2470 Вызывает Clone.SetLineIndex(GetLineIndex())
2471 Возвращает Clone
```

<a id="sym-5753"></a>

## LogFileReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2486 · method

```
LogFileReader(string FilePath)
```

Границы Ctags · строки 2486–2493

```
2488 Записывает в _filePath значение FilePath
2489 Записывает в _file значение File.Open(FilePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite)
2490 Записывает в _stream значение new StreamReader(_file)
2491 Записывает в _lineIndex значение 0
2492 Записывает в _targetLineIndex значение 0
```

<a id="sym-5754"></a>

## ~LogFileReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2495 · method

```
~LogFileReader()
```

Границы Ctags · строки 2495–2498

```
2497 Вызывает Dispose()
```

<a id="sym-5755"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2500 · method

```
Dispose()
```

AST · строки 2500–2504

```
2502 Вызывает _stream.Dispose()
2503 Вызывает _file.Dispose()
```

<a id="sym-5756"></a>

## SetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2506 · method

```
SetLineIndex(int Index)
```

AST · строки 2506–2509

```
2508 Записывает в _targetLineIndex значение Index
```

<a id="sym-5757"></a>

## GetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2511 · method

```
GetLineIndex()
```

AST · строки 2511–2511

```
2511 Результат выражения — _targetLineIndex
```

<a id="sym-5758"></a>

## GetNextLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2513 · method

```
GetNextLine()
```

AST · строки 2513–2538

```
2515 Если _targetLineIndex < _lineIndex
2517   Вызывает _stream.DiscardBufferedData()
2518   Вызывает _stream.BaseStream.Seek(0, SeekOrigin.Begin)
2519   Записывает в _lineIndex значение 0
2521 Цикл с условием — while(_lineIndex < _targetLineIndex)
2523   Если _stream.ReadLine() != null
2525     Операция — _lineIndex++
2528   Иначе
2529     Записывает в _targetLineIndex значение _lineIndex
2532 Объявляет — string Line = _stream.ReadLine();
2533 Если Line != null
2535   Записывает в _targetLineIndex значение ++_lineIndex
2537 Возвращает Line
```

<a id="sym-5759"></a>

## GetContent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2540 · method

```
GetContent()
```

AST · строки 2540–2552

```
2542 Объявляет — long CurrentCharIndex = _stream.BaseStream.Position;
2543 Если CurrentCharIndex != 0
2545   Вызывает _stream.DiscardBufferedData()
2546   Вызывает _stream.BaseStream.Seek(0, SeekOrigin.Begin)
2548 Объявляет — string Content = _stream.ReadToEnd();
2549 Вызывает _stream.DiscardBufferedData()
2550 Вызывает _stream.BaseStream.Seek(CurrentCharIndex, SeekOrigin.Begin)
2551 Возвращает Content
```

<a id="sym-5760"></a>

## EnumerateNextLines

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2554 · method

```
EnumerateNextLines()
```

AST · строки 2554–2562

```
2556 Объявляет — string Line = GetNextLine();
2557 Цикл с условием — while (Line != null)
2559   Передаёт управление итератору — yield return Line;
2560   Записывает в Line значение GetNextLine()
```

<a id="sym-5761"></a>

## GetAvailableLineCount

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2564 · method

```
GetAvailableLineCount()
```

AST · строки 2564–2582

```
2566 Объявляет — long CurrentCharIndex = _stream.BaseStream.Position;
2567 Вызывает _stream.DiscardBufferedData()
2568 Вызывает _stream.BaseStream.Seek(0, SeekOrigin.Begin)
2569 Объявляет — int LineCount = 0;
2570 Объявляет — int Char = '\0';
2571 Тело цикла — do
2573   Записывает в Char значение _stream.Read()
2574   Если Char == '\n'
2576     Операция — LineCount++
2571 Условие продолжения — Char != -1
2579 Вызывает _stream.DiscardBufferedData()
2580 Вызывает _stream.BaseStream.Seek(CurrentCharIndex, SeekOrigin.Begin)
2581 Возвращает LineCount
```

<a id="sym-5762"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2584 · method

```
Clone()
```

AST · строки 2584–2589

```
2586 Объявляет — LogFileReader Clone = new LogFileReader(_filePath);
2587 Вызывает Clone.SetLineIndex(GetLineIndex())
2588 Возвращает Clone
```

<a id="sym-5763"></a>

## LogBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2600 · method

```
LogBufferReader(CircularLogBuffer Buffer)
```

Границы Ctags · строки 2600–2604

```
2602 Записывает в _lineIndex значение Buffer.GetFirstAvailableLineIndex()
2603 Записывает в _buffer значение Buffer
```

<a id="sym-5764"></a>

## SetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2606 · method

```
SetLineIndex(int LineIndex)
```

AST · строки 2606–2616

```
2608 Если LineIndex < 0
2610   Записывает в _lineIndex значение _buffer.GetLastLineIndex() + 1 + LineIndex
2613 Иначе
2614   Записывает в _lineIndex значение Math.Min(LineIndex, _buffer.GetLastLineIndex() + 1)
```

<a id="sym-5765"></a>

## GetLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2618 · method

```
GetLineIndex()
```

AST · строки 2618–2618

```
2618 Результат выражения — _lineIndex
```

<a id="sym-5766"></a>

## GetNextLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2620 · method

```
GetNextLine()
```

AST · строки 2620–2629

```
2622 Записывает в _lineIndex значение Math.Max(_buffer.GetFirstAvailableLineIndex(), _lineIndex)
2623 Объявляет — string Line = _buffer.GetLine(_lineIndex);
2624 Если Line != null
2626   Операция — _lineIndex++
2628 Возвращает Line
```

<a id="sym-5767"></a>

## EnumerateNextLines

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2631 · method

```
EnumerateNextLines()
```

AST · строки 2631–2639

```
2633 Объявляет — string Line = GetNextLine();
2634 Цикл с условием — while (Line != null)
2636   Передаёт управление итератору — yield return Line;
2637   Записывает в Line значение GetNextLine()
```

<a id="sym-5768"></a>

## GetContent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2641 · method

```
GetContent()
```

AST · строки 2641–2641

```
2641 Результат выражения — _buffer.GetContent()
```

<a id="sym-5769"></a>

## GetAvailableLineCount

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2643 · method

```
GetAvailableLineCount()
```

AST · строки 2643–2643

```
2643 Результат выражения — _buffer.GetAvailableLineCount()
```

<a id="sym-5770"></a>

## Clone

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2645 · method

```
Clone()
```

AST · строки 2645–2650

```
2647 Объявляет — LogBufferReader Clone = new LogBufferReader(_buffer);
2648 Вызывает Clone.SetLineIndex(GetLineIndex())
2649 Возвращает Clone
```

<a id="sym-5771"></a>

## CircularLogBuffer

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2663 · method

```
CircularLogBuffer(int Capacity)
```

Границы Ctags · строки 2663–2673

```
2665 Если Capacity <= 0
2667   Выбрасывает исключение — throw new AutomationException("CircularLogBuffer capacity must be larger than 0.");
2670 Записывает в _list значение new string[Capacity]
2671 Записывает в _capacity значение Capacity
2672 Записывает в _lineIndex значение -1
```

<a id="sym-5772"></a>

## Feed

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2680 · method

```
Feed(string Content)
```

AST · строки 2680–2694

```
2682 Цикл — for (int BaseIdx = 0; BaseIdx < Content.Length;)
2684   Объявляет — int EndIdx = Content.IndexOf('\n', BaseIdx);
2685   Если EndIdx == -1
2687     Записывает в EndIdx значение Content.Length
2689   Вызывает AppendLine(Content.Substring(BaseIdx, EndIdx - BaseIdx).TrimEnd('\r'))
2690   Записывает в BaseIdx значение EndIdx + 1
2693 Возвращает this
```

<a id="sym-5773"></a>

## AppendLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2701 · method

```
AppendLine(string Item)
```

AST · строки 2701–2715

```
2703 Вызывает _lock.EnterWriteLock()
2704 Защищённый блок — try
2706   Операция — _lineIndex++
2707   Записывает в _list[_lineIndex % _capacity] значение Item
2709 finally
2711   Вызывает _lock.ExitWriteLock()
2714 Возвращает this
```

<a id="sym-5774"></a>

## GetLastLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2721 · method

```
GetLastLineIndex()
```

AST · строки 2721–2724

```
2723 Возвращает _lineIndex
```

<a id="sym-5775"></a>

## GetFirstAvailableLineIndex

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2732 · method

```
GetFirstAvailableLineIndex()
```

AST · строки 2732–2735

```
2734 Возвращает _lineIndex < _capacity ? 0 : _lineIndex - _capacity + 1
```

<a id="sym-5776"></a>

## GetAvailableLineCount

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2742 · method

```
GetAvailableLineCount()
```

AST · строки 2742–2745

```
2744 Возвращает _lineIndex < _capacity ? _lineIndex + 1 : _capacity
```

<a id="sym-5777"></a>

## GetLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2752 · method

```
GetLine(int LineIndex)
```

AST · строки 2752–2773

```
2754 Если LineIndex < 0
2756   Записывает в LineIndex значение _lineIndex + 1 + LineIndex
2759 Если _lineIndex < 0 || LineIndex > _lineIndex || LineIndex < GetFirstAvailableLineIndex()
2761   Возвращает null
2764 Вызывает _lock.EnterReadLock()
2765 Защищённый блок — try
2767   Возвращает _list[LineIndex % _capacity]
2769 finally
2771   Вызывает _lock.ExitReadLock()
```

<a id="sym-5778"></a>

## GetReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2779 · method

```
GetReader()
```

AST · строки 2779–2782

```
2781 Возвращает new LogBufferReader(this)
```

<a id="sym-5779"></a>

## GetEnumerator

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2788 · method

```
GetEnumerator()
```

AST · строки 2788–2811

```
2790 Если _lineIndex == -1
2792   Передаёт управление итератору — yield break;
2795 Объявляет — int Cursor = _lineIndex < _capacity ? -1 : _lineIndex;
2798 Тело цикла — do
2800   Вызывает _lock.EnterReadLock()
2801   Защищённый блок — try
2803     Записывает в Cursor значение (Cursor + 1) % _capacity
2804     Передаёт управление итератору — yield return _list[Cursor];
2806   finally
2808     Вызывает _lock.ExitReadLock()
2798 Условие продолжения — Cursor != _lineIndex % _capacity
```

<a id="sym-5780"></a>

## System.Collections.IEnumerable.GetEnumerator

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2817 · method

```
System.Collections.IEnumerable.GetEnumerator()
```

Границы Ctags · строки 2817–2820

```
2819 Возвращает this.GetEnumerator()
```

<a id="sym-5781"></a>

## GetContent

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2826 · method

```
GetContent()
```

AST · строки 2826–2829

```
2828 Возвращает string.Join('\n', this)
```

<a id="sym-5782"></a>

## FileLogger

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2848 · method

```
FileLogger(string FilePath, string CommandLine, bool bKeepStreamOpen = true)
```

Границы Ctags · строки 2848–2868

```
2850 Записывает в _buffer значение ProcessUtils.CreateLogBuffer()
2851 Записывает в _filepath значение FilePath
2852 Записывает в _commandline значение CommandLine
2853 Записывает в _writer значение null
2854 Защищённый блок — try
2856   Записывает в _writer значение ProcessUtils.CreateWriterForProcessLog(FilePath, CommandLine)
2857   Если !bKeepStreamOpen
2859     Вызывает _writer.Close()
2860     Записывает в _writer значение null
2863   Обработчик исключения — catch (IOException Ex)
2865     Вызывает Log.Warning("Could not write log file '{Filename}'.\n {Exception}", _filepath, Ex)
2866     Записывает в _filepath значение null
```

<a id="sym-5783"></a>

## ~FileLogger

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2870 · method

```
~FileLogger()
```

Границы Ctags · строки 2870–2873

```
2872 Вызывает CloseStream()
```

<a id="sym-5784"></a>

## CloseStream

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2875 · method

```
CloseStream()
```

AST · строки 2875–2882

```
2877 Если _writer != null
2879   Вызывает _writer.Close()
2880   Записывает в _writer значение null
```

<a id="sym-5785"></a>

## AppendLine

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2884 · method

```
AppendLine(string Data)
```

AST · строки 2884–2911

```
2886 Если !string.IsNullOrEmpty(_filepath)
2888   Защищённый блок — try
2890     Если _writer == null
2892       Вызывает File.AppendAllText(_filepath, Data + '\n')
2895     Иначе
2896       Вызывает _writer.Write(Data + '\n')
2897       Вызывает _writer.Flush()
2900     Обработчик исключения — catch (Exception Ex)
2902       Вызывает Log.Warning("Could not write in log file '{Filename}'.\n {Exception}", _filepath, Ex)
2903       Записывает в _filepath значение null
2907 Перебор — foreach (string Line in Data.Split('\n'))
2909   Вызывает _buffer.AppendLine(Line.TrimEnd('\r'))
```

<a id="sym-5786"></a>

## GetReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2913 · method

```
GetReader()
```

AST · строки 2913–2921

```
2915 Если string.IsNullOrEmpty(_filepath) || !File.Exists(_filepath)
2917   Возвращает GetBufferReader()
2920 Возвращает new LogFileReader(_filepath)
```

<a id="sym-5787"></a>

## GetBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2923 · method

```
GetBufferReader()
```

AST · строки 2923–2926

```
2925 Возвращает _buffer.GetReader()
```

<a id="sym-5788"></a>

## CopyFile

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2928 · method

```
CopyFile(string FilePath)
```

AST · строки 2928–2953

```
2930 Объявляет — FileReference NewFilePathRef = new FileReference(FilePath);
2931 Если FilePath != _filepath
2933   Если !Directory.Exists(NewFilePathRef.Directory.FullName)
2935     Вызывает Directory.CreateDirectory(NewFilePathRef.Directory.FullName)
2937   Если string.IsNullOrEmpty(_filepath)
2939     Объявляет — StreamWriter Writer = ProcessUtils.CreateWriterForProcessLog(NewFilePathRef.FullName, _commandline);
2940     Перебор — foreach (string Line in _buffer)
2942       Вызывает Writer.WriteLine(Line)
2944     Вызывает Writer.Close()
2945     Записывает в _filepath значение NewFilePathRef.FullName
2948   Иначе
2949     Вызывает ProcessUtils.CheckProcessLogReachedSizeLimit(new FileReference(_filepath))
2950     Вызывает File.Copy(_filepath, NewFilePathRef.FullName, true)
```

<a id="sym-5789"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2965 · method

```
GetLogReader()
```

Комментарий исходника

```
<summary>
Return an ILogStreamReader using the log file as a source
</summary>
<returns></returns>
```

<a id="sym-5790"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2971 · method

```
GetLogBufferReader()
```

Комментарий исходника

```
<summary>
Return an ILogStreamReader using the log buffer as a source
</summary>
<returns></returns>
```

<a id="sym-5791"></a>

## AppendToOutput

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2978 · method

```
AppendToOutput(string InData, bool IsStdErr)
```

Комментарий исходника

```
<summary>
Append string to the log output
</summary>
<param name="InData"></param>
<param name="IsStdErr"></param>
```

<a id="sym-5792"></a>

## OutputFilterCallbackType

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 2995 · method

```
OutputFilterCallbackType(string Message, bool bIsStdErr)
```

Явное объявление · строки 2995–2995

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-5793"></a>

## LongProcessResult

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3021 · method

```
LongProcessResult(string Command, string Args, ERunOptions Options, OutputFilterCallbackType OutputCallback = null, string WorkingDir = null, string LocalCache = null)
```

Границы Ctags · строки 3021–3078

```
3023 Записывает в ExitCode значение -1
3024 Записывает в Logger значение null
3025 Записывает в LocalCachePath значение string.IsNullOrEmpty(LocalCache)? ProcessUtils.LocalLogsPath : Path.Combine(LocalCache, "Logs")
3026 Записывает в ProcSyncObject значение new object()
3027 Записывает в OutputSyncObject значение new object()
3028 Записывает в OutputFilterCallback значение OutputCallback
3029 Объявляет — ProcessStartInfo StartInfo;
3030 Если OperatingSystem.IsWindows()
3032   Записывает в StartInfo значение new ProcessStartInfo(Command, Args)
3035 Иначе
3036   Записывает в StartInfo значение new ProcessStartInfo(Command, GauntletCommandLine.GetArgumentList(Args))
3039 Если WorkingDir != null
3041   Записывает в StartInfo.WorkingDirectory значение WorkingDir
3043 Записывает в AppName значение Path.GetFileNameWithoutExtension(StartInfo.FileName)
3044 Записывает в CommandLine значение $"{Path.GetFileName(StartInfo.FileName)} {Args}"
3045 Если !Options.HasFlag(ERunOptions.NoLoggingOfRunCommand)
3047   Вызывает Log.Info("Running: {CommandLine}", CommandLine)
3050 Записывает в LocalProcess значение new Process()
3051 Записывает в LocalProcess.StartInfo значение StartInfo
3052 Записывает в bOutputToConsole значение Options.HasFlag(ERunOptions.AllowSpew)
3053 Если !Options.HasFlag(ERunOptions.NoStdOutRedirect)
3055   Вызывает TryCreateLogFile()
3056   Записывает в LocalProcess.StartInfo.RedirectStandardOutput значение true
3057   Записывает в LocalProcess.StartInfo.RedirectStandardError значение true
3058   Записывает в LocalProcess.StartInfo.StandardOutputEncoding значение new UTF8Encoding(false, false)
3059   Обновляет LocalProcess.OutputDataReceived операцией += с StdOut
3060   Обновляет LocalProcess.ErrorDataReceived операцией += с StdErr
3063 Защищённый блок — try
3065   Вызывает LocalProcess.Start()
3066   Если !Options.HasFlag(ERunOptions.NoStdOutRedirect)
3068     Вызывает LocalProcess.BeginOutputReadLine()
3069     Вызывает LocalProcess.BeginErrorReadLine()
3072   Обработчик исключения — catch (Exception ex)
3074     Выбрасывает исключение — throw new AutomationException(ex, "Failed to start local process for action (\"{0}\"): {1} {2}", ex.Message, LocalProcess.StartInfo.FileName, LocalProcess.StartInfo.Arguments);
3077 Вызывает RegisterProcessExit()
```

<a id="sym-5794"></a>

## TryCreateLogFile

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3080 · method

```
TryCreateLogFile()
```

AST · строки 3080–3087

```
3082 Объявляет — string LogFilename = ProcessUtils.GetLogFilePath(AppName, LocalCachePath);
3083 Если !string.IsNullOrEmpty(LogFilename)
3085   Записывает в Logger значение new FileLogger(LogFilename, CommandLine)
```

<a id="sym-5795"></a>

## StdOut

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3089 · method

```
StdOut(object sender, DataReceivedEventArgs Args)
```

AST · строки 3089–3099

```
3091 Если Args.Data != null
3093   Вызывает AppendToOutput(Args.Data, false)
3096 Иначе
3097   Вызывает StdOutCloseHandle.Set()
```

<a id="sym-5796"></a>

## StdErr

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3101 · method

```
StdErr(object sender, DataReceivedEventArgs Args)
```

AST · строки 3101–3111

```
3103 Если Args.Data != null
3105   Вызывает AppendToOutput(Args.Data, true)
3108 Иначе
3109   Вызывает StdErrCloseHandle.Set()
```

<a id="sym-5797"></a>

## AppendToOutput

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3113 · method

```
AppendToOutput(string InData, bool IsStdErr)
```

AST · строки 3113–3127

```
3115 Под блокировкой — lock (OutputSyncObject)
3117   Объявляет — string Data = OutputFilterCallback != null ? OutputFilterCallback(InData, IsStdErr) : InData;
3118   Если Data != null
3120     Вызывает Logger?.AppendLine(Data)
3121     Если bOutputToConsole
3123       Вызывает EpicGames.Core.Log.WriteLine(LogEventType.Console, Data)
```

<a id="sym-5798"></a>

## GetLogReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3131 · method

```
GetLogReader()
```

AST · строки 3131–3131

```
3131 Результат выражения — Logger?.GetReader()
```

<a id="sym-5799"></a>

## GetLogBufferReader

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3133 · method

```
GetLogBufferReader()
```

AST · строки 3133–3133

```
3133 Результат выражения — Logger?.GetBufferReader()
```

<a id="sym-5800"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3135 · method

```
WriteOutputToFile(string FilePath)
```

AST · строки 3135–3145

```
3137 Если Logger == null
3139   Возвращает null
3142 Вызывает Logger.CopyFile(FilePath)
3144 Возвращает new FileReference(FilePath)
```

<a id="sym-5801"></a>

## DisposeProcess

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3176 · method

```
DisposeProcess()
```

AST · строки 3176–3183

```
3178 Если LocalProcess != null
3180   Вызывает LocalProcess.Dispose()
3181   Записывает в LocalProcess значение null
```

<a id="sym-5802"></a>

## ~LongProcessResult

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3185 · method

```
~LongProcessResult()
```

Границы Ctags · строки 3185–3189

```
3187 Вызывает DisposeProcess()
3188 Вызывает Logger?.CloseStream()
```

<a id="sym-5803"></a>

## GetProcessName

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3191 · method

```
GetProcessName()
```

AST · строки 3191–3199

```
3193 Если LocalProcess != null
3195   Возвращает LocalProcess.ProcessName
3198 Возвращает AppName
```

<a id="sym-5804"></a>

## StopProcess

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3201 · method

```
StopProcess(bool KillDescendants = true)
```

AST · строки 3201–3233

```
3203 Если LocalProcess != null && !HasExited
3205   Объявляет — Process ProcToKill = null;
3206   Под блокировкой — lock (ProcSyncObject)
3208     Записывает в ProcToKill значение LocalProcess
3209     Записывает в LocalProcess значение null
3211   Объявляет — string ProcessName = ProcToKill.ProcessName;
3212   Защищённый блок — try
3214     Вызывает ProcToKill.Kill(KillDescendants)
3215     Вызывает ProcToKill.WaitForExit(60000)
3216     Если !ProcToKill.HasExited
3218       Вызывает Log.Verbose("Process {ProcessName} failed to exit.", ProcessName)
3221     Иначе
3222       Записывает в ExitCode значение ProcToKill.ExitCode
3223       Вызывает Log.Verbose("Process {ProcessName} successfully exited.", ProcessName)
3224       Вызывает OnProcessExited()
3226     Вызывает ProcToKill.Close()
3228     Обработчик исключения — catch (Exception Ex)
3230       Вызывает Log.Warning("Exception while trying to kill process {ProcessName}:\n{Exception}", ProcessName, LogUtils.FormatException(Ex))
```

<a id="sym-5805"></a>

## Kill

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3235 · method

```
Kill(bool KillDescendants = true)
```

AST · строки 3235–3247

```
3237 Если LocalProcess != null && !HasExited
3239   Объявляет — Process ProcToKill = null;
3240   Под блокировкой — lock (ProcSyncObject)
3242     Записывает в ProcToKill значение LocalProcess
3243     Записывает в LocalProcess значение null
3245   Вызывает ProcToKill.Kill(KillDescendants)
```

<a id="sym-5806"></a>

## ProcessExit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3249 · method

```
ProcessExit(object sender, EventArgs e)
```

AST · строки 3249–3252

```
3251 Вызывает Kill()
```

<a id="sym-5807"></a>

## OnProcessExited

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3254 · method

```
OnProcessExited()
```

AST · строки 3254–3259

```
3256 Объявляет — AppDomain Domain = AppDomain.CurrentDomain;
3257 Обновляет Domain.ProcessExit операцией -= с ProcessExit
3258 Обновляет Domain.DomainUnload операцией -= с ProcessExit
```

<a id="sym-5808"></a>

## RegisterProcessExit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3261 · method

```
RegisterProcessExit()
```

AST · строки 3261–3266

```
3263 Объявляет — AppDomain Domain = AppDomain.CurrentDomain;
3264 Обновляет Domain.ProcessExit операцией += с ProcessExit
3265 Обновляет Domain.DomainUnload операцией += с ProcessExit
```

<a id="sym-5809"></a>

## WaitForExit

Source/Programs/AutomationTool/Gauntlet/Framework/Gauntlet.Utils.cs, строка 3268 · method

```
WaitForExit()
```

AST · строки 3268–3295

```
3270 Если (LocalProcess != null) && !LocalProcess.HasExited
3272   Объявляет — Process Proc = null;
3273   Под блокировкой — lock (ProcSyncObject)
3275     Записывает в Proc значение LocalProcess
3277   Вызывает Proc.WaitForExit()
3278   Записывает в ExitCode значение Proc.ExitCode
3279   Под блокировкой — lock (ProcSyncObject)
3281     Записывает в LocalProcess значение null
3286 Объявляет — int WaitTimeout = 10000;
3287 Если !(StdOutCloseHandle.WaitOne(WaitTimeout) && StdErrCloseHandle.WaitOne(WaitTimeout))
3289   Вызывает Log.Info("Outputs did not close in time after process {ProcessName} exited.", LocalProcess.ProcessName)
3291 Под блокировкой — lock (OutputSyncObject)
3293   Вызывает Logger?.CloseStream()
```

<a id="sym-5810"></a>

## HordeStepMessage

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 64 · method

```
HordeStepMessage(string InMessage, JobStepMessageLevels InSeverity)
```

Границы Ctags · строки 64–68

```
66 Записывает в Message значение InMessage
67 Записывает в Severity значение InSeverity
```

<a id="sym-5811"></a>

## UpdateStepMessage

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 146 · method

```
UpdateStepMessage(HordeStepMessage InStepMessage)
```

AST · строки 146–150

```
148 Записывает в curStepMessage значение InStepMessage.Message
149 Записывает в curStepSeverity значение InStepMessage.Severity.ToString()
```

<a id="sym-5812"></a>

## ReportInvalidatingIssue

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 161 · method

```
ReportInvalidatingIssue(HordeStepMessage InMessage, string IssueDescription, bool bGenerateSummary = true)
```

AST · строки 161–177

```
163 Объявляет — string InterruptColorOverride = "User1";
164 Записывает в curStepColor значение InterruptColorOverride
165 Объявляет — string InvalidatingIssueString = $"**Invalidating issue found:** {InMessage.Message}\n";
166 Обновляет OnStepSummary операцией += с () => InvalidatingIssueString
167 Если !string.IsNullOrEmpty(IssueDescription)
169   Обновляет OnStepSummary операцией += с () => $"More details: {IssueDescription}"
172 Вызывает UpdateStepMessage(InMessage)
173 Если bGenerateSummary
175   Вызывает GenerateStepSummary()
```

<a id="sym-5813"></a>

## SummaryLineDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 212 · method

```
SummaryLineDelegate()
```

Явное объявление · строки 212–212

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-5814"></a>

## AddJobBuildMetaData

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 233 · method

```
AddJobBuildMetaData(IBuildSource buildSource)
```

AST · строки 233–252

```
235 Защищённый блок — try
237   Если !IsHordeJob
239     Завершает вызов без значения
242   Если buildSource != null
244     Вызывает CommandUtils.AddHordeJobMetadata(EpicGames.Horde.Jobs.JobId.Parse(JobId!), null, new Dictionary<string, List<string>> { { StepId!, new List<string> { $"BuildName=${buildSource.BuildName}?display=true" } } }).Wait()
248   Обработчик исключения — catch (Exception Ex)
250     Вызывает Log.Info("Exception while tagging Horde job with build metadata\n{0}\n", Ex.Message)
```

<a id="sym-5815"></a>

## GenerateArtifactLink

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 254 · method

```
GenerateArtifactLink(string ArtifactPath)
```

AST · строки 254–259

```
258 Возвращает $"* **Netshare Artifacts**: {System.Text.RegularExpressions.Regex.Replace(ArtifactPath, @"([|\\*\+])", @"\$1")}"
```

<a id="sym-5816"></a>

## GenerateStepSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 261 · method

```
GenerateStepSummary()
```

AST · строки 261–326

```
263 Защищённый блок — try
265   Если !IsHordeJob
267     Завершает вызов без значения
270   Если bHasGeneratedStepReport
272     Вызывает Log.Info("Trying to generate a step report when we have already generated one. ")
273     Завершает вызов без значения
276   Объявляет — StringBuilder Markdown = new StringBuilder();
278   Если OnStepSummary != null
280     Перебор — foreach (SummaryLineDelegate callback in OnStepSummary.GetInvocationList())
282       Вызывает Markdown.AppendLine(callback())
285   Если OnStepSummaryFinalization != null
287     Перебор — foreach (SummaryLineDelegate callback in OnStepSummaryFinalization.GetInvocationList())
289       Вызывает Markdown.AppendLine(callback())
294   Если !UseTestDataV1
296     Объявляет — DirectoryInfo TestDataOutputFolder = new DirectoryInfo(Path.Combine(CommandUtils.CmdEnv.EngineSavedFolder, "TestData"));
297     Если TestDataOutputFolder.Exists && TestDataOutputFolder.GetFiles("*.json", SearchOption.TopDirectoryOnly).Any()
299       Вызывает Markdown.AppendLine($"* **Test Results**: [Open report](/test-automation?job={JobId}&step={StepId})")
302     Иначе
303       Вызывает Log.Verbose("Did not add Horde report link as any test data files in '{0}' was found.\n", TestDataOutputFolder.FullName)
307   Если Markdown.Length > 0
309     Объявляет — string LogFolder = CommandUtils.CmdEnv.LogFolder;
310     Объявляет — string MarkdownFilename = "GauntletStepDetails.md";
312     Вызывает File.WriteAllText(Path.Combine(LogFolder, MarkdownFilename), Markdown.ToString())
313     Объявляет — JsonSerializerOptions options = new() { DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull };
317     Объявляет — JobStepReport report = new JobStepReport() { name = "Gauntlet Step Details", fileName = MarkdownFilename, message = curStepMessage, severity = curStepSeverity, color = curStepColor };
318     Вызывает File.WriteAllText(Path.Combine(LogFolder, "GauntletStepDetails.report.json"), JsonSerializer.Serialize(report, options))
320   Записывает в bHasGeneratedStepReport значение true
322   Обработчик исключения — catch (Exception Ex)
324     Вызывает Log.Info("Exception while generating Horde step summary\n{0}\n", Ex)
```

<a id="sym-5817"></a>

## GenerateJobSummary

Source/Programs/AutomationTool/Gauntlet/Framework/Horde/Gauntlet.Horde.cs, строка 328 · method

```
GenerateJobSummary()
```

AST · строки 328–375

```
330 Защищённый блок — try
332   Если !IsHordeJob
334     Завершает вызов без значения
337   Если bHasGeneratedJobReport
339     Вызывает Log.Info("Trying to generate a job summary report when we have already generated one. ")
340     Завершает вызов без значения
343   Объявляет — StringBuilder Markdown = new StringBuilder();
345   Если OnJobSummary != null
347     Перебор — foreach (SummaryLineDelegate callback in OnJobSummary.GetInvocationList())
349       Вызывает Markdown.AppendLine(callback())
353   Если Markdown.Length > 0
356     Вызывает Markdown.AppendLine()
358     Объявляет — string LogFolder = CommandUtils.CmdEnv.LogFolder;
359     Объявляет — string MarkdownFilename = "GauntletJobSummary.md";
361     Вызывает File.WriteAllText(Path.Combine(LogFolder, MarkdownFilename), Markdown.ToString())
362     Объявляет — JsonSerializerOptions options = new() { DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull };
366     Объявляет — JobSummaryReport report = new JobSummaryReport() { name = $"{StepName} Summary", fileName = MarkdownFilename };
367     Вызывает File.WriteAllText(Path.Combine(LogFolder, "GauntletJobSummary.report.json"), JsonSerializer.Serialize(report, options))
369   Записывает в bHasGeneratedJobReport значение true
371   Обработчик исключения — catch (Exception Ex)
373     Вызывает Log.Info("Exception while generating Horde job summary\n{0}\n", Ex)
```

<a id="sym-5818"></a>

## GauntletHttpClient

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 10 · method

```
GauntletHttpClient()
```

Границы Ctags · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-5819"></a>

## GauntletHttpClient

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 14 · method

```
GauntletHttpClient(HttpMessageHandler Handler)
```

Границы Ctags · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-5820"></a>

## GetRequestAsync

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 18 · method

```
GetRequestAsync(string Route)
```

AST · строки 18–22

```
20 Вызывает LogOutgoingRequestURI(Route)
21 Возвращает await GetAsync(Route)
```

<a id="sym-5821"></a>

## SendRequestAsync

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 24 · method

```
SendRequestAsync(HttpRequestMessage Msg)
```

AST · строки 24–29

```
26 Вызывает LogOutgoingRequestURI(Msg.RequestUri.ToString())
27 Операция — await LogOutgoingRequestPayload(Msg)
28 Возвращает await SendAsync(Msg)
```

<a id="sym-5822"></a>

## LogOutgoingRequestPayload

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 31 · method

```
LogOutgoingRequestPayload(HttpRequestMessage Msg)
```

AST · строки 31–41

```
33 Объявляет — string Payload = await Msg.Content.ReadAsStringAsync();
35 Если string.IsNullOrEmpty(Payload)
37   Завершает вызов без значения
40 Вызывает Log.Verbose("Request Payload: {0}", Payload)
```

<a id="sym-5823"></a>

## LogOutgoingRequestURI

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.GauntletHttpClient.cs, строка 43 · method

```
LogOutgoingRequestURI(string Route)
```

AST · строки 43–46

```
45 Вызывает Log.Verbose("Making Http Request to URI:{0}{1}", BaseAddress, Route)
```

<a id="sym-5824"></a>

## ResponseData

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 64 · method

```
ResponseData()
```

Границы Ctags · строки 64–68

```
66 Записывает в ResponseBody значение ""
67 Записывает в ResponseCode значение (int)HttpStatusCode.OK
```

<a id="sym-5825"></a>

## RouteMapping

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 78 · method

```
RouteMapping(string InPath, string InVerb = "post")
```

Границы Ctags · строки 78–82

```
80 Записывает в Path значение InPath.ToLower()
81 Записывает в Verb значение InVerb.ToLower()
```

<a id="sym-5826"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 84 · method

```
Equals(object TargetObject)
```

AST · строки 84–87

```
86 Возвращает this.Equals(TargetObject as RouteMapping)
```

<a id="sym-5827"></a>

## Equals

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 89 · method

```
Equals(RouteMapping InMap)
```

AST · строки 89–92

```
91 Возвращает (InMap.Path.ToLower() == Path.ToLower() && InMap.Verb.ToLower() == Verb.ToLower())
```

<a id="sym-5828"></a>

## GetHashCode

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 94 · method

```
GetHashCode()
```

AST · строки 94–98

```
96 Объявляет — string OverallString = string.Format("{0}|{1}", Path.ToLower(), Verb.ToLower());
97 Возвращает OverallString.GetHashCode()
```

<a id="sym-5829"></a>

## ToString

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 99 · method

```
ToString()
```

AST · строки 99–102

```
101 Возвращает string.Format("{0}|{1}", Path.ToLower(), Verb.ToLower())
```

<a id="sym-5830"></a>

## RpcExecutor

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 137 · method

```
RpcExecutor()
```

Границы Ctags · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-5831"></a>

## ~RpcExecutor

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 140 · method

```
~RpcExecutor()
```

Границы Ctags · строки 140–148

```
142 Записывает в ActiveTargetRegistry значение null
143 Если HttpListenThread != null && HttpListenThread.ThreadState == ThreadState.Running
145   Записывает в bHasReceivedTerminationCall значение true
146   Вызывает RequestListener.Abort()
```

<a id="sym-5832"></a>

## SetRpcTargetRegistry

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 154 · method

```
SetRpcTargetRegistry(RpcTargetRegistry CurrentRegistry, [CallerFilePath] string Caller = "", [CallerLineNumber] int Line = 0)
```

AST · строки 154–161

```
156 Если ActiveTargetRegistry != null && ActiveTargetRegistry != CurrentRegistry
158   Вызывает Log.Warning($"{nameof(SetRpcTargetRegistry)} unexpectedly invoked from {Caller} line {Line} while another registry was already set. This may disable RPC communication in another running test.")
160 Записывает в ActiveTargetRegistry значение CurrentRegistry
```

<a id="sym-5833"></a>

## GetListenAddressAndPort

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 163 · method

```
GetListenAddressAndPort()
```

AST · строки 163–190

```
165 Объявляет — string LocalIP = "127.0.0.1";
166 Защищённый блок — try
168   Объявляет — IEnumerable<NetworkInterface> NetworkInterfaces = NetworkInterface.GetAllNetworkInterfaces() .Where(ni => ni.OperationalStatus == OperationalStatus.Up && ni.NetworkInterfaceType != NetworkInterfaceType.Loopback);
172   Перебор — foreach (var ni in NetworkInterfaces)
174     Объявляет — IPInterfaceProperties IpProperties = ni.GetIPProperties();
175     Объявляет — UnicastIPAddressInformation Ipv4Address = IpProperties.UnicastAddresses .FirstOrDefault(ip => ip.Address.AddressFamily == AddressFamily.InterNetwork);
178     Если Ipv4Address != null
180       Записывает в LocalIP значение Ipv4Address.Address.ToString()
181       Выходит из ближайшего цикла или switch — break;
185   Обработчик исключения — catch (Exception ex)
187     Вызывает Log.Verbose($"Failed to get network IP, using loopback: {ex.Message}")
189 Возвращает String.Format("{0}:{1}", LocalIP, GauntletRPCListenPort)
```

<a id="sym-5834"></a>

## ListenLoopThread

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 215 · method

```
ListenLoopThread()
```

AST · строки 215–241

```
218 Записывает в RequestListener значение new HttpListener()
220 Защищённый блок — try
222   Вызывает RequestListener.Prefixes.Add(String.Format("http://{0}/", GetListenAddressAndPort()))
223   Вызывает Log.Info("Base URL is: " + String.Format("http://{0}/", GetListenAddressAndPort()))
224   Вызывает RegisterHttpRoute(new RouteMapping("/sendmessage"), HandleIncomingMessage, true)
225   Вызывает RequestListener.Start()
227   Обработчик исключения — catch (Exception ex)
229     Вызывает Log.Warning("Not able to open listener on external port unless running as admin. Error Message:" + ex.Message)
230     Завершает вызов без значения
232 Вызывает Console.WriteLine(String.Format("Listening on port {0}...", GauntletRPCListenPort))
235 Цикл с условием — while (!bHasReceivedTerminationCall && RequestListener.IsListening)
237   Объявляет — IAsyncResult ListenerContext = RequestListener.BeginGetContext(new AsyncCallback(ReceiveListenRequest), RequestListener);
238   Вызывает ListenerContext.AsyncWaitHandle.WaitOne()
```

<a id="sym-5835"></a>

## HandleIncomingMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 244 · method

```
HandleIncomingMessage(string MessageBody, ResponseData CallResponse)
```

AST · строки 244–277

```
246 Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.OK
247 Объявляет — GauntletIncomingRpcMessage IncomingMessage = JsonConvert.DeserializeObject<GauntletIncomingRpcMessage>(MessageBody);
248 Если IncomingMessage != null
250   Вызывает FireRelevantMessageDelegates(IncomingMessage)
252   Если null == ActiveTargetRegistry
254     Вызывает IncomingMessageQueue.Enqueue(IncomingMessage)
257   Иначе
258     Объявляет — RpcTarget Target = ActiveTargetRegistry.GetTarget(IncomingMessage.SenderId);
259     Если null == Target
261       Вызывает Log.Warning($"No RPC target registered for '{IncomingMessage.SenderId}' in active registry; routing to central queue to prevent message loss (Category: '{IncomingMessage.Category}').")
262       Вызывает IncomingMessageQueue.Enqueue(IncomingMessage)
265     Иначе
266       Вызывает Target.IncomingMessageQueue.Enqueue(IncomingMessage)
269   Записывает в CallResponse.ResponseBody значение String.Format("New message enqueued! Source: {0} \n Category: {1} \n Payload: {2} \n", IncomingMessage.SenderId, IncomingMessage.Category, IncomingMessage.Payload)
272 Иначе
273   Записывает в CallResponse.ResponseBody значение "Body could not be processed. Contents: " + MessageBody
274   Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.UnprocessableEntity
276 Вызывает Log.Verbose(CallResponse.ResponseBody)
```

<a id="sym-5836"></a>

## ReceiveListenRequest

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 279 · method

```
ReceiveListenRequest(IAsyncResult ListenResult)
```

AST · строки 279–378

```
281 Объявляет — HttpListener RequestListener = (HttpListener)ListenResult.AsyncState;
282 Если bHasReceivedTerminationCall
284   Завершает вызов без значения
286 Объявляет — HttpListenerContext ListenerContext = RequestListener.EndGetContext(ListenResult);
287 Объявляет — HttpListenerRequest ListenerRequest = ListenerContext.Request;
290 Объявляет — RouteMapping CallPath = new RouteMapping(ListenerContext.Request.Url.LocalPath, ListenerContext.Request.HttpMethod);
291 Вызывает Log.Verbose(string.Format("In ReceiveListenRequest callback for {0} | {1}", CallPath.Path, CallPath.Verb))
292 Объявляет — ResponseData CallResponse = new ResponseData();
293 Записывает в CallResponse.ResponseBody значение "This endpoint is not handled"
295 Перебор — foreach (KeyValuePair<RouteMapping, GauntletHttpRouteDelegate> RouteEntry in HttpRoutes)
297   Если CallPath.Equals(RouteEntry.Key)
299     Защищённый блок — try
301       Область использования — using (HttpListenerResponse ListenerResponse = ListenerContext.Response)
303         Если ListenerResponse == null
305           Завершает вызов без значения
307         Вызывает ListenerResponse.Headers.Set("Content-Type", "text/plain")
309         Область использования — using (Stream ResponseStream = ListenerResponse.OutputStream)
311           Если ResponseStream == null
313             Завершает вызов без значения
315           Объявляет — StreamReader RequestReader = new StreamReader(ListenerRequest.InputStream, ListenerRequest.ContentEncoding);
316           Объявляет — string RequestBody = RequestReader.ReadToEnd();
317           Вызывает RouteEntry.Value.Invoke(RequestBody, CallResponse)
318           Записывает в ListenerContext.Response.StatusCode значение CallResponse.ResponseCode
319           Объявляет — byte[] ResponseBuffer = Encoding.UTF8.GetBytes(CallResponse.ResponseBody);
320           Если ResponseBuffer == null
322             Завершает вызов без значения
324           Записывает в ListenerResponse.ContentLength64 значение ResponseBuffer.Length
325           Вызывает ResponseStream.Write(ResponseBuffer, 0, ResponseBuffer.Length)
329       Обработчик исключения — catch (Exception Error)
331         Если bHasReceivedTerminationCall
333           Вызывает Log.SuspendECErrorParsing()
334           Вызывает Log.Info("Prevented Shutdown failure. Discarded response for call to {CallPath} because we are in the process of shutting down. Error: {ErrorMessage}", CallPath.Path, Error.Message)
335           Вызывает Log.ResumeECErrorParsing()
338         Иначе
339           Вызывает Log.SuspendECErrorParsing()
340           Вызывает Log.Warning("Call to {CallPath} failed. Error: {ErrorMessage}", CallPath.Path, Error.Message)
341           Вызывает Log.ResumeECErrorParsing()
344     Завершает вызов без значения
348 Защищённый блок — try
350   Область использования — using (HttpListenerResponse ListenerResponse = ListenerContext.Response)
352     Вызывает ListenerResponse.Headers.Set("Content-Type", "text/plain")
354     Область использования — using (Stream ResponseStream = ListenerResponse.OutputStream)
356       Записывает в ListenerContext.Response.StatusCode значение (int)HttpStatusCode.NotFound
357       Объявляет — byte[] ResponseBuffer = Encoding.UTF8.GetBytes(CallResponse.ResponseBody);
358       Записывает в ListenerResponse.ContentLength64 значение ResponseBuffer.Length
359       Вызывает ResponseStream.Write(ResponseBuffer, 0, ResponseBuffer.Length)
363   Обработчик исключения — catch (Exception Error)
365     Если bHasReceivedTerminationCall
367       Вызывает Log.SuspendECErrorParsing()
368       Вызывает Log.Info("Prevented Shutdown failure. Discarded response for call to {CallPath} because we are in the process of shutting down. Error: {ErrorMessage}", CallPath.Path, Error.Message)
369       Вызывает Log.ResumeECErrorParsing()
372     Иначе
373       Вызывает Log.SuspendECErrorParsing()
374       Вызывает Log.Warning("Call to {CallPath} failed. Error: {ErrorMessage}", CallPath.Path, Error.Message)
375       Вызывает Log.ResumeECErrorParsing()
```

<a id="sym-5837"></a>

## GetNewMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 379 · method

```
GetNewMessages(bool bClearMessageQueue = true)
```

AST · строки 379–398

```
381 Объявляет — List<GauntletIncomingRpcMessage> NewMessages = [];
382 Объявляет — int TargetsMessageCount = 0;
383 Если null != ActiveTargetRegistry
385   Перебор — foreach (RpcTarget Target in ActiveTargetRegistry.RpcTargets.Values)
387     Обновляет TargetsMessageCount операцией += с Target.IncomingMessageQueue.Count
390 Если IncomingMessageQueue.Count == 0 && TargetsMessageCount == 0
392   Возвращает NewMessages
395 Вызывает PopulateNewMessagesFromCentralQueue(NewMessages, bClearMessageQueue)
396 Вызывает PopulateNewMessagesFromActiveTargetQueues(NewMessages, bClearMessageQueue)
397 Возвращает NewMessages
```

<a id="sym-5838"></a>

## GetAllMessageStrings

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 404 · method

```
GetAllMessageStrings()
```

AST · строки 404–409

```
406 Возвращает GetNewMessages(bClearMessageQueue: false) .Select(Msg => $"[{Msg.SenderId}][{Msg.Category}] {Msg.Payload}") .ToList()
```

<a id="sym-5839"></a>

## PopulateNewMessagesFromQueue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 411 · method

```
PopulateNewMessagesFromQueue(ConcurrentQueue<GauntletIncomingRpcMessage> Queue, List<GauntletIncomingRpcMessage> Messages, bool bClearMessageQueue)
```

AST · строки 411–438

```
413 Объявляет — int InitialCount = Queue.Count;
414 Если InitialCount > 0
416   Если bClearMessageQueue
418     Цикл — for(int MessageIndex = 0; MessageIndex < InitialCount; ++MessageIndex)
420       Если Queue.TryDequeue(out GauntletIncomingRpcMessage NewMessage)
422         Вызывает Messages.Add(new GauntletIncomingRpcMessage(NewMessage))
425       Иначе
426         Вызывает Log.Warning("Message queue unexpectedly dequeued from another thread. RPC messages may be missing.")
431   Иначе
432     Перебор — foreach (GauntletIncomingRpcMessage NewMessage in Queue)
434       Вызывает Messages.Add(new GauntletIncomingRpcMessage(NewMessage))
```

<a id="sym-5840"></a>

## PopulateNewMessagesFromCentralQueue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 440 · method

```
PopulateNewMessagesFromCentralQueue(List<GauntletIncomingRpcMessage> Messages, bool bClearMessageQueue = true)
```

AST · строки 440–443

```
442 Вызывает PopulateNewMessagesFromQueue(IncomingMessageQueue, Messages, bClearMessageQueue)
```

<a id="sym-5841"></a>

## PopulateNewMessagesFromActiveTargetQueues

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 445 · method

```
PopulateNewMessagesFromActiveTargetQueues(List<GauntletIncomingRpcMessage> Messages, bool bClearMessageQueue = true)
```

AST · строки 445–454

```
447 Если null != ActiveTargetRegistry
449   Перебор — foreach (RpcTarget Target in ActiveTargetRegistry.RpcTargets.Values)
451     Вызывает PopulateNewMessagesFromQueue(Target.IncomingMessageQueue, Messages, bClearMessageQueue)
```

<a id="sym-5842"></a>

## SafeClearMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 459 · method

```
SafeClearMessages(ConcurrentQueue<GauntletIncomingRpcMessage> Queue, int MessagesToClear)
```

AST · строки 459–465

```
461 Цикл — for (int MessageIndex = 0; MessageIndex < MessagesToClear; ++MessageIndex)
463   Вызывает Queue.TryDequeue(out GauntletIncomingRpcMessage Unused)
```

<a id="sym-5843"></a>

## ClearIncomingMessageQueue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 467 · method

```
ClearIncomingMessageQueue()
```

AST · строки 467–477

```
469 Вызывает SafeClearMessages(IncomingMessageQueue, IncomingMessageQueue.Count)
470 Если null != ActiveTargetRegistry
472   Перебор — foreach (RpcTarget Target in ActiveTargetRegistry.RpcTargets.Values)
474     Вызывает SafeClearMessages(Target.IncomingMessageQueue, Target.IncomingMessageQueue.Count)
```

<a id="sym-5844"></a>

## ClearMessageDelegates

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 479 · method

```
ClearMessageDelegates()
```

AST · строки 479–482

```
481 Вызывает MessageDelegates.Clear()
```

<a id="sym-5845"></a>

## GetMessageFilterMatches

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 491 · method

```
GetMessageFilterMatches(GauntletIncomingRpcMessage NewMessage, List<GauntletRpcDelegateRegistryFilter> MessageFilters)
```

AST · строки 491–519

```
493 Объявляет — int FiltersMatched = 0;
495 Если NewMessage == null
497   Вызывает Log.Warning("Cannot check message because it is null.")
498   Возвращает 0
501 Если MessageFilters == null || MessageFilters.Count == 0
503   Вызывает Log.Warning("No Filter provided, cannot match without a filter.")
504   Возвращает 0
507 Перебор — foreach (GauntletRpcDelegateRegistryFilter MessageFilter in MessageFilters.Where(filter => NewMessage.MatchesMessageFilter(filter)).ToList())
509   Объявляет — string SenderId = string.IsNullOrEmpty(NewMessage.SenderId) ? "Any Sender ID" : NewMessage.SenderId;
510   Объявляет — string Category = string.IsNullOrEmpty(NewMessage.Category) ? "Any Category" : NewMessage.Category;
511   Объявляет — string Payload = string.IsNullOrEmpty(NewMessage.Payload) ? "Any Payload" : NewMessage.Payload;
513   Вызывает Log.Info("Incoming message from RPC Target: {0} Found! Category: {1} Payload: {2}", SenderId, Category, Payload)
515   Операция — FiltersMatched++
518 Возвращает FiltersMatched
```

<a id="sym-5846"></a>

## ConsumeIncomingMessagesFromQueue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 529 · method

```
ConsumeIncomingMessagesFromQueue(ConcurrentQueue<GauntletIncomingRpcMessage> MessageQueue, List<GauntletRpcDelegateRegistryFilter> MessageFilters, bool bSaveUnmatchedMessages)
```

AST · строки 529–561

```
531 Вызывает ArgumentNullException.ThrowIfNull(MessageQueue)
532 Вызывает ArgumentNullException.ThrowIfNull(MessageFilters)
533 Если MessageFilters.Count == 0
535   Вызывает Log.Warning("Requested Incoming Messages to be matched, but no filters were provided to match against.")
536   Возвращает 0
539 Объявляет — int MatchesFound = 0;
540 Объявляет — List<GauntletIncomingRpcMessage> UnmatchedMessages = [];
541 Объявляет — List<GauntletIncomingRpcMessage> NewMessages = [];
542 Вызывает PopulateNewMessagesFromQueue(MessageQueue, NewMessages, bClearMessageQueue: true)
543 Перебор — foreach (var Message in NewMessages)
545   Если GetMessageFilterMatches(Message, MessageFilters) > 0
547     Операция — ++MatchesFound
549   Иначе
549     Если bSaveUnmatchedMessages
551       Вызывает UnmatchedMessages.Add(Message)
555 Перебор — foreach (var Message in UnmatchedMessages)
557   Вызывает MessageQueue.Enqueue(Message)
559 Вызывает Log.Verbose("Matched {0} messages from {1} filters.", MatchesFound, MessageFilters.Count)
560 Возвращает MatchesFound
```

<a id="sym-5847"></a>

## ConsumeIncomingMessagesFromTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 570 · method

```
ConsumeIncomingMessagesFromTarget(RpcTarget Target, List<GauntletRpcDelegateRegistryFilter> MessageFilters, bool bSaveUnmatchedMessages)
```

AST · строки 570–573

```
572 Возвращает ConsumeIncomingMessagesFromQueue(Target.IncomingMessageQueue, MessageFilters, bSaveUnmatchedMessages)
```

<a id="sym-5848"></a>

## ConsumeIncomingMessagesFromAllQueues

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 581 · method

```
ConsumeIncomingMessagesFromAllQueues(List<GauntletRpcDelegateRegistryFilter> MessageFilters, bool bSaveUnmatchedMessages)
```

AST · строки 581–593

```
583 Объявляет — int MatchesFound = ConsumeIncomingMessagesFromQueue(IncomingMessageQueue, MessageFilters, bSaveUnmatchedMessages);
585 Если null != ActiveTargetRegistry
587   Перебор — foreach (RpcTarget Target in ActiveTargetRegistry.RpcTargets.Values)
589     Обновляет MatchesFound операцией += с ConsumeIncomingMessagesFromTarget(Target, MessageFilters, bSaveUnmatchedMessages)
592 Возвращает MatchesFound
```

<a id="sym-5849"></a>

## CheckIncomingMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 606 · method

```
CheckIncomingMessages(List<GauntletRpcDelegateRegistryFilter> MessageFilters, bool bSaveUnmatchedMessages)
```

AST · строки 606–612

```
608 Вызывает Log.Info("Checking for new Messages from {0} Targets. Category: {1}, Contents: {2}", MessageFilters.Count, MessageFilters[0].DesiredCategory, MessageFilters[0].DesiredPayload)
609 Объявляет — int MatchesFound = ConsumeIncomingMessagesFromAllQueues(MessageFilters, bSaveUnmatchedMessages);
610 Вызывает Log.Info("Found {0} messages from {1} targets.", MatchesFound, MessageFilters.Count)
611 Возвращает MatchesFound
```

<a id="sym-5850"></a>

## CheckIncomingMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 626 · method

```
CheckIncomingMessages(GauntletRpcDelegateRegistryFilter MessageFilter, bool bSaveUnmatchedMessages)
```

AST · строки 626–629

```
628 Возвращает CheckIncomingMessages(new List<GauntletRpcDelegateRegistryFilter>(new GauntletRpcDelegateRegistryFilter[] { MessageFilter }), bSaveUnmatchedMessages)
```

<a id="sym-5851"></a>

## CheckIncomingMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 643 · method

```
CheckIncomingMessages(string TargetSenderId, string TargetMessageCategory, string TargetMessagePayload, bool bSaveUnmatchedMessages)
```

AST · строки 643–647

```
645 Объявляет — GauntletRpcDelegateRegistryFilter NewFilter = new GauntletRpcDelegateRegistryFilter(TargetSenderId, TargetMessageCategory, TargetMessagePayload, false);
646 Возвращает CheckIncomingMessages(NewFilter, bSaveUnmatchedMessages)
```

<a id="sym-5852"></a>

## CheckIncomingMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 659 · method

```
CheckIncomingMessages(List<RpcTarget> InTargets, string TargetMessageCategory, string TargetMessagePayload, bool bSaveUnmatchedMessages)
```

AST · строки 659–670

```
661 Объявляет — List<GauntletRpcDelegateRegistryFilter> NewFilters = new List<GauntletRpcDelegateRegistryFilter>();
663 Перебор — foreach(RpcTarget Target in InTargets)
665   Вызывает NewFilters.Add(new GauntletRpcDelegateRegistryFilter(Target.TargetName, TargetMessageCategory, TargetMessagePayload, false))
668 Возвращает CheckIncomingMessages(NewFilters, bSaveUnmatchedMessages)
```

<a id="sym-5853"></a>

## CheckIncomingMessages

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 683 · method

```
CheckIncomingMessages(RpcTarget InTarget, string TargetMessageCategory, string TargetMessagePayload, bool bSaveUnmatchedMessages)
```

AST · строки 683–687

```
685 Объявляет — GauntletRpcDelegateRegistryFilter NewFilter = new GauntletRpcDelegateRegistryFilter(InTarget.TargetName, TargetMessageCategory, TargetMessagePayload, false);
686 Возвращает CheckIncomingMessages(NewFilter, bSaveUnmatchedMessages)
```

<a id="sym-5854"></a>

## GauntletRpcDelegateRegistryFilter

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 699 · method

```
GauntletRpcDelegateRegistryFilter(string InSender, string InCategory, string InPayload, bool bInDeregisterAfterFirstTrigger)
```

Границы Ctags · строки 699–705

```
701 Записывает в DesiredSenderId значение InSender
702 Записывает в DesiredCategory значение InCategory
703 Записывает в DesiredPayload значение InPayload
704 Записывает в bDeregisterAfterFirstTrigger значение bInDeregisterAfterFirstTrigger
```

<a id="sym-5855"></a>

## GauntletIncomingRpcMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 718 · method

```
GauntletIncomingRpcMessage()
```

Границы Ctags · строки 718–724

```
720 Записывает в SenderId значение string.Empty
721 Записывает в Category значение string.Empty
722 Записывает в Payload значение string.Empty
```

<a id="sym-5856"></a>

## GauntletIncomingRpcMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 726 · method

```
GauntletIncomingRpcMessage(GauntletIncomingRpcMessage CopyTarget)
```

Границы Ctags · строки 726–731

```
728 Записывает в SenderId значение CopyTarget.SenderId
729 Записывает в Category значение CopyTarget.Category
730 Записывает в Payload значение CopyTarget.Payload
```

<a id="sym-5857"></a>

## GauntletIncomingRpcMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 733 · method

```
GauntletIncomingRpcMessage(string InSender, string InCategory, string InPayload)
```

Границы Ctags · строки 733–738

```
735 Записывает в SenderId значение InSender
736 Записывает в Category значение InCategory
737 Записывает в Payload значение InPayload
```

<a id="sym-5858"></a>

## MatchesMessageFilter

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 740 · method

```
MatchesMessageFilter(GauntletRpcDelegateRegistryFilter MessageFilter)
```

AST · строки 740–755

```
742 Если !string.IsNullOrEmpty(MessageFilter.DesiredSenderId) && SenderId != MessageFilter.DesiredSenderId
744   Возвращает false
746 Если !string.IsNullOrEmpty(MessageFilter.DesiredCategory) && Category != MessageFilter.DesiredCategory
748   Возвращает false
750 Если !string.IsNullOrEmpty(MessageFilter.DesiredPayload) && Payload != MessageFilter.DesiredPayload
752   Возвращает false
754 Возвращает true
```

<a id="sym-5859"></a>

## GauntletIncomingRpcMessageDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 761 · method

```
GauntletIncomingRpcMessageDelegate(GauntletIncomingRpcMessage Message)
```

Явное объявление · строки 761–761

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-5860"></a>

## RegisterMessageDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 771 · method

```
RegisterMessageDelegate(GauntletIncomingRpcMessageDelegate FunctionToRun, string SenderFilter = "", string CategoryFilter = "", string PayloadFilter = "", bool bDeregisterAfterTrigger = false)
```

AST · строки 771–787

```
773 Если string.IsNullOrEmpty(SenderFilter) && string.IsNullOrEmpty(CategoryFilter) && string.IsNullOrEmpty(PayloadFilter)
775   Вызывает Log.Warning("Cannot register Delegate with no filter at all.")
776   Завершает вызов без значения
779 Если MessageDelegates.TryAdd(new GauntletRpcDelegateRegistryFilter(SenderFilter, CategoryFilter, PayloadFilter, bDeregisterAfterTrigger), FunctionToRun)
781   Вызывает Log.Info("New delegate registered: " + SenderFilter + " | " + CategoryFilter + " | " + PayloadFilter)
784 Иначе
785   Вызывает Log.Error("Unexpectedly failed to register new delegate with duplicate filter")
```

<a id="sym-5861"></a>

## DeregisterMessageDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 797 · method

```
DeregisterMessageDelegate(GauntletIncomingRpcMessageDelegate FunctionToRun, string SenderFilter = "", string CategoryFilter = "", string PayloadFilter = "")
```

AST · строки 797–820

```
799 Объявляет — bool bDeregisteredDelegate = false;
800 Перебор — foreach (GauntletRpcDelegateRegistryFilter MessageFilter in MessageDelegates.Keys)
802   Если MessageFilter.DesiredSenderId == SenderFilter && MessageFilter.DesiredCategory == CategoryFilter && MessageFilter.DesiredPayload == PayloadFilter
804     Если FunctionToRun == MessageDelegates[MessageFilter]
806       Если MessageDelegates.TryRemove(MessageFilter, out var Unused)
808         Записывает в bDeregisteredDelegate значение true
809         Вызывает Log.Verbose("Delegate removed for filter: Sender: " + SenderFilter + " | Category: " + CategoryFilter + " | Payload: " + PayloadFilter)
812       Иначе
813         Вызывает Log.Verbose("Delegate unexpectedly already removed")
819 Возвращает bDeregisteredDelegate
```

<a id="sym-5862"></a>

## FireRelevantMessageDelegates

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 823 · method

```
FireRelevantMessageDelegates(GauntletIncomingRpcMessage NewMessage)
```

AST · строки 823–837

```
825 Объявляет — var MatchedFilters = MessageDelegates.Keys .Where(key => NewMessage.MatchesMessageFilter(key)) .ToList();
829 Перебор — foreach (GauntletRpcDelegateRegistryFilter MessageFilter in MatchedFilters)
831   Вызывает MessageDelegates[MessageFilter].Invoke(NewMessage)
832   Если MessageFilter.bDeregisterAfterFirstTrigger
834     Вызывает MessageDelegates.TryRemove(MessageFilter, out var Unused)
```

<a id="sym-5863"></a>

## StartListenThread

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 839 · method

```
StartListenThread()
```

AST · строки 839–857

```
841 Если HttpListenThread == null
843   Записывает в HttpListenThread значение new Thread(ListenLoopThread)
844   Вызывает HttpListenThread.Start()
847 Иначе
848   Вызывает Gauntlet.Log.Warning(KnownLogEvents.Gauntlet, "RPC Executor tried to start a new listening thread but there's already an active one in the \"{RPCListeningThreadState}\" state", HttpListenThread.ThreadState)
849   Если HttpListenThread.ThreadState != ThreadState.Running && !RequestListener.IsListening
851     Вызывает Gauntlet.Log.Info("Trying to force start RPC listen thread")
852     Записывает в bHasReceivedTerminationCall значение false
853     Записывает в HttpListenThread значение new Thread(ListenLoopThread)
854     Вызывает HttpListenThread.Start()
```

<a id="sym-5864"></a>

## ShutdownListenThread

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 859 · method

```
ShutdownListenThread()
```

AST · строки 859–867

```
861 Вызывает Gauntlet.Log.Verbose("RPC Executor shutting down Listen Thread")
862 Если HttpListenThread != null
864   Записывает в bHasReceivedTerminationCall значение true
865   Вызывает RequestListener.Abort()
```

<a id="sym-5865"></a>

## GauntletHttpRouteDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 872 · method

```
GauntletHttpRouteDelegate(string MessageBody, ResponseData CallResponse)
```

Явное объявление · строки 872–872

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-5866"></a>

## RegisterHttpRoute

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 874 · method

```
RegisterHttpRoute(RouteMapping Path, GauntletHttpRouteDelegate RouteDelegate, bool bOverrideIfExists = false)
```

AST · строки 874–896

```
876 Если HttpRoutes.ContainsKey(Path)
878   Если bOverrideIfExists
880     Вызывает Log.Info(string.Format("Overwriting endpoint {0} | {1} with new delegate.", Path.Path, Path.Verb))
881     Записывает в HttpRoutes[Path] значение RouteDelegate
884   Иначе
885     Вызывает Log.Error(string.Format("Unable to register endpoint {0} | {1}  as that route is already in use and bOverrideIfExists is set to false.", Path.Path, Path.Verb))
889 Иначе
890   Вызывает Log.Info(string.Format("Registering endpoint {0} | {1} with new delegate.", Path.Path, Path.Verb))
891   Если !HttpRoutes.TryAdd(Path, RouteDelegate)
893     Вызывает Log.Error($"Unexpectedly encountered existing RouteMapping for {Path}")
```

<a id="sym-5867"></a>

## DeregisterHttpRoute

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 898 · method

```
DeregisterHttpRoute(RouteMapping Path)
```

AST · строки 898–908

```
900 Если HttpRoutes.ContainsKey(Path) && HttpRoutes.TryRemove(Path, out var Unused)
902   Вызывает Log.Info(string.Format("Deregistered endpoint {0}", Path))
905 Иначе
906   Вызывает Log.Info(string.Format("Failed to deregister nonexistant endpoint {0}", Path))
```

<a id="sym-5868"></a>

## CallRpc

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 910 · method

```
CallRpc(RpcTarget InTarget, string RpcName, int Timeout = 5000, Dictionary<string, object> InArgs = null, string InContentType = "application/json")
```

AST · строки 910–1029

```
912 Объявляет — string RpcUrl = InTarget.CreateRpcUrl(RpcName);
913 Объявляет — RpcDefinition RpcEntry = InTarget.GetRpc(RpcName);
915 Вызывает Log.VeryVerbose($"Calling RPC {RpcName} on target {InTarget.TargetName} at {RpcUrl}")
916 Если string.IsNullOrEmpty(RpcUrl) || RpcEntry == null
918   Вызывает Log.Verbose($"Failed Calling RPC {RpcName}")
919   Возвращает null
921 Если InArgs == null
923   Записывает в InArgs значение new Dictionary<string, object>()
926 Объявляет — HttpMethod MethodToUse = new HttpMethod(RpcEntry.Verb);
927 Объявляет — HttpRequestMessage RpcRequest = new HttpRequestMessage(MethodToUse, RpcUrl);
928 Вызывает RpcRequest.Headers.Add("rpcname", RpcName)
929 Вызывает RpcRequest.Headers.Connection.Add("keep-alive")
930 Вызывает RpcRequest.Headers.Add("Keep-Alive", $"{Timeout}")
931 Если RpcEntry.Args != null && RpcEntry.Args.Count > 0
933   Перебор — foreach (RpcArgumentDesc ArgDesc in RpcEntry.Args)
935     Объявляет — object ArgValue;
937     Если !InArgs.TryGetValue(ArgDesc.Name, out ArgValue)
939       Если !ArgDesc.Optional
941         Вызывает Log.Warning(string.Format("RPC {0} lists mandatory argument {1} of type {2} which was not provided. Please either repair argument list or update RPC Definition.", RpcName, ArgDesc.Name, ArgDesc.Type))
944       Переходит к следующей итерации — continue;
947     Если ArgValue == null
949       Вызывает Log.Warning(string.Format("RPC {0} argument {1} of expected type {2} is null. If null is a possible value please make value optional in RPC instead.", RpcName, ArgDesc.Name, ArgDesc.Type))
951       Переходит к следующей итерации — continue;
953     Объявляет — bool CastSucceeded = false;
954     Выбор ветви — switch (ArgDesc.Type.ToLower())
955       Операция — { case "bool": { CastSucceeded = ArgValue is bool; break; } case "int": { CastSucceeded = ArgValue is int; break; } case "float": { CastSucceeded = ArgValue is float; break; } case "double": { CastSucceeded = ArgValue is double; break; } case "string": { CastSucceeded = ArgValue is string; break; } case "object": { CastSucceeded = ArgValue is not null; break; } default: { // If listed object type is something not handled in this switch, either add a new handler or we basically just // accept that it is a var type that is not going to be automatically linted. break; } }
993     Если !CastSucceeded
995       Вызывает Log.Warning(string.Format("RPC {0} unable to cast arg {1} value \"{2}\" to defined type {3}. Please either repair argument list or update RPC Definition.", RpcName, ArgDesc.Name, ArgValue, ArgDesc.Type))
1000 Если InArgs.Count > 0
1002   Объявляет — ASCIIEncoding Encoding = new ASCIIEncoding();
1003   Объявляет — string JsonBody = JsonConvert.SerializeObject(InArgs);
1004   Объявляет — byte[] RequestBytes = Encoding.GetBytes(JsonBody);
1005   Записывает в RpcRequest.Content значение new StringContent(JsonBody)
1008 Защищённый блок — try
1010   Объявляет — HttpResponseMessage RpcResponse = ExecutorClient.Send(RpcRequest);
1011   Возвращает RpcResponse
1013   Обработчик исключения — catch (Exception Error)
1015     Объявляет — string Message = $"CallRpc for: {RpcName} failed with following exception: {Error}";
1017     Вызывает Log.SuspendECErrorParsing()
1018     Если InTarget.IsInvalidated()
1020       Вызывает Log.Verbose(Message)
1023     Иначе
1024       Вызывает Log.Info(Message)
1026     Вызывает Log.ResumeECErrorParsing()
1027     Возвращает null
```

<a id="sym-5869"></a>

## CallRPCWithUrlParams

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutor.cs, строка 1031 · method

```
CallRPCWithUrlParams(RpcTarget InTarget, string RpcName, Dictionary<string, object> InArgs, int Timeout = 5000, string InContentType = "application/json")
```

AST · строки 1031–1095

```
1033 Вызывает Log.VeryVerbose($"Calling RPC {RpcName}")
1034 Объявляет — string RpcUrl = InTarget.CreateRpcUrl(RpcName);
1035 Объявляет — RpcDefinition RpcEntry = InTarget.GetRpc(RpcName);
1036 Если string.IsNullOrEmpty(RpcUrl) || RpcEntry == null
1038   Вызывает Log.Verbose($"Failed Calling RPC {RpcName}")
1039   Возвращает null
1044 Объявляет — string UrlArgs = string.Empty;
1045 Объявляет — string SanitizingRegex = "[^a-zA-Z0-9._-]";
1046 Перебор — foreach (KeyValuePair<string, object> Argument in InArgs)
1048   Объявляет — string Key = Regex.Replace(Argument.Key, SanitizingRegex, string.Empty);
1049   Если Key != Argument.Key
1051     Вызывает Log.Verbose($"Argument Key {Argument.Key} sanitized to remove invalid characters. New Value: {Key}")
1054   Объявляет — string ArgumentValue = $"{Argument.Value}";
1055   Объявляет — string Value = Regex.Replace(ArgumentValue, SanitizingRegex, string.Empty);
1056   Если Value != ArgumentValue
1058     Вызывает Log.Verbose($"Argument Value {ArgumentValue} sanitized to remove invalid characters. New Value: {Value}")
1061   Обновляет UrlArgs операцией += с $"{Key}={Value}"
1062   Если !Argument.Equals(InArgs.Last())
1064     Обновляет UrlArgs операцией += с "&"
1067 Записывает в RpcUrl значение String.Format($"{RpcUrl}?{UrlArgs}")
1068 Объявляет — HttpMethod MethodToUse = new HttpMethod(RpcEntry.Verb);
1069 Объявляет — HttpRequestMessage RpcRequest = new HttpRequestMessage(MethodToUse, RpcUrl);
1070 Вызывает RpcRequest.Headers.Connection.Add("keep-alive")
1071 Вызывает RpcRequest.Headers.Add("Keep-Alive", "600")
1074 Защищённый блок — try
1076   Объявляет — HttpResponseMessage RpcResponse = ExecutorClient.Send(RpcRequest);
1077   Возвращает RpcResponse
1079   Обработчик исключения — catch (Exception Error)
1081     Объявляет — string Message = $"CallRpc for: {RpcName} failed with following exception: {Error}";
1083     Вызывает Log.SuspendECErrorParsing()
1084     Если InTarget.IsInvalidated()
1086       Вызывает Log.Verbose(Message)
1089     Иначе
1090       Вызывает Log.Info(Message)
1092     Вызывает Log.ResumeECErrorParsing()
1093     Возвращает null
```

<a id="sym-5870"></a>

## CallRpcAsync

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutorAsync.cs, строка 38 · method

```
CallRpcAsync( RpcTarget InTarget, string InRpcName, IReadOnlyDictionary<string, object> InArgs, CancellationToken InCancellationToken = default)
```

AST · строки 38–78

```
44 Вызывает ArgumentNullException.ThrowIfNull(InTarget)
45 Вызывает ArgumentException.ThrowIfNullOrEmpty(InRpcName)
46 Вызывает ArgumentNullException.ThrowIfNull(InArgs)
48 Если !TryGetRpcDefinition(InTarget, InRpcName, out var RpcEntry)
50   Выбрасывает исключение — throw new ArgumentException(@"Failed to find RPC definition.", nameof(InRpcName));
53 Если !TryGetRpcUrl(InTarget, InRpcName, out var RpcUrl)
56   Выбрасывает исключение — throw new ArgumentException(@"Failed to create RPC url.", nameof(InRpcName));
59 Вызывает ValidateRpcArguments(RpcEntry, InArgs)
61 Объявляет — var MethodToUse = new HttpMethod(RpcEntry.Verb);
63 Объявляет — var RpcRequest = new HttpRequestMessage(MethodToUse, RpcUrl);
64 Вызывает RpcRequest.Headers.Connection.Add("keep-alive")
65 Вызывает RpcRequest.Headers.Add("Keep-Alive", "600")
66 Вызывает RpcRequest.Headers.Add("rpcname", InRpcName)
68 Если InArgs.Count > 0
70   Объявляет — var JsonBody = JsonConvert.SerializeObject(InArgs);
72   Записывает в RpcRequest.Content значение new StringContent(JsonBody)
75 Вызывает Log.VeryVerbose($"calling RPC {InRpcName} on target {InTarget.TargetName} at {RpcUrl}")
77 Возвращает ExecutorClient.SendAsync(RpcRequest, InCancellationToken)
```

<a id="sym-5871"></a>

## ValidateRpcArguments

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutorAsync.cs, строка 80 · method

```
ValidateRpcArguments(RpcDefinition InRpcDefinition, IReadOnlyDictionary<string, object> InArgs)
```

AST · строки 80–122

```
84 Если InRpcDefinition.Args is null
86   Завершает вызов без значения
89 Перебор — foreach (var RpcArgument in InRpcDefinition.Args)
91   Если !InArgs.TryGetValue(RpcArgument.Name, out var Value)
93     Если !RpcArgument.Optional
95       Выбрасывает исключение — throw new ArgumentException($@"Required RPC argument '{RpcArgument.Name}' is missing.");
98     Переходит к следующей итерации — continue;
103   Если Value is null
105     Выбрасывает исключение — throw new ArgumentException($@"RPC argument '{RpcArgument.Name}' is null. It should be marked as optional if not required.");
108   Если RpcArgumentTypes.TryGetValue(RpcArgument.Type, out var Type)
110     Объявляет — var ValueType = Value.GetType();
112     Если Value.GetType() != Type
114       Выбрасывает исключение — throw new ArgumentException($"Invalid type for RPC argument '{RpcArgument.Name}'. Expected {Type.Name}. Was {ValueType.Name}");
118   Иначе
```

<a id="sym-5872"></a>

## TryGetRpcDefinition

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutorAsync.cs, строка 132 · method

```
TryGetRpcDefinition(RpcTarget InTarget, string InName, [NotNullWhen(true)] out RpcDefinition? OutDefinition)
```

AST · строки 132–137

```
134 Записывает в OutDefinition значение InTarget.GetRpc(InName)
136 Возвращает OutDefinition is not null
```

<a id="sym-5873"></a>

## TryGetRpcUrl

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcExecutorAsync.cs, строка 139 · method

```
TryGetRpcUrl(RpcTarget InTarget, string InName, [NotNullWhen(true)] out string? OutUrl)
```

AST · строки 139–144

```
141 Записывает в OutUrl значение InTarget.CreateRpcUrl(InName)
143 Возвращает !string.IsNullOrEmpty(OutUrl)
```

<a id="sym-5874"></a>

## ValidateTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 33 · method

```
ValidateTarget(RpcTarget InTarget)
```

AST · строки 33–48

```
35 Защищённый блок — try
37   Если InTarget == null
39     Выбрасывает исключение — throw new TestException("RPC Target Passed in is null.");
42   Возвращает true
44   Обработчик исключения — catch
46     Выбрасывает исключение — throw;
```

<a id="sym-5875"></a>

## ValidateResponse

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 55 · method

```
ValidateResponse(RpcTarget InTarget, HttpResponseMessage InResponse)
```

AST · строки 55–70

```
57 Защищённый блок — try
59   Если InResponse == null
61     Выбрасывает исключение — throw new TestException($"No HTTP Response from Target '{InTarget.TargetName}'. Process may not be responding or the RPC failed.");
64   Возвращает true
66   Обработчик исключения — catch
68     Выбрасывает исключение — throw;
```

<a id="sym-5876"></a>

## GetResponseAsString

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 104 · method

```
GetResponseAsString(HttpResponseMessage InResponse, bool bExceptionIfEmpty = false)
```

AST · строки 104–127

```
106 Защищённый блок — try
108   Объявляет — StreamReader responseReader = new StreamReader(InResponse.Content.ReadAsStream());
109   Объявляет — string ResponseString = responseReader.ReadToEnd();
111   Если bExceptionIfEmpty && string.IsNullOrEmpty(ResponseString)
113     Выбрасывает исключение — throw new TestException("Response String is empty!");
115   Возвращает ResponseString
117   Обработчик исключения — catch (TestException)
119     Выбрасывает исключение — throw;
121   Обработчик исключения — catch (Exception Ex)
123     Объявляет — string ErrorMsg = string.Format("Failed to Get Response as String. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace);
124     Вызывает Log.Error(ErrorMsg)
125     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5877"></a>

## GetResponseAsObject

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 136 · method

```
GetResponseAsObject(HttpResponseMessage InResponse)
```

AST · строки 136–161

```
138 Защищённый блок — try
140   Объявляет — string ResponseString = GetResponseAsString(InResponse);
141   Объявляет — T ResponseObject = JsonConvert.DeserializeObject<T>(ResponseString);
143   Если ResponseObject == null
145     Выбрасывает исключение — throw new TestException("Failed to deserialize HTTP Response!");
148   Возвращает ResponseObject
150   Обработчик исключения — catch (TestException)
152     Выбрасывает исключение — throw;
154   Обработчик исключения — catch (Exception Ex)
156     Объявляет — string ErrorMsg = string.Format("Failed to Get Response as Object. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace);
157     Вызывает Log.Error(ErrorMsg)
158     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5878"></a>

## GetSimpleResponse

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 163 · method

```
GetSimpleResponse(HttpResponseMessage InResponse, bool bExceptionIfEmpty = false)
```

AST · строки 163–205

```
165 Защищённый блок — try
167   Если !bExceptionIfEmpty && InResponse == null
169     Возвращает new SimpleResponse { Succeeded = false, Value = string.Empty }
171   Объявляет — StreamReader responseReader = new StreamReader(InResponse.Content.ReadAsStream());
172   Если !bExceptionIfEmpty && responseReader == null
174     Возвращает new SimpleResponse { Succeeded = false, Value = string.Empty }
176   Объявляет — string ResponseString = responseReader.ReadToEnd();
177   Вызывает responseReader.Close()
178   Объявляет — SimpleResponse ResponseObject = JsonConvert.DeserializeObject<SimpleResponse>(ResponseString);
180   Если ResponseObject == null
182     Если bExceptionIfEmpty
184       Выбрасывает исключение — throw new TestException("Failed to deserialize HTTP Response!");
187     Иначе
188       Возвращает new SimpleResponse { Succeeded = false, Value = string.Empty }
192   Возвращает ResponseObject
194   Обработчик исключения — catch (TestException)
196     Выбрасывает исключение — throw;
198   Обработчик исключения — catch (Exception Ex)
200     Объявляет — string ErrorMsg = string.Format("Failed to Get Response as Object. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace);
201     Вызывает Log.Error(ErrorMsg)
202     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5879"></a>

## OnBeforeTimeoutDelegate

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 207 · method

```
OnBeforeTimeoutDelegate()
```

Явное объявление · строки 207–207

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-5880"></a>

## DoWhile

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 209 · method

```
DoWhile(string FuncName, Func<bool> RpcCall, int DelayInMilliseconds = 5 * 1000, int TimeoutInMilliseconds = 60 * 1000, bool bSuppressExceptions = false, bool bSuppressTimeoutException = false, OnBeforeTimeoutDelegate OnBeforeTimeout = null)
```

AST · строки 209–254

```
212 Объявляет — Stopwatch StopTimer = Stopwatch.StartNew();
213 Объявляет — int CallCount = 0;
214 Цикл с условием — while (true)
216   Защищённый блок — try
218     Операция — ++CallCount
220     Если !RpcCall()
222       Возвращает true
225     Обработчик исключения — catch (Exception Err)
227       Если !bSuppressExceptions
229         Вызывает Log.Info($"{Err.GetType()} encountered during call {CallCount} of {FuncName}")
230         Выбрасывает исключение — throw;
233       Иначе
234         Вызывает Log.Verbose($"Suppressed Exception during call {CallCount} of {FuncName}: {Err}")
238   Если StopTimer.ElapsedMilliseconds > TimeoutInMilliseconds
240     Вызывает OnBeforeTimeout?.Invoke()
241     Объявляет — string TimeoutErrorMessage = $"Hang detected during {FuncName}: call never succeeded after {CallCount} attempts in {TimeoutInMilliseconds}ms";
243     Если !bSuppressTimeoutException
245       Выбрасывает исключение — throw new TestException(TimeoutErrorMessage);
247     Вызывает Log.Info(TimeoutErrorMessage)
248     Выходит из ближайшего цикла или switch — break;
251   Вызывает Thread.Sleep(DelayInMilliseconds)
253 Возвращает false
```

<a id="sym-5881"></a>

## DoUntil

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 256 · method

```
DoUntil(string FuncName, Func<bool> RpcCall, int DelayInMilliseconds = 5 * 1000, int TimeoutInMilliseconds = 60 * 1000, bool bSuppressExceptions = false)
```

AST · строки 256–260

```
259 Возвращает DoWhile(FuncName, () => { return !RpcCall(); }, DelayInMilliseconds, TimeoutInMilliseconds, bSuppressExceptions)
```

<a id="sym-5882"></a>

## ExecuteRpcCheckSuccess

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 262 · method

```
ExecuteRpcCheckSuccess(RpcTarget InTarget, string RpcName, Dictionary<string, object> Args = null)
```

AST · строки 262–283

```
264 Вызывает RpcLibrary.ValidateTarget(InTarget)
265 Вызывает InTarget.LogInfo($"Calling {RpcName}")
267 Объявляет — HttpResponseMessage Response = RpcExecutor.CallRpc(InTarget, RpcName, InArgs: Args);
268 Вызывает RpcLibrary.ValidateResponse(InTarget, Response)
270 Объявляет — FortBaseRpcHttpResponse ResponseObject = RpcLibrary.GetResponseAsObject<FortBaseRpcHttpResponse>(Response);
271 Если ResponseObject.WasSuccessful
273   Возвращает true
275 Иначе
275   Если !string.IsNullOrEmpty(ResponseObject.Message)
277     Выбрасывает исключение — throw new TestException($"{ResponseObject.Message}");
280   Иначе
281     Выбрасывает исключение — throw new TestException($"Unknown failure in {RpcName}");
```

<a id="sym-5883"></a>

## RunCheatCommand

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 285 · method

```
RunCheatCommand(RpcTarget InTarget, string CheatString)
```

AST · строки 285–295

```
287 Если InTarget == null
289   Возвращает false
291 Объявляет — Dictionary<string, object> RequestArgs = new Dictionary<string, object>();
292 Вызывает RequestArgs.Add("command", CheatString)
293 Объявляет — HttpResponseMessage Response = RpcExecutor.CallRpc(InTarget, "CheatCommand", 5000, RequestArgs);
294 Возвращает Response != null && Response.IsSuccessStatusCode
```

<a id="sym-5884"></a>

## GetRequestHistory

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 298 · method

```
GetRequestHistory(RpcTarget InTarget)
```

AST · строки 298–316

```
300 Если InTarget == null
302   Возвращает null
305 Объявляет — List<RpcLedgerEntry> RequestHistory = null;
306 Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, "GetRequestHistory", 5000))
308   Объявляет — StreamReader responseReader = new StreamReader(RpcResponse.Content.ReadAsStream());
309   Объявляет — string ResponseString = responseReader.ReadToEnd();
310   Объявляет — JsonSerializerSettings SerializerSettings = new JsonSerializerSettings();
311   Записывает в SerializerSettings.Formatting значение Formatting.Indented
312   Записывает в RequestHistory значение JsonConvert.DeserializeObject<List<RpcLedgerEntry>>(ResponseString, SerializerSettings)
315 Возвращает RequestHistory
```

<a id="sym-5885"></a>

## LogMessageInTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 318 · method

```
LogMessageInTarget(RpcTarget InTarget, string Message)
```

AST · строки 318–330

```
320 Если InTarget == null
322   Возвращает false
324 Объявляет — Dictionary<string, object> RequestArgs = new Dictionary<string, object> { { "Message", Message } };
328 Вызывает RpcExecutor.CallRpc(InTarget, "Log", 5000, RequestArgs)
329 Возвращает true
```

<a id="sym-5886"></a>

## RunAndWaitForCheatCommand

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 332 · method

```
RunAndWaitForCheatCommand(RpcTarget InTarget, string CheatString)
```

AST · строки 332–352

```
334 Если InTarget == null
336   Возвращает false
339 Объявляет — Dictionary<string, object> RequestArgs = new Dictionary<string, object>();
340 Вызывает RequestArgs.Add("command", CheatString)
342 Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, "CheatCommand", 5000, RequestArgs))
344   Если RpcResponse == null
346     Вызывает Log.Info($"No response from CheatCommand with argument: {CheatString}")
347     Возвращает false
351 Возвращает true
```

<a id="sym-5887"></a>

## ExitClient

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 354 · method

```
ExitClient(RpcTarget InTarget)
```

AST · строки 354–362

```
356 Если InTarget == null
358   Возвращает false
360 Вызывает RpcExecutor.CallRpc(InTarget, "BotExitClient")
361 Возвращает true
```

<a id="sym-5888"></a>

## QuitEditor

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 368 · method

```
QuitEditor(RpcTarget InTarget)
```

AST · строки 368–416

```
370 Если !InTarget.TargetType.IsEditor()
372   Выбрасывает исключение — throw new TestException("QuitEditor failed! The target is not an editor. 'QuitEditor' can only be executed in an editor context.");
375 Защищённый блок — try
377   Вызывает ValidateTarget(InTarget)
379   Вызывает InTarget.LogInfo("Calling Quit Editor RPC.")
381   Объявляет — HttpResponseMessage Response = RpcExecutor.CallRpc(InTarget, "QuitEditor");
383   Вызывает ValidateResponse(InTarget, Response)
385   Объявляет — FortBaseRpcHttpResponse ResponseObject = GetResponseAsObject<FortBaseRpcHttpResponse>(Response);
387   Если !ResponseObject.WasSuccessful
389     Если !string.IsNullOrEmpty(ResponseObject.Message)
391       Выбрасывает исключение — throw new TestException("QuitEditor failed! Error Reported from Editor: {0}", ResponseObject.Message);
394     Выбрасывает исключение — throw new TestException("QuitEditor Failed, but no error message was reported.");
397   Если !string.IsNullOrEmpty(ResponseObject.Message)
399     Вызывает Log.Info("Response from Editor: {0}", ResponseObject.Message)
403   Вызывает Thread.Sleep(10000)
405   Возвращает true
408   Обработчик исключения — catch (TestException)
410     Выбрасывает исключение — throw;
412   Обработчик исключения — catch (Exception Ex)
414     Выбрасывает исключение — throw new TestException(InTarget.LogError("QuitEditor RPC failed due to an exception. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace));
```

<a id="sym-5889"></a>

## CheckFEngineLoopInitComplete

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 418 · method

```
CheckFEngineLoopInitComplete(RpcTarget InTarget)
```

AST · строки 418–451

```
420 Защищённый блок — try
422   Вызывает ValidateTarget(InTarget)
424   Объявляет — HttpResponseMessage Response = RpcExecutor.CallRpc(InTarget, "CheckFEngineLoopInitComplete");
427   Если Response == null
429     Вызывает InTarget.LogWarning("RPC Target {0} did not respond or refused HTTP connection.", InTarget.TargetName)
430     Возвращает false
433   Объявляет — SimpleResponse SimpleResponse = GetSimpleResponse(Response);
434   Если !SimpleResponse.Succeeded
436     Вызывает InTarget.LogInfo("CheckFEngineLoopInitComplete failed! Error: {0}", SimpleResponse.Value)
437     Возвращает false
440   Возвращает true
443   Обработчик исключения — catch (TestException)
445     Выбрасывает исключение — throw;
447   Обработчик исключения — catch (Exception Ex)
449     Выбрасывает исключение — throw new TestException(InTarget.LogError("CheckFEngineLoopInitComplete RPC failed due to an unhandled exception. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace));
```

<a id="sym-5890"></a>

## GetScriptedBehaviorStatus

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 466 · method

```
GetScriptedBehaviorStatus(RpcTarget InTarget)
```

AST · строки 466–487

```
468 Объявляет — const string RPCName = "ScriptedBehaviorStatus";
469 Объявляет — using HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, RPCName, 5000);
471 Если RpcResponse == null || !RpcResponse.IsSuccessStatusCode
473   Вызывает Log.Error(KnownLogEvents.Gauntlet_TestEvent, "RPC call {RPCName} failed", RPCName)
474   Возвращает new ScriptedBehaviorStatusResponse { IsRunning = false, BehaviorName = string.Empty }
477 Объявляет — string ResponseContent = RpcResponse.Content.ReadAsStringAsync().Result;
478 Защищённый блок — try
480   Возвращает System.Text.Json.JsonSerializer.Deserialize<ScriptedBehaviorStatusResponse>(ResponseContent, DefaultSerializationOptions)
482   Обработчик исключения — catch(System.Text.Json.JsonException)
484     Вызывает Log.Error(KnownLogEvents.Gauntlet_TestEvent, "RPC call {RPCName} failed, malformed JSON input", RPCName)
486 Возвращает new ScriptedBehaviorStatusResponse()
```

<a id="sym-5891"></a>

## IsPlayerCosmeticSet

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 494 · method

```
IsPlayerCosmeticSet(RpcTarget InTarget)
```

AST · строки 494–506

```
496 Объявляет — const string RPCName = "IsPlayerCosmeticSet";
497 Объявляет — using HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, RPCName, 5000);
498 Объявляет — SimpleResponse Response = GetSimpleResponse(RpcResponse);
499 Если Response is null || !Response.Succeeded
501   Вызывает Log.Error(KnownLogEvents.Gauntlet_TestEvent, "RPC call {RPCName} failed", RPCName)
502   Возвращает false
505 Возвращает bool.TryParse(Response.Value, out bool bIsCosmeticSet) && bIsCosmeticSet
```

<a id="sym-5892"></a>

## WaitForIncomingTargetMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 517 · method

```
WaitForIncomingTargetMessage(RpcTarget InTarget, string MessageCategory, string MessageContents, int TimeoutInSeconds = 300, int TimeBetweenRetriesInSeconds = 60)
```

AST · строки 517–522

```
520 Вызывает WaitForIncomingTargetMessage(new List<RpcTarget>(new RpcTarget[] { InTarget }), MessageCategory, MessageContents, TimeoutInSeconds, TimeBetweenRetriesInSeconds)
```

<a id="sym-5893"></a>

## WaitForIncomingTargetMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 533 · method

```
WaitForIncomingTargetMessage(List<RpcTarget> InTargets, string MessageCategory, string MessageContents, int TimeoutInSeconds = 300, int TimeBetweenRetriesInSeconds = 60)
```

AST · строки 533–578

```
536 Объявляет — int DeferedRolesAmount = InTargets.Count(Target => Target.IsDeferStart);
537 Объявляет — int TotalTargets = InTargets.Count - DeferedRolesAmount;
538 Объявляет — int TotalMatches = 0;
540 Объявляет — DateTime TimeoutEnd = DateTime.UtcNow.AddSeconds(TimeoutInSeconds);
542 Вызывает Log.Info("Beginning wait for {0} RPC Target(s) to send a message. Category: {1}, Contents: {2}", TotalTargets, MessageCategory, MessageContents)
543 Вызывает Log.Info("Timeout will occur after {0} seconds ({1}).", TimeoutInSeconds, TimeoutEnd.ToShortTimeString())
545 Цикл с условием — while (TotalMatches < TotalTargets && DateTime.UtcNow < TimeoutEnd)
547   Обновляет TotalMatches операцией += с RpcExecutor.Instance.CheckIncomingMessages(InTargets, MessageCategory, MessageContents, true)
549   Вызывает Log.Info("{0} out of {1} targets have sent the requested message.", TotalMatches, TotalTargets)
551   Если TotalMatches < TotalTargets
553     Вызывает Log.Info("Not all targets have reported ready. Will check again in {0} seconds", TimeBetweenRetriesInSeconds)
554     Вызывает Thread.Sleep(TimeBetweenRetriesInSeconds * 1000)
558 Если DateTime.UtcNow >= TimeoutEnd
560   Объявляет — string NamesMissing = string.Join(", ", InTargets.Where(Target => !Target.HasSentMessage).Select(Target => Target.TargetName));
561   Объявляет — string ErrorMsg = $"Hang detected waiting for targets to send requested '{MessageCategory}' message. {TotalMatches} targets reported ready within {TimeoutInSeconds}sec.";
562   Если NamesMissing.Length > 0
564     Обновляет ErrorMsg операцией += с $" The following targets never responded: {NamesMissing}"
566   Вызывает Log.Error(ErrorMsg)
568   Объявляет — List<string> UnmatchedMessages = RpcExecutor.Instance.GetAllMessageStrings();
569   Если UnmatchedMessages.Count > 0
571     Вызывает Log.Warning($"At the time of failure, the following unhandled RPC messages were queued:\n{String.Join('\n', UnmatchedMessages)}")
574   Выбрасывает исключение — throw new TestException(ErrorMsg);
577 Вызывает Log.Info($"Message '{MessageCategory}' received from all RPC Targets!")
```

<a id="sym-5894"></a>

## PollAllTargetsForReady

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 588 · method

```
PollAllTargetsForReady(List<RpcTarget> InTargets, int TimeoutInSeconds = 300, int TimeBetweenRetriesInSeconds = 60)
```

AST · строки 588–637

```
590 Защищённый блок — try
592   Объявляет — int TotalTargets = InTargets.Count;
593   Объявляет — int TargetsReportingReady = 0;
595   Объявляет — DateTime TimeoutEnd = DateTime.UtcNow.AddSeconds(TimeoutInSeconds);
597   Цикл с условием — while (TargetsReportingReady < TotalTargets && DateTime.UtcNow < TimeoutEnd)
599     Записывает в TargetsReportingReady значение 0
600     Вызывает Log.Info("Polling all RPC targets to check if ready.")
602     Перебор — foreach (RpcTarget Target in InTargets)
604       Если CheckFEngineLoopInitComplete(Target)
606         Операция — TargetsReportingReady++
610     Если TargetsReportingReady < TotalTargets
612       Вызывает Log.Warning("Not all processes have reported ready. Will check again in {0} seconds", TimeBetweenRetriesInSeconds)
613       Вызывает Thread.Sleep(TimeBetweenRetriesInSeconds * 1000)
617   Если DateTime.UtcNow >= TimeoutEnd
619     Объявляет — string ErrorMsg = string.Format("Polling timed out waiting for targets to be ready. {0} targets reported ready before timeout.", TargetsReportingReady);
620     Вызывает Log.Error(ErrorMsg)
621     Выбрасывает исключение — throw new TestException(ErrorMsg);
624   Вызывает Log.Info("All RPC Targets Reported Ready!")
626   Обработчик исключения — catch (TestException)
628     Выбрасывает исключение — throw;
630   Обработчик исключения — catch (Exception Ex)
632     Объявляет — string ErrorMsg = string.Format("PollAllTargetsForReady failed due to an unhandled exception. Message: {0}, Stacktrace: {1}", Ex.Message, Ex.StackTrace);
633     Вызывает Log.Error(ErrorMsg)
634     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5895"></a>

## WaitForAllTargetsToReportReady

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 639 · method

```
WaitForAllTargetsToReportReady(List<RpcTarget> InTargets, int TimeoutInSeconds = 1200, int TimeBetweenRetriesInSeconds = 60)
```

AST · строки 639–646

```
641 Объявляет — string ReadyMessageCategory = "TargetStatus";
642 Объявляет — string ReadyMessageContents = "FEngineLoopInitComplete";
644 Вызывает Log.Info("Starting wait for all targets to report ready.")
645 Вызывает WaitForIncomingTargetMessage(InTargets, ReadyMessageCategory, ReadyMessageContents, TimeoutInSeconds, TimeBetweenRetriesInSeconds)
```

<a id="sym-5896"></a>

## WaitForAllTargetsToGetEndpoints

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 655 · method

```
WaitForAllTargetsToGetEndpoints(List<RpcTarget> InTargets, int TimeoutInSeconds = 300, int TimeBetweenRetriesInSeconds = 60)
```

AST · строки 655–710

```
657 Объявляет — int DeferedRolesAmount = InTargets.Count(Target => Target.IsDeferStart);
658 Объявляет — int TotalTargets = InTargets.Count - DeferedRolesAmount;
659 Объявляет — int TargetsThatHaveRpcs = 0;
660 Объявляет — DateTime TimeoutEnd = DateTime.UtcNow.AddSeconds(TimeoutInSeconds);
663 Цикл с условием — while (DateTime.UtcNow < TimeoutEnd)
665   Записывает в TargetsThatHaveRpcs значение 0
667   Перебор — foreach (RpcTarget Target in InTargets)
669     Если Target.IsDeferStart
671       Вызывает Target.LogInfo("Target {0} is marked as a defer start. Move on to the next target.", Target.TargetName)
672       Переходит к следующей итерации — continue;
675     Вызывает Target.LogInfo("Attempting to get RPC's from Remote Process")
678     Если Target.AvailableRPCs.Count > 0
680       Вызывает Target.LogInfo("{0} already has RPC's. Going to next target.", Target.TargetName)
681       Операция — TargetsThatHaveRpcs++
682       Переходит к следующей итерации — continue;
686     Если Target.UpdateAvailableRpcs()
688       Вызывает Target.LogInfo("{0} Retrieved RPCs! Count: {1}", Target.TargetName, Target.AvailableRPCs.Count)
689       Операция — TargetsThatHaveRpcs++
690       Переходит к следующей итерации — continue;
693     Вызывает Target.LogWarning("Failed To Get RPC List from Remote Process.")
696   Если TargetsThatHaveRpcs == TotalTargets
698     Вызывает Log.Info("All Processes Have retrieved RPC's.")
699     Завершает вызов без значения
702   Вызывает Log.Warning("Could not update RPC Registry for all expected processes. Will try again in {0} seconds.", TimeBetweenRetriesInSeconds)
704   Вызывает Thread.Sleep(TimeBetweenRetriesInSeconds * 1000)
707 Объявляет — string ErrorMsg = string.Format("Failed to retrieve endpoints from one or more processes. {0} targets retrieved RPCs before the operation timed out.", TargetsThatHaveRpcs);
708 Вызывает Log.Error(ErrorMsg)
709 Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5897"></a>

## AddOptional

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 718 · method

```
AddOptional(this Dictionary<string, object> InArgs, string InKey, [NotNullWhen(true)] T? InValue)
```

AST · строки 718–728

```
720 Если InValue is not null
722   Вызывает InArgs.Add(InKey, InValue)
724   Возвращает true
727 Возвращает false
```

<a id="sym-5898"></a>

## IsRpcAvailable

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 733 · method

```
IsRpcAvailable(this RpcTarget RpcTarget, string RPCName)
```

AST · строки 733–736

```
735 Возвращает RpcTarget.AvailableRPCs.Any(R => Equals(RPCName, R.Name))
```

<a id="sym-5899"></a>

## ChangeCVarValue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 738 · method

```
ChangeCVarValue(this RpcTarget RpcTarget, string CVar, string NewCVarValue)
```

AST · строки 738–756

```
740 Объявляет — var RequestArgs = new Dictionary<string, object>() { { "cvarname", CVar}, { "newcvarvalue", NewCVarValue}, };
745 Объявляет — const string RPCName = "ChangeCVar";
746 Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(RpcTarget, RPCName, InArgs: RequestArgs))
748   Объявляет — RpcLibrary.SimpleResponse Response = RpcLibrary.GetSimpleResponse(RpcResponse);
749   Если !Response.Succeeded
751     Выбрасывает исключение — throw new TestException($"RPC '{RPCName}' failed: {Response.Value}");
754   Возвращает true
```

<a id="sym-5900"></a>

## EnableExposureCapture

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 758 · method

```
EnableExposureCapture(this RpcTarget RpcTarget)
```

AST · строки 758–771

```
760 Объявляет — const string RPCName = "EnableExposureCapture";
761 Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(RpcTarget, RPCName))
763   Объявляет — RpcLibrary.SimpleResponse Response = RpcLibrary.GetSimpleResponse(RpcResponse);
764   Если !Response.Succeeded
766     Выбрасывает исключение — throw new TestException($"RPC '{RPCName}' failed: {Response.Value}");
769   Возвращает true
```

<a id="sym-5901"></a>

## AutomationControllerClearReports

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 773 · method

```
AutomationControllerClearReports(this RpcTarget InTarget)
```

AST · строки 773–786

```
775 Объявляет — const string RPCName = "AutomationControllerClearReports";
776 Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, RPCName))
778   Объявляет — RpcLibrary.SimpleResponse Response = RpcLibrary.GetSimpleResponse(RpcResponse);
779   Если !Response.Succeeded
781     Выбрасывает исключение — throw new TestException($"RPC '{RPCName}' failed: {Response.Value}");
784   Возвращает true
```

<a id="sym-5902"></a>

## AutomationControllerSummarizeReports

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 788 · method

```
AutomationControllerSummarizeReports(this RpcTarget InTarget, out Dictionary<string, string> OutResponse)
```

AST · строки 788–811

```
790 Объявляет — const string RPCName = "AutomationControllerSummarizeReports";
791 Защищённый блок — try
793   Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.CallRpc(InTarget, RPCName))
795     Если RpcResponse != null
797       Записывает в OutResponse значение RpcLibrary.GetResponseAsObject<Dictionary<string, string>>(RpcResponse)
798       Возвращает true
801     Записывает в OutResponse значение null
802     Возвращает false
805   Обработчик исключения — catch (TestException Exception)
807     Вызывает Log.Error($"Automation test caused {Exception}")
808     Записывает в OutResponse значение null
809     Возвращает false
```

<a id="sym-5903"></a>

## RunRpc

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 842 · method

```
RunRpc(RpcTarget InTarget, string InRpcName, Dictionary<string, object> InRequestArgs, int InTimeout = 5000, bool InSilenceErrors = false)
```

AST · строки 842–871

```
844 Вызывает ValidateRpcTarget(InTarget)
846 Объявляет — string MessageContent = string.Empty;
848 Объявляет — HttpResponseMessage MessageResponse = RpcExecutor.CallRpc(InTarget, InRpcName, InTimeout, InRequestArgs);
849 Если MessageResponse == null
851   Если !InSilenceErrors
853     Выбрасывает исключение — throw new AutomationException($"An error occurred calling {InRpcName}. Check the logs.");
857 Иначе
858   Объявляет — var RunValidatorStatus = MessageResponse.StatusCode;
859   Записывает в MessageContent значение MessageResponse.Content.ReadAsStringAsync().Result
860   Вызывает Log.Info($"=============>RPC test attempt is: {RunValidatorStatus} | {MessageContent}")
862 Объявляет — SimpleResponse SimpleResponse = GetSimpleResponse(MessageResponse);
863 Возвращает new BaseRpcResponse { Succeeded = SimpleResponse.Succeeded, Value = SimpleResponse.Value, Fatal = SimpleResponse.Fatal, HttpResponse = MessageResponse, RawContent = MessageContent }
```

<a id="sym-5904"></a>

## ValidateRpcTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 873 · method

```
ValidateRpcTarget(RpcTarget Target)
```

AST · строки 873–888

```
875 Если null == Target
877   Выбрасывает исключение — throw new AutomationException("The RpcTarget is null.");
880 Если "localhost" != Target.IpAddress.ToLower()
882   Объявляет — IPAddress IpAddress = null;
883   Если !IPAddress.TryParse(Target.IpAddress, out IpAddress)
885     Выбрасывает исключение — throw new AutomationException($"The rpcTarget has an invalid IPAddress: {Target.IpAddress}");
```

<a id="sym-5905"></a>

## RegistrationFinished

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 893 · method

```
RegistrationFinished(RpcTarget InTarget)
```

AST · строки 893–896

```
895 Возвращает RunRpc(InTarget, REGISTRATION_FINISHED, null, 0, true)
```

<a id="sym-5906"></a>

## GetResponseValueAsJson

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 898 · method

```
GetResponseValueAsJson(SimpleResponse InResponse)
```

AST · строки 898–919

```
900 Если InResponse == null
902   Выбрасывает исключение — throw new AutomationException("[GetResponseValueAsJson] SimpleResponse cannot be null.");
905 Если !InResponse.Succeeded
907   Вызывает Log.Warning("[GetResponseValueAsJson] SimpleResponse \"succeeded\" field is false.")
910 Если InResponse.Succeeded
912   Возвращает JsonObject.Parse(InResponse.Value)
914 Иначе
914   Если InResponse.Fatal
916     Выбрасывает исключение — throw new AutomationException("[GetResponseValueAsJson] SimpleResponse \"fatal\" field is true, its value field is: {0}.", InResponse.Value);
918 Возвращает new JsonObject()
```

<a id="sym-5907"></a>

## GetResponseBoolFieldValue

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcLibrary.cs, строка 921 · method

```
GetResponseBoolFieldValue(SimpleResponse InResponse, string InBoolFieldName)
```

AST · строки 921–930

```
923 Объявляет — JsonObject ResponseJson = GetResponseValueAsJson(InResponse);
924 Объявляет — bool ResponseBoolFieldValue = false;
925 Если !ResponseJson.TryGetBoolField(InBoolFieldName, out ResponseBoolFieldValue)
927   Выбрасывает исключение — throw new AutomationException("[GetResponseBoolFieldValue] Failed to get bool field {0} from response json.", InBoolFieldName);
929 Возвращает ResponseBoolFieldValue
```

<a id="sym-5908"></a>

## RpcTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 44 · method

```
RpcTarget(string InIpAddress, int InPort, string InName, UnrealTargetRole InType = UnrealTargetRole.Client)
```

Границы Ctags · строки 44–51

```
46 Записывает в IpAddress значение InIpAddress
47 Записывает в Port значение InPort
48 Записывает в AvailableRPCs значение new List<RpcDefinition>()
49 Записывает в TargetType значение InType
50 Записывает в TargetName значение InName
```

<a id="sym-5909"></a>

## GetRpc

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 53 · method

```
GetRpc(string RpcName)
```

AST · строки 53–63

```
55 Перебор — foreach (RpcDefinition CurrentEntry in AvailableRPCs)
57   Если CurrentEntry.Name == RpcName
59     Возвращает CurrentEntry
62 Возвращает null
```

<a id="sym-5910"></a>

## CreateRpcUrl

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 65 · method

```
CreateRpcUrl(string RpcName)
```

AST · строки 65–73

```
67 Объявляет — RpcDefinition TargetRPC = GetRpc(RpcName);
68 Если TargetRPC == null
70   Возвращает String.Empty
72 Возвращает string.Format("http://{0}:{1}{2}", IpAddress, Port, TargetRPC.Route)
```

<a id="sym-5911"></a>

## UpdateAvailableRpcs

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 75 · method

```
UpdateAvailableRpcs()
```

AST · строки 75–117

```
77 Объявляет — string StatusUrl = string.Format("http://{0}:{1}/listrpcs", IpAddress, Port);
78 Объявляет — HttpRequestMessage ListRpcRequest = new HttpRequestMessage(HttpMethod.Get, StatusUrl);
79 Защищённый блок — try
81   Область использования — using (HttpResponseMessage RpcResponse = RpcExecutor.ExecutorClient.Send(ListRpcRequest))
83     Объявляет — string ResponseString = "";
84     Область использования — using (StreamReader ResponseReader = new StreamReader(RpcResponse.Content.ReadAsStream()))
86       Записывает в ResponseString значение ResponseReader.ReadToEnd()
87       Вызывает ResponseReader.Close()
89     Если ResponseString.Contains("errorCode") || ResponseString.Contains("errorMessage")
91       Если ResponseString.Contains("route_handler_not_found")
93         Вызывает Log.Error($"Failed to call {StatusUrl} - The RPC was not identified by the target \"{TargetName}\".")
95       Иначе
95         Если ResponseString.Contains("mismatched_content_length_body_too_large")
97           Вызывает Log.Warning($"Failed to call {StatusUrl} (\"{TargetName}\") - Response body exceeded the declared Content-Length. The target's RPC list may have changed during serialization. This is typically transient and will resolve on the next update.")
100         Иначе
101           Вызывает Log.Error($"Failed to call {StatusUrl} (\"{TargetName}\") - Reason unknown. Please check the following Response String and update the error handler: {ResponseString}")
103       Возвращает false
105     Записывает в AvailableRPCs значение JsonConvert.DeserializeObject<List<RpcDefinition>>(ResponseString)
108   Вызывает Log.Verbose($"{TargetName} received new list of {AvailableRPCs.Count} available RPCs.")
110   Обработчик исключения — catch (Exception e)
112     Вызывает Log.Info(e.Message)
114     Возвращает false
116 Возвращает AvailableRPCs.Count > 0
```

<a id="sym-5912"></a>

## LogInfo

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 121 · method

```
LogInfo(string Format, params object[] Args)
```

AST · строки 121–124

```
123 Возвращает LogMessage(Microsoft.Extensions.Logging.LogLevel.Information, Format, Args)
```

<a id="sym-5913"></a>

## LogWarning

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 126 · method

```
LogWarning(string Format, params object[] Args)
```

AST · строки 126–129

```
128 Возвращает LogMessage(Microsoft.Extensions.Logging.LogLevel.Warning, Format, Args)
```

<a id="sym-5914"></a>

## LogError

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 131 · method

```
LogError(string Format, params object[] Args)
```

AST · строки 131–134

```
133 Возвращает LogMessage(Microsoft.Extensions.Logging.LogLevel.Error, Format, Args)
```

<a id="sym-5915"></a>

## LogVerbose

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 135 · method

```
LogVerbose(string Format, params object[] Args)
```

AST · строки 135–138

```
137 Возвращает LogMessage(Microsoft.Extensions.Logging.LogLevel.Debug, Format, Args)
```

<a id="sym-5916"></a>

## LogMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 140 · method

```
LogMessage(Microsoft.Extensions.Logging.LogLevel LogLevel, string Format, params object[] Args)
```

AST · строки 140–165

```
143 Если !string.IsNullOrEmpty(TargetName)
145   Записывает в Format значение string.Format("{0} - {1}", TargetName, Format)
148 Выбор ветви — switch (LogLevel)
149   Операция — { case Microsoft.Extensions.Logging.LogLevel.Warning: Log.Warning(Format, Args); break; case Microsoft.Extensions.Logging.LogLevel.Error: Log.Error(Format, Args); break; case Microsoft.Extensions.Logging.LogLevel.Debug: Log.Verbose(Format, Args); break; default: Log.Info(Format, Args); break; }
164 Возвращает string.Format(Format, Args)
```

<a id="sym-5917"></a>

## SetIsInvalidated

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 167 · method

```
SetIsInvalidated(bool InIsInvalidated = true)
```

AST · строки 167–170

```
169 Записывает в bIsInvalidated значение InIsInvalidated
```

<a id="sym-5918"></a>

## IsInvalidated

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 172 · method

```
IsInvalidated()
```

AST · строки 172–175

```
174 Возвращает bIsInvalidated
```

<a id="sym-5919"></a>

## RpcTargetRegistry

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 259 · method

```
RpcTargetRegistry()
```

Границы Ctags · строки 259–263

```
261 Вызывает RpcExecutor.Instance.RegisterHttpRoute(new RouteMapping("/updateip"), UpdateTargetIp, true)
262 Вызывает RpcExecutor.Instance.RegisterMessageDelegate(ReceivedRpcListUpdateMessage, "", "", RpcUpdateMessage)
```

<a id="sym-5920"></a>

## ~RpcTargetRegistry

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 265 · method

```
~RpcTargetRegistry()
```

Границы Ctags · строки 265–268

```
267 Вызывает ReleaseUnmanagedResources()
```

<a id="sym-5921"></a>

## AddNewTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 270 · method

```
AddNewTarget(string InName, string IpAddress = "localhost", int Port = 12321, UnrealTargetRole InType = UnrealTargetRole.Client)
```

AST · строки 270–273

```
272 Вызывает AddNewTarget(new RpcTarget(IpAddress, Port, InName, InType))
```

<a id="sym-5922"></a>

## AddNewTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 275 · method

```
AddNewTarget(RpcTarget InTarget)
```

AST · строки 275–282

```
277 Если GetTarget(InTarget.IpAddress, InTarget.Port) == null
279   Вызывает RpcTargets.TryAdd(InTarget.TargetName, InTarget)
280   Вызывает CacheFirstRpcTargetByType(InTarget.TargetName, InTarget.TargetType)
```

<a id="sym-5923"></a>

## GetTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 284 · method

```
GetTarget(string InIpAddress, int InPort)
```

AST · строки 284–294

```
286 Перебор — foreach (RpcTarget Registry in RpcTargets.Values)
288   Если Registry.IpAddress == InIpAddress && Registry.Port == InPort
290     Возвращает Registry
293 Возвращает null
```

<a id="sym-5924"></a>

## GetTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 296 · method

```
GetTarget(string InTargetName)
```

AST · строки 296–304

```
298 Если !RpcTargets.ContainsKey(InTargetName)
300   Возвращает null
303 Возвращает RpcTargets[InTargetName]
```

<a id="sym-5925"></a>

## ReceivedRpcListUpdateMessage

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 306 · method

```
ReceivedRpcListUpdateMessage(RpcExecutor.GauntletIncomingRpcMessage InMessage)
```

AST · строки 306–313

```
308 Объявляет — RpcTarget InTarget = GetTarget(InMessage.SenderId);
309 Если InTarget != null
311   Записывает в InTarget.HasSentMessage значение InTarget.UpdateAvailableRpcs()
```

<a id="sym-5926"></a>

## UpdateAvailableRpcForAllTargets

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 315 · method

```
UpdateAvailableRpcForAllTargets()
```

AST · строки 315–324

```
317 Перебор — foreach (RpcTarget NextTarget in RpcTargets.Values)
319   Если !NextTarget.HasSentMessage
321     Вызывает NextTarget.UpdateAvailableRpcs()
```

<a id="sym-5927"></a>

## GetAllTargetsOfType

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 326 · method

```
GetAllTargetsOfType(UnrealTargetRole InTargetType)
```

AST · строки 326–329

```
328 Возвращает RpcTargets.Values.Where(t => t.TargetType == InTargetType).ToList()
```

<a id="sym-5928"></a>

## GetAllClients

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 331 · method

```
GetAllClients()
```

AST · строки 331–334

```
333 Возвращает GetAllTargetsOfType(UnrealTargetRole.Client)
```

<a id="sym-5929"></a>

## GetAllServers

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 336 · method

```
GetAllServers()
```

AST · строки 336–339

```
338 Возвращает GetAllTargetsOfType(UnrealTargetRole.Server)
```

<a id="sym-5930"></a>

## UpdateTargetIp

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 341 · method

```
UpdateTargetIp(string MessageBody, ResponseData CallResponse)
```

AST · строки 341–377

```
343 Объявляет — ConsoleColor PrevForegroundColor = Console.ForegroundColor;
344 Записывает в Console.ForegroundColor значение ConsoleColor.Magenta
345 Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.OK
346 Объявляет — Dictionary<string, string> IncomingMessage = JsonConvert.DeserializeObject<Dictionary<string, string>>(MessageBody);
347 Если !IncomingMessage.ContainsKey("newip") || !IncomingMessage.ContainsKey("target")
349   Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.BadRequest
350   Записывает в CallResponse.ResponseBody значение "UpdateTargetIp: Request requires both newip and target values in body"
351   Завершает вызов без значения
354 Если !IPAddress.TryParse(IncomingMessage["newip"], out IPAddress NewIp)
356   Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.BadRequest
357   Записывает в CallResponse.ResponseBody значение "UpdateTargetIp: newip is invalid"
358   Завершает вызов без значения
361 Объявляет — RpcTarget DesiredTarget = GetTarget(IncomingMessage["target"]);
362 Если DesiredTarget == null
364   Записывает в CallResponse.ResponseCode значение (int)HttpStatusCode.BadRequest
365   Записывает в CallResponse.ResponseBody значение "UpdateTargetIp: Target not found"
366   Завершает вызов без значения
371 Записывает в DesiredTarget.IpAddress значение NewIp.MapToIPv4().ToString()
372 Записывает в CallResponse.ResponseBody значение String.Format("UpdateTargetIp: Target {0} IP updated to {1}", DesiredTarget.TargetName, DesiredTarget.IpAddress)
373 Вызывает Console.WriteLine(CallResponse.ResponseBody)
374 Записывает в Console.ForegroundColor значение PrevForegroundColor
375 Вызывает Log.Info(CallResponse.ResponseBody)
376 Вызывает DesiredTarget.UpdateAvailableRpcs()
```

<a id="sym-5931"></a>

## GetNextAvailableRpcTarget

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 384 · method

```
GetNextAvailableRpcTarget(UnrealTargetRole Role)
```

AST · строки 384–429

```
386 Объявляет — int TargetPort = 0;
387 Объявляет — string TargetName = string.Empty;
388 Защищённый блок — try
390   Выбор ветви — switch (Role)
391     Операция — { case UnrealTargetRole.Client: case UnrealTargetRole.EditorGame: TargetPort = BaseClientRpcTargetListeningPort + CurrentClientRpcTargetIndex; TargetName = BaseClientRpcTargetName + CurrentClientRpcTargetIndex.ToString(); CurrentClientRpcTargetIndex++; break; case UnrealTargetRole.Editor: case UnrealTargetRole.CookedEditor: TargetPort = BaseEditorRpcTargetListeningPort + CurrentEditorRpcTargetIndex; TargetName = BaseEditorRpcTargetName + CurrentEditorRpcTargetIndex.ToString(); CurrentEditorRpcTargetIndex++; break; case UnrealTargetRole.Server: case UnrealTargetRole.EditorServer: TargetPort = BaseServerRpcTargetListeningPort + CurrentServerRpcTargetIndex; TargetName = BaseServerRpcTargetName + CurrentServerRpcTargetIndex.ToString(); CurrentServerRpcTargetIndex++; break; default: string ErrorMsg = "Trying to initialize RPC Target without an unknown UnrealTargetRole!"; Log.Error(ErrorMsg); throw new TestException(ErrorMsg); }
416   Объявляет — RpcTarget NextAvailableTarget = new RpcTarget(BaseRpcTargetUri, TargetPort, TargetName, Role);
417   Возвращает NextAvailableTarget
419   Обработчик исключения — catch (TestException)
421     Выбрасывает исключение — throw;
423   Обработчик исключения — catch (Exception Ex)
425     Объявляет — string ErrorMsg = string.Format("GetNextAvailableRpcTarget failed due to general exception: Message: {0}, Call Stack: {1}", Ex.Message, Ex.StackTrace);
426     Вызывает Log.Error(ErrorMsg)
427     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5932"></a>

## CacheFirstRpcTargetByType

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 450 · method

```
CacheFirstRpcTargetByType(string RpcTargetName, UnrealTargetRole TargetType)
```

AST · строки 450–476

```
452 Если !InitialTargetRoleIsSet(TargetType)
454   Объявляет — RpcTarget RpcTargetToBeCached = GetTarget(RpcTargetName);
455   Выбор ветви — switch (TargetType)
456     Операция — { case UnrealTargetRole.Client: case UnrealTargetRole.EditorGame: ClientTarget = RpcTargetToBeCached; break; case UnrealTargetRole.Editor: case UnrealTargetRole.CookedEditor: EditorTarget = RpcTargetToBeCached; break; case UnrealTargetRole.Server: case UnrealTargetRole.EditorServer: ServerTarget = RpcTargetToBeCached; break; case UnrealTargetRole.Unknown: case UnrealTargetRole.Host: default: Log.Error($"No handling for setting {TargetType} client/editor/server target property on {nameof(RpcTargetRegistry)}."); break; }
```

<a id="sym-5933"></a>

## EnableRpcForRole

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 486 · method

```
EnableRpcForRole(UnrealTestRole TestRole, int PortOverride = 0, string UriOverride = "")
```

AST · строки 486–550

```
488 Защищённый блок — try
490   Объявляет — RpcTarget CurrentTarget;
491   Если RoleTargets.TryGetValue(TestRole, out CurrentTarget)
493     Вызывает Log.Verbose($"RPC already enabled for {TestRole.Type}:{TestRole.GetHashCode()}")
496   Иначе
497     Записывает в CurrentTarget значение GetNextAvailableRpcTarget(TestRole.Type)
498     Если RoleTargets.TryAdd(TestRole, CurrentTarget)
500       Вызывает AddNewTarget(CurrentTarget)
501       Вызывает CacheFirstRpcTargetByType(CurrentTarget.TargetName, TestRole.Type)
504     Иначе
506       Записывает в CurrentTarget значение RoleTargets[TestRole]
507       Вызывает Log.VeryVerbose($"RPC already enabled while trying to register for {TestRole.Type}:{TestRole.GetHashCode()}")
509     Вызывает Log.Verbose($"RPC enabled for {TestRole.Type}:{TestRole.GetHashCode()}")
512   Если PortOverride != 0
514     Записывает в CurrentTarget.Port значение PortOverride
517   Если !string.IsNullOrEmpty(UriOverride)
519     Записывает в CurrentTarget.IpAddress значение UriOverride
522   Иначе
523     Записывает в CurrentTarget.IpAddress значение ResolveProcessUri(TestRole)
526   Если TestRole.DeferredLaunch
528     Записывает в CurrentTarget.IsDeferStart значение true
532   Вызывает TestRole.CommandLineParams.AddRawCommandline(string.Format("-rpcport={0}", CurrentTarget.Port))
534   Вызывает TestRole.CommandLineParams.AddRawCommandline(string.Format("-ini:Engine:[HTTPServer.Listeners]:DefaultBindAddress={0},[HTTPServer.Listeners]:DefaultReuseAddressAndPort=true -logcmds=\"LogSockets VeryVerbose\"", CurrentTarget.IpAddress))
536   Вызывает TestRole.CommandLineParams.Add("rpcsenderid", CurrentTarget.TargetName)
538   Вызывает TestRole.CommandLineParams.Add("externalrpclistenaddress", RpcExecutor.GetListenAddressAndPort())
540   Обработчик исключения — catch (TestException)
542     Выбрасывает исключение — throw;
544   Обработчик исключения — catch (Exception Ex)
546     Объявляет — string ErrorMsg = string.Format("EnableRpcForRole failed due to general exception: Message: {0}, Call Stack: {1}", Ex.Message, Ex.StackTrace);
547     Вызывает Log.Error(ErrorMsg)
548     Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5934"></a>

## UpdateIPsForRemoteAndNonDesktopTargets

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 559 · method

```
UpdateIPsForRemoteAndNonDesktopTargets(UnrealSession UnrealApp, Action<string, object[]> ActionReportInterrupt)
```

AST · строки 559–584

```
561 Перебор — foreach (ITargetDevice ReservedDevice in UnrealApp.UnrealDeviceReservation.ReservedDevices)
563   Объявляет — bool IsLocalDevice = ReservedDevice.Name.StartsWith("LocalDevice");
565   Если (ReservedDevice is not TargetDeviceDesktopCommon) || (!IsLocalDevice)
567     Объявляет — UnrealSessionRole TargetRole = UnrealApp.RolesToDevices.FirstOrDefault(x => x.Value == ReservedDevice).Key;
568     Объявляет — string RpcTargetName = TargetRole.CommandLineParams.GetParamValue("rpcsenderid").ToString();
570     Защищённый блок — try
572       Записывает в this.RpcTargets[RpcTargetName].IpAddress значение ReservedDevice.Name
574       Обработчик исключения — catch (KeyNotFoundException Ex)
576         Объявляет — string ErrorMsg = string.Format("Test failed due to absence of required RpcTargetName in RpcTargets dictionary." + " Message: {0}, Call Stack: {1}", Ex.Message, Ex.StackTrace);
578         Вызывает ActionReportInterrupt(ErrorMsg, [Ex])
580         Выбрасывает исключение — throw new TestException(ErrorMsg);
```

<a id="sym-5935"></a>

## ResolveProcessUri

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 593 · method

```
ResolveProcessUri(UnrealTestRole TestRole)
```

AST · строки 593–656

```
595 Объявляет — string ProcessUri = BaseRpcTargetUri;
598 Объявляет — var LocalAddress = Dns.GetHostEntry(Dns.GetHostName()).AddressList .Where(o => o.AddressFamily == System.Net.Sockets.AddressFamily.InterNetwork && o.GetAddressBytes()[0] != 169) .FirstOrDefault();
603 Объявляет — var ActiveInterfaces = NetworkInterface.GetAllNetworkInterfaces() .Where(I => I.OperationalStatus == OperationalStatus.Up);
606 Объявляет — bool MultipleInterfaces = ActiveInterfaces.Count() > 1;
608 Если MultipleInterfaces
611   Объявляет — var PreferredInterface = ActiveInterfaces .Where(I => I.GetIPProperties().DnsSuffix.Equals("epicgames.net", StringComparison.OrdinalIgnoreCase)) .SelectMany(I => I.GetIPProperties().UnicastAddresses) .Where(A => A.Address.AddressFamily == System.Net.Sockets.AddressFamily.InterNetwork) .FirstOrDefault();
617   Если PreferredInterface != null
619     Записывает в LocalAddress значение PreferredInterface.Address
623 Если LocalAddress == null
625   Выбрасывает исключение — throw new AutomationException("Could not find local IP address");
629 Объявляет — string RequestedServerIp = Globals.Params.ParseValue("serverip", "");
630 Объявляет — string RequestedClientIp = Globals.Params.ParseValue("clientip", "");
631 Объявляет — string ServerIp = string.IsNullOrEmpty(RequestedServerIp) ? LocalAddress.ToString() : RequestedServerIp;
632 Объявляет — string ClientIp = string.IsNullOrEmpty(RequestedClientIp) ? LocalAddress.ToString() : RequestedClientIp;
635 Если TestRole.Type.IsServer() && (MultipleInterfaces || !string.IsNullOrEmpty(RequestedServerIp))
637   Записывает в ProcessUri значение ServerIp
641 Если TestRole.Type.IsClient() && (MultipleInterfaces || !string.IsNullOrEmpty(RequestedClientIp))
643   Объявляет — string Platform = BuildHostPlatform.Current.Platform.ToString();
644   Если Platform == "Win64" || Platform == "Mac"
646     Записывает в ProcessUri значение ClientIp
650 Если TestRole.Type.IsEditor() && MultipleInterfaces
652   Записывает в ProcessUri значение LocalAddress.ToString()
655 Возвращает ProcessUri
```

<a id="sym-5936"></a>

## ReleaseUnmanagedResources

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 659 · method

```
ReleaseUnmanagedResources()
```

AST · строки 659–676

```
661 Если RpcExecutor.Instance != null
663   Вызывает Log.Verbose("Cleaning RPC executor instance")
664   Вызывает RpcExecutor.Instance.ShutdownListenThread()
665   Вызывает RpcExecutor.Instance.ClearIncomingMessageQueue()
666   Вызывает RpcExecutor.Instance.ClearMessageDelegates()
668 Вызывает RpcTargets.Clear()
670 Записывает в EditorTarget значение null
671 Записывает в CurrentEditorRpcTargetIndex значение 0
672 Записывает в ServerTarget значение null
673 Записывает в CurrentServerRpcTargetIndex значение 0
674 Записывает в ClientTarget значение null
675 Записывает в CurrentClientRpcTargetIndex значение 0
```

<a id="sym-5937"></a>

## Dispose

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTargetRegistry.cs, строка 678 · method

```
Dispose()
```

AST · строки 678–681

```
680 Вызывает ReleaseUnmanagedResources()
```

<a id="sym-5938"></a>

## RpcTimedSections

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 45 · method

```
RpcTimedSections(RpcTargetRegistry TargetRegistry, PhaseQueue? Phases = null)
```

Границы Ctags · строки 45–49

```
47 Записывает в this.TargetRegistry значение TargetRegistry
48 Записывает в this.Phases значение Phases
```

<a id="sym-5939"></a>

## OnAddToReport

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 94 · method

```
OnAddToReport(TestPhase ReportedPhase)
```

AST · строки 94–102

```
96 Если ReportedPhase.outcome == TestPhaseOutcome.Interrupted && !ReportedPhase.GetStream().GetEvents() .Where(E => E.Level == Logging.LogLevel.Error || E.Level == Logging.LogLevel.Critical).Any()
100   Вызывает ReportedPhase.GetStream().AddError("Failed to complete phase. See failing nested phases and Closure for details.")
```

<a id="sym-5940"></a>

## StartSection

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 109 · method

```
StartSection(string Name)
```

AST · строки 109–146

```
111 Объявляет — TimedSection Section = new();
112 Записывает в Section.Watch значение Stopwatch.StartNew()
114 Если ExecutionStopwatch == null
116   Вызывает Log.Warning($"ExecutionStopwatch wasn't explicitly started. Automatically starting it during start of section '{Name}'")
117   Записывает в ExecutionStopwatch значение Stopwatch.StartNew()
120 Объявляет — double SectionStartExecutionOffset = ExecutionStopwatch?.Elapsed.TotalSeconds ?? 0;
122 Записывает в Section.SectionName значение Name
123 Записывает в Section.SectionIndex значение FinishedSections.Count
124 Объявляет — int Depth = ActiveSections.Count;
125 Объявляет — string Line = $"{new string('=', Depth)}> START: {Name}";
126 Вызывает LogAllInfo(Line)
127 Вызывает ActiveSections.Push(Section)
128 Объявляет — ExecutedSectionData SectionData = new ExecutedSectionData { SectionName = Section.SectionName, Depth = Depth, StartOffsetSec = SectionStartExecutionOffset, };
135 Если !FinishedSections.TryAdd(FinishedSections.Count, SectionData)
137   Вызывает Log.Warning($"Unable to add new item '{SectionData.SectionName}' to FinishedSections")
138   Завершает вызов без значения
142 Если Phases != null
144   Вызывает Phases.Start(Name, SectionData)
```

<a id="sym-5941"></a>

## GetCurrentActiveSection

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 152 · method

```
GetCurrentActiveSection()
```

AST · строки 152–162

```
154 Если ActiveSections.TryPeek(out TimedSection? Section)
156   Возвращает Section
159 Вызывает Log.Warning("Unable to peek value from ActiveSections, the stack may be empty.")
161 Возвращает new()
```

<a id="sym-5942"></a>

## FinishSection

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 167 · method

```
FinishSection()
```

AST · строки 167–209

```
169 Объявляет — bool PopResult = ActiveSections.TryPop(out TimedSection? Section);
171 Если !PopResult
173   Вызывает Log.Warning("Unable to pop TimedSection from ActiveSections stack")
175   Если ActiveSections.Count == 0
177     Вызывает Log.Warning("Count of Active Sections is 0. Looks like FinishSection called without calling StartSection first")
180   Завершает вызов без значения
183 Вызывает Section?.Watch?.Stop()
184 Объявляет — double SectionStopExecutionOffset = ExecutionStopwatch?.Elapsed.TotalSeconds ?? 0;
186 Объявляет — string Line = $"{new string('=', ActiveSections.Count)}> END: {Section?.SectionName} at " + $"{SectionStopExecutionOffset:0.00}s (took {Section?.Watch?.Elapsed.TotalSeconds:0.00}s)";
188 Вызывает LogAllInfo(Line)
190 Объявляет — int VerifiedSectionIndex = Section != null ? Section.SectionIndex : 0;
191 Объявляет — ExecutedSectionData FinishedSectionData = FinishedSections[VerifiedSectionIndex];
192 Записывает в FinishedSectionData.DurationInSeconds значение Section?.Watch?.Elapsed.TotalSeconds ?? 0
193 Записывает в FinishedSectionData.EndOffsetSec значение SectionStopExecutionOffset
196 Если Phases != null
198   Если !string.IsNullOrEmpty(Section?.SectionName)
198     Вызывает Phases.Get(Section.SectionName)?.End()
199   Если ActiveSections.Count > 0
201     Объявляет — TimedSection SectionParent = GetCurrentActiveSection();
203     Если SectionParent != null && !string.IsNullOrEmpty(SectionParent.SectionName)
205       Вызывает Phases.SetCurrent(SectionParent.SectionName)
```

<a id="sym-5943"></a>

## LogAllInfo

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 215 · method

```
LogAllInfo(string Message)
```

AST · строки 215–223

```
217 Вызывает Log.Info(Message)
219 Перебор — foreach (var RpcTarget in TargetRegistry.RpcTargets)
221   Вызывает RpcLibrary.LogMessageInTarget(RpcTarget.Value, Message)
```

<a id="sym-5944"></a>

## GetFormattedSummary

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 231 · method

```
GetFormattedSummary()
```

AST · строки 231–269

```
233 Объявляет — StringBuilder SB = new();
235 Если ActiveSections.Count > 0
239   Вызывает SB.AppendLine("## Active sections:")
240   Объявляет — int Depth = 0;
241   Перебор — foreach (var Section in ActiveSections.Reverse())
243     Вызывает SB.AppendLine(new string('=', Depth) + $"> {Section.SectionName}")
244     Обновляет Depth операцией += с 1
246   Вызывает SB.AppendLine()
249 Иначе
251   Вызывает SB.AppendLine("## Finished sections:")
252   Объявляет — int NumSectionsWritten = 0;
253   Перебор — foreach (var Section in FinishedSections.OrderBy(data => data.Value.StartOffsetSec))
255     Если Section.Value.DurationInSeconds > 0
257       Операция — NumSectionsWritten++
258       Вызывает SB.AppendLine(new string('=', Section.Value.Depth) + $"> {Section.Value.SectionName} ({Section.Value.DurationInSeconds:0.00}s)")
261   Если NumSectionsWritten == 0
263     Вызывает SB.AppendLine("(no sections finished, this run likely crashed very early)")
265   Вызывает SB.AppendLine()
268 Возвращает SB.ToString()
```

<a id="sym-5945"></a>

## GetSectionsData

Source/Programs/AutomationTool/Gauntlet/Framework/RpcFramework/Gauntlet.RpcTimedSections.cs, строка 276 · method

```
GetSectionsData()
```

AST · строки 276–302

```
278 Объявляет — IList<object> SectionsData = [];
281 Объявляет — double BootDuration = FinishedSections.Count > 0 ? FinishedSections[0].StartOffsetSec : 0.0;
282 Объявляет — Dictionary<string, object> BootSectionData = new() { { "SectionName", "Boot" }, { "Depth", 0 }, { "StartOffsetSec", 0.0 }, { "EndOffsetSec", BootDuration }, };
289 Вызывает SectionsData.Add(BootSectionData)
291 Перебор — foreach (var section in FinishedSections)
293   Объявляет — Dictionary<string, object> CurrentSectionData = [];
294   Вызывает CurrentSectionData.Add("SectionName", section.Value.SectionName ?? "null")
295   Вызывает CurrentSectionData.Add("Depth", section.Value.Depth)
296   Вызывает CurrentSectionData.Add("StartOffsetSec", section.Value.StartOffsetSec)
297   Вызывает CurrentSectionData.Add("EndOffsetSec", section.Value.EndOffsetSec)
298   Вызывает SectionsData.Add(CurrentSectionData)
301 Возвращает SectionsData
```

<a id="sym-5946"></a>

## Load

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CSVParser.cs, строка 13 · method

```
Load(string File, string DefaultForMissingColumns = null)
```

AST · строки 13–56

```
15 Объявляет — List<Dictionary<string, string>> Rows = new List<Dictionary<string, string>>();
17 Область использования — using (StreamReader Reader = new StreamReader(File))
20   Объявляет — string FirstLine = Reader.ReadLine();
21   Объявляет — int LineNumber = 1;
22   Объявляет — string[] HeaderValues = FirstLine.Split(',');
24   Цикл с условием — while (!Reader.EndOfStream)
26     Объявляет — Dictionary<string, string> OneRow = new Dictionary<string, string>();
27     Объявляет — string Line = Reader.ReadLine();
28     Операция — LineNumber++
29     Объявляет — string[] Values = Line.Split(',');
31     Если DefaultForMissingColumns != null
33       Если Values.Length < HeaderValues.Length
36         Записывает в Values значение Enumerable.Concat(Values,Enumerable.Repeat(DefaultForMissingColumns, HeaderValues.Length - Values.Length)).ToArray()
40     Если Values.Length >= HeaderValues.Length
42       Цикл — for (int i = 0; i < HeaderValues.Length; i++)
44         Записывает в OneRow[HeaderValues[i]] значение Values[i]
46       Вызывает Rows.Add(OneRow)
49     Иначе
50       Выбрасывает исключение — throw new AutomationException(string.Format("Not enough number of columns at line {0}.", LineNumber));
55 Возвращает Rows
```

<a id="sym-5947"></a>

## ToDict

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 29 · method

```
ToDict()
```

Комментарий исходника

```
<summary>
Get as a completed dict;
</summary>
```

<a id="sym-5948"></a>

## AddAdditionalFile

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 92 · method

```
AddAdditionalFile(string FileType, string Filename)
```

Комментарий исходника

```
<summary>
Adds an additional file to this import.
</summary>
<param name="FileType">The unique FileType.</param>
<param name="Filename">The path to the file.</param>
```

<a id="sym-5949"></a>

## CsvImportEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 117 · method

```
CsvImportEntry(string CsvFilename, string LogFilename = null, Dictionary<string, dynamic> CustomFields = null)
```

Границы Ctags · строки 117–124

```
119 Записывает в this.ImportType значение CsvImportType.CsvFile
120 Записывает в this.ImportName значение Path.GetFileName(CsvFilename)
121 Записывает в this.CsvFilename значение CsvFilename
122 Записывает в this.LogFilename значение LogFilename
123 Записывает в this.CustomFields значение CustomFields ?? new Dictionary<string, dynamic>()
```

<a id="sym-5950"></a>

## CreateCsvFileImportEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 132 · method

```
CreateCsvFileImportEntry(string CsvFilename, string LogFilename = null, Dictionary<string, dynamic> CustomFields = null)
```

AST · строки 132–135

```
134 Возвращает new CsvImportEntry(CsvFilename, LogFilename, CustomFields)
```

<a id="sym-5951"></a>

## CreateInlineImportEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 148 · method

```
CreateInlineImportEntry(string ImportName, ICsvMetadata CsvMetadata, Dictionary<string, double> AdditionalStatAverages = null, Dictionary<string, dynamic> CustomFields = null)
```

AST · строки 148–175

```
150 Если CsvMetadata == null
152   Выбрасывает исключение — throw new ArgumentNullException("CsvMetadata", "Inline imports must have valid metadata.");
155 Если AdditionalStatAverages != null
157   Перебор — foreach ((string StatName, double Value) in AdditionalStatAverages)
159     Если !CsvStatSanitizer.IsValidStatName(StatName)
161       Выбрасывает исключение — throw new ArgumentException($"AdditionalStat {StatName} is invalid. Please sanitize stats with CsvStatSanitizer first.", "AdditionalStatAverages");
166 Возвращает new CsvImportEntry() { ImportType = CsvImportType.Inline, ImportName = ImportName, Metadata = CsvMetadata, CustomFields = CustomFields ?? new Dictionary<string, dynamic>(), CsvFilename = null, AdditionalStatAverages = AdditionalStatAverages }
```

<a id="sym-5952"></a>

## AddAdditionalFile

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 177 · method

```
AddAdditionalFile(string FileType, string Filename)
```

AST · строки 177–190

```
179 Объявляет — Dictionary<string, string> MutableAdditionalFiles = AdditionalFiles != null ? AdditionalFiles.ToDictionary(Kvp => Kvp.Key, Kvp => Kvp.Value) : new Dictionary<string, string>();
183 Если MutableAdditionalFiles.ContainsKey(FileType)
185   Выбрасывает исключение — throw new Exception("Filetype " + FileType + " already registered with CSV " + CsvFilename);
188 Записывает в MutableAdditionalFiles[FileType] значение Filename
189 Записывает в AdditionalFiles значение MutableAdditionalFiles
```

<a id="sym-5953"></a>

## CsvImportEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 192 · method

```
CsvImportEntry()
```

Границы Ctags · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-5954"></a>

## Import

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 202 · method

```
Import(IEnumerable<ICsvImport> Imports)
```

Явное объявление · строки 202–202

```
202 Объявляет член интерфейса ICsvImporter. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5955"></a>

## Import

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 203 · method

```
Import(IEnumerable<ICsvImport> Imports, out string URLLink)
```

Явное объявление · строки 203–203

```
203 Объявляет член интерфейса ICsvImporter. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-5956"></a>

## IsValidStatName

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 217 · method

```
IsValidStatName(string StatName)
```

AST · строки 217–220

```
219 Возвращает StatName.All(c => ValidCharacters.Contains(c))
```

<a id="sym-5957"></a>

## GetSanitizedStatName

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 225 · method

```
GetSanitizedStatName(string StatName)
```

AST · строки 225–228

```
227 Возвращает SanitizeNameWithReplacement(StatName, (c) => null)
```

<a id="sym-5958"></a>

## SanitizeNameWithReplacement

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.CsvImporter.cs, строка 234 · method

```
SanitizeNameWithReplacement(string StatName, Func<char, char?> ReplacementFunc)
```

AST · строки 234–253

```
236 Объявляет — string SanitizedName = string.Empty;
237 Перебор — foreach (char c in StatName)
239   Если !ValidCharacters.Contains(c)
241     Объявляет — char? ReplacementChar = ReplacementFunc(c);
242     Если ReplacementChar != null
244       Обновляет SanitizedName операцией += с ReplacementChar
248   Иначе
249     Обновляет SanitizedName операцией += с c
252 Возвращает SanitizedName
```

<a id="sym-5959"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 61 · method

```
AttachArtifact(string ArtifactPath, string Name = null)
```

AST · строки 61–64

```
63 Возвращает AttachArtifact(ArtifactPath, Name, false)
```

<a id="sym-5960"></a>

## AttachArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 72 · method

```
AttachArtifact(string ArtifactPath, string Name = null, bool Overwrite = false)
```

AST · строки 72–117

```
74 Если string.IsNullOrEmpty(OutputArtifactPath)
76   Выбрасывает исключение — throw new InvalidOperationException("OutputArtifactPath must be set before attaching any artifact");
80 Объявляет — string ArtifactHash = Hasher.ComputeHash(ArtifactPath, Hasher.DefaultAlgo, 8);
82 Если ArtifactProcessedHashes == null
84   Записывает в ArtifactProcessedHashes значение new HashSet<string>()
87 Иначе
88   Если ArtifactProcessedHashes.Contains(ArtifactHash)
91     Возвращает true
96 Вызывает ArtifactProcessedHashes.Add(ArtifactHash)
98 Объявляет — string TargetPath = Utils.SystemHelpers.GetFullyQualifiedPath(Path.Combine(OutputArtifactPath, Name ?? Path.GetFileName(ArtifactPath)));
99 Записывает в ArtifactPath значение Utils.SystemHelpers.GetFullyQualifiedPath(ArtifactPath)
100 Объявляет — bool isFileExist = File.Exists(ArtifactPath);
101 Если isFileExist && (!File.Exists(TargetPath) || Overwrite)
103   Защищённый блок — try
105     Объявляет — string TargetDirectry = Path.GetDirectoryName(TargetPath);
106     Если !Directory.Exists(TargetDirectry)
106       Вызывает Directory.CreateDirectory(TargetDirectry)
107     Вызывает File.Copy(ArtifactPath, TargetPath, true)
108     Возвращает true
110     Обработчик исключения — catch (Exception Ex)
112       Вызывает Log.Error("Failed to copy artifact '{0}'. {1}", Path.GetFileName(ArtifactPath), Ex)
114   Возвращает false
116 Возвращает isFileExist
```

<a id="sym-5961"></a>

## SetOutputArtifactPath

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 124 · method

```
SetOutputArtifactPath(string InPath)
```

AST · строки 124–133

```
126 Записывает в OutputArtifactPath значение Path.GetFullPath(InPath)
128 Если !Directory.Exists(OutputArtifactPath)
130   Вызывает Directory.CreateDirectory(OutputArtifactPath)
132 Вызывает Log.Verbose(string.Format("Test Report output artifact path is set to: {0}", OutputArtifactPath))
```

<a id="sym-5962"></a>

## AttachDeviceLog

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 142 · method

```
AttachDeviceLog(string InstanceName, string LogPath, string LogName)
```

Явное объявление · строки 142–142

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-5963"></a>

## AttachDependencyReport

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 144 · method

```
AttachDependencyReport(object InReport, string Key = null)
```

AST · строки 144–155

```
146 Если ExtraReports == null
148   Записывает в ExtraReports значение new Dictionary<string, object>()
150 Если InReport is BaseHordeReport InHordeReport
152   Записывает в Key значение InHordeReport.GetTestDataKey(Key)
154 Записывает в ExtraReports[Key] значение InReport
```

<a id="sym-5964"></a>

## GetReportDependencies

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 157 · method

```
GetReportDependencies()
```

AST · строки 157–165

```
159 Объявляет — var Reports = base.GetReportDependencies();
160 Если ExtraReports != null
162   Вызывает ExtraReports.ToList().ForEach(Item => Reports.Add(Item.Key, Item.Value))
164 Возвращает Reports
```

<a id="sym-5965"></a>

## GetTestDataKey

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 172 · method

```
GetTestDataKey(string BaseKey = null)
```

AST · строки 172–179

```
174 Если BaseKey == null
176   Возвращает Type
178 Возвращает string.Format("{0}::{1}", Type, BaseKey)
```

<a id="sym-5966"></a>

## GetTestData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 185 · method

```
GetTestData()
```

AST · строки 185–188

```
187 Возвращает this
```

<a id="sym-5967"></a>

## Artifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 224 · method

```
Artifact()
```

Границы Ctags · строки 224–227

```
226 Записывает в Files значение new ComparisonFiles()
```

<a id="sym-5968"></a>

## Entry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 249 · method

```
Entry()
```

Границы Ctags · строки 249–252

```
251 Записывает в Event значение new Event()
```

<a id="sym-5969"></a>

## TestResultDetailed

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 264 · method

```
TestResultDetailed()
```

Границы Ctags · строки 264–268

```
266 Записывает в Artifacts значение new List<Artifact>()
267 Записывает в Entries значение new List<Entry>()
```

<a id="sym-5970"></a>

## AddNewArtifact

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 282 · method

```
AddNewArtifact()
```

AST · строки 282–288

```
284 Объявляет — Artifact NewArtifact = new Artifact();
285 Вызывает Artifacts.Add(NewArtifact)
287 Возвращает NewArtifact
```

<a id="sym-5971"></a>

## AddNewEntry

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 293 · method

```
AddNewEntry()
```

AST · строки 293–299

```
295 Объявляет — Entry NewEntry = new Entry();
296 Вызывает Entries.Add(NewEntry)
298 Возвращает NewEntry
```

<a id="sym-5972"></a>

## TestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 306 · method

```
TestResult()
```

Границы Ctags · строки 306–309

```
308 Записывает в TestDetailed значение new TestResultDetailed()
```

<a id="sym-5973"></a>

## GetTestResultDetailed

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 350 · method

```
GetTestResultDetailed()
```

AST · строки 350–353

```
352 Возвращает TestDetailed
```

<a id="sym-5974"></a>

## SetTestResultDetailed

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 357 · method

```
SetTestResultDetailed(TestResultDetailed InTestResultDetailed)
```

AST · строки 357–360

```
359 Записывает в TestDetailed значение InTestResultDetailed
```

<a id="sym-5975"></a>

## UnrealEngineTestPassResults

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 373 · method

```
UnrealEngineTestPassResults()
```

Границы Ctags · строки 373–377

```
375 Записывает в Devices значение new List<Device>()
376 Записывает в Tests значение new List<TestResult>()
```

<a id="sym-5976"></a>

## AddNewDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 393 · method

```
AddNewDevice()
```

AST · строки 393–399

```
395 Объявляет — Device NewDevice = new Device();
396 Вызывает Devices.Add(NewDevice)
398 Возвращает NewDevice
```

<a id="sym-5977"></a>

## AttachDeviceLog

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 401 · method

```
AttachDeviceLog(string InstanceName, string LogPath, string LogName)
```

AST · строки 401–413

```
403 Если AttachArtifact(LogPath, LogName)
405   Объявляет — Device item = Devices.LastOrDefault(D => D.Instance == InstanceName);
406   Если item != null
408     Записывает в item.AppInstanceLog значение LogName
409     Возвращает true
412 Возвращает false
```

<a id="sym-5978"></a>

## AddNewTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 418 · method

```
AddNewTestResult()
```

AST · строки 418–424

```
420 Объявляет — TestResult NewTestResult = new TestResult();
421 Вызывает Tests.Add(NewTestResult)
423 Возвращает NewTestResult
```

<a id="sym-5979"></a>

## AddEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 426 · method

```
AddEvent(EventType Type, string Message, params object[] Args)
```

AST · строки 426–429

```
428 Выбрасывает исключение — throw new System.NotImplementedException("AddEvent not implemented");
```

<a id="sym-5980"></a>

## FromUnrealAutomatedTests

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 436 · method

```
FromUnrealAutomatedTests(UnrealAutomatedTestPassResults InTestPassResults, string ReportURL)
```

AST · строки 436–506

```
438 Объявляет — UnrealEngineTestPassResults OutTestPassResults = new UnrealEngineTestPassResults();
439 Если InTestPassResults.Devices != null
441   Перебор — foreach (UnrealAutomationDevice InDevice in InTestPassResults.Devices)
443     Объявляет — Device ConvertedDevice = OutTestPassResults.AddNewDevice();
444     Записывает в ConvertedDevice.DeviceName значение InDevice.DeviceName
445     Записывает в ConvertedDevice.Instance значение InDevice.Instance
446     Записывает в ConvertedDevice.Platform значение InDevice.Platform
447     Записывает в ConvertedDevice.OSVersion значение InDevice.OSVersion
448     Записывает в ConvertedDevice.Model значение InDevice.Model
449     Записывает в ConvertedDevice.GPU значение InDevice.GPU
450     Записывает в ConvertedDevice.CPUModel значение InDevice.CPUModel
451     Записывает в ConvertedDevice.RAMInGB значение InDevice.RAMInGB
452     Записывает в ConvertedDevice.RenderMode значение InDevice.RenderMode
453     Записывает в ConvertedDevice.RHI значение InDevice.RHI
456 Записывает в OutTestPassResults.ReportCreatedOn значение InTestPassResults.ReportCreatedOn
457 Записывает в OutTestPassResults.ReportURL значение ReportURL
458 Записывает в OutTestPassResults.SucceededCount значение InTestPassResults.Succeeded
459 Записывает в OutTestPassResults.SucceededWithWarningsCount значение InTestPassResults.SucceededWithWarnings
460 Записывает в OutTestPassResults.FailedCount значение InTestPassResults.Failed
461 Записывает в OutTestPassResults.NotRunCount значение InTestPassResults.NotRun
462 Записывает в OutTestPassResults.InProcessCount значение InTestPassResults.InProcess
463 Записывает в OutTestPassResults.TotalDurationSeconds значение InTestPassResults.TotalDuration
464 Если InTestPassResults.Tests != null
466   Перебор — foreach (UnrealAutomatedTestResult InTestResult in InTestPassResults.Tests)
468     Объявляет — TestResult ConvertedTestResult = OutTestPassResults.AddNewTestResult();
469     Записывает в ConvertedTestResult.TestDisplayName значение InTestResult.TestDisplayName
470     Записывает в ConvertedTestResult.FullTestPath значение InTestResult.FullTestPath
471     Записывает в ConvertedTestResult.State значение InTestResult.State
472     Записывает в ConvertedTestResult.DeviceInstance значение InTestResult.DeviceInstance.FirstOrDefault()
473     Объявляет — Guid TestGuid = Guid.NewGuid();
474     Записывает в ConvertedTestResult.ArtifactName значение TestGuid + ".json"
475     Записывает в InTestResult.ArtifactName значение ConvertedTestResult.ArtifactName
477     Объявляет — TestResultDetailed ConvertedTestResultDetailed = ConvertedTestResult.GetTestResultDetailed();
478     Записывает в ConvertedTestResultDetailed.Errors значение InTestResult.Errors
479     Записывает в ConvertedTestResultDetailed.Warnings значение InTestResult.Warnings
480     Перебор — foreach (UnrealAutomationArtifact InTestArtifact in InTestResult.Artifacts)
482       Объявляет — Artifact NewArtifact = ConvertedTestResultDetailed.AddNewArtifact();
483       Записывает в NewArtifact.Id значение InTestArtifact.Id
484       Записывает в NewArtifact.Name значение InTestArtifact.Name
485       Записывает в NewArtifact.Type значение InTestArtifact.Type
486       Объявляет — ComparisonFiles ArtifactFiles = NewArtifact.Files;
487       Записывает в ArtifactFiles.Difference значение InTestArtifact.Files.GetValueOrDefault("difference")
488       Записывает в ArtifactFiles.Approved значение InTestArtifact.Files.GetValueOrDefault("approved")
489       Записывает в ArtifactFiles.Unapproved значение InTestArtifact.Files.GetValueOrDefault("unapproved")
491     Перебор — foreach (UnrealAutomationEntry InTestEntry in InTestResult.Entries)
493       Объявляет — Entry NewEntry = ConvertedTestResultDetailed.AddNewEntry();
494       Записывает в NewEntry.Filename значение InTestEntry.Filename
495       Записывает в NewEntry.LineNumber значение InTestEntry.LineNumber
496       Записывает в NewEntry.Timestamp значение InTestEntry.Timestamp
497       Объявляет — Event EntryEvent = NewEntry.Event;
498       Записывает в EntryEvent.Artifact значение InTestEntry.Event.Artifact
499       Записывает в EntryEvent.Context значение InTestEntry.Event.Context
500       Записывает в EntryEvent.Message значение InTestEntry.Event.Message
501       Записывает в EntryEvent.Type значение InTestEntry.Event.Type
505 Возвращает OutTestPassResults
```

<a id="sym-5981"></a>

## CopyTestResultsArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 513 · method

```
CopyTestResultsArtifacts(string ReportPath, string InOutputArtifactPath)
```

AST · строки 513–543

```
515 Вызывает SetOutputArtifactPath(InOutputArtifactPath)
516 Объявляет — int ArtifactsCount = 0;
517 Перебор — foreach (TestResult OutputTestResult in Tests)
519   Объявляет — TestResultDetailed OutputTestResultDetailed = OutputTestResult.GetTestResultDetailed();
521   Перебор — foreach (Artifact TestArtifact in OutputTestResultDetailed.Artifacts)
524     Объявляет — string[] ArtifactPaths = { TestArtifact.Files.Difference, TestArtifact.Files.Approved, TestArtifact.Files.Unapproved };
525     Перебор — foreach (string ArtifactPath in ArtifactPaths)
527       Если !string.IsNullOrEmpty(ArtifactPath) && AttachArtifact(Path.Combine(ReportPath, ArtifactPath), ArtifactPath)
527         Операция — ArtifactsCount++
531   Объявляет — string TestResultFilePath = Path.Combine(OutputArtifactPath, OutputTestResult.ArtifactName);
532   Защищённый блок — try
534     Вызывает File.WriteAllText(TestResultFilePath, JsonSerializer.Serialize(OutputTestResultDetailed, GetDefaultJsonOptions()))
535     Операция — ArtifactsCount++
537     Обработчик исключения — catch (Exception Ex)
539       Вызывает Log.Error("Failed to save Test Result for '{0}'. {1}", OutputTestResult.TestDisplayName, Ex)
542 Вызывает Log.Verbose("Copied {0} artifacts for Horde to {1}", ArtifactsCount, OutputArtifactPath)
```

<a id="sym-5982"></a>

## TestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 573 · method

```
TestResult(string InName, List<string> InTags, string InSuite, TestStateType InState, List<string> InDevices, string InDateTime)
```

Границы Ctags · строки 573–585

```
575 Записывает в Name значение InName
576 Записывает в Tags значение InTags
577 Записывает в TestUID значение GenerateHash(Name)
578 Записывает в Suite значение InSuite
579 Записывает в State значение InState
580 Записывает в DeviceAppInstanceName значение InDevices
581 Записывает в ErrorHashes значение new SortedSet<string>()
582 Записывает в ErrorHashAggregate значение ""
583 Записывает в DateTime значение InDateTime
584 Записывает в Events значение new List<TestEvent>()
```

<a id="sym-5983"></a>

## GenerateHash

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 586 · method

```
GenerateHash(string InName)
```

AST · строки 586–589

```
588 Возвращает Hasher.ComputeHash(InName, Hasher.DefaultAlgo, 8)
```

<a id="sym-5984"></a>

## NewEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 590 · method

```
NewEvent(string InDateTime, EventType InType, string InMessage, string InTag, string InContext = null)
```

AST · строки 590–618

```
592 Объявляет — TestEvent NewItem = new TestEvent(InType, InMessage, InTag, InContext ?? "", InDateTime);
593 Вызывает Events.Add(NewItem)
594 Выбор ветви — switch (InType)
595   Операция — { case EventType.Error: ErrorCount++; if (ErrorHashes.Count == 0 || !ErrorHashes.Contains(NewItem.Hash)) { // Avoid error duplication and order sensitivity ErrorHashes.Add(NewItem.Hash); if (ErrorHashes.Count > 1) { ErrorHashAggregate = GenerateHash(string.Join("", ErrorHashes.ToArray())); } else { ErrorHashAggregate = NewItem.Hash; } } break; case EventType.Warning: WarningCount++; break; }
617 Возвращает NewItem
```

<a id="sym-5985"></a>

## GetLastEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 619 · method

```
GetLastEvent()
```

AST · строки 619–626

```
621 Если Events.Count == 0
623   Выбрасывает исключение — throw new AutomationException("A test event must be added first to the report!");
625 Возвращает Events.Last()
```

<a id="sym-5986"></a>

## TestSession

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 634 · method

```
TestSession()
```

Границы Ctags · строки 634–638

```
636 Записывает в Tests значение new Dictionary<string, TestResult>()
637 Записывает в TestResultsTestDataUID значение Guid.NewGuid().ToString()
```

<a id="sym-5987"></a>

## NewTestResult

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 639 · method

```
NewTestResult(string InName, List<string> InTags, string InSuite, TestStateType InState, List<string> InDevices, string InDateTime)
```

AST · строки 639–644

```
641 Объявляет — TestResult NewItem = new TestResult(InName, InTags, InSuite, InState, InDevices, InDateTime);
642 Записывает в Tests[NewItem.TestUID] значение NewItem
643 Возвращает NewItem
```

<a id="sym-5988"></a>

## Device

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 652 · method

```
Device(string InName, string InInstance, string InInstanceLog)
```

Границы Ctags · строки 652–658

```
654 Записывает в Name значение InName
655 Записывает в AppInstanceName значение InInstance
656 Записывает в AppInstanceLog значение InInstanceLog
657 Записывает в Metadata значение new Dictionary<string, string>()
```

<a id="sym-5989"></a>

## SetMetaData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 659 · method

```
SetMetaData(string Key, string Value)
```

AST · строки 659–662

```
661 Вызывает Metadata.Add(Key, Value)
```

<a id="sym-5990"></a>

## TestEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 678 · method

```
TestEvent(EventType InType, string InMessage, string InTag, string InContext, string InDateTime)
```

Границы Ctags · строки 678–687

```
680 Записывает в Type значение InType
681 Записывает в Message значение InMessage
682 Записывает в Context значение InContext
683 Записывает в Tag значение InTag
684 Записывает в Hash значение InType != EventType.Info ? GenerateEventHash() : ""
685 Записывает в DateTime значение InDateTime
686 Записывает в Artifacts значение new List<TestArtifact>()
```

<a id="sym-5991"></a>

## NewArtifacts

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 688 · method

```
NewArtifacts(string InTag, string InReferencePath)
```

AST · строки 688–695

```
690 Объявляет — TestArtifact NewItem = new TestArtifact();
691 Записывает в NewItem.Tag значение InTag
692 Записывает в NewItem.ReferencePath значение InReferencePath
693 Вызывает Artifacts.Add(NewItem)
694 Возвращает NewItem
```

<a id="sym-5992"></a>

## FilterEvent

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 696 · method

```
FilterEvent(string Text)
```

AST · строки 696–721

```
700 Объявляет — Regex Regex_timestamp = new Regex(@"\[[0-9]+\.[0-9]+\.[0-9]+-[0-9]+\.[0-9]+\.[0-9]+(:[0-9]+)?\](\[ *[0-9]+\])?");
701 Записывает в Text значение Regex_timestamp.Replace(Text, "")
705 Объявляет — Regex Regex_workernumber = new Regex(@"Worker #[0-9]+");
706 Записывает в Text значение Regex_workernumber.Replace(Text, "")
710 Объявляет — Regex Regex_pathstring = new Regex(@"([A-Z]:)?([\\/][^\\/]+)+[\\/]");
711 Записывает в Text значение Regex_pathstring.Replace(Text, "")
717 Объявляет — Regex Regex_hexstring = new Regex(@"(0x)?[0-9a-fA-F]{6,32}");
718 Записывает в Text значение Regex_hexstring.Replace(Text, "")
720 Возвращает Text
```

<a id="sym-5993"></a>

## GenerateEventHash

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 722 · method

```
GenerateEventHash()
```

AST · строки 722–726

```
724 Объявляет — string FilteredEvent = FilterEvent(string.Format("{0}{1}{2}{3}", Type.ToString(), Message, Context, Tag));
725 Возвращает Hasher.ComputeHash(FilteredEvent, Hasher.DefaultAlgo, 8)
```

<a id="sym-5994"></a>

## TestResultData

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 736 · method

```
TestResultData(TestResult InTestResult)
```

Границы Ctags · строки 736–739

```
738 Записывает в Result значение InTestResult
```

<a id="sym-5995"></a>

## IndexedError

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 746 · method

```
IndexedError(string InMessage, string InTag)
```

Границы Ctags · строки 746–751

```
748 Записывает в Message значение InMessage
749 Записывает в Tag значение InTag
750 Записывает в TestUIDs значение new List<string>()
```

<a id="sym-5996"></a>

## AutomatedTestSessionData_legacy

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 754 · method

```
AutomatedTestSessionData_legacy(string InName)
```

Границы Ctags · строки 754–762

```
756 Записывает в Name значение InName
757 Записывает в PreFlightChange значение ""
758 Записывает в TestSessionInfo значение new TestSession()
759 Записывает в Devices значение new List<Device>()
760 Записывает в IndexedErrors значение new Dictionary<string, IndexedError>()
761 Записывает в TestResults значение new Dictionary<string, TestResultData>()
```

<a id="sym-5997"></a>

## NewDevice

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 781 · method

```
NewDevice(string InName, string InInstance, string InInstanceLog = null)
```

AST · строки 781–786

```
783 Объявляет — Device NewItem = new Device(InName, InInstance, InInstanceLog);
784 Вызывает Devices.Add(NewItem)
785 Возвращает NewItem
```

<a id="sym-5998"></a>

## IndexTestError

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 788 · method

```
IndexTestError(string ErrorHash, string TestUID, string Message, string Tag)
```

AST · строки 788–800

```
790 Если !IndexedErrors.ContainsKey(ErrorHash)
792   Записывает в IndexedErrors[ErrorHash] значение new IndexedError(Message, Tag)
794 Иначе
794   Если IndexedErrors[ErrorHash].TestUIDs.Contains(TestUID)
797     Завершает вызов без значения
799 Вызывает IndexedErrors[ErrorHash].TestUIDs.Add(TestUID)
```

<a id="sym-5999"></a>

## GetCurrentTest

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 802 · method

```
GetCurrentTest()
```

AST · строки 802–809

```
804 Если string.IsNullOrEmpty(CurrentTestUID)
806   Выбрасывает исключение — throw new AutomationException("A test must be set to the report!");
808 Возвращает TestSessionInfo.Tests[CurrentTestUID]
```

<a id="sym-6000"></a>

## SetTest

Source/Programs/AutomationTool/Gauntlet/Framework/Utils/Gauntlet.HordeReport.cs, строка 818 · method

```
SetTest(string InName, List<string> InTags, string InSuite, List<string> InDevices, string InDateTime = null)
```

AST · строки 818–824

```
820 Объявляет — TestResult Test = TestSessionInfo.NewTestResult(InName, InTags, InSuite, TestStateType.Unknown, InDevices, InDateTime);
821 Записывает в CurrentTestUID значение Test.TestUID
823 Записывает в TestResults[Test.TestUID] значение new TestResultData(Test)
```

