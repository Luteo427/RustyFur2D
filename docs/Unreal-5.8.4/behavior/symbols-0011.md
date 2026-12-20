# Записи 10001–11000

[По модулям](README.md) · [Предыдущий том](symbols-0010.md) · [Следующий том](symbols-0012.md)

<a id="sym-10001"></a>

## TestReadIgnorePatterns_ValidPatternsAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 437 · method

```
TestReadIgnorePatterns_ValidPatternsAsync()
```

AST · строки 437–453

```
439 Объявляет — using TempWorkspace workspace = new();
440 Объявляет — FileReference file = workspace.CreatePatternFile("patterns.txt", ".*warning.*\n.*error X4000.*\n.*LNK4099.*");
443 Объявляет — LoggerCapture capture = new();
444 Объявляет — using LogEventParser parser = new(capture);
445 Операция — await parser.ReadIgnorePatternsAsync(file)
447 Вызывает Assert.AreEqual(3, parser.IgnorePatterns.Count)
449 Перебор — foreach (IgnorePatternEntry entry in parser.IgnorePatterns)
451   Вызывает Assert.AreEqual(file.FullName, entry.SourceFile)
```

<a id="sym-10002"></a>

## TestReadIgnorePatterns_CommentsAndBlankLinesAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 456 · method

```
TestReadIgnorePatterns_CommentsAndBlankLinesAsync()
```

AST · строки 456–473

```
458 Объявляет — using TempWorkspace workspace = new();
459 Объявляет — FileReference file = workspace.CreatePatternFile("patterns.txt", "# This is a comment\n" + "\n" + ".*warning.*\n" + "   # Indented comment\n" + "  \n" + ".*error.*");
467 Объявляет — LoggerCapture capture = new();
468 Объявляет — using LogEventParser parser = new(capture);
469 Операция — await parser.ReadIgnorePatternsAsync(file)
472 Вызывает Assert.AreEqual(2, parser.IgnorePatterns.Count)
```

<a id="sym-10003"></a>

## TestReadIgnorePatterns_InvalidRegexAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 476 · method

```
TestReadIgnorePatterns_InvalidRegexAsync()
```

AST · строки 476–492

```
478 Объявляет — using TempWorkspace workspace = new();
479 Объявляет — FileReference file = workspace.CreatePatternFile("patterns.txt", ".*valid_pattern.*\n" + "[invalid_unclosed_bracket\n" + ".*another_valid.*");
484 Объявляет — LoggerCapture capture = new();
485 Объявляет — using LogEventParser parser = new(capture);
486 Операция — await parser.ReadIgnorePatternsAsync(file)
489 Вызывает Assert.AreEqual(2, parser.IgnorePatterns.Count)
491 Вызывает Assert.IsTrue(capture.Events.Any(e => e.Level == LogLevel.Warning))
```

<a id="sym-10004"></a>

## TestIgnorePattern_SuppressesMatchedError

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 495 · method

```
TestIgnorePattern_SuppressesMatchedError()
```

AST · строки 495–510

```
497 Объявляет — LoggerCapture capture = new();
498 Объявляет — TestMatcher matcher = new(LogEventPriority.Highest, LogLevel.Error);
500 Область использования — using (LogEventParser parser = new(capture))
502   Вызывает parser.AddMatchers([matcher])
503   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*hello.*", RegexOptions.Compiled), "test"))
504   Вызывает parser.WriteLine(LineToLog)
508 Вызывает Assert.AreEqual(1, capture.Events.Count)
509 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10005"></a>

## TestIgnorePattern_DoesNotSuppressNonMatchingLine

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 513 · method

```
TestIgnorePattern_DoesNotSuppressNonMatchingLine()
```

AST · строки 513–528

```
515 Объявляет — LoggerCapture capture = new();
516 Объявляет — TestMatcher matcher = new(LogEventPriority.Highest, LogLevel.Error);
518 Область использования — using (LogEventParser parser = new(capture))
520   Вызывает parser.AddMatchers([matcher])
521   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*goodbye.*", RegexOptions.Compiled), "test"))
522   Вызывает parser.WriteLine(LineToLog)
526 Вызывает Assert.AreEqual(1, capture.Events.Count)
527 Вызывает Assert.AreEqual(LogLevel.Error, capture.Events[0].Level)
```

<a id="sym-10006"></a>

## TestIgnorePattern_MultiplePatterns

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 531 · method

```
TestIgnorePattern_MultiplePatterns()
```

AST · строки 531–548

```
533 Объявляет — LoggerCapture capture = new();
534 Объявляет — TestMatcher matcher = new(LogEventPriority.Highest, LogLevel.Error);
536 Область использования — using (LogEventParser parser = new(capture))
538   Вызывает parser.AddMatchers([matcher])
539   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*unrelated.*", RegexOptions.Compiled), "test"))
540   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*hello.*", RegexOptions.Compiled), "test"))
541   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*other.*", RegexOptions.Compiled), "test"))
542   Вызывает parser.WriteLine(LineToLog)
546 Вызывает Assert.AreEqual(1, capture.Events.Count)
547 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10007"></a>

## TestIgnorePattern_StructuredProperties

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 551 · method

```
TestIgnorePattern_StructuredProperties()
```

AST · строки 551–576

```
553 Объявляет — LoggerCapture capture = new();
554 Объявляет — TestMatcher matcher = new(LogEventPriority.Highest, LogLevel.Error);
556 Область использования — using (LogEventParser parser = new(capture))
558   Вызывает parser.AddMatchers([matcher])
559   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*hello.*", RegexOptions.Compiled), "/workspace/Engine/Build/Horde/IgnorePatterns.txt"))
560   Вызывает parser.WriteLine(LineToLog)
563 Вызывает Assert.AreEqual(1, capture.Events.Count)
564 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
567 Вызывает Assert.IsNotNull(capture.Events[0].Properties)
568 Объявляет — KeyValuePair<string, object?>? ignoredLineProperty = capture.Events[0].Properties?.FirstOrDefault(p => p.Key == "IgnoredLine");
569 Вызывает Assert.IsNotNull(ignoredLineProperty)
570 Объявляет — LogValue ignoredLineValue = (LogValue)ignoredLineProperty.Value.Value!;
571 Вызывает Assert.AreEqual(LogValueType.IgnoredLine, ignoredLineValue.Type)
572 Вызывает Assert.IsNotNull(ignoredLineValue.Properties)
573 Вызывает Assert.AreEqual("/workspace/Engine/Build/Horde/IgnorePatterns.txt", ignoredLineValue.Properties[new Utf8String("ignorePatternFile")]?.ToString())
574 Вызывает Assert.AreEqual(".*hello.*", ignoredLineValue.Properties[new Utf8String("ignorePattern")]?.ToString())
575 Вызывает Assert.AreEqual("Error", ignoredLineValue.Properties[new Utf8String("originalLevel")]?.ToString())
```

<a id="sym-10008"></a>

## TestIgnorePattern_RegexTimeoutHandled

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 579 · method

```
TestIgnorePattern_RegexTimeoutHandled()
```

AST · строки 579–596

```
581 Объявляет — LoggerCapture capture = new();
582 Объявляет — TestMatcher matcher = new(LogEventPriority.Highest, LogLevel.Error);
584 Область использования — using (LogEventParser parser = new(capture))
586   Вызывает parser.AddMatchers([matcher])
588   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(@"(a+)+$", RegexOptions.None, TimeSpan.FromTicks(1)), "test"))
590   Вызывает parser.WriteLine(new string('a', 50) + "!")
595 Вызывает Assert.IsTrue(capture.Events.Any(e => e.Level == LogLevel.Error))
```

<a id="sym-10009"></a>

## TestReadIgnorePatternsFromWorkspaceAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 599 · method

```
TestReadIgnorePatternsFromWorkspaceAsync()
```

AST · строки 599–610

```
601 Объявляет — using TempWorkspace workspace = new();
602 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*engine_warning.*")
603 Вызывает workspace.CreatePatternFile("MyGame/Build/Horde/IgnorePatterns.txt", ".*game_warning.*")
605 Объявляет — LoggerCapture capture = new();
606 Объявляет — using LogEventParser parser = new(capture);
607 Операция — await parser.ReadIgnorePatternsFromWorkspaceAsync(workspace.Dir)
609 Вызывает Assert.AreEqual(2, parser.IgnorePatterns.Count)
```

<a id="sym-10010"></a>

## TestReadIgnorePatternsFromWorkspace_WithRestrictedDirsAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 613 · method

```
TestReadIgnorePatternsFromWorkspace_WithRestrictedDirsAsync()
```

AST · строки 613–625

```
615 Объявляет — using TempWorkspace workspace = new();
616 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*engine.*")
617 Вызывает workspace.CreatePatternFile("Engine/Restricted/Internal/Build/Horde/IgnorePatterns.txt", ".*internal.*")
618 Вызывает workspace.CreatePatternFile("MyGame/Build/Horde/IgnorePatterns.txt", ".*game.*")
620 Объявляет — LoggerCapture capture = new();
621 Объявляет — using LogEventParser parser = new(capture);
622 Операция — await parser.ReadIgnorePatternsFromWorkspaceAsync(workspace.Dir)
624 Вызывает Assert.AreEqual(3, parser.IgnorePatterns.Count)
```

<a id="sym-10011"></a>

## TestReadIgnorePatterns_MissingAdditionalFilesAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 628 · method

```
TestReadIgnorePatterns_MissingAdditionalFilesAsync()
```

AST · строки 628–639

```
630 Объявляет — LoggerCapture capture = new();
631 Объявляет — using LogEventParser parser = new(capture);
632 Объявляет — FileReference missingFile = new(Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString("N"), "nonexistent.txt"));
633 Операция — await parser.ReadIgnorePatternsAsync([missingFile])
636 Вызывает Assert.AreEqual(0, parser.IgnorePatterns.Count)
638 Вызывает Assert.IsTrue(capture.Events.Any(e => e.Level == LogLevel.Warning))
```

<a id="sym-10012"></a>

## TestReadIgnorePatterns_AdditionalFilesLoadedAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 642 · method

```
TestReadIgnorePatterns_AdditionalFilesLoadedAsync()
```

AST · строки 642–653

```
644 Объявляет — using TempWorkspace workspace = new();
645 Объявляет — FileReference file1 = workspace.CreatePatternFile("extra/patterns1.txt", ".*pattern1.*");
646 Объявляет — FileReference file2 = workspace.CreatePatternFile("extra/patterns2.txt", ".*pattern2.*\n.*pattern3.*");
648 Объявляет — LoggerCapture capture = new();
649 Объявляет — using LogEventParser parser = new(capture);
650 Операция — await parser.ReadIgnorePatternsAsync([file1, file2])
652 Вызывает Assert.AreEqual(3, parser.IgnorePatterns.Count)
```

<a id="sym-10013"></a>

## TestReadIgnorePatterns_MixedValidAndMissingAdditionalFilesAsync

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 656 · method

```
TestReadIgnorePatterns_MixedValidAndMissingAdditionalFilesAsync()
```

AST · строки 656–669

```
658 Объявляет — using TempWorkspace workspace = new();
659 Объявляет — FileReference validFile = workspace.CreatePatternFile("extra/patterns.txt", ".*valid.*");
660 Объявляет — FileReference missingFile = new(Path.Combine(workspace.Dir.FullName, "nonexistent.txt"));
662 Объявляет — LoggerCapture capture = new();
663 Объявляет — using LogEventParser parser = new(capture);
664 Операция — await parser.ReadIgnorePatternsAsync([validFile, missingFile])
667 Вызывает Assert.AreEqual(1, parser.IgnorePatterns.Count)
668 Вызывает Assert.IsTrue(capture.Events.Any(e => e.Level == LogLevel.Warning))
```

<a id="sym-10014"></a>

## TestIgnorePattern_SuppressesStructuredJsonError

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 681 · method

```
TestIgnorePattern_SuppressesStructuredJsonError()
```

AST · строки 681–694

```
683 Объявляет — LoggerCapture capture = new();
685 Область использования — using (LogEventParser parser = new(capture))
687   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*C1234.*", RegexOptions.Compiled), "test.txt"))
688   Вызывает parser.WriteLine(JsonErrorLine)
692 Вызывает Assert.AreEqual(1, capture.Events.Count)
693 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10015"></a>

## TestIgnorePattern_SuppressesStructuredJsonWarning

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 697 · method

```
TestIgnorePattern_SuppressesStructuredJsonWarning()
```

AST · строки 697–710

```
699 Объявляет — LoggerCapture capture = new();
701 Область использования — using (LogEventParser parser = new(capture))
703   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*variable.*unused.*", RegexOptions.Compiled), "test.txt"))
704   Вызывает parser.WriteLine(JsonWarningLine)
708 Вызывает Assert.AreEqual(1, capture.Events.Count)
709 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10016"></a>

## TestIgnorePattern_DoesNotSuppressNonMatchingStructuredJsonError

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 713 · method

```
TestIgnorePattern_DoesNotSuppressNonMatchingStructuredJsonError()
```

AST · строки 713–726

```
715 Объявляет — LoggerCapture capture = new();
717 Область использования — using (LogEventParser parser = new(capture))
719   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*unrelated_pattern.*", RegexOptions.Compiled), "test.txt"))
720   Вызывает parser.WriteLine(JsonErrorLine)
724 Вызывает Assert.AreEqual(1, capture.Events.Count)
725 Вызывает Assert.AreEqual(LogLevel.Error, capture.Events[0].Level)
```

<a id="sym-10017"></a>

## TestIgnorePattern_DoesNotCheckStructuredJsonInformationEvents

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 729 · method

```
TestIgnorePattern_DoesNotCheckStructuredJsonInformationEvents()
```

AST · строки 729–743

```
731 Объявляет — LoggerCapture capture = new();
733 Область использования — using (LogEventParser parser = new(capture))
736   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*Build succeeded.*", RegexOptions.Compiled), "test.txt"))
737   Вызывает parser.WriteLine(JsonInfoLine)
741 Вызывает Assert.AreEqual(1, capture.Events.Count)
742 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10018"></a>

## TestIgnorePattern_StructuredJsonViaWriteData

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 746 · method

```
TestIgnorePattern_StructuredJsonViaWriteData()
```

AST · строки 746–761

```
748 Объявляет — LoggerCapture capture = new();
750 Область использования — using (LogEventParser parser = new(capture))
752   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*C1234.*", RegexOptions.Compiled), "test.txt"))
754   Объявляет — byte[] data = System.Text.Encoding.UTF8.GetBytes(JsonErrorLine + "\n");
755   Вызывает parser.WriteData(data)
759 Вызывает Assert.AreEqual(1, capture.Events.Count)
760 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
```

<a id="sym-10019"></a>

## TestIgnorePattern_StructuredJsonPreservesIgnoreMetadata

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 764 · method

```
TestIgnorePattern_StructuredJsonPreservesIgnoreMetadata()
```

AST · строки 764–787

```
766 Объявляет — LoggerCapture capture = new();
768 Область использования — using (LogEventParser parser = new(capture))
770   Вызывает parser.IgnorePatterns.Add(new IgnorePatternEntry(new Regex(".*C1234.*", RegexOptions.Compiled), "/workspace/Engine/Build/Horde/IgnorePatterns.txt"))
771   Вызывает parser.WriteLine(JsonErrorLine)
774 Вызывает Assert.AreEqual(1, capture.Events.Count)
775 Вызывает Assert.AreEqual(LogLevel.Information, capture.Events[0].Level)
778 Вызывает Assert.IsNotNull(capture.Events[0].Properties)
779 Объявляет — KeyValuePair<string, object?>? ignoredLineProperty = capture.Events[0].Properties?.FirstOrDefault(p => p.Key == "IgnoredLine");
780 Вызывает Assert.IsNotNull(ignoredLineProperty)
781 Объявляет — LogValue ignoredLineValue = (LogValue)ignoredLineProperty.Value.Value!;
782 Вызывает Assert.AreEqual(LogValueType.IgnoredLine, ignoredLineValue.Type)
783 Вызывает Assert.IsNotNull(ignoredLineValue.Properties)
784 Вызывает Assert.AreEqual("/workspace/Engine/Build/Horde/IgnorePatterns.txt", ignoredLineValue.Properties[new Utf8String("ignorePatternFile")]?.ToString())
785 Вызывает Assert.AreEqual(".*C1234.*", ignoredLineValue.Properties[new Utf8String("ignorePattern")]?.ToString())
786 Вызывает Assert.AreEqual("Error", ignoredLineValue.Properties[new Utf8String("originalLevel")]?.ToString())
```

<a id="sym-10020"></a>

## Log

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 800 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 800–813

```
802 Объявляет — LogEvent logEvent = LogEvent.Read(JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter).Data.Span);
803 Если logEvent.Message.StartsWith("[LogEventParser]", StringComparison.Ordinal) && logLevel == LogLevel.Trace
805   Завершает вызов без значения
808 Объявляет — KeyValuePair<string, object?>[] items = [new KeyValuePair<string, object?>(LogLineProperty, _logLineIndex)];
809 Записывает в logEvent.Properties значение (logEvent.Properties == null) ? items : Enumerable.Concat(logEvent.Properties, items)
810 Вызывает Events.Add(logEvent)
812 Операция — _logLineIndex++
```

<a id="sym-10021"></a>

## TestMatcher

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 820 · method

```
TestMatcher(LogEventPriority priority, LogLevel level, int requiredLineCount = 1)
```

Границы Ctags с фрагментами · строки 820–842

```
822 Вложенное определение — public LogEventMatch? Match(ILogCursor cursor)
837 Объявляет — public LogEventPriority Priority
837 Фрагмент с неоднозначным синтаксисом — { get; } = priority;
838 Объявляет — public LogLevel Level
838 Фрагмент с неоднозначным синтаксисом — { get; } = level;
839 Объявляет — public int MatchCalls
839 Фрагмент с неоднозначным синтаксисом — get
839 Операция — ;
839 Объявляет — private set;
839 Записывает в  значение 0
841 Вложенное определение — public string GetMatcherName() => Priority.ToString();
```

<a id="sym-10022"></a>

## TestHangingLinesMatcher

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 844 · method

```
TestHangingLinesMatcher(LogEventPriority priority, LogLevel level, int requiredLineCount = 1)
```

Границы Ctags с фрагментами · строки 844–866

```
846 Вложенное определение — public LogEventMatch? Match(ILogCursor cursor)
861 Объявляет — public LogEventPriority Priority
861 Фрагмент с неоднозначным синтаксисом — { get; } = priority;
862 Объявляет — public LogLevel Level
862 Фрагмент с неоднозначным синтаксисом — { get; } = level;
863 Объявляет — public int MatchCalls
863 Фрагмент с неоднозначным синтаксисом — get
863 Операция — ;
863 Объявляет — private set;
863 Записывает в  значение 0
865 Вложенное определение — public string GetMatcherName() => Priority.ToString();
```

<a id="sym-10023"></a>

## TempWorkspace

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 875 · method

```
TempWorkspace()
```

Границы Ctags · строки 875–879

```
877 Записывает в Dir значение new DirectoryReference(Path.Combine(Path.GetTempPath(), "HordeTest_" + Guid.NewGuid().ToString("N")))
878 Вызывает Directory.CreateDirectory(Dir.FullName)
```

<a id="sym-10024"></a>

## CreatePatternFile

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 881 · method

```
CreatePatternFile(string relativePath, string contents)
```

AST · строки 881–887

```
883 Объявляет — string fullPath = Path.Combine(Dir.FullName, relativePath);
884 Вызывает Directory.CreateDirectory(Path.GetDirectoryName(fullPath)!)
885 Вызывает File.WriteAllText(fullPath, contents)
886 Возвращает new FileReference(fullPath)
```

<a id="sym-10025"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 889 · method

```
Dispose()
```

AST · строки 889–899

```
891 Защищённый блок — try
893   Вызывает Directory.Delete(Dir.FullName, true)
895   Обработчик исключения — catch
```

<a id="sym-10026"></a>

## ToString

Source/Programs/Shared/EpicGames.Core.Tests/LogEventTests.cs, строка 21 · method

```
ToString()
```

AST · строки 21–22

```
22 Результат выражения — $"TestClass({Foo},{Bar})"
```

<a id="sym-10027"></a>

## ArgumentTests

Source/Programs/Shared/EpicGames.Core.Tests/LogEventTests.cs, строка 26 · method

```
ArgumentTests()
```

AST · строки 26–35

```
28 Объявляет — CaptureLogger logger = new();
29 Вызывает logger.LogInformation("Test {Value} {@Value}", new TestClass { Foo = 123, Bar = "456" }, new TestClass { Foo = 789, Bar = "hello" })
31 Объявляет — LogEvent logEvent = logger.Events[0];
32 Записывает в logEvent.Time значение new DateTime(2024, 1, 1)
34 Вызывает Assert.AreEqual("Test TestClass(123,456) {\"foo\":789,\"bar\":\"hello\"}", logEvent.ToString())
```

<a id="sym-10028"></a>

## RoundTripTests

Source/Programs/Shared/EpicGames.Core.Tests/LogEventTests.cs, строка 38 · method

```
RoundTripTests()
```

AST · строки 38–53

```
40 Объявляет — DateTime time = new(2024, 1, 1);
41 Объявляет — LogEvent ev = new(time, LogLevel.Information, default, "hello", null, [KeyValuePair.Create<string, object?>("foo", new LogValue(new Utf8String("type"), "text"))], null);
43 Объявляет — JsonLogEvent jev = JsonLogEvent.Parse(ev.ToJsonBytes());
44 Объявляет — string jevs = jev.ToString();
45 Вызывает Assert.AreEqual("{\"time\":\"2024-01-01T00:00:00\",\"level\":\"Information\",\"message\":\"hello\",\"properties\":{\"foo\":{\"$type\":\"type\",\"$text\":\"text\"}}}", jevs)
47 Объявляет — LogEvent ev2 = LogEvent.Read(jev.Data.Span);
48 Вызывает Assert.AreEqual(ev.ToString(), ev2.ToString())
50 Объявляет — JsonLogEvent jev2 = JsonLogEvent.Parse(ev2.ToJsonBytes());
51 Объявляет — string jevs2 = jev2.ToString();
52 Вызывает Assert.AreEqual(jevs, jevs2)
```

<a id="sym-10029"></a>

## ReadMultiSegment

Source/Programs/Shared/EpicGames.Core.Tests/LogEventTests.cs, строка 62 · method

```
ReadMultiSegment(int splitPoint)
```

AST · строки 62–77

```
64 Объявляет — string json = "{\"message\":\"hello\",\"format\":\"{Foo}\",\"properties\":{\"Foo\":{\"$type\":\"Symbol\",\"$text\":\"bar\"},\"count\":42}}";
65 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
68 Объявляет — LogEvent expected = LogEvent.Read(bytes);
71 Объявляет — ReadOnlySequence<byte> sequence = ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
72 Объявляет — Utf8JsonReader reader = new(sequence);
73 Вызывает reader.Read()
74 Объявляет — LogEvent actual = LogEvent.Read(ref reader);
76 Вызывает Assert.AreEqual(Encoding.UTF8.GetString(expected.ToJsonBytes()), Encoding.UTF8.GetString(actual.ToJsonBytes()))
```

<a id="sym-10030"></a>

## ReadMultiSegmentEscapedStrings

Source/Programs/Shared/EpicGames.Core.Tests/LogEventTests.cs, строка 83 · method

```
ReadMultiSegmentEscapedStrings(int splitPoint)
```

AST с фрагментами · строки 83–86

```
86 Объявляет — string json = """{"message":"hello","format":"{Foo}","properties":{"Foo":"line1\nline2","Bar":"say \"hi\""}}""";
```

<a id="sym-10031"></a>

## ToString

Source/Programs/Shared/EpicGames.Core.Tests/LogValueTests.cs, строка 17 · method

```
ToString()
```

AST · строки 17–17

```
17 Результат выражения — "hello"
```

<a id="sym-10032"></a>

## RenderLogValue

Source/Programs/Shared/EpicGames.Core.Tests/LogValueTests.cs, строка 20 · method

```
RenderLogValue(object value)
```

AST · строки 20–28

```
22 Объявляет — ArrayBufferWriter<byte> buffer = new();
23 Область использования — using (Utf8JsonWriter writer = new(buffer))
25   Вызывает LogValueFormatter.Format(value, writer)
27 Возвращает Encoding.UTF8.GetString(buffer.WrittenSpan)
```

<a id="sym-10033"></a>

## TaggedTypeTest

Source/Programs/Shared/EpicGames.Core.Tests/LogValueTests.cs, строка 31 · method

```
TaggedTypeTest()
```

AST · строки 31–35

```
33 Объявляет — string value = RenderLogValue(new TaggedType());
34 Вызывает Assert.AreEqual("{\"$type\":\"TaggedType\",\"$text\":\"hello\"}", value)
```

<a id="sym-10034"></a>

## LinkTest

Source/Programs/Shared/EpicGames.Core.Tests/LogValueTests.cs, строка 38 · method

```
LinkTest()
```

AST · строки 38–42

```
40 Объявляет — string value = RenderLogValue(LogValue.Link(new Uri("https://epicgames.com/"), "Epic Games"));
41 Вызывает Assert.AreEqual("{\"$type\":\"Link\",\"$text\":\"Epic Games\",\"target\":\"https://epicgames.com/\"}", value)
```

<a id="sym-10035"></a>

## SourceFile

Source/Programs/Shared/EpicGames.Core.Tests/LogValueTests.cs, строка 45 · method

```
SourceFile()
```

AST · строки 45–50

```
47 Объявляет — FileReference file = new("foo.txt");
48 Объявляет — string value = RenderLogValue(LogValue.SourceFile(file, "foo"));
49 Вызывает Assert.AreEqual(value, "{\"$type\":\"SourceFile\",\"$text\":\"foo\",\"file\":\"" + file.FullName.Replace("\\", "\\\\", StringComparison.Ordinal) + "\"}")
```

<a id="sym-10036"></a>

## TestGlobalAllocator

Source/Programs/Shared/EpicGames.Core.Tests/MemoryAllocatorTests.cs, строка 12 · method

```
TestGlobalAllocator()
```

AST · строки 12–18

```
14 Объявляет — GlobalHeapAllocator allocator = new();
16 Объявляет — using IMemoryOwner<byte> handle = allocator.Alloc(1024, null);
17 Записывает в handle.Memory.Span[0] значение 123
```

<a id="sym-10037"></a>

## TestVirtualAllocator

Source/Programs/Shared/EpicGames.Core.Tests/MemoryAllocatorTests.cs, строка 21 · method

```
TestVirtualAllocator()
```

AST · строки 21–27

```
23 Объявляет — VirtualMemoryAllocator allocator = new();
25 Объявляет — using IMemoryOwner<byte> handle = allocator.Alloc(1024, null);
26 Записывает в handle.Memory.Span[0] значение 123
```

<a id="sym-10038"></a>

## SignedIntegers

Source/Programs/Shared/EpicGames.Core.Tests/MemorySerializerTests.cs, строка 13 · method

```
SignedIntegers()
```

AST · строки 13–44

```
15 Объявляет — byte[] data;
17 Объявляет — ByteArrayBuilder writer = new();
18 Вызывает writer.WriteInt32(12345)
19 Вызывает writer.WriteInt32(-12345)
20 Вызывает writer.WriteInt8(SByte.MinValue)
21 Вызывает writer.WriteInt8(SByte.MaxValue)
22 Вызывает writer.WriteInt16(Int16.MinValue)
23 Вызывает writer.WriteInt16(Int16.MaxValue)
24 Вызывает writer.WriteInt32(Int32.MinValue)
25 Вызывает writer.WriteInt32(Int32.MaxValue)
26 Вызывает writer.WriteInt64(Int64.MinValue)
27 Вызывает writer.WriteInt64(Int64.MaxValue)
28 Записывает в data значение writer.ToByteArray()
31 Объявляет — MemoryReader reader = new(data);
32 Вызывает Assert.AreEqual(12345, reader.ReadInt32())
33 Вызывает Assert.AreEqual(-12345, reader.ReadInt32())
34 Вызывает Assert.AreEqual(SByte.MinValue, reader.ReadInt8())
35 Вызывает Assert.AreEqual(SByte.MaxValue, reader.ReadInt8())
36 Вызывает Assert.AreEqual(Int16.MinValue, reader.ReadInt16())
37 Вызывает Assert.AreEqual(Int16.MaxValue, reader.ReadInt16())
38 Вызывает Assert.AreEqual(Int32.MinValue, reader.ReadInt32())
39 Вызывает Assert.AreEqual(Int32.MaxValue, reader.ReadInt32())
40 Вызывает Assert.AreEqual(Int64.MinValue, reader.ReadInt64())
41 Вызывает Assert.AreEqual(Int64.MaxValue, reader.ReadInt64())
42 Вызывает reader.CheckEmpty()
```

<a id="sym-10039"></a>

## UnsignedIntegers

Source/Programs/Shared/EpicGames.Core.Tests/MemorySerializerTests.cs, строка 47 · method

```
UnsignedIntegers()
```

AST · строки 47–68

```
49 Объявляет — byte[] data;
51 Объявляет — ByteArrayBuilder writer = new();
52 Вызывает writer.WriteUInt32(12345)
53 Вызывает writer.WriteUInt8(Byte.MaxValue)
54 Вызывает writer.WriteUInt16(UInt16.MaxValue)
55 Вызывает writer.WriteUInt32(UInt32.MaxValue)
56 Вызывает writer.WriteUInt64(UInt64.MaxValue)
57 Записывает в data значение writer.ToByteArray()
60 Объявляет — MemoryReader reader = new(data);
61 Вызывает Assert.AreEqual(12345U, reader.ReadUInt32())
62 Вызывает Assert.AreEqual(Byte.MaxValue, reader.ReadUInt8())
63 Вызывает Assert.AreEqual(UInt16.MaxValue, reader.ReadUInt16())
64 Вызывает Assert.AreEqual(UInt32.MaxValue, reader.ReadUInt32())
65 Вызывает Assert.AreEqual(UInt64.MaxValue, reader.ReadUInt64())
66 Вызывает reader.CheckEmpty()
```

<a id="sym-10040"></a>

## TestMemory

Source/Programs/Shared/EpicGames.Core.Tests/MemorySerializerTests.cs, строка 71 · method

```
TestMemory()
```

AST · строки 71–86

```
73 Объявляет — byte[] data;
75 Объявляет — ByteArrayBuilder writer = new();
76 Вызывает writer.WriteVariableLengthBytes([1, 2, 3])
77 Вызывает writer.WriteVariableLengthBytes([4, 5, 6])
78 Записывает в data значение writer.ToByteArray()
81 Объявляет — MemoryReader reader = new(data);
82 Вызывает Assert.IsTrue(reader.ReadVariableLengthBytes().Span.SequenceEqual(new byte[] { 1, 2, 3 }))
83 Вызывает Assert.IsTrue(reader.ReadVariableLengthBytes().Span.SequenceEqual(new byte[] { 4, 5, 6 }))
84 Вызывает reader.CheckEmpty()
```

<a id="sym-10041"></a>

## TestStrings

Source/Programs/Shared/EpicGames.Core.Tests/MemorySerializerTests.cs, строка 89 · method

```
TestStrings()
```

AST · строки 89–106

```
91 Объявляет — byte[] data;
93 Объявляет — ByteArrayBuilder writer = new();
94 Вызывает writer.WriteString("hello", Encoding.UTF8)
95 Вызывает writer.WriteString("there", Encoding.Unicode)
96 Вызывает writer.WriteString("world", Encoding.UTF32)
97 Записывает в data значение writer.ToByteArray()
100 Объявляет — MemoryReader reader = new(data);
101 Вызывает Assert.AreEqual("hello", reader.ReadString(Encoding.UTF8))
102 Вызывает Assert.AreEqual("there", reader.ReadString(Encoding.Unicode))
103 Вызывает Assert.AreEqual("world", reader.ReadString(Encoding.UTF32))
104 Вызывает reader.CheckEmpty()
```

<a id="sym-10042"></a>

## Allocation

Source/Programs/Shared/EpicGames.Core.Tests/MemoryWriterTests.cs, строка 16 · method

```
Allocation(MemoryWriterTests.TestAllocator allocator, Memory<byte> memory)
```

Границы Ctags с фрагментами · строки 16–31

```
18 Объявляет — TestAllocator? _allocator = allocator;
20 Объявляет — public Memory<byte> Memory => memory;
22 Вложенное определение — public void Dispose()
```

<a id="sym-10043"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core.Tests/MemoryWriterTests.cs, строка 39 · method

```
Alloc(int size, object? tag = null)
```

AST · строки 39–44

```
41 Вызывает Interlocked.Increment(ref _allocatedCount)
42 Вызывает Interlocked.Add(ref _allocatedSize, size)
43 Возвращает new Allocation(this, new byte[size])
```

<a id="sym-10044"></a>

## RefCountedMemoryWriter

Source/Programs/Shared/EpicGames.Core.Tests/MemoryWriterTests.cs, строка 48 · method

```
RefCountedMemoryWriter()
```

AST · строки 48–63

```
50 Объявляет — TestAllocator allocator = new();
51 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
52 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
54 Область использования — using (RefCountedMemoryWriter writer = new(allocator, 4096))
56   Вызывает writer.WriteString("Hello world")
57   Вызывает Assert.IsTrue(allocator.AllocatedSize > 0)
58   Вызывает Assert.AreEqual(1, allocator.AllocatedCount)
61 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
62 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
```

<a id="sym-10045"></a>

## RefCountedMemoryWriterSequence

Source/Programs/Shared/EpicGames.Core.Tests/MemoryWriterTests.cs, строка 66 · method

```
RefCountedMemoryWriterSequence()
```

AST · строки 66–104

```
68 Объявляет — TestAllocator allocator = new();
69 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
70 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
72 Объявляет — IRefCountedHandle<ReadOnlyMemory<byte>> memory;
73 Объявляет — IRefCountedHandle<ReadOnlySequence<byte>> sequence;
75 Область использования — using (RefCountedMemoryWriter writer = new(allocator, 10))
77   Вызывает writer.WriteString("This should be written to a single buffer and the original buffer should be freed")
78   Объявляет — int allocatedSize1 = allocator.AllocatedSize;
79   Вызывает Assert.IsTrue(allocatedSize1 > 0)
80   Вызывает Assert.AreEqual(1, allocator.AllocatedCount)
82   Вызывает writer.WriteString("This should be written to a separate buffer")
83   Объявляет — int allocatedSize2 = allocator.AllocatedSize;
84   Вызывает Assert.IsTrue(allocatedSize2 > allocatedSize1)
85   Вызывает Assert.AreEqual(2, allocator.AllocatedCount)
87   Записывает в sequence значение writer.AsRefCountedSequence()
88   Вызывает Assert.AreEqual(allocatedSize2, allocator.AllocatedSize)
89   Вызывает Assert.AreEqual(2, allocator.AllocatedCount)
91   Записывает в memory значение writer.AsRefCountedMemory()
92   Вызывает Assert.IsTrue(allocator.AllocatedSize > allocatedSize2)
93   Вызывает Assert.AreEqual(3, allocator.AllocatedCount)
96 Вызывает Assert.AreEqual(3, allocator.AllocatedCount)
97 Вызывает memory.Dispose()
99 Вызывает Assert.AreEqual(2, allocator.AllocatedCount)
100 Вызывает sequence.Dispose()
102 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
103 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
```

<a id="sym-10046"></a>

## RefCountedMemoryWriterSequence2

Source/Programs/Shared/EpicGames.Core.Tests/MemoryWriterTests.cs, строка 107 · method

```
RefCountedMemoryWriterSequence2()
```

AST · строки 107–141

```
109 Объявляет — TestAllocator allocator = new();
110 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
111 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
113 Объявляет — int allocatedSize1;
114 Объявляет — IRefCountedHandle<ReadOnlySequence<byte>> sequence;
116 Область использования — using (RefCountedMemoryWriter writer = new(allocator, 10))
118   Вызывает writer.WriteString("This should be written to a single buffer and the original buffer should be freed")
119   Записывает в allocatedSize1 значение allocator.AllocatedSize
120   Вызывает Assert.IsTrue(allocatedSize1 > 0)
121   Вызывает Assert.AreEqual(1, allocator.AllocatedCount)
123   Вызывает writer.WriteString("This should be written to a separate buffer")
124   Объявляет — int allocatedSize2 = allocator.AllocatedSize;
125   Вызывает Assert.IsTrue(allocatedSize2 > allocatedSize1)
126   Вызывает Assert.AreEqual(2, allocator.AllocatedCount)
128   Записывает в sequence значение writer.AsRefCountedSequence(6, 6)
129   Вызывает Assert.AreEqual(allocatedSize2, allocator.AllocatedSize)
130   Вызывает Assert.AreEqual(2, allocator.AllocatedCount)
133 Вызывает Assert.AreEqual(allocatedSize1, allocator.AllocatedSize)
134 Вызывает Assert.AreEqual(1, allocator.AllocatedCount)
135 Вызывает Assert.AreEqual("should", Encoding.UTF8.GetString(sequence.Target.FirstSpan))
137 Вызывает sequence.Dispose()
139 Вызывает Assert.AreEqual(0, allocator.AllocatedSize)
140 Вызывает Assert.AreEqual(0, allocator.AllocatedCount)
```

<a id="sym-10047"></a>

## PrecedenceTests

Source/Programs/Shared/EpicGames.Core.Tests/SemVerTests.cs, строка 11 · method

```
PrecedenceTests()
```

AST · строки 11–22

```
13 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0") < SemVer.Parse("1.0.0"))
14 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0") > SemVer.Parse("1.0.0"))
15 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") <= SemVer.Parse("1.0.0"))
16 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") >= SemVer.Parse("1.0.0"))
17 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") == SemVer.Parse("1.0.0"))
19 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") < SemVer.Parse("2.0.0"))
20 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") < SemVer.Parse("1.2.0"))
21 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0") < SemVer.Parse("1.0.2"))
```

<a id="sym-10048"></a>

## PrereleaseTests

Source/Programs/Shared/EpicGames.Core.Tests/SemVerTests.cs, строка 25 · method

```
PrereleaseTests()
```

AST · строки 25–52

```
27 Вызывает Assert.IsTrue(SemVer.Compare(SemVer.Parse("5.1.0-19607491"), SemVer.Parse("5.1.0-19607492")) < 0)
28 Вызывает Assert.IsTrue(SemVer.Compare(SemVer.Parse("5.1.0-19607492"), SemVer.Parse("5.1.0-19607492")) == 0)
29 Вызывает Assert.IsTrue(SemVer.Compare(SemVer.Parse("5.1.0-19607493"), SemVer.Parse("5.1.0-19607492")) > 0)
31 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-123") < SemVer.Parse("1.0.0-124"))
32 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-124") > SemVer.Parse("1.0.0-123"))
34 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-1230") > SemVer.Parse("1.0.0-122"))
35 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-122") < SemVer.Parse("1.0.0-1230"))
37 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-alpha") < SemVer.Parse("1.0.0-alpha.1"))
38 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-alpha.1") < SemVer.Parse("1.0.0-alpha.beta"))
39 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-alpha.beta") < SemVer.Parse("1.0.0-beta"))
40 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-beta") < SemVer.Parse("1.0.0-beta.2"))
41 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-beta.2") < SemVer.Parse("1.0.0-beta.11"))
42 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-beta.11") < SemVer.Parse("1.0.0-rc.1"))
43 Вызывает Assert.IsTrue(SemVer.Parse("1.0.0-rc.1") < SemVer.Parse("1.0.0"))
45 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-alpha") > SemVer.Parse("1.0.0-alpha.1"))
46 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-alpha.1") > SemVer.Parse("1.0.0-alpha.beta"))
47 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-alpha.beta") > SemVer.Parse("1.0.0-beta"))
48 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-beta") > SemVer.Parse("1.0.0-beta.2"))
49 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-beta.2") > SemVer.Parse("1.0.0-beta.11"))
50 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-beta.11") > SemVer.Parse("1.0.0-rc.1"))
51 Вызывает Assert.IsFalse(SemVer.Parse("1.0.0-rc.1") > SemVer.Parse("1.0.0"))
```

<a id="sym-10049"></a>

## JsonConverterMultiSegment

Source/Programs/Shared/EpicGames.Core.Tests/Sha1HashTests.cs, строка 20 · method

```
JsonConverterMultiSegment(int splitPoint)
```

AST · строки 20–30

```
22 Объявляет — string json = $"\"{s_testHash}\"";
23 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
24 Объявляет — ReadOnlySequence<byte> sequence = ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
26 Объявляет — Utf8JsonReader reader = new(sequence);
27 Вызывает reader.Read()
28 Объявляет — Sha1Hash result = JsonSerializer.Deserialize<Sha1Hash>(ref reader);
29 Вызывает Assert.AreEqual(s_testHash, result)
```

<a id="sym-10050"></a>

## AcquiringGlobalMutexSynchronouslyBlocksCorrectlyAsync

Source/Programs/Shared/EpicGames.Core.Tests/SingleInstanceMutexTests.cs, строка 15 · method

```
AcquiringGlobalMutexSynchronouslyBlocksCorrectlyAsync()
```

AST · строки 15–48

```
17 Объявляет — const string MutexName = "EpicGames.Build.Tests.UnitTestMutex0";
18 Объявляет — IDisposable? mutex1 = SingleInstanceMutex.Acquire(MutexName);
20 Защищённый блок — try
22   Объявляет — Task mutex2Task = Task.Run(() => { using IDisposable mutex2 = SingleInstanceMutex.Acquire(MutexName); }, TestContext.CancellationToken);
28   Объявляет — Task delayTask = Task.Delay(200, TestContext.CancellationToken);
29   Объявляет — Task finishedTask = await Task.WhenAny(mutex2Task, delayTask);
31   Вызывает Assert.AreSame(delayTask, finishedTask)
34   Вызывает mutex1.Dispose()
35   Записывает в mutex1 значение null
37   Записывает в delayTask значение Task.Delay(200, TestContext.CancellationToken)
38   Записывает в finishedTask значение await Task.WhenAny(mutex2Task, delayTask)
39   Операция — await finishedTask
42   Вызывает Assert.AreSame(mutex2Task, finishedTask)
44 finally
46   Вызывает mutex1?.Dispose()
```

<a id="sym-10051"></a>

## AcquiringGlobalMutexAsynchronouslyBlocksCorrectlyAsync

Source/Programs/Shared/EpicGames.Core.Tests/SingleInstanceMutexTests.cs, строка 52 · method

```
AcquiringGlobalMutexAsynchronouslyBlocksCorrectlyAsync()
```

AST · строки 52–84

```
54 Объявляет — const string MutexName = "EpicGames.Build.Tests.UnitTestMutex1";
55 Объявляет — IDisposable? mutex1 = await SingleInstanceMutex.AcquireAsync(MutexName, TestContext.CancellationToken);
57 Защищённый блок — try
59   Объявляет — Task<IDisposable> mutex2Task = SingleInstanceMutex.AcquireAsync(MutexName, TestContext.CancellationToken);
62   Объявляет — Task delayTask = Task.Delay(200, TestContext.CancellationToken);
63   Объявляет — Task finishedTask = await Task.WhenAny(mutex2Task, delayTask);
65   Вызывает Assert.AreSame(delayTask, finishedTask)
68   Вызывает mutex1.Dispose()
69   Записывает в mutex1 значение null
71   Записывает в delayTask значение Task.Delay(200, TestContext.CancellationToken)
72   Записывает в finishedTask значение await Task.WhenAny(mutex2Task, delayTask)
73   Операция — await finishedTask
76   Вызывает Assert.AreSame(mutex2Task, finishedTask)
78   Вызывает (await mutex2Task).Dispose()
80 finally
82   Вызывает mutex1?.Dispose()
```

<a id="sym-10052"></a>

## AcquiringGlobalMutexAsynchronouslyCancelsCorrectlyAsync

Source/Programs/Shared/EpicGames.Core.Tests/SingleInstanceMutexTests.cs, строка 87 · method

```
AcquiringGlobalMutexAsynchronouslyCancelsCorrectlyAsync()
```

AST · строки 87–120

```
89 Объявляет — const string MutexName = "EpicGames.Build.Tests.UnitTestMutex2";
90 Объявляет — IDisposable? mutex1 = await SingleInstanceMutex.AcquireAsync(MutexName, TestContext.CancellationToken);
92 Защищённый блок — try
94   Область использования — using (CancellationTokenSource cancellationTokenSource = new())
96     Объявляет — Task mutex2Task = SingleInstanceMutex.AcquireAsync(MutexName, cancellationTokenSource.Token);
99     Объявляет — Task delayTask = Task.Delay(200, TestContext.CancellationToken);
100     Объявляет — Task finishedTask = await Task.WhenAny(mutex2Task, delayTask);
102     Вызывает Assert.AreSame(delayTask, finishedTask)
104     Операция — await cancellationTokenSource.CancelAsync()
106     Операция — await Assert.ThrowsAsync<OperationCanceledException>(async () => await mutex2Task)
109     Вызывает mutex1.Dispose()
110     Записывает в mutex1 значение null
113     Записывает в mutex1 значение await SingleInstanceMutex.AcquireAsync(MutexName, TestContext.CancellationToken)
116 finally
118   Вызывает mutex1?.Dispose()
```

<a id="sym-10053"></a>

## TryAcquiringGlobalMutex

Source/Programs/Shared/EpicGames.Core.Tests/SingleInstanceMutexTests.cs, строка 123 · method

```
TryAcquiringGlobalMutex()
```

AST · строки 123–144

```
125 Объявляет — const string MutexName = "EpicGames.Build.Tests.UnitTestMutex3";
126 Объявляет — IDisposable? mutex1 = null;
127 Объявляет — IDisposable? mutex2 = null;
129 Защищённый блок — try
131   Объявляет — bool didAcquire = SingleInstanceMutex.TryAcquire(MutexName, out mutex1);
132   Вызывает Assert.IsTrue(didAcquire)
133   Вызывает Assert.IsNotNull(mutex1)
135   Записывает в didAcquire значение SingleInstanceMutex.TryAcquire(MutexName, out mutex2)
136   Вызывает Assert.IsFalse(didAcquire)
137   Вызывает Assert.IsNull(mutex2)
139 finally
141   Вызывает mutex1?.Dispose()
142   Вызывает mutex2?.Dispose()
```

<a id="sym-10054"></a>

## TasksAreExecutedOnTheSameThreadInOrderAsync

Source/Programs/Shared/EpicGames.Core.Tests/SingleThreadTaskSchedulerTests.cs, строка 17 · method

```
TasksAreExecutedOnTheSameThreadInOrderAsync()
```

AST · строки 17–52

```
19 Объявляет — using SingleThreadTaskScheduler scheduler = new();
21 Объявляет — const int NumTasksToRun = 10;
22 Объявляет — ConcurrentQueue<int> threadIDs = [];
23 Объявляет — ConcurrentQueue<int> taskIDs = [];
24 Объявляет — ConcurrentQueue<long> timestamps = [];
25 Объявляет — Task[] tasks = new Task[NumTasksToRun];
27 Цикл — for (int i = 0; i < NumTasksToRun; ++i)
29   Объявляет — int taskID = i;
30   Записывает в tasks[i] значение Task.Factory.StartNew(() => { threadIDs.Enqueue(Environment.CurrentManagedThreadId); taskIDs.Enqueue(taskID); timestamps.Enqueue(Stopwatch.GetTimestamp()); // Sleep for just long enough to not be instantaneous. Thread.Sleep(1); timestamps.Enqueue(Stopwatch.GetTimestamp()); }, CancellationToken.None, TaskCreationOptions.None, scheduler)
44 Операция — await Task.WhenAll(tasks)
47 Вызывает Assert.AreEqual(1, threadIDs.Distinct().Count())
49 Вызывает CollectionAssert.AreEqual(Enumerable.Range(0, NumTasksToRun).ToList(), taskIDs)
51 Вызывает CollectionAssert.AreEqual(timestamps.OrderBy(x => x).ToList(), timestamps)
```

<a id="sym-10055"></a>

## GetLogicalProcessorCount_ReturnsPositiveValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 14 · method

```
GetLogicalProcessorCount_ReturnsPositiveValue()
```

AST · строки 14–18

```
16 Объявляет — int count = SystemUtils.GetLogicalProcessorCount();
17 Вызывает Assert.IsGreaterThan(0, count, $"Expected logical processor count > 0, got {count}")
```

<a id="sym-10056"></a>

## GetLogicalProcessorCount_AtLeastEnvironmentProcessorCount

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 21 · method

```
GetLogicalProcessorCount_AtLeastEnvironmentProcessorCount()
```

AST · строки 21–32

```
23 Если !OperatingSystem.IsWindows()
25   Завершает вызов без значения
30 Объявляет — int count = SystemUtils.GetLogicalProcessorCount();
31 Вызывает Assert.IsGreaterThanOrEqualTo(Environment.ProcessorCount, count, $"Expected >= Environment.ProcessorCount ({Environment.ProcessorCount}), got {count}")
```

<a id="sym-10057"></a>

## GetPhysicalProcessorCount_ReturnsValidSentinelOrPositiveValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 39 · method

```
GetPhysicalProcessorCount_ReturnsValidSentinelOrPositiveValue()
```

AST · строки 39–43

```
41 Объявляет — int count = SystemUtils.GetPhysicalProcessorCount();
42 Вызывает Assert.IsGreaterThan(0, count, $"Expected positive count, got {count}")
```

<a id="sym-10058"></a>

## GetPhysicalProcessorCount_DoesNotExceedLogicalCount

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 46 · method

```
GetPhysicalProcessorCount_DoesNotExceedLogicalCount()
```

AST · строки 46–51

```
48 Объявляет — int physical = SystemUtils.GetPhysicalProcessorCount();
49 Объявляет — int logical = SystemUtils.GetLogicalProcessorCount();
50 Вызывает Assert.IsLessThanOrEqualTo(logical, physical, $"Physical core count ({physical}) must not exceed logical core count ({logical})")
```

<a id="sym-10059"></a>

## IsAsymmetricalProcessor_FalseWhenPhysicalEqualsLogical

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 58 · method

```
IsAsymmetricalProcessor_FalseWhenPhysicalEqualsLogical()
```

AST · строки 58–66

```
60 Объявляет — int physical = SystemUtils.GetPhysicalProcessorCount();
61 Объявляет — int logical = SystemUtils.GetLogicalProcessorCount();
62 Если physical == logical
64   Вызывает Assert.IsFalse(SystemUtils.IsAsymmetricalProcessor(), $"Expected false when physical ({physical}) == logical ({logical})")
```

<a id="sym-10060"></a>

## IsAsymmetricalProcessor_FalseWhenPhysicalIsHalfLogical

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 69 · method

```
IsAsymmetricalProcessor_FalseWhenPhysicalIsHalfLogical()
```

AST · строки 69–77

```
71 Объявляет — int physical = SystemUtils.GetPhysicalProcessorCount();
72 Объявляет — int logical = SystemUtils.GetLogicalProcessorCount();
73 Если logical == physical * 2
75   Вызывает Assert.IsFalse(SystemUtils.IsAsymmetricalProcessor(), $"Expected false for symmetric HT setup: physical={physical}, logical={logical}")
```

<a id="sym-10061"></a>

## GetTotalSystemMemoryBytes_ReturnsPositiveValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 84 · method

```
GetTotalSystemMemoryBytes_ReturnsPositiveValue()
```

AST · строки 84–88

```
86 Объявляет — long bytes = SystemUtils.GetTotalSystemMemoryBytes();
87 Вызывает Assert.IsGreaterThan(0, bytes, $"Expected total system memory > 0, got {bytes}")
```

<a id="sym-10062"></a>

## GetAvailableMemoryBytes_ReturnsValidValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 95 · method

```
GetAvailableMemoryBytes_ReturnsValidValue()
```

AST · строки 95–100

```
97 Вызывает GC.Collect()
98 Объявляет — long bytes = SystemUtils.GetAvailableMemoryBytes();
99 Вызывает Assert.IsGreaterThan(0, bytes, $"Expected available memory > 0 after GC.Collect(), got {bytes}")
```

<a id="sym-10063"></a>

## GetAvailableMemoryBytes_NotGreaterThanTotal

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 103 · method

```
GetAvailableMemoryBytes_NotGreaterThanTotal()
```

AST · строки 103–109

```
105 Вызывает GC.Collect()
106 Объявляет — long available = SystemUtils.GetAvailableMemoryBytes();
107 Объявляет — long total = SystemUtils.GetTotalSystemMemoryBytes();
108 Вызывает Assert.IsLessThanOrEqualTo(total, available, $"Available ({available}) must not exceed total ({total})")
```

<a id="sym-10064"></a>

## GetFreeMemoryBytes_ReturnsValidValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 116 · method

```
GetFreeMemoryBytes_ReturnsValidValue()
```

AST · строки 116–121

```
118 Вызывает GC.Collect()
119 Объявляет — long bytes = SystemUtils.GetFreeMemoryBytes();
120 Вызывает Assert.IsGreaterThanOrEqualTo(0, bytes, $"Expected free memory >= 0 after GC.Collect(), got {bytes}")
```

<a id="sym-10065"></a>

## GetFreeMemoryBytes_NotGreaterThanTotal

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 124 · method

```
GetFreeMemoryBytes_NotGreaterThanTotal()
```

AST · строки 124–130

```
126 Вызывает GC.Collect()
127 Объявляет — long free = SystemUtils.GetFreeMemoryBytes();
128 Объявляет — long total = SystemUtils.GetTotalSystemMemoryBytes();
129 Вызывает Assert.IsLessThanOrEqualTo(total, free, $"Free ({free}) must not exceed total ({total})")
```

<a id="sym-10066"></a>

## GetCurrentCommittedMemoryBytes_ReturnsPositiveValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 137 · method

```
GetCurrentCommittedMemoryBytes_ReturnsPositiveValue()
```

AST · строки 137–141

```
139 Объявляет — long bytes = SystemUtils.GetCurrentCommittedMemoryBytes();
140 Вызывает Assert.IsGreaterThan(0, bytes, $"Expected current committed memory > 0, got {bytes}")
```

<a id="sym-10067"></a>

## GetCurrentCommittedMemoryBytes_NotGreaterThanMax

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 144 · method

```
GetCurrentCommittedMemoryBytes_NotGreaterThanMax()
```

AST · строки 144–152

```
146 Объявляет — long current = SystemUtils.GetCurrentCommittedMemoryBytes();
147 Объявляет — long max = SystemUtils.GetMaxCommittedMemoryBytes();
148 Если current >= 0 && max >= 0
150   Вызывает Assert.IsLessThanOrEqualTo(max, current, $"Current committed ({current}) must not exceed max committed ({max})")
```

<a id="sym-10068"></a>

## GetMaxCommittedMemoryBytes_ReturnsPositiveValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 159 · method

```
GetMaxCommittedMemoryBytes_ReturnsPositiveValue()
```

AST · строки 159–163

```
161 Объявляет — long bytes = SystemUtils.GetMaxCommittedMemoryBytes();
162 Вызывает Assert.IsGreaterThan(0, bytes, $"Expected max committed memory > 0, got {bytes}")
```

<a id="sym-10069"></a>

## GetMaxCommittedMemoryBytes_AtLeastTotalSystemMemory

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 166 · method

```
GetMaxCommittedMemoryBytes_AtLeastTotalSystemMemory()
```

AST · строки 166–180

```
168 Если !OperatingSystem.IsWindows()
170   Завершает вызов без значения
173 Объявляет — long max = SystemUtils.GetMaxCommittedMemoryBytes();
174 Объявляет — long total = SystemUtils.GetTotalSystemMemoryBytes();
175 Если max >= 0 && total > 0
178   Вызывает Assert.IsGreaterThanOrEqualTo(total, max, $"Max committed ({max}) should be >= total physical memory ({total})")
```

<a id="sym-10070"></a>

## GetTotalCpuUtilization_ReturnsValidValue

Source/Programs/Shared/EpicGames.Core.Tests/SystemUtilsTests.cs, строка 187 · method

```
GetTotalCpuUtilization_ReturnsValidValue()
```

AST · строки 187–196

```
189 Если OperatingSystem.IsWindows()
191   Объявляет — bool success = SystemUtils.GetTotalCpuUtilization(out float utilization);
192   Вызывает Assert.IsTrue(success, "Expected GetTotalCpuUtilization to return true on Windows")
193   Вызывает Assert.IsGreaterThanOrEqualTo(0.0f, utilization, $"Expected utilization in [0, 100], got {utilization}")
194   Вызывает Assert.IsLessThanOrEqualTo(100.0f, utilization, $"Expected utilization in [0, 100], got {utilization}")
```

<a id="sym-10071"></a>

## TestVarInt

Source/Programs/Shared/EpicGames.Core.Tests/VarIntTests.cs, строка 11 · method

```
TestVarInt()
```

AST · строки 11–24

```
13 Объявляет — byte[] buffer = new byte[20];
15 Объявляет — int length = VarInt.WriteUnsigned(buffer, -1);
16 Вызывает Assert.AreEqual(9, length)
17 Вызывает Assert.AreEqual(9, VarInt.MeasureUnsigned(-1))
19 Вызывает Assert.AreEqual(9, VarInt.Measure(buffer))
20 Объявляет — int value = (int)(long)VarInt.ReadUnsigned(buffer, out int bytesRead);
21 Вызывает Assert.AreEqual(9, bytesRead)
23 Вызывает Assert.AreEqual(-1, value)
```

<a id="sym-10072"></a>

## AppContainerException

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 20 · method

```
AppContainerException(string? message)
```

Границы Ctags · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-10073"></a>

## AppContainerException

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 25 · method

```
AppContainerException(string? message, Exception? innerException)
```

Границы Ctags · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-10074"></a>

## FreeSid

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 73 · method

```
FreeSid(IntPtr pSid)
```

Явное объявление · строки 73–73

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10075"></a>

## ConvertSidToStringSid

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 76 · method

```
ConvertSidToStringSid(IntPtr pSid, out IntPtr ptrSid)
```

Явное объявление · строки 76–76

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10076"></a>

## DeleteProcThreadAttributeList

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 79 · method

```
DeleteProcThreadAttributeList(IntPtr lpAttributeList)
```

Явное объявление · строки 79–79

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10077"></a>

## LocalFree

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 82 · method

```
LocalFree(IntPtr hMem)
```

Явное объявление · строки 82–82

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10078"></a>

## UpdateProcThreadAttribute

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 86 · method

```
UpdateProcThreadAttribute( IntPtr lpAttributeList, uint dwFlags, IntPtr attribute, IntPtr lpValue, IntPtr cbSize, IntPtr lpPreviousValue, IntPtr lpReturnSize)
```

Явное объявление · строки 86–86

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10079"></a>

## InitializeProcThreadAttributeList

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 97 · method

```
InitializeProcThreadAttributeList( IntPtr lpAttributeList, int dwAttributeCount, int dwFlags, ref IntPtr lpSize)
```

Явное объявление · строки 97–97

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10080"></a>

## CreateAppContainerProfile

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 104 · method

```
CreateAppContainerProfile( [MarshalAs(UnmanagedType.LPWStr)] string pszAppContainerName, [MarshalAs(UnmanagedType.LPWStr)] string pszDisplayName, [MarshalAs(UnmanagedType.LPWStr)] string pszDescription, [In] SID_AND_ATTRIBUTES[] pCapabilities, uint dwCapabilityCount, out IntPtr ppSidAppContainerSid)
```

Явное объявление · строки 104–104

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10081"></a>

## GetAppContainerFolderPath

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 113 · method

```
GetAppContainerFolderPath( [MarshalAs(UnmanagedType.LPWStr)] string pszAppContainerSid, [MarshalAs(UnmanagedType.LPWStr)] out string ppszPath)
```

Явное объявление · строки 113–113

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10082"></a>

## DeleteAppContainerProfile

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 118 · method

```
DeleteAppContainerProfile([MarshalAs(UnmanagedType.LPWStr)] string pszAppContainerName)
```

Явное объявление · строки 118–118

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10083"></a>

## DeriveAppContainerSidFromAppContainerName

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 121 · method

```
DeriveAppContainerSidFromAppContainerName([MarshalAs(UnmanagedType.LPWStr)] string pszAppContainerName, out IntPtr ppsidAppContainerSid)
```

Явное объявление · строки 121–121

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10084"></a>

## ManagedConvertSidToStringSid

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 123 · method

```
ManagedConvertSidToStringSid(IntPtr sid)
```

AST · строки 123–143

```
125 Объявляет — IntPtr sidStringPtr = IntPtr.Zero;
126 Защищённый блок — try
128   Если !ConvertSidToStringSid(sid, out sidStringPtr)
130     Выбрасывает исключение — throw new AppContainerException("Failed converting SID to string SID", new Win32Exception());
133   Объявляет — string? sidString = Marshal.PtrToStringAuto(sidStringPtr);
134   Возвращает sidString ?? throw new AppContainerException("Failed converting string pointer")
136 finally
138   Если sidStringPtr != IntPtr.Zero
140     Вызывает LocalFree(sidStringPtr)
```

<a id="sym-10085"></a>

## HResultFromWin32

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 145 · method

```
HResultFromWin32(uint errorCode)
```

AST · строки 145–153

```
147 Объявляет — const int FacilityWin32 = 7;
148 Если errorCode <= 0
150   Возвращает (HRESULT)errorCode
152 Возвращает (HRESULT)((errorCode & 0x0000FFFF) | (FacilityWin32 << 16) | 0x80000000)
```

<a id="sym-10086"></a>

## AppContainer

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 166 · method

```
AppContainer(string containerName, IntPtr sid)
```

Границы Ctags · строки 166–170

```
168 Записывает в ContainerName значение containerName
169 Записывает в _sid значение sid
```

<a id="sym-10087"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 173 · method

```
Dispose()
```

AST · строки 173–190

```
175 Если !_isDisposed
177   Если _sid != IntPtr.Zero
179     Вызывает FreeSid(_sid)
182   Если _attribList != IntPtr.Zero
184     Вызывает DeleteProcThreadAttributeList(_attribList)
187   Вызывает GC.SuppressFinalize(this)
188   Записывает в _isDisposed значение true
```

<a id="sym-10088"></a>

## Create

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 201 · method

```
Create(string containerName, string displayName, string description, bool errorIfExists = false)
```

AST · строки 201–216

```
203 Объявляет — HRESULT res = CreateAppContainerProfile(containerName, displayName, description, null!, 0, out IntPtr sid);
204 Если !errorIfExists && res == HResultFromWin32((uint)Win32Error.ERROR_ALREADY_EXISTS)
206   Записывает в res значение DeriveAppContainerSidFromAppContainerName(containerName, out sid)
209 Если res != HRESULT.S_OK
211   Вызывает FreeSid(sid)
212   Выбрасывает исключение — throw new AppContainerException($"Unable to create AppContainer profile '{containerName}. Error: {res}");
215 Возвращает new AppContainer(containerName, sid)
```

<a id="sym-10089"></a>

## Delete

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 223 · method

```
Delete(string containerName)
```

AST · строки 223–230

```
225 Объявляет — HRESULT res = DeleteAppContainerProfile(containerName);
226 Если res != HRESULT.S_OK
228   Выбрасывает исключение — throw new AppContainerException($"Unable to delete AppContainer profile '{containerName}. Error: {res}");
```

<a id="sym-10090"></a>

## GetFolderPath

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 237 · method

```
GetFolderPath()
```

AST · строки 237–247

```
239 Объявляет — string sidString = ManagedConvertSidToStringSid(_sid);
240 Объявляет — HRESULT res = GetAppContainerFolderPath(sidString, out string folderPath);
241 Если res != HRESULT.S_OK
243   Выбрасывает исключение — throw new Exception("Unable to get AppContainer folder path. Error: " + res, new Win32Exception());
246 Возвращает new DirectoryInfo(folderPath)
```

<a id="sym-10091"></a>

## AddDirectoryAccess

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 254 · method

```
AddDirectoryAccess(DirectoryInfo dirInfo, FileSystemRights rights)
```

AST · строки 254–263

```
256 Объявляет — AccessControlType controlType = AccessControlType.Allow;
257 Объявляет — DirectorySecurity dirSecurity = dirInfo.GetAccessControl();
258 Объявляет — SecurityIdentifier sid = new(_sid);
259 Объявляет — const InheritanceFlags InheritanceFlags = InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit;
261 Вызывает dirSecurity.AddAccessRule(new FileSystemAccessRule(sid, rights, InheritanceFlags, PropagationFlags.None, controlType))
262 Вызывает dirInfo.SetAccessControl(dirSecurity)
```

<a id="sym-10092"></a>

## GetAttributeList

Source/Programs/Shared/EpicGames.Core/AppContainer.cs, строка 270 · method

```
GetAttributeList()
```

AST · строки 270–312

```
272 Если _attribList != IntPtr.Zero
274   Возвращает _attribList
277 Объявляет — SECURITY_CAPABILITIES securityCapabilities = new() { AppContainerSid = _sid, Capabilities = IntPtr.Zero, CapabilityCount = 0, Reserved = 0 };
278 Объявляет — IntPtr lpSize = IntPtr.Zero;
280 Объявляет — bool isSuccess = InitializeProcThreadAttributeList(IntPtr.Zero, 1, 0, ref lpSize);
281 Если isSuccess || lpSize == IntPtr.Zero
283   Выбрасывает исключение — throw new Exception("Unable to initialize thread attribute list size", new Win32Exception());
286 Объявляет — IntPtr attribList = Marshal.AllocHGlobal(lpSize);
287 Записывает в isSuccess значение InitializeProcThreadAttributeList(attribList, 1, 0, ref lpSize)
288 Если !isSuccess
290   Выбрасывает исключение — throw new Exception("Unable to initialize thread attribute list", new Win32Exception());
293 Объявляет — IntPtr scPtr = Marshal.AllocHGlobal(Marshal.SizeOf(securityCapabilities));
294 Вызывает Marshal.StructureToPtr(securityCapabilities, scPtr, false)
296 Записывает в isSuccess значение UpdateProcThreadAttribute( attribList, 0, (IntPtr)PROC_THREAD_ATTRIBUTES.PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, scPtr, (IntPtr)Marshal.SizeOf(securityCapabilities), IntPtr.Zero, IntPtr.Zero)
305 Если !isSuccess
307   Выбрасывает исключение — throw new Exception("Unable to update thread attribute list", new Win32Exception());
310 Записывает в _attribList значение attribList
311 Возвращает attribList
```

<a id="sym-10093"></a>

## ConvertAll

Source/Programs/Shared/EpicGames.Core/ArrayExtensions.cs, строка 20 · method

```
ConvertAll(this TIn[] input, Func<TIn, TOut> func)
```

AST · строки 20–28

```
22 Объявляет — TOut[] output = new TOut[input.Length];
23 Цикл — for (int idx = 0; idx < input.Length; idx++)
25   Записывает в output[idx] значение func(input[idx])
27 Возвращает output
```

<a id="sym-10094"></a>

## GetOriginalLocation

Source/Programs/Shared/EpicGames.Core/AssemblyUtils.cs, строка 23 · method

```
GetOriginalLocation(this Assembly thisAssembly)
```

AST · строки 23–26

```
25 Возвращает new Uri(thisAssembly.Location).LocalPath
```

<a id="sym-10095"></a>

## InstallRecursiveAssemblyResolver

Source/Programs/Shared/EpicGames.Core/AssemblyUtils.cs, строка 37 · method

```
InstallRecursiveAssemblyResolver(string rootDirectory)
```

AST · строки 37–47

```
39 Если Directory.Exists(rootDirectory)
42   Перебор — foreach (string discoveredAssembly in Directory.EnumerateFiles(rootDirectory, "*.dll", SearchOption.AllDirectories))
44     Вызывает AddFileToAssemblyCache(discoveredAssembly)
```

<a id="sym-10096"></a>

## AddFileToAssemblyCache

Source/Programs/Shared/EpicGames.Core/AssemblyUtils.cs, строка 53 · method

```
AddFileToAssemblyCache(string assemblyPath)
```

AST · строки 53–82

```
56 Объявляет — string? directory = Path.GetFileName(Path.GetDirectoryName(assemblyPath));
57 Если !String.IsNullOrEmpty(directory) && (directory == "ref" | directory == "refint")
59   Завершает вызов без значения
62 Объявляет — string assemblyName = Path.GetFileNameWithoutExtension(assemblyPath);
63 Объявляет — DateTime assemblyLastWriteTime = File.GetLastWriteTimeUtc(assemblyPath);
64 Под блокировкой — lock (s_assemblyLocationCache)
66   Если !s_assemblyLocationCache.TryAdd(assemblyName, assemblyPath)
69     Если assemblyLastWriteTime > s_assemblyWriteTimes[assemblyName]
71       Записывает в s_assemblyLocationCache[assemblyName] значение assemblyPath
72       Записывает в s_assemblyWriteTimes[assemblyName] значение assemblyLastWriteTime
76   Иначе
77     Вызывает s_assemblyWriteTimes.Add(assemblyName, assemblyLastWriteTime)
81 Вызывает AddAssemblyCacheResolverIfNecessary()
```

<a id="sym-10097"></a>

## AddAssemblyCacheResolverIfNecessary

Source/Programs/Shared/EpicGames.Core/AssemblyUtils.cs, строка 84 · method

```
AddAssemblyCacheResolverIfNecessary()
```

AST · строки 84–115

```
86 Если !s_addedToAssemblyResolver
88   Обновляет AppDomain.CurrentDomain.AssemblyResolve операцией += с (sender, args) => { // Name is fully qualified assembly definition - e.g. "p4dn, Version=1.0.0.0, Culture=neutral, PublicKeyToken=ff968dc1933aba6f" string assemblyName = args.Name!.Split(',')[0]; lock (s_assemblyLocationCache) { if (s_assemblyLocationCache.TryGetValue(assemblyName, out string? assemblyLocation)) { // We have this assembly in our folder. if (File.Exists(assemblyLocation)) { // The assembly still exists, so load it into the default, shared context, so we only get one version of the assembly. return AssemblyLoadContext.Default.LoadFromAssemblyPath(assemblyLocation); } else { // The assembly no longer exists on disk, so remove it from our cache. s_assemblyLocationCache.Remove(assemblyName); } } } return null; }
113   Записывает в s_addedToAssemblyResolver значение true
```

<a id="sym-10098"></a>

## Set

Source/Programs/Shared/EpicGames.Core/AsyncEvent.cs, строка 21 · method

```
Set()
```

AST · строки 21–21

```
21 Результат выражения — Pulse()
```

<a id="sym-10099"></a>

## Pulse

Source/Programs/Shared/EpicGames.Core/AsyncEvent.cs, строка 26 · method

```
Pulse()
```

AST · строки 26–42

```
28 Цикл — for (; ; )
30   Объявляет — TaskCompletionSource<bool> prevSource = _source;
31   Если prevSource.Task.IsCompleted
34     Выходит из ближайшего цикла или switch — break;
36   Если Interlocked.CompareExchange(ref _source, new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously), prevSource) == prevSource
38     Вызывает prevSource.TrySetResult(true)
39     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-10100"></a>

## Reset

Source/Programs/Shared/EpicGames.Core/AsyncEvent.cs, строка 47 · method

```
Reset()
```

AST · строки 47–61

```
49 Цикл — for (; ; )
51   Объявляет — TaskCompletionSource<bool> prevSource = _source;
52   Если !prevSource.Task.IsCompleted
54     Выходит из ближайшего цикла или switch — break;
56   Иначе
56     Если Interlocked.CompareExchange(ref _source, new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously), prevSource) == prevSource
58       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-10101"></a>

## Latch

Source/Programs/Shared/EpicGames.Core/AsyncEvent.cs, строка 66 · method

```
Latch()
```

AST · строки 66–69

```
68 Вызывает _source.TrySetResult(true)
```

<a id="sym-10102"></a>

## IsSet

Source/Programs/Shared/EpicGames.Core/AsyncEvent.cs, строка 75 · method

```
IsSet()
```

AST · строки 75–78

```
77 Возвращает _source.Task.IsCompleted
```

<a id="sym-10103"></a>

## AsyncPipeline

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 31 · method

```
AsyncPipeline(CancellationToken cancellationToken)
```

Границы Ctags · строки 31–36

```
33 Записывает в _tasks значение []
34 Записывает в _cancellationToken значение cancellationToken
35 Записывает в _cancellationSource значение CancellationTokenSource.CreateLinkedTokenSource(cancellationToken)
```

<a id="sym-10104"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 39 · method

```
DisposeAsync()
```

AST · строки 39–64

```
41 Если _cancellationSource != null
43   Операция — await _cancellationSource.CancelAsync()
46 Если _tasks.Count > 0
48   Защищённый блок — try
50     Операция — await Task.WhenAll(_tasks)
52     Обработчик исключения — catch (OperationCanceledException)
56   Вызывает _tasks.Clear()
59 Если _cancellationSource != null
61   Вызывает _cancellationSource.Dispose()
62   Записывает в _cancellationSource значение null!
```

<a id="sym-10105"></a>

## AddTask

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 70 · method

```
AddTask(Func<CancellationToken, Task> taskFunc)
```

AST · строки 70–75

```
72 Объявляет — Task task = Task.Run(() => RunGuardedAsync(taskFunc), _cancellationSource.Token);
73 Вызывает _tasks.Add(task)
74 Возвращает task
```

<a id="sym-10106"></a>

## AddTasks

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 82 · method

```
AddTasks(int count, Func<CancellationToken, Task> taskFunc)
```

AST · строки 82–90

```
84 Объявляет — Task[] tasks = new Task[count];
85 Цикл — for (int idx = 0; idx < count; idx++)
87   Записывает в tasks[idx] значение AddTask(taskFunc)
89 Возвращает tasks
```

<a id="sym-10107"></a>

## RunGuardedAsync

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 92 · method

```
RunGuardedAsync(Func<CancellationToken, Task> taskFunc)
```

AST · строки 92–111

```
94 Защищённый блок — try
96   Операция — await taskFunc(_cancellationSource.Token)
98   Обработчик исключения — catch (OperationCanceledException)
102   Обработчик исключения — catch (Exception ex)
104     Если _exceptionDispatchInfo == null
106       Объявляет — ExceptionDispatchInfo dispatchInfo = ExceptionDispatchInfo.Capture(ex);
107       Вызывает Interlocked.CompareExchange(ref _exceptionDispatchInfo, dispatchInfo, null)
109     Операция — await _cancellationSource.CancelAsync()
```

<a id="sym-10108"></a>

## WaitForCompletionAsync

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 116 · method

```
WaitForCompletionAsync()
```

AST · строки 116–123

```
118 Операция — await Task.WhenAll(_tasks)
120 Вызывает _cancellationToken.ThrowIfCancellationRequested()
122 Вызывает _exceptionDispatchInfo?.Throw()
```

<a id="sym-10109"></a>

## AddTask

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 138 · method

```
AddTask(this AsyncPipeline pipeline, ChannelReader<T> reader, Func<T, CancellationToken, ValueTask> taskFunc)
```

AST · строки 138–139

```
139 Результат выражения — pipeline.AddTask(ctx => ProcessItemsAsync(reader, taskFunc, ctx))
```

<a id="sym-10110"></a>

## AddTask

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 150 · method

```
AddTask(this AsyncPipeline pipeline, ChannelReader<TInput> reader, ChannelWriter<TOutput> writer, Func<TInput, CancellationToken, ValueTask<TOutput>> taskFunc)
```

AST · строки 150–151

```
151 Результат выражения — pipeline.AddTask(ctx => ProcessItemsAsync(reader, writer, taskFunc, ctx))
```

<a id="sym-10111"></a>

## AddTasks

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 161 · method

```
AddTasks(this AsyncPipeline pipeline, int count, ChannelReader<T> reader, Func<T, CancellationToken, ValueTask> taskFunc)
```

AST · строки 161–169

```
163 Объявляет — Task[] tasks = new Task[count];
164 Цикл — for (int idx = 0; idx < count; idx++)
166   Записывает в tasks[idx] значение AddTask(pipeline, reader, taskFunc)
168 Возвращает tasks
```

<a id="sym-10112"></a>

## AddTasks

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 181 · method

```
AddTasks(this AsyncPipeline pipeline, int count, ChannelReader<TInput> reader, ChannelWriter<TOutput> writer, Func<TInput, CancellationToken, ValueTask<TOutput>> taskFunc)
```

AST · строки 181–189

```
183 Объявляет — Task[] tasks = new Task[count];
184 Цикл — for (int idx = 0; idx < count; idx++)
186   Записывает в tasks[idx] значение AddTask(pipeline, reader, writer, taskFunc)
188 Возвращает tasks
```

<a id="sym-10113"></a>

## ProcessItemsAsync

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 191 · method

```
ProcessItemsAsync(ChannelReader<T> reader, Func<T, CancellationToken, ValueTask> taskFunc, CancellationToken cancellationToken)
```

AST · строки 191–201

```
193 Цикл с условием — while (await reader.WaitToReadAsync(cancellationToken))
195   Объявляет — T? item;
196   Если reader.TryRead(out item)
198     Операция — await taskFunc(item, cancellationToken)
```

<a id="sym-10114"></a>

## ProcessItemsAsync

Source/Programs/Shared/EpicGames.Core/AsyncPipeline.cs, строка 203 · method

```
ProcessItemsAsync(ChannelReader<TInput> reader, ChannelWriter<TOutput> writer, Func<TInput, CancellationToken, ValueTask<TOutput>> taskFunc, CancellationToken cancellationToken)
```

AST · строки 203–214

```
205 Цикл с условием — while (await reader.WaitToReadAsync(cancellationToken))
207   Объявляет — TInput? input;
208   Если reader.TryRead(out input)
210     Объявляет — TOutput output = await taskFunc(input, cancellationToken);
211     Операция — await writer.WriteAsync(output, cancellationToken)
```

<a id="sym-10115"></a>

## AsyncQueue

Source/Programs/Shared/EpicGames.Core/AsyncQueue.cs, строка 24 · method

```
AsyncQueue(int numWorkers)
```

Границы Ctags · строки 24–30

```
26 Цикл — for (int idx = 0; idx < numWorkers; idx++)
28   Вызывает _workerTasks.Add(Task.Run(() => RunWorkerAsync(), _cancellationSource.Token))
```

<a id="sym-10116"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Core/AsyncQueue.cs, строка 36 · method

```
StopAsync(CancellationToken cancellationToken)
```

AST · строки 36–40

```
38 Вызывает _queuedTasks.Writer.TryComplete()
39 Операция — await Task.WhenAll(_workerTasks).WaitAsync(cancellationToken)
```

<a id="sym-10117"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/AsyncQueue.cs, строка 43 · method

```
DisposeAsync()
```

AST · строки 43–49

```
45 Операция — await _cancellationSource.CancelAsync()
46 Операция — await StopAsync(CancellationToken.None).ConfigureAwait(false)
48 Вызывает _cancellationSource.Dispose()
```

<a id="sym-10118"></a>

## RunWorkerAsync

Source/Programs/Shared/EpicGames.Core/AsyncQueue.cs, строка 61 · method

```
RunWorkerAsync()
```

AST · строки 61–79

```
63 Защищённый блок — try
65   Перебор — await foreach (Func<CancellationToken, Task> task in _queuedTasks.Reader.ReadAllAsync(_cancellationSource.Token))
67     Защищённый блок — try
69       Операция — await task(_cancellationSource.Token)
71       Обработчик исключения — catch
76   Обработчик исключения — catch (OperationCanceledException)
```

<a id="sym-10119"></a>

## AsyncThreadPoolWorkQueue

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 46 · method

```
AsyncThreadPoolWorkQueue(int numWorkers)
```

Границы Ctags · строки 46–49

```
48 Записывает в _numWorkers значение numWorkers
```

<a id="sym-10120"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 54 · method

```
Dispose()
```

AST · строки 54–57

```
56 Вызывает _emptyEvent.Dispose()
```

<a id="sym-10121"></a>

## EnqueueAsync

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 63 · method

```
EnqueueAsync(Func<CancellationToken, Task> task)
```

AST · строки 63–70

```
65 Если Interlocked.Increment(ref _numOutstandingTasks) == 1
67   Вызывает SetEventState()
69 Операция — await _tasks.Writer.WriteAsync(task)
```

<a id="sym-10122"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 77 · method

```
ExecuteAsync(CancellationToken cancellationToken = default)
```

AST · строки 77–98

```
79 Если _numOutstandingTasks < 1
81   Завершает вызов без значения
84 Объявляет — List<Task> tasks = [];
85 Цикл — for (int i = 0; i < _numWorkers; i++)
87   Вызывает tasks.Add(Task.Run(() => WorkerAsync(cancellationToken), cancellationToken))
90 Объявляет — Task queueCompletionTask = Task.Run(async () => { await _emptyEvent.WaitOneAsync(cancellationToken: cancellationToken); _tasks.Writer.Complete(); }, cancellationToken);
96 Вызывает tasks.Add(queueCompletionTask)
97 Операция — await Task.WhenAll(tasks)
```

<a id="sym-10123"></a>

## WorkerAsync

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 104 · method

```
WorkerAsync(CancellationToken cancellationToken)
```

AST · строки 104–120

```
106 Перебор — await foreach (Func<CancellationToken, Task> task in _tasks.Reader.ReadAllAsync(cancellationToken))
108   Защищённый блок — try
110     Операция — await task(cancellationToken)
112   finally
114     Если Interlocked.Decrement(ref _numOutstandingTasks) == 0
116       Вызывает SetEventState()
```

<a id="sym-10124"></a>

## SetEventState

Source/Programs/Shared/EpicGames.Core/AsyncThreadPoolWorkQueue.cs, строка 127 · method

```
SetEventState()
```

AST · строки 127–140

```
129 Под блокировкой — lock (_lockObject)
131   Если _numOutstandingTasks > 0
133     Вызывает _emptyEvent?.Reset()
136   Иначе
137     Вызывает _emptyEvent?.Set()
```

<a id="sym-10125"></a>

## AsTask

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 21 · method

```
AsTask(this CancellationToken token)
```

AST · строки 21–24

```
23 Возвращает Task.Delay(-1, token).ContinueWith(x => { }, TaskScheduler.Default)
```

<a id="sym-10126"></a>

## AsTask

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 31 · method

```
AsTask(this CancellationToken token)
```

AST · строки 31–34

```
33 Возвращает Task.Delay(-1, token).ContinueWith(_ => Task.FromCanceled<T>(token), TaskScheduler.Default).Unwrap()
```

<a id="sym-10127"></a>

## IgnoreCanceledExceptionsAsync

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 40 · method

```
IgnoreCanceledExceptionsAsync(this Task task)
```

AST · строки 40–49

```
42 Защищённый блок — try
44   Операция — await task.ConfigureAwait(false)
46   Обработчик исключения — catch (OperationCanceledException)
```

<a id="sym-10128"></a>

## AbandonOnCancelAsync

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 57 · method

```
AbandonOnCancelAsync(this Task<T> task, CancellationToken cancellationToken)
```

AST · строки 57–64

```
59 Если cancellationToken.CanBeCanceled
61   Операция — await await Task.WhenAny(task, Task.Delay(-1, cancellationToken))
63 Возвращает await task
```

<a id="sym-10129"></a>

## TryGetResult

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 73 · method

```
TryGetResult(this Task<T> task, out T result)
```

AST · строки 73–85

```
75 Если task.IsCompleted
77   Записывает в result значение task.Result
78   Возвращает true
81 Иначе
82   Записывает в result значение default!
83   Возвращает false
```

<a id="sym-10130"></a>

## DelayNoThrow

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 93 · method

```
DelayNoThrow(TimeSpan time, CancellationToken token)
```

AST · строки 93–96

```
95 Возвращает Task.Delay(time, token).ContinueWith(x => { }, CancellationToken.None, TaskContinuationOptions.None, TaskScheduler.Default)
```

<a id="sym-10131"></a>

## RemoveCompleteTasks

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 102 · method

```
RemoveCompleteTasks(this List<Task> tasks)
```

AST · строки 102–132

```
104 Объявляет — List<Exception> exceptions = [];
106 Объявляет — int outIdx = 0;
107 Цикл — for (int idx = 0; idx < tasks.Count; idx++)
109   Если tasks[idx].IsCompleted
111     Объявляет — AggregateException? exception = tasks[idx].Exception;
112     Если exception != null
114       Вызывает exceptions.AddRange(exception.InnerExceptions)
118   Иначе
119     Если idx != outIdx
121       Записывает в tasks[outIdx] значение tasks[idx]
123     Операция — outIdx++
126 Вызывает tasks.RemoveRange(outIdx, tasks.Count - outIdx)
128 Если exceptions.Count > 0
130   Выбрасывает исключение — throw new AggregateException(exceptions);
```

<a id="sym-10132"></a>

## RemoveCompleteTasks

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 139 · method

```
RemoveCompleteTasks(this List<Task<T>> tasks)
```

AST · строки 139–158

```
141 Объявляет — List<T> results = [];
143 Объявляет — int outIdx = 0;
144 Цикл — for (int idx = 0; idx < tasks.Count; idx++)
146   Если tasks[idx].IsCompleted
148     Вызывает results.Add(tasks[idx].Result)
150   Иначе
150     Если idx != outIdx
152       Записывает в tasks[outIdx++] значение tasks[idx]
155 Вызывает tasks.RemoveRange(outIdx, tasks.Count - outIdx)
157 Возвращает results
```

<a id="sym-10133"></a>

## PrefetchAsync

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 167 · method

```
PrefetchAsync(this IAsyncEnumerable<T> source, [EnumeratorCancellation] CancellationToken cancellationToken)
```

AST · строки 167–196

```
169 Объявляет — await using IAsyncEnumerator<T> enumerator = source.GetAsyncEnumerator(cancellationToken);
170 Если await enumerator.MoveNextAsync()
172   Объявляет — T value = enumerator.Current;
174   Цикл — for (; ; )
176     Вызывает cancellationToken.ThrowIfCancellationRequested()
178     Объявляет — Task<bool> task = enumerator.MoveNextAsync().AsTask();
179     Защищённый блок — try
181       Передаёт управление итератору — yield return value;
183     finally
185       Операция — await task
188     Если !await task
190       Выходит из ближайшего цикла или switch — break;
193     Записывает в value значение enumerator.Current
```

<a id="sym-10134"></a>

## Prefetch

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 206 · method

```
Prefetch(this IAsyncEnumerable<T> source, int count, CancellationToken cancellationToken = default)
```

AST · строки 206–216

```
208 Если count == 0
210   Возвращает source
213 Иначе
214   Возвращает Prefetch(source, count - 1, cancellationToken)
```

<a id="sym-10135"></a>

## WaitOneAsync

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 223 · method

```
WaitOneAsync(this WaitHandle handle, CancellationToken cancellationToken = default)
```

AST · строки 223–223

```
223 Результат выражения — handle.WaitOneAsync(-1, cancellationToken)
```

<a id="sym-10136"></a>

## WaitOneAsync

Source/Programs/Shared/EpicGames.Core/AsyncUtils.cs, строка 231 · method

```
WaitOneAsync(this WaitHandle handle, int timeoutMs, CancellationToken cancellationToken = default)
```

AST · строки 231–245

```
233 Объявляет — TaskCompletionSource<bool> completionSource = new();
235 Объявляет — RegisteredWaitHandle waitHandle = ThreadPool.RegisterWaitForSingleObject(handle, (state, timedOut) => ((TaskCompletionSource<bool>)state!).TrySetResult(!timedOut), completionSource, timeoutMs, true);
236 Защищённый блок — try
238   Объявляет — using IDisposable registration = cancellationToken.Register(x => ((TaskCompletionSource<bool>)x!).SetCanceled(), completionSource);
239   Операция — await completionSource.Task
241 finally
243   Вызывает waitHandle.Unregister(null)
```

<a id="sym-10137"></a>

## BackgroundTask

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 27 · method

```
BackgroundTask(Func<CancellationToken, Task> runTask)
```

Границы Ctags · строки 27–30

```
29 Записывает в _runTask значение runTask
```

<a id="sym-10138"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 33 · method

```
DisposeAsync()
```

AST · строки 33–37

```
35 Операция — await StopAsync().ConfigureAwait(false)
36 Вызывает _cancellationTokenSource.Dispose()
```

<a id="sym-10139"></a>

## StartNew

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 44 · method

```
StartNew(Func<CancellationToken, Task> runTask)
```

AST · строки 44–49

```
46 Объявляет — BackgroundTask task = new(runTask);
47 Вызывает task.Start()
48 Возвращает task
```

<a id="sym-10140"></a>

## StartNew

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 56 · method

```
StartNew(Func<CancellationToken, Task<T>> runTask)
```

AST · строки 56–61

```
58 Объявляет — BackgroundTask<T> task = new(runTask);
59 Вызывает task.Start()
60 Возвращает task
```

<a id="sym-10141"></a>

## Start

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 66 · method

```
Start()
```

AST · строки 66–73

```
68 Если _task != null
70   Выбрасывает исключение — throw new InvalidOperationException("Background task is already running");
72 Записывает в _task значение Task.Run(() => _runTask(_cancellationTokenSource.Token), _cancellationTokenSource.Token)
```

<a id="sym-10142"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 79 · method

```
StopAsync(CancellationToken cancellationToken = default)
```

AST · строки 79–92

```
81 Если _task != null && !_task.IsCompleted
83   Защищённый блок — try
85     Операция — await _cancellationTokenSource.CancelAsync()
86     Операция — await _task.WaitAsync(cancellationToken).ConfigureAwait(false)
88     Обработчик исключения — catch (OperationCanceledException)
```

<a id="sym-10143"></a>

## WaitAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 98 · method

```
WaitAsync(CancellationToken cancellationToken)
```

AST · строки 98–105

```
100 Если _task == null
102   Выбрасывает исключение — throw new InvalidOperationException("Task has not been started.");
104 Операция — await _task.WaitAsync(cancellationToken)
```

<a id="sym-10144"></a>

## BackgroundTask

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 126 · method

```
BackgroundTask(Func<CancellationToken, Task<T>> runTask)
```

Границы Ctags · строки 126–129

```
128 Записывает в _runTask значение runTask
```

<a id="sym-10145"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 132 · method

```
DisposeAsync()
```

AST · строки 132–136

```
134 Операция — await StopAsync()
135 Вызывает _cancellationTokenSource.Dispose()
```

<a id="sym-10146"></a>

## Start

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 141 · method

```
Start()
```

AST · строки 141–148

```
143 Если _task != null
145   Выбрасывает исключение — throw new InvalidOperationException("Background task is already running");
147 Записывает в _task значение System.Threading.Tasks.Task.Run(() => _runTask(_cancellationTokenSource.Token), _cancellationTokenSource.Token)
```

<a id="sym-10147"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 154 · method

```
StopAsync(CancellationToken cancellationToken = default)
```

AST · строки 154–167

```
156 Если _task != null && !_task.IsCompleted
158   Защищённый блок — try
160     Операция — await _cancellationTokenSource.CancelAsync()
161     Операция — await _task.WaitAsync(cancellationToken)
163     Обработчик исключения — catch (OperationCanceledException)
```

<a id="sym-10148"></a>

## WaitAsync

Source/Programs/Shared/EpicGames.Core/BackgroundTask.cs, строка 172 · method

```
WaitAsync(CancellationToken cancellationToken = default)
```

AST · строки 172–179

```
174 Если _task == null
176   Выбрасывает исключение — throw new InvalidOperationException("Task has not been started.");
178 Возвращает _task.WaitAsync(cancellationToken)
```

<a id="sym-10149"></a>

## TypeSerializer

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 29 · method

```
TypeSerializer(MethodInfo readMethodInfo, MethodInfo writeMethodInfo)
```

Границы Ctags · строки 29–37

```
31 Записывает в ReadMethodInfo значение readMethodInfo
32 Записывает в WriteMethodInfo значение writeMethodInfo
34 Объявляет — Type type = readMethodInfo.ReturnType;
35 Записывает в ReadMethod значение CreateBoxedReadMethod(type, readMethodInfo)
36 Записывает в WriteMethod значение CreateBoxedWriteMethod(type, writeMethodInfo)
```

<a id="sym-10150"></a>

## CreateBoxedReadMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 39 · method

```
CreateBoxedReadMethod(Type type, MethodInfo methodInfo)
```

AST · строки 39–53

```
41 Объявляет — DynamicMethod readerMethod = new($"Boxed_{methodInfo.Name}", typeof(object), [typeof(BinaryArchiveReader)]);
43 Объявляет — ILGenerator generator = readerMethod.GetILGenerator(64);
44 Вызывает generator.Emit(OpCodes.Ldarg_0)
45 Вызывает generator.EmitCall(OpCodes.Call, methodInfo, null)
46 Если !type.IsClass
48   Вызывает generator.Emit(OpCodes.Box)
50 Вызывает generator.Emit(OpCodes.Ret)
52 Возвращает (Func<BinaryArchiveReader, object>)readerMethod.CreateDelegate(typeof(Func<BinaryArchiveReader, object>))
```

<a id="sym-10151"></a>

## CreateBoxedWriteMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 55 · method

```
CreateBoxedWriteMethod(Type type, MethodInfo methodInfo)
```

AST · строки 55–67

```
57 Объявляет — DynamicMethod writerMethod = new($"Boxed_{methodInfo.Name}", typeof(void), [typeof(BinaryArchiveWriter), typeof(object)]);
59 Объявляет — ILGenerator generator = writerMethod.GetILGenerator(64);
60 Вызывает generator.Emit(OpCodes.Ldarg_0)
61 Вызывает generator.Emit(OpCodes.Ldarg_1)
62 Вызывает generator.Emit(OpCodes.Unbox_Any, type)
63 Вызывает generator.EmitCall(OpCodes.Call, methodInfo, null)
64 Вызывает generator.Emit(OpCodes.Ret)
66 Возвращает (Action<BinaryArchiveWriter, object>)writerMethod.CreateDelegate(typeof(Action<BinaryArchiveWriter, object>))
```

<a id="sym-10152"></a>

## Create

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 69 · method

```
Create(Expression<Func<BinaryArchiveReader, T>> readerExpr, Expression<Action<BinaryArchiveWriter, T>> writerExpr)
```

AST · строки 69–74

```
71 Объявляет — MethodInfo readMethod = ((MethodCallExpression)readerExpr.Body).Method;
72 Объявляет — MethodInfo writeMethod = ((MethodCallExpression)writerExpr.Body).Method;
73 Возвращает new TypeSerializer(readMethod, writeMethod)
```

<a id="sym-10153"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 93 · method

```
GetMethodInfo(Expression<Action> expr)
```

AST · строки 93–96

```
95 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-10154"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 98 · method

```
GetMethodInfo(Expression<Action<T>> expr)
```

AST · строки 98–101

```
100 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-10155"></a>

## GetGenericMethodInfo

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 103 · method

```
GetGenericMethodInfo(Expression<Action<T, T1>> expr)
```

AST · строки 103–106

```
105 Возвращает ((MethodCallExpression)expr.Body).Method.GetGenericMethodDefinition()
```

<a id="sym-10156"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 121 · method

```
Write(this BinaryArchiveWriter writer, T value)
```

AST · строки 121–132

```
123 Объявляет — Type type = typeof(T);
124 Если type.IsClass && !type.IsSealed
126   Вызывает writer.WriteObjectReference(value!, () => WriteNewPolymorphicObject(writer, value!))
129 Иначе
130   Вызывает FindOrAddSerializerInfo(type).WriteMethod(writer, value!)
```

<a id="sym-10157"></a>

## RegisterType

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 138 · method

```
RegisterType(Type type)
```

AST · строки 138–143

```
140 Объявляет — ContentHash digest = ContentHash.MD5($"{type.Assembly.FullName}\n{type.FullName}");
141 Вызывает s_typeToDigest.TryAdd(type, digest)
142 Вызывает s_digestToType.TryAdd(digest, type)
```

<a id="sym-10158"></a>

## RegisterTypes

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 149 · method

```
RegisterTypes(Assembly assembly)
```

AST · строки 149–158

```
151 Перебор — foreach (Type type in assembly.GetTypes())
153   Если type.GetCustomAttribute<BinarySerializableAttribute>() != null
155     Вызывает RegisterType(type)
```

<a id="sym-10159"></a>

## ReadType

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 165 · method

```
ReadType(this BinaryArchiveReader reader)
```

AST · строки 165–168

```
167 Возвращает reader.ReadObjectReference(() => s_digestToType[reader.ReadContentHash()!])
```

<a id="sym-10160"></a>

## WriteType

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 175 · method

```
WriteType(this BinaryArchiveWriter writer, Type type)
```

AST · строки 175–178

```
177 Вызывает writer.WriteObjectReference(type, () => writer.WriteContentHash(s_typeToDigest[type]))
```

<a id="sym-10161"></a>

## ReadNewPolymorphicObject

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 180 · method

```
ReadNewPolymorphicObject(BinaryArchiveReader reader)
```

AST · строки 180–190

```
182 Объявляет — Type? finalType = reader.ReadType();
183 Если finalType == null
185   Возвращает null
188 Объявляет — TypeSerializer info = FindOrAddSerializerInfo(finalType);
189 Возвращает info.ReadMethod(reader)!
```

<a id="sym-10162"></a>

## ReadObject

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 197 · method

```
ReadObject(this BinaryArchiveReader reader)
```

AST · строки 197–200

```
199 Возвращает reader.ReadUntypedObjectReference(() => ReadNewPolymorphicObject(reader))
```

<a id="sym-10163"></a>

## WriteNewPolymorphicObject

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 202 · method

```
WriteNewPolymorphicObject(BinaryArchiveWriter writer, object value)
```

AST · строки 202–209

```
204 Объявляет — Type actualType = value.GetType();
205 Вызывает writer.WriteType(actualType)
207 Объявляет — TypeSerializer info = FindOrAddSerializerInfo(actualType);
208 Вызывает info.WriteMethod(writer, value)
```

<a id="sym-10164"></a>

## WritePolymorphicObject

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 211 · method

```
WritePolymorphicObject(this BinaryArchiveWriter writer, object value)
```

AST · строки 211–214

```
213 Вызывает writer.WriteObjectReference(value, () => WriteNewPolymorphicObject(writer, value))
```

<a id="sym-10165"></a>

## FindOrAddSerializerInfo

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 222 · method

```
FindOrAddSerializerInfo(Type type, Type? converterType = null)
```

AST · строки 222–237

```
224 Объявляет — Type serializerKey = converterType ?? type;
227 Если !s_typeToSerializerInfo.TryGetValue(serializerKey, out TypeSerializer? serializerInfo)
229   Под блокировкой — lock (s_typeToSerializerInfo)
231     Записывает в serializerInfo значение CreateTypeSerializer(type, converterType)
232     Записывает в s_typeToSerializerInfo[serializerKey] значение serializerInfo
236 Возвращает serializerInfo
```

<a id="sym-10166"></a>

## CreateTypeSerializer

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 245 · method

```
CreateTypeSerializer(Type type, Type? converterType = null)
```

AST · строки 245–324

```
248 Если converterType != null
251   Объявляет — Type interfaceType = typeof(IBinaryConverter<>).MakeGenericType(type);
252   Если !interfaceType.IsAssignableFrom(converterType)
254     Выбрасывает исключение — throw new NotImplementedException($"Converter does not implement IBinaryArchiveConverter<{type.Name}>");
258   Объявляет — Type instantiatorType = typeof(Instantiator<>).MakeGenericType(converterType);
259   Объявляет — FieldInfo converterField = instantiatorType.GetField(nameof(Instantiator<object>.Instance))!;
262   Объявляет — InterfaceMapping interfaceMapping = converterType.GetInterfaceMap(interfaceType);
265   Объявляет — DynamicMethod readerMethod = new($"BinaryArchiveReader_Dynamic_{type.Name}_With_{converterType.Name}", type, [typeof(BinaryArchiveReader)]);
266   Объявляет — int readerIdx = Array.FindIndex(interfaceMapping.InterfaceMethods, x => x.Name.Equals(nameof(IBinaryConverter<object>.Read), StringComparison.Ordinal));
267   Вызывает GenerateConverterReaderForwardingMethod(readerMethod, converterField, interfaceMapping.TargetMethods[readerIdx])
270   Объявляет — DynamicMethod writerMethod = new($"BinaryArchiveWriter_Dynamic_{type.Name}_With_{converterType.Name}", typeof(void), [typeof(BinaryArchiveWriter), typeof(object)]);
271   Объявляет — int writerIdx = Array.FindIndex(interfaceMapping.InterfaceMethods, x => x.Name.Equals(nameof(IBinaryConverter<object>.Write), StringComparison.Ordinal));
272   Вызывает GenerateConverterWriterForwardingMethod(writerMethod, converterField, interfaceMapping.TargetMethods[writerIdx])
274   Возвращает new TypeSerializer(readerMethod, writerMethod)
278 Если BinaryConverter.TryGetConverterType(type, out Type? defaultConverterType)
280   Возвращает FindOrAddSerializerInfo(type, defaultConverterType)
284 Если type.IsArray
286   Объявляет — Type elementType = type.GetElementType()!;
288   Объявляет — MethodInfo readerMethod = s_readArrayMethodInfo.MakeGenericMethod(elementType);
289   Объявляет — MethodInfo writerMethod = s_writeArrayMethodInfo.MakeGenericMethod(elementType);
291   Возвращает new TypeSerializer(readerMethod, writerMethod)
295 Если type.IsClass
298   Объявляет — List<PropertyInfo> properties = [];
299   Перебор — foreach (PropertyInfo property in type.GetProperties(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance))
301     Объявляет — MethodInfo? getMethod = property.GetGetMethod();
302     Объявляет — MethodInfo? setMethod = property.GetSetMethod();
303     Если getMethod != null && setMethod != null && property.GetCustomAttribute<BinaryIgnoreAttribute>() == null
305       Вызывает properties.Add(property)
310   Объявляет — ConstructorInfo? constructorInfo = type.GetConstructor(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic, null, [], null) ?? throw new NotImplementedException($"Type '{type.Name}' does not have a parameterless constructor");
314   Объявляет — DynamicMethod writerMethod = new($"BinaryArchiveWriter_Dynamic_{type.Name}", typeof(void), [typeof(BinaryArchiveWriter), type]);
315   Вызывает GenerateClassWriterMethod(writerMethod, properties)
317   Объявляет — DynamicMethod readerMethod = new($"BinaryArchiveReader_Dynamic_{type.Name}", type, [typeof(BinaryArchiveReader)]);
318   Вызывает GenerateClassReaderMethod(readerMethod, constructorInfo, properties)
320   Возвращает new TypeSerializer(readerMethod, writerMethod)
323 Выбрасывает исключение — throw new NotImplementedException($"Unable to create a serializer for {type.Name}");
```

<a id="sym-10167"></a>

## GenerateClassWriterMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 326 · method

```
GenerateClassWriterMethod(DynamicMethod writerMethod, List<PropertyInfo> properties)
```

AST · строки 326–372

```
329 Объявляет — ILGenerator generator = writerMethod.GetILGenerator(256 + (properties.Count * 24));
332 Объявляет — Label nonNullInstance = generator.DefineLabel();
333 Вызывает generator.Emit(OpCodes.Ldarg_1)
334 Вызывает generator.Emit(OpCodes.Brtrue, nonNullInstance)
336 Вызывает generator.Emit(OpCodes.Ldarg_0)
337 Вызывает generator.Emit(OpCodes.Ldc_I4_0)
338 Вызывает generator.EmitCall(OpCodes.Call, s_writeBoolMethodInfo, null)
340 Вызывает generator.Emit(OpCodes.Ret)
343 Вызывает generator.MarkLabel(nonNullInstance)
345 Вызывает generator.Emit(OpCodes.Ldarg_0)
346 Вызывает generator.Emit(OpCodes.Ldc_I4_1)
347 Вызывает generator.EmitCall(OpCodes.Call, s_writeBoolMethodInfo, null)
350 Перебор — foreach (PropertyInfo property in properties)
352   Объявляет — BinaryConverterAttribute? converter = property.GetCustomAttribute<BinaryConverterAttribute>();
354   Объявляет — MethodInfo? writePropertyMethod;
355   Если property.PropertyType.IsClass && !property.PropertyType.IsSealed && converter == null
357     Записывает в writePropertyMethod значение s_writePolymorphicObjectMethodInfo
360   Иначе
361     Записывает в writePropertyMethod значение FindOrAddSerializerInfo(property.PropertyType, converter?.Type).WriteMethodInfo
364   Вызывает generator.Emit(OpCodes.Ldarg_0)
365   Вызывает generator.Emit(OpCodes.Ldarg_1)
366   Вызывает generator.EmitCall(OpCodes.Call, property.GetGetMethod(true)!, null)
367   Вызывает generator.EmitCall(OpCodes.Call, writePropertyMethod, null)
371 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-10168"></a>

## GenerateClassReaderMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 374 · method

```
GenerateClassReaderMethod(DynamicMethod readerMethod, ConstructorInfo constructorInfo, List<PropertyInfo> properties)
```

AST · строки 374–417

```
377 Объявляет — ILGenerator generator = readerMethod.GetILGenerator(256 + (properties.Count * 24));
380 Вызывает generator.Emit(OpCodes.Ldarg_0)
381 Вызывает generator.EmitCall(OpCodes.Call, s_readBoolMethodInfo, null)
383 Объявляет — Label nonNullInstance = generator.DefineLabel();
384 Вызывает generator.Emit(OpCodes.Brtrue, nonNullInstance)
385 Вызывает generator.Emit(OpCodes.Ldnull)
386 Вызывает generator.Emit(OpCodes.Ret)
389 Вызывает generator.MarkLabel(nonNullInstance)
390 Вызывает generator.Emit(OpCodes.Newobj, constructorInfo)
393 Перебор — foreach (PropertyInfo property in properties)
395   Объявляет — BinaryConverterAttribute? converter = property.GetCustomAttribute<BinaryConverterAttribute>();
397   Объявляет — MethodInfo? readPropertyMethod;
398   Если property.PropertyType.IsClass && !property.PropertyType.IsSealed && converter == null
400     Записывает в readPropertyMethod значение s_readPolymorphicObjectMethodInfo
403   Иначе
404     Записывает в readPropertyMethod значение FindOrAddSerializerInfo(property.PropertyType, converter?.Type).ReadMethodInfo
407   Вызывает generator.Emit(OpCodes.Dup)
409   Вызывает generator.Emit(OpCodes.Ldarg_0)
410   Вызывает generator.Emit(OpCodes.Call, readPropertyMethod)
412   Вызывает generator.Emit(OpCodes.Call, property.GetSetMethod(true)!)
416 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-10169"></a>

## GenerateConverterReaderForwardingMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 419 · method

```
GenerateConverterReaderForwardingMethod(DynamicMethod readerMethod, FieldInfo converterField, MethodInfo targetMethod)
```

AST · строки 419–426

```
421 Объявляет — ILGenerator generator = readerMethod.GetILGenerator(64);
422 Вызывает generator.Emit(OpCodes.Ldsfld, converterField)
423 Вызывает generator.Emit(OpCodes.Ldarg_0)
424 Вызывает generator.Emit(OpCodes.Call, targetMethod)
425 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-10170"></a>

## GenerateConverterWriterForwardingMethod

Source/Programs/Shared/EpicGames.Core/BinaryArchive.cs, строка 428 · method

```
GenerateConverterWriterForwardingMethod(DynamicMethod writerMethod, FieldInfo converterField, MethodInfo targetMethod)
```

AST · строки 428–436

```
430 Объявляет — ILGenerator generator = writerMethod.GetILGenerator(64);
431 Вызывает generator.Emit(OpCodes.Ldsfld, converterField)
432 Вызывает generator.Emit(OpCodes.Ldarg_0)
433 Вызывает generator.Emit(OpCodes.Ldarg_1)
434 Вызывает generator.Emit(OpCodes.Call, targetMethod)
435 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-10171"></a>

## BinaryIgnoreAttribute

Source/Programs/Shared/EpicGames.Core/BinaryArchiveAttributes.cs, строка 16 · method

```
BinaryIgnoreAttribute()
```

Границы Ctags · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-10172"></a>

## BinarySerializableAttribute

Source/Programs/Shared/EpicGames.Core/BinaryArchiveAttributes.cs, строка 30 · method

```
BinarySerializableAttribute()
```

Границы Ctags · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-10173"></a>

## BinaryConverterAttribute

Source/Programs/Shared/EpicGames.Core/BinaryArchiveAttributes.cs, строка 50 · method

```
BinaryConverterAttribute(Type type)
```

Границы Ctags · строки 50–53

```
52 Записывает в Type значение type
```

<a id="sym-10174"></a>

## BinaryArchiveReader

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 42 · method

```
BinaryArchiveReader(byte[] buffer)
```

Границы Ctags · строки 42–45

```
44 Записывает в _buffer значение buffer
```

<a id="sym-10175"></a>

## BinaryArchiveReader

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 51 · method

```
BinaryArchiveReader(FileReference fileName)
```

Границы Ctags · строки 51–54

```
53 Записывает в _buffer значение FileReference.ReadAllBytes(fileName)
```

<a id="sym-10176"></a>

## BinaryArchiveReader

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 60 · method

```
BinaryArchiveReader(Stream stream)
```

Границы Ctags · строки 60–64

```
62 Записывает в _buffer значение new byte[stream.Length]
63 Вызывает stream.ReadExactly(_buffer, 0, _buffer.Length)
```

<a id="sym-10177"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 69 · method

```
Dispose()
```

AST · строки 69–75

```
71 Вызывает _stream?.Dispose()
72 Записывает в _stream значение null
74 Записывает в _buffer значение null
```

<a id="sym-10178"></a>

## ReadBool

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 81 · method

```
ReadBool()
```

AST · строки 81–84

```
83 Возвращает ReadByte() != 0
```

<a id="sym-10179"></a>

## ReadByte

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 90 · method

```
ReadByte()
```

AST · строки 90–95

```
92 Объявляет — byte value = _buffer![_bufferPos];
93 Операция — _bufferPos++
94 Возвращает value
```

<a id="sym-10180"></a>

## ReadSignedByte

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 101 · method

```
ReadSignedByte()
```

AST · строки 101–104

```
103 Возвращает (sbyte)ReadByte()
```

<a id="sym-10181"></a>

## ReadShort

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 110 · method

```
ReadShort()
```

AST · строки 110–113

```
112 Возвращает (short)ReadUnsignedShort()
```

<a id="sym-10182"></a>

## ReadUnsignedShort

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 119 · method

```
ReadUnsignedShort()
```

AST · строки 119–124

```
121 Объявляет — ushort value = (ushort)(_buffer![_bufferPos + 0] | (_buffer[_bufferPos + 1] << 8));
122 Обновляет _bufferPos операцией += с 2
123 Возвращает value
```

<a id="sym-10183"></a>

## ReadInt

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 131 · method

```
ReadInt()
```

AST · строки 131–134

```
133 Возвращает (int)ReadUnsignedInt()
```

<a id="sym-10184"></a>

## ReadUnsignedInt

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 141 · method

```
ReadUnsignedInt()
```

AST · строки 141–146

```
143 Объявляет — uint value = (uint)(_buffer![_bufferPos + 0] | (_buffer[_bufferPos + 1] << 8) | (_buffer[_bufferPos + 2] << 16) | (_buffer[_bufferPos + 3] << 24));
144 Обновляет _bufferPos операцией += с 4
145 Возвращает value
```

<a id="sym-10185"></a>

## ReadLong

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 152 · method

```
ReadLong()
```

AST · строки 152–155

```
154 Возвращает (long)ReadUnsignedLong()
```

<a id="sym-10186"></a>

## ReadUnsignedLong

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 161 · method

```
ReadUnsignedLong()
```

AST · строки 161–166

```
163 Объявляет — ulong value = (ulong)ReadUnsignedInt();
164 Обновляет value операцией |= с (ulong)ReadUnsignedInt() << 32
165 Возвращает value
```

<a id="sym-10187"></a>

## ReadDouble

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 172 · method

```
ReadDouble()
```

AST · строки 172–175

```
174 Возвращает BitConverter.Int64BitsToDouble(ReadLong())
```

<a id="sym-10188"></a>

## ReadString

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 181 · method

```
ReadString()
```

AST · строки 181–195

```
184 Объявляет — int length = ReadInt();
185 Если length < 0
187   Возвращает null
190 Иначе
191   Объявляет — int offset = _bufferPos;
192   Обновляет _bufferPos операцией += с length
193   Возвращает Encoding.UTF8.GetString(_buffer!, offset, length)
```

<a id="sym-10189"></a>

## ReadLogEvent

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 201 · method

```
ReadLogEvent()
```

AST · строки 201–204

```
203 Возвращает LogEvent.Read(ReadByteArray())
```

<a id="sym-10190"></a>

## ReadByteArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 210 · method

```
ReadByteArray()
```

AST · строки 210–213

```
212 Возвращает ReadPrimitiveArray<byte>(sizeof(byte))
```

<a id="sym-10191"></a>

## ReadShortArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 219 · method

```
ReadShortArray()
```

AST · строки 219–222

```
221 Возвращает ReadPrimitiveArray<short>(sizeof(short))
```

<a id="sym-10192"></a>

## ReadIntArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 228 · method

```
ReadIntArray()
```

AST · строки 228–231

```
230 Возвращает ReadPrimitiveArray<int>(sizeof(int))
```

<a id="sym-10193"></a>

## ReadFixedSizeByteArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 258 · method

```
ReadFixedSizeByteArray(int length)
```

AST · строки 258–261

```
260 Возвращает ReadFixedSizePrimitiveArray<byte>(sizeof(byte), length)
```

<a id="sym-10194"></a>

## ReadFixedSizeShortArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 268 · method

```
ReadFixedSizeShortArray(int length)
```

AST · строки 268–271

```
270 Возвращает ReadFixedSizePrimitiveArray<short>(sizeof(short), length)
```

<a id="sym-10195"></a>

## ReadFixedSizeIntArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 278 · method

```
ReadFixedSizeIntArray(int length)
```

AST · строки 278–281

```
280 Возвращает ReadFixedSizePrimitiveArray<int>(sizeof(int), length)
```

<a id="sym-10196"></a>

## ReadBulkData

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 292 · method

```
ReadBulkData(result, elementSize * elementCount)
```

Вхождение вызова · строки 292–292

```
292 В содержащем коде вызывается ReadBulkData(result, elementSize * elementCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-10197"></a>

## ReadBulkData

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 301 · method

```
ReadBulkData(Array data, int size)
```

AST · строки 301–305

```
303 Вызывает Buffer.BlockCopy(_buffer!, _bufferPos, data, 0, size)
304 Обновляет _bufferPos операцией += с size
```

<a id="sym-10198"></a>

## ReadArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 311 · method

```
ReadArray(Func<T> readElement)
```

AST · строки 311–327

```
313 Объявляет — int count = ReadInt();
314 Если count < 0
316   Возвращает null
319 Иначе
320   Объявляет — T[] result = new T[count];
321   Цикл — for (int idx = 0; idx < count; idx++)
323     Записывает в result[idx] значение readElement()
325   Возвращает result
```

<a id="sym-10199"></a>

## ReadList

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 335 · method

```
ReadList(Func<T> readElement)
```

AST · строки 335–351

```
337 Объявляет — int count = ReadInt();
338 Если count < 0
340   Возвращает null
343 Иначе
344   Объявляет — List<T> result = new(count);
345   Цикл — for (int idx = 0; idx < count; idx++)
347     Вызывает result.Add(readElement())
349   Возвращает result
```

<a id="sym-10200"></a>

## ReadHashSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 359 · method

```
ReadHashSet(Func<T> readElement)
```

AST · строки 359–375

```
361 Объявляет — int count = ReadInt();
362 Если count < 0
364   Возвращает null
367 Иначе
368   Объявляет — HashSet<T> result = [];
369   Цикл — for (int idx = 0; idx < count; idx++)
371     Вызывает result.Add(readElement())
373   Возвращает result
```

<a id="sym-10201"></a>

## ReadHashSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 384 · method

```
ReadHashSet(Func<T> readElement, IEqualityComparer<T> comparer)
```

AST · строки 384–400

```
386 Объявляет — int count = ReadInt();
387 Если count < 0
389   Возвращает null
392 Иначе
393   Объявляет — HashSet<T> result = new(comparer);
394   Цикл — for (int idx = 0; idx < count; idx++)
396     Вызывает result.Add(readElement())
398   Возвращает result
```

<a id="sym-10202"></a>

## ReadSortedSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 408 · method

```
ReadSortedSet(Func<T> readElement)
```

AST · строки 408–424

```
410 Объявляет — int count = ReadInt();
411 Если count < 0
413   Возвращает null
416 Иначе
417   Объявляет — SortedSet<T> result = [];
418   Цикл — for (int idx = 0; idx < count; idx++)
420     Вызывает result.Add(readElement())
422   Возвращает result
```

<a id="sym-10203"></a>

## ReadSortedSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 433 · method

```
ReadSortedSet(Func<T> readElement, IComparer<T> comparer)
```

AST · строки 433–449

```
435 Объявляет — int count = ReadInt();
436 Если count < 0
438   Возвращает null
441 Иначе
442   Объявляет — SortedSet<T> result = new(comparer);
443   Цикл — for (int idx = 0; idx < count; idx++)
445     Вызывает result.Add(readElement())
447   Возвращает result
```

<a id="sym-10204"></a>

## ReadUntypedObjectReference

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 573 · method

```
ReadUntypedObjectReference(Func<object?> readObject)
```

AST · строки 573–594

```
575 Объявляет — int index = ReadInt();
576 Если index < 0
578   Возвращает null
581 Иначе
583   Если index == _objects.Count
585     Вызывает _objects.Add(null)
586     Записывает в _objects[index] значение readObject()
588   Если _objects[index] == null
590     Выбрасывает исключение — throw new InvalidOperationException("Attempt to serialize reference to object recursively.");
592   Возвращает _objects[index]
```

<a id="sym-10205"></a>

## ReadUntypedObjectReference

Source/Programs/Shared/EpicGames.Core/BinaryArchiveReader.cs, строка 603 · method

```
ReadUntypedObjectReference(Func<BinaryArchiveReader, object?> readObject)
```

AST · строки 603–624

```
605 Объявляет — int index = ReadInt();
606 Если index < 0
608   Возвращает null
611 Иначе
613   Если index == _objects.Count
615     Вызывает _objects.Add(null)
616     Записывает в _objects[index] значение readObject(this)
618   Если _objects[index] == null
620     Выбрасывает исключение — throw new InvalidOperationException("Attempt to serialize reference to object recursively.");
622   Возвращает _objects[index]
```

<a id="sym-10206"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 26 · method

```
GetHashCode(object x)
```

Границы Ctags · строки 26–29

```
28 Возвращает RuntimeHelpers.GetHashCode(x)
```

<a id="sym-10207"></a>

## BinaryArchiveWriter

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 61 · method

```
BinaryArchiveWriter(Stream stream)
```

Границы Ctags · строки 61–65

```
63 Записывает в _stream значение stream
64 Записывает в _buffer значение new byte[4096]
```

<a id="sym-10208"></a>

## BinaryArchiveWriter

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 71 · method

```
BinaryArchiveWriter(FileReference fileName)
```

Границы Ctags · строки 71–74

```
73 Пустое тело функции.
```

<a id="sym-10209"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 79 · method

```
Dispose()
```

AST · строки 79–84

```
81 Вызывает Flush()
82 Вызывает _stream?.Dispose()
83 Записывает в _stream значение null
```

<a id="sym-10210"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 89 · method

```
Flush()
```

AST · строки 89–96

```
91 Если _bufferPos > 0
93   Вызывает _stream!.Write(_buffer, 0, _bufferPos)
94   Записывает в _bufferPos значение 0
```

<a id="sym-10211"></a>

## EnsureSpace

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 102 · method

```
EnsureSpace(int numBytes)
```

AST · строки 102–112

```
104 Если _bufferPos + numBytes > _buffer.Length
106   Вызывает Flush()
107   Если numBytes > _buffer.Length
109     Записывает в _buffer значение new byte[numBytes]
```

<a id="sym-10212"></a>

## WriteBool

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 118 · method

```
WriteBool(bool value)
```

AST · строки 118–121

```
120 Вызывает WriteByte(value ? (byte)1 : (byte)0)
```

<a id="sym-10213"></a>

## WriteByte

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 127 · method

```
WriteByte(byte value)
```

AST · строки 127–134

```
129 Вызывает EnsureSpace(1)
131 Записывает в _buffer[_bufferPos] значение value
133 Операция — _bufferPos++
```

<a id="sym-10214"></a>

## WriteSignedByte

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 140 · method

```
WriteSignedByte(sbyte value)
```

AST · строки 140–143

```
142 Вызывает WriteByte((byte)value)
```

<a id="sym-10215"></a>

## WriteShort

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 149 · method

```
WriteShort(short value)
```

AST · строки 149–152

```
151 Вызывает WriteUnsignedShort((ushort)value)
```

<a id="sym-10216"></a>

## WriteUnsignedShort

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 158 · method

```
WriteUnsignedShort(ushort value)
```

AST · строки 158–166

```
160 Вызывает EnsureSpace(2)
162 Записывает в _buffer[_bufferPos + 0] значение (byte)value
163 Записывает в _buffer[_bufferPos + 1] значение (byte)(value >> 8)
165 Обновляет _bufferPos операцией += с 2
```

<a id="sym-10217"></a>

## WriteInt

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 172 · method

```
WriteInt(int value)
```

AST · строки 172–175

```
174 Вызывает WriteUnsignedInt((uint)value)
```

<a id="sym-10218"></a>

## WriteUnsignedInt

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 181 · method

```
WriteUnsignedInt(uint value)
```

AST · строки 181–191

```
183 Вызывает EnsureSpace(4)
185 Записывает в _buffer[_bufferPos + 0] значение (byte)value
186 Записывает в _buffer[_bufferPos + 1] значение (byte)(value >> 8)
187 Записывает в _buffer[_bufferPos + 2] значение (byte)(value >> 16)
188 Записывает в _buffer[_bufferPos + 3] значение (byte)(value >> 24)
190 Обновляет _bufferPos операцией += с 4
```

<a id="sym-10219"></a>

## WriteLong

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 197 · method

```
WriteLong(long value)
```

AST · строки 197–200

```
199 Вызывает WriteUnsignedLong((ulong)value)
```

<a id="sym-10220"></a>

## WriteUnsignedLong

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 206 · method

```
WriteUnsignedLong(ulong value)
```

AST · строки 206–220

```
208 Вызывает EnsureSpace(8)
210 Записывает в _buffer[_bufferPos + 0] значение (byte)value
211 Записывает в _buffer[_bufferPos + 1] значение (byte)(value >> 8)
212 Записывает в _buffer[_bufferPos + 2] значение (byte)(value >> 16)
213 Записывает в _buffer[_bufferPos + 3] значение (byte)(value >> 24)
214 Записывает в _buffer[_bufferPos + 4] значение (byte)(value >> 32)
215 Записывает в _buffer[_bufferPos + 5] значение (byte)(value >> 40)
216 Записывает в _buffer[_bufferPos + 6] значение (byte)(value >> 48)
217 Записывает в _buffer[_bufferPos + 7] значение (byte)(value >> 56)
219 Обновляет _bufferPos операцией += с 8
```

<a id="sym-10221"></a>

## WriteDouble

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 226 · method

```
WriteDouble(double value)
```

AST · строки 226–229

```
228 Вызывает WriteLong(BitConverter.DoubleToInt64Bits(value))
```

<a id="sym-10222"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 235 · method

```
WriteString(string? value)
```

AST · строки 235–247

```
237 Объявляет — byte[]? bytes;
238 Если value == null
240   Записывает в bytes значение null
243 Иначе
244   Записывает в bytes значение Encoding.UTF8.GetBytes(value)
246 Вызывает WriteByteArray(bytes)
```

<a id="sym-10223"></a>

## WriteLogEvent

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 253 · method

```
WriteLogEvent(LogEvent value)
```

AST · строки 253–256

```
255 Вызывает WriteByteArray(value.ToJsonBytes())
```

<a id="sym-10224"></a>

## WriteShortArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 271 · method

```
WriteShortArray(short[]? data)
```

AST · строки 271–274

```
273 Вызывает WritePrimitiveArray(data, sizeof(short))
```

<a id="sym-10225"></a>

## WriteIntArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 280 · method

```
WriteIntArray(int[]? data)
```

AST · строки 280–283

```
282 Вызывает WritePrimitiveArray(data, sizeof(int))
```

<a id="sym-10226"></a>

## WriteFixedSizeByteArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 307 · method

```
WriteFixedSizeByteArray(byte[] data)
```

AST · строки 307–310

```
309 Вызывает WriteFixedSizePrimitiveArray(data, sizeof(byte))
```

<a id="sym-10227"></a>

## WriteFixedSizeShortArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 316 · method

```
WriteFixedSizeShortArray(short[] data)
```

AST · строки 316–319

```
318 Вызывает WriteFixedSizePrimitiveArray(data, sizeof(short))
```

<a id="sym-10228"></a>

## WriteFixedSizeIntArray

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 325 · method

```
WriteFixedSizeIntArray(int[] data)
```

AST · строки 325–328

```
327 Вызывает WriteFixedSizePrimitiveArray(data, sizeof(int))
```

<a id="sym-10229"></a>

## WriteBulkData

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 337 · method

```
WriteBulkData(data, data.Length * elementSize)
```

Вхождение вызова · строки 337–337

```
337 В содержащем коде вызывается WriteBulkData(data, data.Length * elementSize). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-10230"></a>

## WriteBulkData

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 345 · method

```
WriteBulkData(Array data, int size)
```

AST · строки 345–365

```
347 Если size > 0
349   Цикл — for (int pos = 0; ;)
351     Объявляет — int copySize = Math.Min(size - pos, _buffer.Length - _bufferPos);
353     Вызывает Buffer.BlockCopy(data, pos, _buffer, _bufferPos, copySize)
354     Обновляет _bufferPos операцией += с copySize
355     Обновляет pos операцией += с copySize
357     Если pos == size
359       Выходит из ближайшего цикла или switch — break;
362     Вызывает Flush()
```

<a id="sym-10231"></a>

## WriteHashSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 417 · method

```
WriteHashSet(HashSet<T> set, Action<T> writeElement)
```

AST · строки 417–431

```
419 Если set == null
421   Вызывает WriteInt(-1)
424 Иначе
425   Вызывает WriteInt(set.Count)
426   Перебор — foreach (T element in set)
428     Вызывает writeElement(element)
```

<a id="sym-10232"></a>

## WriteSortedSet

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 439 · method

```
WriteSortedSet(SortedSet<T> set, Action<T> writeElement)
```

AST · строки 439–453

```
441 Если set == null
443   Вызывает WriteInt(-1)
446 Иначе
447   Вызывает WriteInt(set.Count)
448   Перебор — foreach (T element in set)
450     Вызывает writeElement(element)
```

<a id="sym-10233"></a>

## WriteNullObjectReference

Source/Programs/Shared/EpicGames.Core/BinaryArchiveWriter.cs, строка 521 · method

```
WriteNullObjectReference()
```

AST · строки 521–524

```
523 Вызывает WriteInt(-1)
```

<a id="sym-10234"></a>

## Read

Source/Programs/Shared/EpicGames.Core/BinaryConverter.cs, строка 31 · method

```
Read(BinaryArchiveReader reader)
```

Комментарий исходника

```
<summary>
Reads a value from the archive
</summary>
<param name="reader">The archive reader</param>
<returns>New instance of the value</returns>
```

<a id="sym-10235"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryConverter.cs, строка 38 · method

```
Write(BinaryArchiveWriter writer, TValue value)
```

Комментарий исходника

```
<summary>
Writes a value to the archive
</summary>
<param name="writer">The archive writer</param>
<param name="value">The value to write</param>
```

<a id="sym-10236"></a>

## RegisterConverter

Source/Programs/Shared/EpicGames.Core/BinaryConverter.cs, строка 56 · method

```
RegisterConverter(Type type, Type converterType)
```

AST · строки 56–62

```
58 Если !s_typeToConverterType.TryAdd(type, converterType)
60   Выбрасывает исключение — throw new Exception($"Type '{type.Name}' already has a registered converter ({s_typeToConverterType[type].Name})");
```

<a id="sym-10237"></a>

## TryGetConverterType

Source/Programs/Shared/EpicGames.Core/BinaryConverter.cs, строка 70 · method

```
TryGetConverterType(Type type, out Type? converterType)
```

AST · строки 70–97

```
72 Если s_typeToConverterType.TryGetValue(type, out Type? customConverterType)
74   Записывает в converterType значение customConverterType
75   Возвращает true
78 Объявляет — BinaryConverterAttribute? converterAttribute = type.GetCustomAttribute<BinaryConverterAttribute>();
79 Если converterAttribute != null
81   Записывает в converterType значение converterAttribute.Type
82   Возвращает true
85 Если type.IsGenericType
87   Объявляет — BinaryConverterAttribute? genericConverterAttribute = type.GetGenericTypeDefinition().GetCustomAttribute<BinaryConverterAttribute>();
88   Если genericConverterAttribute != null
90     Записывает в converterType значение genericConverterAttribute.Type.MakeGenericType(type.GetGenericArguments())
91     Возвращает true
95 Записывает в converterType значение null
96 Возвращает false
```

<a id="sym-10238"></a>

## Load

Source/Programs/Shared/EpicGames.Core/BinaryFormatterUtils.cs, строка 18 · method

```
Load(FileReference location)
```

AST · строки 18–23

```
20 Объявляет — using FileStream stream = new(location.FullName, FileMode.Open, FileAccess.Read);
21 Объявляет — DataContractSerializer serializer = new(typeof(T));
22 Возвращает (T?)serializer.ReadObject(stream) ?? throw new SerializationException($"Unable to deserialize {location} as {typeof(T)}")
```

<a id="sym-10239"></a>

## Save

Source/Programs/Shared/EpicGames.Core/BinaryFormatterUtils.cs, строка 30 · method

```
Save(FileReference location, object obj)
```

AST · строки 30–36

```
32 Вызывает DirectoryReference.CreateDirectory(location.Directory)
33 Объявляет — using FileStream stream = new(location.FullName, FileMode.Create, FileAccess.Write);
34 Объявляет — DataContractSerializer serializer = new(obj.GetType());
35 Вызывает serializer.WriteObject(stream, obj)
```

<a id="sym-10240"></a>

## SaveIfDifferent

Source/Programs/Shared/EpicGames.Core/BinaryFormatterUtils.cs, строка 43 · method

```
SaveIfDifferent(FileReference location, object obj)
```

AST · строки 43–55

```
45 Объявляет — byte[] contents;
46 Область использования — using (MemoryStream stream = new())
48   Объявляет — DataContractSerializer serializer = new(obj.GetType());
49   Вызывает serializer.WriteObject(stream, obj)
50   Записывает в contents значение stream.ToArray()
53 Вызывает DirectoryReference.CreateDirectory(location.Directory)
54 Вызывает FileReference.WriteAllBytesIfDifferent(location, contents)
```

<a id="sym-10241"></a>

## ReadStringArray

Source/Programs/Shared/EpicGames.Core/BinaryReaderExtensions.cs, строка 30 · method

```
ReadStringArray(this BinaryReader reader)
```

AST · строки 30–33

```
32 Возвращает reader.ReadArray(() => reader.ReadString())
```

<a id="sym-10242"></a>

## ReadArray

Source/Programs/Shared/EpicGames.Core/BinaryReaderExtensions.cs, строка 53 · method

```
ReadArray(this BinaryReader reader, Func<T> readElement)
```

AST · строки 53–67

```
55 Объявляет — int numItems = reader.ReadInt32();
56 Если numItems < 0
58   Возвращает null
61 Объявляет — T[] items = new T[numItems];
62 Цикл — for (int idx = 0; idx < numItems; idx++)
64   Записывает в items[idx] значение readElement()
66 Возвращает items
```

<a id="sym-10243"></a>

## ReadStringList

Source/Programs/Shared/EpicGames.Core/BinaryReaderExtensions.cs, строка 74 · method

```
ReadStringList(this BinaryReader reader)
```

AST · строки 74–77

```
76 Возвращает reader.ReadList(() => reader.ReadString())
```

<a id="sym-10244"></a>

## ReadList

Source/Programs/Shared/EpicGames.Core/BinaryReaderExtensions.cs, строка 97 · method

```
ReadList(this BinaryReader reader, Func<T> readElement)
```

AST · строки 97–111

```
99 Объявляет — int numItems = reader.ReadInt32();
100 Если numItems < 0
102   Возвращает null
105 Объявляет — List<T> items = new(numItems);
106 Цикл — for (int idx = 0; idx < numItems; idx++)
108   Вызывает items.Add(readElement())
110 Возвращает items
```

<a id="sym-10245"></a>

## ReadObject

Source/Programs/Shared/EpicGames.Core/BinaryReaderExtensions.cs, строка 165 · method

```
ReadObject(this BinaryReader reader, Type objectType)
```

AST · строки 165–220

```
167 Если objectType == typeof(string)
169   Возвращает reader.ReadString()
171 Иначе
171   Если objectType == typeof(bool)
173     Возвращает reader.ReadBoolean()
175   Иначе
175     Если objectType == typeof(int)
177       Возвращает reader.ReadInt32()
179     Иначе
179       Если objectType == typeof(float)
181         Возвращает reader.ReadSingle()
183       Иначе
183         Если objectType == typeof(double)
185           Возвращает reader.ReadDouble()
187         Иначе
187           Если objectType == typeof(string[])
189             Возвращает reader.ReadStringArray()
191           Иначе
191             Если objectType == typeof(bool?)
193               Объявляет — int value = reader.ReadInt32();
194               Возвращает (value == -1) ? (bool?)null : (value == 0) ? (bool?)false : (bool?)true
196             Иначе
196               Если objectType == typeof(FileReference)
198                 Возвращает reader.ReadFileReference()
200               Иначе
200                 Если objectType.IsEnum
202                   Возвращает Enum.ToObject(objectType, reader.ReadInt32())
204                 Иначе
204                   Если objectType.IsArray && objectType.GetElementType()!.IsEnum
206                     Объявляет — Type elementType = objectType.GetElementType()!;
207                     Объявляет — int[]? enumValuesAsInts = reader.ReadArray(reader.ReadInt32);
208                     Если enumValuesAsInts is null
210                       Возвращает null
212                     Объявляет — Array array = Array.CreateInstance(elementType, enumValuesAsInts.Length);
213                     Вызывает enumValuesAsInts.CopyTo(array, 0)
214                     Возвращает array
217                   Иначе
218                     Выбрасывает исключение — throw new Exception(String.Format("Reading binary objects of type '{0}' is not currently supported.", objectType.Name));
```

<a id="sym-10246"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 20 · method

```
Write(BinaryWriter writer)
```

Комментарий исходника

```
<summary>
Write an item
</summary>
<param name="writer"></param>
```

<a id="sym-10247"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 33 · method

```
Write(this BinaryWriter writer, IBinarySerializable item)
```

AST · строки 33–36

```
35 Вызывает item.Write(writer)
```

<a id="sym-10248"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 43 · method

```
Write(this BinaryWriter writer, string[] items)
```

AST · строки 43–46

```
45 Вызывает Write(writer, items, item => writer.Write(item))
```

<a id="sym-10249"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 56 · method

```
Write(writer, items, item => writer.Write(item))
```

Вхождение вызова · строки 56–56

```
56 В содержащем коде вызывается Write(writer, items, item => writer.Write(item)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-10250"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 66 · method

```
Write(this BinaryWriter writer, T[] items, Action<T> writeElement)
```

AST · строки 66–80

```
68 Если items == null
70   Вызывает writer.Write(-1)
73 Иначе
74   Вызывает writer.Write(items.Length)
75   Цикл — for (int idx = 0; idx < items.Length; idx++)
77     Вызывает writeElement(items[idx])
```

<a id="sym-10251"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 87 · method

```
Write(this BinaryWriter writer, List<string> items)
```

AST · строки 87–90

```
89 Вызывает Write(writer, items, item => writer.Write(item))
```

<a id="sym-10252"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 100 · method

```
Write(writer, items, item => writer.Write(item))
```

Вхождение вызова · строки 100–100

```
100 В содержащем коде вызывается Write(writer, items, item => writer.Write(item)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-10253"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 110 · method

```
Write(this BinaryWriter writer, List<T> items, Action<T> writeElement)
```

AST · строки 110–124

```
112 Если items == null
114   Вызывает writer.Write(-1)
117 Иначе
118   Вызывает writer.Write(items.Count)
119   Цикл — for (int idx = 0; idx < items.Count; idx++)
121     Вызывает writeElement(items[idx])
```

<a id="sym-10254"></a>

## Write

Source/Programs/Shared/EpicGames.Core/BinaryWriterExtensions.cs, строка 180 · method

```
Write(this BinaryWriter writer, Type fieldType, object value)
```

AST · строки 180–233

```
182 Если fieldType == typeof(string)
184   Вызывает writer.Write((string)value)
186 Иначе
186   Если fieldType == typeof(bool)
188     Вызывает writer.Write((bool)value)
190   Иначе
190     Если fieldType == typeof(int)
192       Вызывает writer.Write((int)value)
194     Иначе
194       Если fieldType == typeof(float)
196         Вызывает writer.Write((float)value)
198       Иначе
198         Если fieldType == typeof(double)
200           Вызывает writer.Write((double)value)
202         Иначе
202           Если fieldType.IsEnum
204             Вызывает writer.Write((int)value)
206           Иначе
206             Если fieldType == typeof(string[])
208               Вызывает writer.Write((string[])value)
210             Иначе
210               Если fieldType == typeof(bool?)
212                 Объявляет — bool? nullableValue = (bool?)value;
213                 Вызывает writer.Write(nullableValue.HasValue ? nullableValue.Value ? 1 : 0 : -1)
215               Иначе
215                 Если fieldType == typeof(FileReference)
217                   Вызывает writer.Write((FileReference)value)
219                 Иначе
219                   Если fieldType.IsArray && fieldType.GetElementType()!.IsEnum
221                     Объявляет — List<int> arrayEnumValuesAsInts = [];
222                     Объявляет — Array arrayValues = (Array)value;
223                     Перебор — foreach (object arrayValue in arrayValues)
225                       Вызывает arrayEnumValuesAsInts.Add((int)arrayValue)
227                     Вызывает writer.Write(arrayEnumValuesAsInts, writer.Write)
230                   Иначе
231                     Выбрасывает исключение — throw new Exception(String.Format("Unsupported type '{0}' for binary serialization", fieldType.Name));
```

<a id="sym-10255"></a>

## Boxed

Source/Programs/Shared/EpicGames.Core/Boxed.cs, строка 20 · method

```
Boxed(T value)
```

Границы Ctags · строки 20–23

```
22 Записывает в Value значение value
```

<a id="sym-10256"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Boxed.cs, строка 26 · method

```
ToString()
```

AST · строки 26–29

```
28 Возвращает Value?.ToString()
```

<a id="sym-10257"></a>

## operator T

Source/Programs/Shared/EpicGames.Core/Boxed.cs, строка 35 · method

```
operator T(Boxed<T> boxed)
```

Границы Ctags · строки 35–38

```
37 Возвращает boxed.Value
```

<a id="sym-10258"></a>

## operator Boxed<T>

Source/Programs/Shared/EpicGames.Core/Boxed.cs, строка 44 · method

```
operator Boxed<T>(T value)
```

Границы Ctags · строки 44–47

```
46 Возвращает new Boxed<T>(value)
```

<a id="sym-10259"></a>

## BuzHash

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 47 · method

```
BuzHash()
```

Границы Ctags · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-10260"></a>

## BuzHash

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 56 · method

```
BuzHash(uint state)
```

Границы Ctags · строки 56–59

```
58 Записывает в _state значение state
```

<a id="sym-10261"></a>

## Reset

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 64 · method

```
Reset()
```

AST · строки 64–67

```
66 Записывает в _state значение 0
```

<a id="sym-10262"></a>

## Add

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 73 · method

```
Add(byte value)
```

AST · строки 73–76

```
75 Записывает в _state значение Add(_state, value)
```

<a id="sym-10263"></a>

## Add

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 82 · method

```
Add(ReadOnlySpan<byte> span)
```

AST · строки 82–85

```
84 Записывает в _state значение Add(_state, span)
```

<a id="sym-10264"></a>

## Add

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 93 · method

```
Add(uint state, byte value)
```

AST · строки 93–96

```
95 Возвращает Rol32(state, 1) ^ s_table[value]
```

<a id="sym-10265"></a>

## Add

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 104 · method

```
Add(uint state, ReadOnlySpan<byte> data)
```

AST · строки 104–115

```
106 Операция — fixed (uint* table = s_table) fixed (byte* dataPtr = data) { for (int idx = 0; idx < data.Length; idx++) { state = Rol32(state, 1) ^ table[dataPtr[idx]]; } }
114 Возвращает state
```

<a id="sym-10266"></a>

## Sub

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 122 · method

```
Sub(byte value, int count)
```

AST · строки 122–125

```
124 Обновляет _state операцией ^= с Rol32(s_table[value], (int)(count - 1))
```

<a id="sym-10267"></a>

## Sub

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 133 · method

```
Sub(uint state, byte value, int count)
```

AST · строки 133–136

```
135 Возвращает state ^ Rol32(s_table[value], (int)(count - 1))
```

<a id="sym-10268"></a>

## Sub

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 145 · method

```
Sub(uint state, ReadOnlySpan<byte> data, int count)
```

AST · строки 145–156

```
147 Операция — fixed (uint* table = s_table) fixed (byte* dataPtr = data) { for (int idx = 0; idx < data.Length; idx++) { state ^= Rol32(s_table[dataPtr[idx]], --count); } }
155 Возвращает state
```

<a id="sym-10269"></a>

## Update

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 162 · method

```
Update(ReadOnlySpan<byte> data)
```

AST · строки 162–168

```
164 Цикл — for (int idx = 0; idx < data.Length; ++idx)
166   Вызывает Add(data[idx])
```

<a id="sym-10270"></a>

## Update

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 180 · method

```
Update(ReadOnlySpan<byte> prev, ReadOnlySpan<byte> next, int windowSize, uint threshold, ref uint state)
```

AST · строки 180–204

```
183 Вызывает Debug.Assert(prev.Length == next.Length)
185 Операция — fixed (uint* table = s_table) fixed (byte* prevPtr = prev) fixed (byte* nextPtr = next) { uint hash = state; for (int idx = 0; idx < prev.Length; idx++) { if (hash < threshold) { state = hash; return idx; } hash ^= Rol32(table[prevPtr[idx]], windowSize - 1); hash = Rol32(hash, 1) ^ table[nextPtr[idx]]; } state = hash; }
203 Возвращает -1
```

<a id="sym-10271"></a>

## FindSplitPoints

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 214 · method

```
FindSplitPoints(ReadOnlySpan<byte> span, int minSize, int maxSize, int targetSize)
```

AST · строки 214–233

```
216 Объявляет — List<(int, uint)> chunkPoints = [];
218 Объявляет — int offset = 0;
219 Цикл — for (; ; )
221   Объявляет — int length = FindChunkLength(span[offset..], minSize, maxSize, targetSize, out uint rollingHash);
223   Обновляет offset операцией += с length
224   Если offset >= span.Length
226     Выходит из ближайшего цикла или switch — break;
229   Вызывает chunkPoints.Add((offset, rollingHash))
232 Возвращает chunkPoints
```

<a id="sym-10272"></a>

## FindCandidateSplitPoints

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 243 · method

```
FindCandidateSplitPoints(ReadOnlySpan<byte> span, int windowSize, uint threshold)
```

AST · строки 243–274

```
245 Объявляет — List<(int, uint)> offsets = [];
246 Если span.Length < windowSize
248   Возвращает offsets
251 Объявляет — uint state = Add(0, span[0..windowSize]);
253 Объявляет — ReadOnlySpan<byte> prev = span.Slice(0, span.Length - windowSize);
254 Объявляет — ReadOnlySpan<byte> next = span.Slice(windowSize);
256 Операция — fixed (uint* table = s_table) fixed (byte* prevPtr = prev) fixed (byte* nextPtr = next) { uint hash = state; for (int idx = 0; idx < prev.Length; idx++) { if (hash < threshold) { offsets.Add((idx + windowSize, hash)); } hash ^= Rol32(table[prevPtr[idx]], windowSize - 1); hash = Rol32(hash, 1) ^ table[nextPtr[idx]]; } state = hash; }
273 Возвращает offsets
```

<a id="sym-10273"></a>

## Get

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 280 · method

```
Get()
```

AST · строки 280–283

```
282 Возвращает _state
```

<a id="sym-10274"></a>

## Rol32

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 285 · method

```
Rol32(uint v, int n)
```

AST · строки 285–289

```
287 Обновляет n операцией &= с 31
288 Возвращает ((v) << (n)) | ((v) >> (32 - n))
```

<a id="sym-10275"></a>

## GetThreshold

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 296 · method

```
GetThreshold(int targetSize)
```

AST · строки 296–299

```
298 Возвращает (uint)((1L << 32) / targetSize)
```

<a id="sym-10276"></a>

## FindChunkLength

Source/Programs/Shared/EpicGames.Core/BuzHash.cs, строка 310 · method

```
FindChunkLength(ReadOnlySpan<byte> inputData, int minSize, int maxSize, int targetSize, out uint rollingHash)
```

AST · строки 310–354

```
313 Если minSize == targetSize && maxSize == targetSize
315   Записывает в rollingHash значение 0
316   Возвращает Math.Min(inputData.Length, maxSize)
320 Объявляет — int maxLength = maxSize;
321 Если maxLength < inputData.Length
323   Записывает в inputData значение inputData.Slice(0, maxLength)
326 Объявляет — int windowSize = minSize;
329 Объявляет — int length = Math.Min(windowSize, inputData.Length);
330 Записывает в rollingHash значение Add(0, inputData.Slice(0, length))
333 Объявляет — uint rollingHashThreshold = (uint)((1L << 32) / (targetSize - minSize));
336 Если length < inputData.Length
338   Вызывает Debug.Assert(length >= windowSize)
340   Объявляет — ReadOnlySpan<byte> tailSpan = inputData.Slice(length - windowSize, inputData.Length - windowSize);
341   Объявляет — ReadOnlySpan<byte> headSpan = inputData.Slice(length);
343   Объявляет — int count = Update(tailSpan, headSpan, minSize, rollingHashThreshold, ref rollingHash);
344   Если count != -1
346     Обновляет length операцией += с count
347     Возвращает length
350   Обновляет length операцией += с headSpan.Length
353 Возвращает length
```

<a id="sym-10277"></a>

## Chunk

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 20 · method

```
Chunk(int runningIndex, int size)
```

Границы Ctags · строки 20–24

```
22 Записывает в RunningIndex значение runningIndex
23 Записывает в Data значение new byte[size]
```

<a id="sym-10278"></a>

## ByteArrayBuilder

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 43 · method

```
ByteArrayBuilder(int chunkSize)
```

Границы Ctags · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-10279"></a>

## ByteArrayBuilder

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 53 · method

```
ByteArrayBuilder(int initialSize = 4096, int chunkSize = 4096)
```

Границы Ctags · строки 53–58

```
55 Записывает в _currentChunk значение new Chunk(0, initialSize)
56 Вызывает _chunks.Add(_currentChunk)
57 Записывает в _chunkSize значение chunkSize
```

<a id="sym-10280"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 63 · method

```
Clear()
```

AST · строки 63–69

```
65 Записывает в _currentChunk значение _chunks[0]
66 Записывает в _currentChunk.Length значение 0
67 Вызывает _chunks.RemoveRange(1, _chunks.Count - 1)
68 Записывает в Length значение 0
```

<a id="sym-10281"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 72 · method

```
GetSpan(int sizeHint)
```

AST · строки 72–72

```
72 Результат выражения — GetMemory(sizeHint).Span
```

<a id="sym-10282"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 75 · method

```
GetMemory(int sizeHint)
```

AST · строки 75–84

```
77 Объявляет — int requiredSize = _currentChunk.Length + Math.Max(sizeHint, 1);
78 Если requiredSize > _currentChunk.Data.Length
80   Записывает в _currentChunk значение new Chunk(_currentChunk.RunningIndex + _currentChunk.Length, Math.Max(sizeHint, _chunkSize))
81   Вызывает _chunks.Add(_currentChunk)
83 Возвращает _currentChunk.Data.AsMemory(_currentChunk.Length)
```

<a id="sym-10283"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 87 · method

```
Advance(int length)
```

AST · строки 87–96

```
89 Если length < 0 || _currentChunk.Length + length > _currentChunk.Data.Length
91   Выбрасывает исключение — throw new ArgumentException("Length exceeds possible size of data written to output buffer", nameof(length));
94 Обновляет _currentChunk.Length операцией += с length
95 Обновляет Length операцией += с length
```

<a id="sym-10284"></a>

## AppendTo

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 102 · method

```
AppendTo(ReadOnlySequenceBuilder<byte> builder)
```

AST · строки 102–108

```
104 Перебор — foreach (Chunk chunk in _chunks)
106   Вызывает builder.Append(chunk.WrittenMemory)
```

<a id="sym-10285"></a>

## AsMemory

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 114 · method

```
AsMemory()
```

AST · строки 114–124

```
116 Если _chunks.Count == 1
118   Возвращает _chunks[0].WrittenMemory
121 Иначе
122   Возвращает ToByteArray()
```

<a id="sym-10286"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 130 · method

```
AsSequence()
```

AST · строки 130–135

```
132 Объявляет — ReadOnlySequenceBuilder<byte> builder = new();
133 Вызывает AppendTo(builder)
134 Возвращает builder.Construct()
```

<a id="sym-10287"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 142 · method

```
AsSequence(int offset)
```

AST · строки 142–146

```
145 Возвращает AsSequence().Slice(offset)
```

<a id="sym-10288"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 154 · method

```
AsSequence(int offset, int length)
```

AST · строки 154–158

```
157 Возвращает AsSequence().Slice(offset, length)
```

<a id="sym-10289"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 164 · method

```
CopyTo(Span<byte> span)
```

AST · строки 164–171

```
166 Перебор — foreach (Chunk chunk in _chunks)
168   Объявляет — Span<byte> output = span.Slice(chunk.RunningIndex);
169   Вызывает chunk.WrittenSpan.CopyTo(output)
```

<a id="sym-10290"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Core/ByteArrayBuilder.cs, строка 177 · method

```
ToByteArray()
```

AST · строки 177–182

```
179 Объявляет — byte[] data = new byte[Length];
180 Вызывает CopyTo(data)
181 Возвращает data
```

<a id="sym-10291"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 56 · method

```
Parse(string text)
```

AST · строки 56–56

```
56 Результат выражения — new(StringUtils.ParseHexString(text))
```

<a id="sym-10292"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 64 · method

```
TryParse(ReadOnlySpan<byte> text, out ByteString byteString)
```

AST · строки 64–77

```
66 Объявляет — byte[]? bytes;
67 Если StringUtils.TryParseHexString(text, out bytes)
69   Записывает в byteString значение new ByteString(bytes)
70   Возвращает true
73 Иначе
74   Записывает в byteString значение default
75   Возвращает false
```

<a id="sym-10293"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 85 · method

```
TryParse(Utf8String text, out ByteString byteString)
```

AST · строки 85–85

```
85 Результат выражения — TryParse(text.Span, out byteString)
```

<a id="sym-10294"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 93 · method

```
TryParse(string text, out ByteString byteString)
```

AST · строки 93–106

```
95 Объявляет — byte[]? bytes;
96 Если StringUtils.TryParseHexString(text, out bytes)
98   Записывает в byteString значение new ByteString(bytes)
99   Возвращает true
102 Иначе
103   Записывает в byteString значение default
104   Возвращает false
```

<a id="sym-10295"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 118 · method

```
GetHashCode()
```

AST · строки 118–123

```
120 Объявляет — HashCode hashCode = new();
121 Вызывает hashCode.AddBytes(Data.Span)
122 Возвращает hashCode.ToHashCode()
```

<a id="sym-10296"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 126 · method

```
ToString()
```

AST · строки 126–126

```
126 Результат выражения — StringUtils.FormatHexString(Data.Span)
```

<a id="sym-10297"></a>

## ToUtf8String

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 131 · method

```
ToUtf8String()
```

AST · строки 131–131

```
131 Результат выражения — StringUtils.FormatUtf8HexString(Data.Span)
```

<a id="sym-10298"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 134 · method

```
operator ==(ByteString left, ByteString right)
```

AST C# · строки 134–134

```
134 Результат выражения — left.Equals(right)
```

<a id="sym-10299"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 135 · method

```
operator !=(ByteString left, ByteString right)
```

AST C# · строки 135–135

```
135 Результат выражения — !(left == right)
```

<a id="sym-10300"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 136 · method

```
operator <(ByteString left, ByteString right)
```

AST C# · строки 136–136

```
136 Результат выражения — left.CompareTo(right) < 0
```

<a id="sym-10301"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 139 · method

```
operator >=(ByteString left, ByteString right)
```

AST C# · строки 139–139

```
139 Результат выражения — left.CompareTo(right) >= 0
```

<a id="sym-10302"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 149 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 149–149

```
149 Результат выражения — ByteString.Parse(reader.GetUtf8String())
```

<a id="sym-10303"></a>

## Write

Source/Programs/Shared/EpicGames.Core/ByteString.cs, строка 152 · method

```
Write(Utf8JsonWriter writer, ByteString value, JsonSerializerOptions options)
```

AST · строки 152–152

```
152 Результат выражения — writer.WriteStringValue(value.ToUtf8String().Span)
```

<a id="sym-10304"></a>

## CancellationTask

Source/Programs/Shared/EpicGames.Core/CancellationTask.cs, строка 28 · method

```
CancellationTask(CancellationToken token)
```

Границы Ctags · строки 28–32

```
30 Записывает в _completionSource значение new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously)
31 Записывает в _registration значение token.Register(() => _completionSource.TrySetResult(true))
```

<a id="sym-10305"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/CancellationTask.cs, строка 42 · method

```
Dispose()
```

AST · строки 42–45

```
44 Вызывает _registration.Dispose()
```

<a id="sym-10306"></a>

## CreateSelfSignedCert

Source/Programs/Shared/EpicGames.Core/CertificateUtils.cs, строка 22 · method

```
CreateSelfSignedCert(string dnsName, string friendlyName)
```

AST · строки 22–51

```
24 Записывает в dnsName значение Regex.Replace(dnsName, @"^[a-zA-Z]+://", "")
25 Записывает в dnsName значение Regex.Replace(dnsName, "/.*$", "")
27 Область использования — using (RSA algorithm = RSA.Create(2048))
29   Объявляет — X500DistinguishedName distinguishedName = new($"CN={dnsName}");
30   Объявляет — CertificateRequest request = new(distinguishedName, algorithm, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
32   Вызывает request.CertificateExtensions.Add(new X509BasicConstraintsExtension(false, false, 0, true))
33   Вызывает request.CertificateExtensions.Add(new X509KeyUsageExtension(X509KeyUsageFlags.KeyEncipherment | X509KeyUsageFlags.DigitalSignature, true))
34   Вызывает request.CertificateExtensions.Add(new X509EnhancedKeyUsageExtension([new Oid("1.3.6.1.5.5.7.3.1")], true))
36   Объявляет — SubjectAlternativeNameBuilder alternativeNameBuilder = new();
37   Вызывает alternativeNameBuilder.AddDnsName(dnsName)
38   Вызывает request.CertificateExtensions.Add(alternativeNameBuilder.Build(true))
41   Область использования — using (X509Certificate2 certificate = request.CreateSelfSigned(new DateTimeOffset(DateTime.UtcNow.AddDays(-1)), new DateTimeOffset(DateTime.UtcNow.AddDays(800))))
43     Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
45       Записывает в certificate.FriendlyName значение friendlyName
47     Объявляет — byte[] privateCertData = certificate.Export(X509ContentType.Pkcs12);
48     Возвращает privateCertData
```

<a id="sym-10307"></a>

## ChannelWithRefCount

Source/Programs/Shared/EpicGames.Core/ChannelWithRefCount.cs, строка 24 · method

```
ChannelWithRefCount(Channel<T> inner)
```

Границы Ctags · строки 24–28

```
26 Записывает в Reader значение inner.Reader
27 Записывает в Writer значение inner.Writer
```

<a id="sym-10308"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/ChannelWithRefCount.cs, строка 33 · method

```
AddRef()
```

AST · строки 33–37

```
35 Вызывает Interlocked.Increment(ref _count)
36 Возвращает this
```

<a id="sym-10309"></a>

## Release

Source/Programs/Shared/EpicGames.Core/ChannelWithRefCount.cs, строка 42 · method

```
Release()
```

AST · строки 42–49

```
44 Если Interlocked.Decrement(ref _count) == 0
46   Вызывает OnComplete?.Invoke()
47   Вызывает Writer.Complete()
```

<a id="sym-10310"></a>

## WithRefCount

Source/Programs/Shared/EpicGames.Core/ChannelWithRefCount.cs, строка 60 · method

```
WithRefCount(this Channel<T> channel)
```

AST · строки 60–61

```
61 Результат выражения — new(channel)
```

<a id="sym-10311"></a>

## StartAsync

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 19 · method

```
StartAsync()
```

Комментарий исходника

```
<summary>
Start the ticker
</summary>
```

<a id="sym-10312"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 24 · method

```
StopAsync()
```

Комментарий исходника

```
<summary>
Stop the ticker
</summary>
```

<a id="sym-10313"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 50 · method

```
AddTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask<TimeSpan?>> tickAsync, ILogger logger)
```

Комментарий исходника

```
<summary>
Create an event that will trigger after the given time
</summary>
<param name="name">Name of the event</param>
<param name="interval">Time after which the event will trigger</param>
<param name="tickAsync">Callback for the tick. Returns the time interval until the next tick, or null to cancel the tick.</param>
<param name="logger">Logger for error messages</param>
<returns>Handle to the event</returns>
```

<a id="sym-10314"></a>

## AddSharedTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 61 · method

```
AddSharedTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

Комментарий исходника

```
<summary>
Create a ticker shared between all server processes.
Callback can be run inside any available process but will still only be called once per tick.
</summary>
<param name="name">Name of the event</param>
<param name="interval">Time after which the event will trigger</param>
<param name="tickAsync">Callback for the tick. Returns the time interval until the next tick, or null to cancel the tick.</param>
<param name="logger">Logger for error messages</param>
<returns>New ticker instance</returns>
```

<a id="sym-10315"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 70 · method

```
DisposeAsync()
```

AST · строки 70–70

```
70 Результат выражения — new()
```

<a id="sym-10316"></a>

## StartAsync

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 73 · method

```
StartAsync()
```

AST · строки 73–73

```
73 Результат выражения — Task.CompletedTask
```

<a id="sym-10317"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 76 · method

```
StopAsync()
```

AST · строки 76–76

```
76 Результат выражения — Task.CompletedTask
```

<a id="sym-10318"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 91 · method

```
AddTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask<TimeSpan?>> tickAsync, ILogger logger)
```

AST · строки 91–94

```
93 Возвращает new NullTicker()
```

<a id="sym-10319"></a>

## AddSharedTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 97 · method

```
AddSharedTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

AST · строки 97–100

```
99 Возвращает new NullTicker()
```

<a id="sym-10320"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 121 · method

```
AddTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask<TimeSpan?>> tickAsync, ILogger logger)
```

AST · строки 121–124

```
123 Выбрасывает исключение — throw new NotImplementedException("Not available in stub implementation");
```

<a id="sym-10321"></a>

## AddSharedTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 127 · method

```
AddSharedTicker(string name, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

AST · строки 127–130

```
129 Выбрасывает исключение — throw new NotImplementedException("Not available in stub implementation");
```

<a id="sym-10322"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 136 · method

```
Advance(TimeSpan delta)
```

AST · строки 136–139

```
138 Обновляет _utcNow операцией += с delta
```

<a id="sym-10323"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 156 · method

```
AddTicker(this IClock clock, string name, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

AST · строки 156–166

```
158 Вложенное определение — async ValueTask<TimeSpan?> WrappedTrigger(CancellationToken token)
165 Возвращает clock.AddTicker(name, interval, WrappedTrigger, logger)
```

<a id="sym-10324"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 176 · method

```
AddTicker(this IClock clock, TimeSpan interval, Func<CancellationToken, ValueTask<TimeSpan?>> tickAsync, ILogger logger)
```

AST · строки 176–177

```
177 Результат выражения — clock.AddTicker(typeof(T).Name, interval, tickAsync, logger)
```

<a id="sym-10325"></a>

## AddTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 187 · method

```
AddTicker(this IClock clock, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

AST · строки 187–188

```
188 Результат выражения — clock.AddTicker(typeof(T).Name, interval, tickAsync, logger)
```

<a id="sym-10326"></a>

## AddSharedTicker

Source/Programs/Shared/EpicGames.Core/Clock.cs, строка 198 · method

```
AddSharedTicker(this IClock clock, TimeSpan interval, Func<CancellationToken, ValueTask> tickAsync, ILogger logger)
```

AST · строки 198–199

```
199 Результат выражения — clock.AddSharedTicker(typeof(T).Name, interval, tickAsync, logger)
```

<a id="sym-10327"></a>

## Configure

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 23 · method

```
Configure(CommandLineArguments arguments, ILogger logger)
```

Комментарий исходника

```
<summary>
Configure this object with the given command line arguments
</summary>
<param name="arguments">Command line arguments</param>
<param name="logger">Logger for output</param>
```

<a id="sym-10328"></a>

## GetParameters

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 30 · method

```
GetParameters(CommandLineArguments arguments)
```

Комментарий исходника

```
<summary>
Gets all command line parameters to show in help for this command
</summary>
<param name="arguments">The command line arguments</param>
<returns>List of name/description pairs</returns>
```

<a id="sym-10329"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 37 · method

```
ExecuteAsync(ILogger logger)
```

Комментарий исходника

```
<summary>
Execute this command
</summary>
<param name="logger">The logger to use for this command</param>
<returns>Exit code</returns>
```

<a id="sym-10330"></a>

## CreateInstance

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 68 · method

```
CreateInstance(IServiceProvider serviceProvider)
```

Комментарий исходника

```
<summary>
Create a command instance
</summary>
```

<a id="sym-10331"></a>

## CommandAttribute

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 103 · method

```
CommandAttribute(string name, string description)
```

Границы Ctags · строки 103–107

```
105 Записывает в Names значение [name]
106 Записывает в Description значение description
```

<a id="sym-10332"></a>

## CommandAttribute

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 115 · method

```
CommandAttribute(string category, string name, string description)
```

Границы Ctags · строки 115–119

```
117 Записывает в Names значение [category, name]
118 Записывает в Description значение description
```

<a id="sym-10333"></a>

## Configure

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 129 · method

```
Configure(CommandLineArguments arguments, ILogger logger)
```

AST · строки 129–132

```
131 Вызывает arguments.ApplyTo(this, logger)
```

<a id="sym-10334"></a>

## GetParameters

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 135 · method

```
GetParameters(CommandLineArguments arguments)
```

AST · строки 135–138

```
137 Возвращает CommandLineArguments.GetParameters(GetType())
```

<a id="sym-10335"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 141 · method

```
ExecuteAsync(ILogger logger)
```

Явное объявление · строки 141–141

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-10336"></a>

## CommandFactory

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 156 · method

```
CommandFactory(string[] names, string description, bool advertise, bool acceptsPositionalArguments, Type type)
```

Границы Ctags · строки 156–163

```
158 Записывает в Names значение names
159 Записывает в Description значение description
160 Записывает в Advertise значение advertise
161 Записывает в AcceptsPositionalArguments значение acceptsPositionalArguments
162 Записывает в Type значение type
```

<a id="sym-10337"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 166 · method

```
ToString()
```

AST · строки 166–166

```
166 Результат выражения — String.Join(" ", Names)
```

<a id="sym-10338"></a>

## AddCommandsFromAssembly

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 179 · method

```
AddCommandsFromAssembly(this IServiceCollection services, Assembly assembly)
```

AST · строки 179–194

```
181 Объявляет — List<(CommandAttribute, Type)> commands = [];
182 Перебор — foreach (Type type in assembly.GetTypes())
184   Если typeof(ICommand).IsAssignableFrom(type) && !type.IsAbstract
186     Объявляет — CommandAttribute? attribute = type.GetCustomAttribute<CommandAttribute>();
187     Если attribute != null
189       Вызывает services.AddTransient(type)
190       Вызывает services.AddTransient(typeof(ICommandFactory), sp => new CommandFactory(attribute.Names, attribute.Description, attribute.Advertise, attribute.AcceptsPositionalArguments, type))
```

<a id="sym-10339"></a>

## RunAsync

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 204 · method

```
RunAsync(CommandLineArguments args, IServiceProvider serviceProvider, Type? defaultCommandType, string? toolDescription = null)
```

AST · строки 204–318

```
207 Объявляет — List<ICommandFactory> commandFactories = [.. serviceProvider.GetServices<ICommandFactory>()];
210 Объявляет — ICommand? command = null;
211 Объявляет — ICommandFactory? commandFactory = null;
214 Объявляет — string[] positionalArgs = args.GetPositionalArguments();
215 Если positionalArgs.Length == 0
217   Если defaultCommandType == null || args.HasOption("-Help")
219     Если toolDescription != null
221       Перебор — foreach (string line in toolDescription.Split('\n'))
223         Вызывает Console.WriteLine(line)
225       Вызывает Console.WriteLine("")
228     Вызывает Console.WriteLine("Usage:")
229     Вызывает Console.WriteLine("    [Command] [-Option1] [-Option2]...")
230     Вызывает Console.WriteLine("")
231     Вызывает Console.WriteLine("Commands:")
233     Вызывает PrintCommands(commandFactories)
235     Вызывает Console.WriteLine("")
236     Вызывает Console.WriteLine("Specify \"<CommandName> -Help\" for command-specific help")
237     Возвращает 0
240   Иначе
241     Записывает в command значение (ICommand)serviceProvider.GetService(defaultCommandType)!
245 Иначе
246   Перебор — foreach (ICommandFactory factory in commandFactories)
248     Объявляет — IEnumerable<string> positionalArgsEnum = positionalArgs;
249     Если factory.AcceptsPositionalArguments && factory.Names.Count < positionalArgs.Length
251       Записывает в positionalArgsEnum значение positionalArgsEnum.Take(factory.Names.Count)
253     Если factory.Names.SequenceEqual(positionalArgsEnum, StringComparer.OrdinalIgnoreCase)
255       Вызывает args.RemovePositionalArguments(factory.Names.Count)
256       Записывает в command значение factory.CreateInstance(serviceProvider)
257       Записывает в commandFactory значение factory
258       Выходит из ближайшего цикла или switch — break;
261   Если command == null
263     Вызывает ConsoleUtils.WriteError($"Invalid command '{String.Join(" ", positionalArgs)}'")
264     Вызывает Console.WriteLine("")
265     Вызывает Console.WriteLine("Available commands:")
267     Вызывает PrintCommands(commandFactories)
268     Возвращает 1
273 Если args.HasOption("-Help")
275   Если commandFactory == null
277     Вызывает HelpUtils.PrintHelp(null, null, command.GetParameters(args))
280   Иначе
281     Вызывает HelpUtils.PrintHelp($"Command: {String.Join(" ", commandFactory.Names)}", commandFactory.Description, command.GetParameters(args))
283   Возвращает 1
287 Объявляет — ILogger logger = serviceProvider.GetRequiredService<ILogger<Command>>();
288 Защищённый блок — try
290   Вызывает command.Configure(args, logger)
291   Вызывает args.CheckAllArgumentsUsed(logger)
293   Обработчик исключения — catch (CommandLineArgumentException ex)
295     Вызывает ConsoleUtils.WriteError(ex.Message)
296     Вызывает Console.WriteLine("")
297     Вызывает Console.WriteLine("Valid parameters:")
299     Вызывает HelpUtils.PrintTable(command.GetParameters(args), 4, 24)
300     Возвращает 1
304 Защищённый блок — try
306   Возвращает await command.ExecuteAsync(logger)
308   Обработчик исключения — catch (FatalErrorException ex)
310     Вызывает logger.LogCritical(ex, "Fatal error: {Message}", ex.Message)
311     Возвращает ex.ExitCode
313   Обработчик исключения — catch (Exception ex)
315     Вызывает logger.LogCritical(ex, "Fatal error: {ExceptionInfo}", ex.ToString())
316     Возвращает 1
```

<a id="sym-10340"></a>

## PrintCommands

Source/Programs/Shared/EpicGames.Core/CommandHost.cs, строка 324 · method

```
PrintCommands(IEnumerable<ICommandFactory> attributes)
```

AST · строки 324–335

```
326 Объявляет — List<KeyValuePair<string, string>> commands = [];
327 Перебор — foreach (ICommandFactory attribute in attributes)
329   Если attribute.Advertise
331     Вызывает commands.Add(new KeyValuePair<string, string>(String.Join(" ", attribute.Names), attribute.Description))
334 Вызывает HelpUtils.PrintTable([.. commands.OrderBy(x => x.Key)], 4, 20)
```

<a id="sym-10341"></a>

## CommandLineArgumentListView

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 36 · method

```
CommandLineArgumentListView(CommandLineArguments argumentList)
```

Границы Ctags · строки 36–39

```
38 Записывает в Arguments значение argumentList.GetRawArray()
```

<a id="sym-10342"></a>

## CommandLineArgumentException

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 51 · method

```
CommandLineArgumentException(string message)
```

Границы Ctags · строки 51–54

```
53 Пустое тело функции.
```

<a id="sym-10343"></a>

## CommandLineArgumentException

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 61 · method

```
CommandLineArgumentException(string message, Exception innerException)
```

Границы Ctags · строки 61–64

```
63 Пустое тело функции.
```

<a id="sym-10344"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 70 · method

```
ToString()
```

AST · строки 70–73

```
72 Возвращает Message
```

<a id="sym-10345"></a>

## ArgumentTarget

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 98 · method

```
ArgumentTarget(MemberInfo member, Type valueType, Action<object?, object?> setValue, Func<object?, object?> getValue, CommandLineAttribute[] attributes)
```

Границы Ctags · строки 98–105

```
100 Записывает в Member значение member
101 Записывает в ValueType значение valueType
102 Записывает в SetValue значение setValue
103 Записывает в GetValue значение getValue
104 Записывает в Attributes значение attributes
```

<a id="sym-10346"></a>

## CommandLineArguments

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 147 · method

```
CommandLineArguments(string[] arguments)
```

Границы Ctags · строки 147–217

```
149 Записывает в _arguments значение arguments
150 Записывает в _flagArguments значение new BitArray(arguments.Length)
151 Записывает в _usedArguments значение new BitArray(arguments.Length)
154 Записывает в _nextArgumentIndex значение new int[arguments.Length]
155 Цикл — for (int idx = 0; idx < arguments.Length; idx++)
157   Записывает в _nextArgumentIndex[idx] значение -1
161 Объявляет — int[] lastArgumentIndex = new int[arguments.Length];
164 Записывает в _argumentToFirstIndex значение new Dictionary<string, int>(arguments.Length, StringComparer.OrdinalIgnoreCase)
165 Цикл — for (int idx = 0; idx < arguments.Length; idx++)
167   Если arguments[idx].Equals("--", StringComparison.Ordinal)
170     Вызывает MarkAsUsed(idx++)
171     Цикл — for (; idx < arguments.Length; idx++)
173       Вызывает _positionalArgumentIndices.Add(idx)
175     Выходит из ближайшего цикла или switch — break;
177   Иначе
177     Если arguments[idx].StartsWith('-')
180       Объявляет — int separatorIdx = arguments[idx].IndexOfAny(s_valueSeparators);
181       Если separatorIdx == -1
184         Если !_argumentToFirstIndex.TryAdd(arguments[idx], idx)
186           Вызывает _usedArguments.Set(idx, true)
190         Вызывает _flagArguments.Set(idx, true)
193       Иначе
195         Объявляет — string prefix = arguments[idx].Substring(0, separatorIdx + 1);
198         Объявляет — int existingArgumentIndex;
199         Если _argumentToFirstIndex.TryGetValue(prefix, out existingArgumentIndex)
201           Записывает в _nextArgumentIndex[lastArgumentIndex[existingArgumentIndex]] значение idx
202           Записывает в lastArgumentIndex[existingArgumentIndex] значение idx
205         Иначе
206           Вызывает _argumentToFirstIndex.Add(prefix, idx)
207           Записывает в lastArgumentIndex[idx] значение idx
212     Иначе
214       Вызывает _positionalArgumentIndices.Add(idx)
```

<a id="sym-10347"></a>

## HasBeenUsed

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 236 · method

```
HasBeenUsed(int index)
```

AST · строки 236–239

```
238 Возвращает _usedArguments.Get(index)
```

<a id="sym-10348"></a>

## MarkAsUsed

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 245 · method

```
MarkAsUsed(int index)
```

AST · строки 245–248

```
247 Вызывает _usedArguments.Set(index, true)
```

<a id="sym-10349"></a>

## MarkAsUnused

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 254 · method

```
MarkAsUnused(int index)
```

AST · строки 254–257

```
256 Вызывает _usedArguments.Set(index, false)
```

<a id="sym-10350"></a>

## HasOption

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 264 · method

```
HasOption(string option)
```

AST · строки 264–273

```
266 Объявляет — int index;
267 Если _argumentToFirstIndex.TryGetValue(option, out index)
269   Вызывает _usedArguments.Set(index, true)
270   Возвращает true
272 Возвращает false
```

<a id="sym-10351"></a>

## HasValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 280 · method

```
HasValue(string prefix)
```

AST · строки 280–284

```
282 Вызывает CheckValidPrefix(prefix)
283 Возвращает _argumentToFirstIndex.ContainsKey(prefix)
```

<a id="sym-10352"></a>

## GetPositionalArgumentCount

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 290 · method

```
GetPositionalArgumentCount()
```

AST · строки 290–293

```
292 Возвращает _positionalArgumentIndices.Count
```

<a id="sym-10353"></a>

## GetPositionalArgumentIndex

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 300 · method

```
GetPositionalArgumentIndex(int num)
```

AST · строки 300–303

```
302 Возвращает _positionalArgumentIndices[num]
```

<a id="sym-10354"></a>

## TryGetPositionalArgument

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 310 · method

```
TryGetPositionalArgument([NotNullWhen(true)] out string? argument)
```

AST · строки 310–325

```
312 Цикл — for (int idx = 0; idx < _positionalArgumentIndices.Count; idx++)
314   Объявляет — int index = _positionalArgumentIndices[idx];
315   Если !HasBeenUsed(index)
317     Вызывает MarkAsUsed(index)
318     Записывает в argument значение _arguments[index]
319     Возвращает true
323 Записывает в argument значение null
324 Возвращает false
```

<a id="sym-10355"></a>

## GetPositionalArguments

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 331 · method

```
GetPositionalArguments()
```

AST · строки 331–341

```
333 Объявляет — string[] positionalArguments = new string[_positionalArgumentIndices.Count];
334 Цикл — for (int idx = 0; idx < positionalArguments.Length; idx++)
336   Объявляет — int index = _positionalArgumentIndices[idx];
337   Вызывает MarkAsUsed(index)
338   Записывает в positionalArguments[idx] значение _arguments[index]
340 Возвращает positionalArguments
```

<a id="sym-10356"></a>

## RemovePositionalArguments

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 347 · method

```
RemovePositionalArguments(int count)
```

AST · строки 347–350

```
349 Вызывает _positionalArgumentIndices.RemoveRange(0, count)
```

<a id="sym-10357"></a>

## GetString

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 357 · method

```
GetString(string prefix)
```

AST · строки 357–365

```
359 Объявляет — string? value;
360 Если !TryGetValue(prefix, out value)
362   Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing '{0}...' argument", prefix));
364 Возвращает value
```

<a id="sym-10358"></a>

## GetInteger

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 372 · method

```
GetInteger(string prefix)
```

AST · строки 372–380

```
374 Объявляет — int value;
375 Если !TryGetValue(prefix, out value)
377   Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing '{0}...' argument", prefix));
379 Возвращает value
```

<a id="sym-10359"></a>

## GetFileReference

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 387 · method

```
GetFileReference(string prefix)
```

AST · строки 387–395

```
389 Объявляет — FileReference? value;
390 Если !TryGetValue(prefix, out value)
392   Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing '{0}...' argument", prefix));
394 Возвращает value
```

<a id="sym-10360"></a>

## GetDirectoryReference

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 402 · method

```
GetDirectoryReference(string prefix)
```

AST · строки 402–410

```
404 Объявляет — DirectoryReference? value;
405 Если !TryGetValue(prefix, out value)
407   Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing '{0}...' argument", prefix));
409 Возвращает value
```

<a id="sym-10361"></a>

## GetStringOrDefault

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 434 · method

```
GetStringOrDefault(string prefix, string? defaultValue)
```

AST · строки 434–442

```
436 Объявляет — string? value;
437 Если !TryGetValue(prefix, out value)
439   Записывает в value значение defaultValue
441 Возвращает value
```

<a id="sym-10362"></a>

## GetIntegerOrDefault

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 450 · method

```
GetIntegerOrDefault(string prefix, int defaultValue)
```

AST · строки 450–458

```
452 Объявляет — int value;
453 Если !TryGetValue(prefix, out value)
455   Записывает в value значение defaultValue
457 Возвращает value
```

<a id="sym-10363"></a>

## GetFileReferenceOrDefault

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 467 · method

```
GetFileReferenceOrDefault(string prefix, FileReference? defaultValue)
```

AST · строки 467–475

```
469 Объявляет — FileReference? value;
470 Если !TryGetValue(prefix, out value)
472   Записывает в value значение defaultValue
474 Возвращает value
```

<a id="sym-10364"></a>

## GetDirectoryReferenceOrDefault

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 484 · method

```
GetDirectoryReferenceOrDefault(string prefix, DirectoryReference? defaultValue)
```

AST · строки 484–492

```
486 Объявляет — DirectoryReference? value;
487 Если !TryGetValue(prefix, out value)
489   Записывает в value значение defaultValue
491 Возвращает value
```

<a id="sym-10365"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 516 · method

```
TryGetValue(string prefix, [NotNullWhen(true)] out string? value)
```

AST · строки 516–535

```
518 Вызывает CheckValidPrefix(prefix)
520 Объявляет — int index;
521 Если !_argumentToFirstIndex.TryGetValue(prefix, out index)
523   Записывает в value значение null
524   Возвращает false
527 Если _nextArgumentIndex[index] != -1
529   Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Multiple {0}... arguments are specified", prefix));
532 Вызывает _usedArguments.Set(index, true)
533 Записывает в value значение _arguments[index].Substring(prefix.Length)
534 Возвращает true
```

<a id="sym-10366"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 543 · method

```
TryGetValue(string prefix, out int value)
```

AST · строки 543–563

```
546 Объявляет — string? stringValue;
547 Если !TryGetValue(prefix, out stringValue)
549   Записывает в value значение 0
550   Возвращает false
554 Защищённый блок — try
556   Записывает в value значение Int32.Parse(stringValue)
557   Возвращает true
559   Обработчик исключения — catch (Exception ex)
561     Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("The argument '{0}{1}' does not specify a valid integer", prefix, stringValue), ex);
```

<a id="sym-10367"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 571 · method

```
TryGetValue(string prefix, [NotNullWhen(true)] out FileReference? value)
```

AST · строки 571–591

```
574 Объявляет — string? stringValue;
575 Если !TryGetValue(prefix, out stringValue)
577   Записывает в value значение null
578   Возвращает false
582 Защищённый блок — try
584   Записывает в value значение new FileReference(stringValue)
585   Возвращает true
587   Обработчик исключения — catch (Exception ex)
589     Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("The argument '{0}{1}' does not specify a valid file name", prefix, stringValue), ex);
```

<a id="sym-10368"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 599 · method

```
TryGetValue(string prefix, [NotNullWhen(true)] out DirectoryReference? value)
```

AST · строки 599–619

```
602 Объявляет — string? stringValue;
603 Если !TryGetValue(prefix, out stringValue)
605   Записывает в value значение null
606   Возвращает false
610 Защищённый блок — try
612   Записывает в value значение new DirectoryReference(stringValue)
613   Возвращает true
615   Обработчик исключения — catch (Exception ex)
617     Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("The argument '{0}{1}' does not specify a valid directory name", prefix, stringValue), ex);
```

<a id="sym-10369"></a>

## GetValues

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 654 · method

```
GetValues(string prefix)
```

AST · строки 654–667

```
656 Вызывает CheckValidPrefix(prefix)
658 Объявляет — int index;
659 Если _argumentToFirstIndex.TryGetValue(prefix, out index)
661   Цикл — for (; index != -1; index = _nextArgumentIndex[index])
663     Вызывает _usedArguments.Set(index, true)
664     Передаёт управление итератору — yield return _arguments[index].Substring(prefix.Length);
```

<a id="sym-10370"></a>

## GetValues

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 675 · method

```
GetValues(string prefix, char separator)
```

AST · строки 675–684

```
677 Перебор — foreach (string value in GetValues(prefix))
679   Перебор — foreach (string splitValue in value.Split(separator))
681     Передаёт управление итератору — yield return splitValue;
```

<a id="sym-10371"></a>

## GetArgumentPrefix

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 692 · method

```
GetArgumentPrefix(ArgumentTarget target, CommandLineAttribute attribute)
```

AST · строки 692–721

```
695 Объявляет — Type valueType = target.ValueType;
696 Если valueType.IsGenericType && valueType.GetGenericTypeDefinition() == typeof(Nullable<>)
698   Записывает в valueType значение valueType.GetGenericArguments()[0]
701 Объявляет — string? prefix = attribute.Prefix;
702 Если prefix == null
704   Если valueType == typeof(bool)
706     Записывает в prefix значение String.Format("-{0}", target.Member.Name)
709   Иначе
710     Записывает в prefix значение String.Format("-{0}=", target.Member.Name)
714 Иначе
715   Если valueType != typeof(bool) && attribute.Value == null && !prefix.EndsWith('=') && !prefix.EndsWith(':')
717     Обновляет prefix операцией += с "="
720 Возвращает prefix
```

<a id="sym-10372"></a>

## ApplyTo

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 727 · method

```
ApplyTo(object targetObject)
```

AST · строки 727–730

```
729 Вызывает ApplyTo(targetObject, Log.Logger)
```

<a id="sym-10373"></a>

## ApplyTo

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 737 · method

```
ApplyTo(object targetObject, ILogger logger)
```

AST · строки 737–848

```
739 Объявляет — List<string> missingArguments = [];
742 Объявляет — List<ArgumentTarget> targets = GetArgumentTargetsForType(targetObject.GetType());
743 Перебор — foreach (ArgumentTarget target in targets)
746   Объявляет — string? requiredPrefix = null;
749   Объявляет — string? assignedArgument = null;
752   Перебор — foreach (CommandLineAttribute attribute in target.Attributes)
755     Если attribute.Positional
757       Перебор — foreach (int argIdx in _positionalArgumentIndices)
759         Объявляет — string arg = _arguments[argIdx];
760         Если ApplyArgument(targetObject, target, arg, arg, assignedArgument, logger)
762           Вызывает MarkAsUsed(argIdx)
763           Записывает в assignedArgument значение arg
769     Объявляет — string prefix = GetArgumentPrefix(target, attribute);
772     Объявляет — int firstIndex;
773     Если _argumentToFirstIndex.TryGetValue(prefix, out firstIndex)
775       Цикл — for (int index = firstIndex; index != -1; index = _nextArgumentIndex[index])
778         Объявляет — string argument = _arguments[index];
781         Объявляет — string valueText;
782         Если attribute.Value != null
784           Записывает в valueText значение attribute.Value
786         Иначе
786           Если _flagArguments.Get(index)
788             Записывает в valueText значение "true"
791           Иначе
792             Записывает в valueText значение argument.Substring(prefix.Length)
796         Если attribute.ListSeparator == 0
798           Если ApplyArgument(targetObject, target, argument, valueText, assignedArgument, logger)
800             Записывает в assignedArgument значение argument
804         Иначе
805           Перебор — foreach (string itemValueText in valueText.Split(attribute.ListSeparator))
807             Если ApplyArgument(targetObject, target, argument, itemValueText, assignedArgument, logger)
809               Записывает в assignedArgument значение argument
815         Если attribute.MarkUsed
817           Вызывает _usedArguments.Set(index, true)
823     Если attribute.Required && requiredPrefix == null
825       Записывает в requiredPrefix значение prefix
830   Если assignedArgument == null && requiredPrefix != null
832     Вызывает missingArguments.Add(requiredPrefix)
837 Если missingArguments.Count > 0
839   Если missingArguments.Count == 1
841     Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing {0} argument", missingArguments[0].Replace("=", "=...", StringComparison.Ordinal)));
844   Иначе
845     Выбрасывает исключение — throw new CommandLineArgumentException(String.Format("Missing {0} arguments", StringUtils.FormatList(missingArguments.Select(x => x.Replace("=", "=...", StringComparison.Ordinal)))));
```

<a id="sym-10374"></a>

## GetParameters

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 910 · method

```
GetParameters(Type type)
```

AST · строки 910–952

```
912 Объявляет — List<KeyValuePair<string, string>> parameters = [];
914 Объявляет — List<ArgumentTarget> targets = GetArgumentTargetsForType(type);
915 Перебор — foreach (ArgumentTarget target in targets)
917   Объявляет — StringBuilder descriptionBuilder = new();
918   Перебор — foreach (DescriptionAttribute attribute in target.Member.GetCustomAttributes<DescriptionAttribute>())
920     Если descriptionBuilder.Length > 0
922       Вызывает descriptionBuilder.Append('\n')
924     Вызывает descriptionBuilder.Append(attribute.Description)
926   Перебор — foreach (CommandLineAttribute attribute in target.Member.GetCustomAttributes<CommandLineAttribute>().Where(x => x.Description != null))
928     Если descriptionBuilder.Length > 0
930       Вызывает descriptionBuilder.Append('\n')
932     Вызывает descriptionBuilder.Append(attribute.Description)
935   Объявляет — string description = descriptionBuilder.ToString();
936   Если description.Length == 0
938     Записывает в description значение "No description available."
941   Перебор — foreach (CommandLineAttribute attribute in target.Attributes)
943     Объявляет — string prefix = GetArgumentPrefix(target, attribute);
944     Если prefix.EndsWith('=')
946       Обновляет prefix операцией += с "..."
948     Вызывает parameters.Add(new KeyValuePair<string, string>(prefix, description))
951 Возвращает parameters
```

<a id="sym-10375"></a>

## Quote

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 959 · method

```
Quote(string argument)
```

AST · строки 959–993

```
962 Объявляет — bool bInQuotes = false;
963 Цикл — for (int idx = 0; ; idx++)
965   Если idx == argument.Length
967     Возвращает argument
969   Иначе
969     Если argument[idx] == '\"'
971       Обновляет bInQuotes операцией ^= с true
973     Иначе
973       Если argument[idx] == ' '
975         Выходит из ближайшего цикла или switch — break;
980 Если argument[0] == '-'
982   Цикл — for (int idx = 1; idx < argument.Length && argument[idx] != ' '; idx++)
984     Если argument[idx] == '='
986       Возвращает String.Format("{0}=\"{1}\"", argument.Substring(0, idx), argument.Substring(idx + 1).Replace("\"", "\\\"", StringComparison.Ordinal))
992 Возвращает "\"" + argument.Replace("\"", "\\\"", StringComparison.Ordinal) + "\""
```

<a id="sym-10376"></a>

## Join

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1000 · method

```
Join(IEnumerable<string> arguments)
```

AST · строки 1000–1012

```
1002 Объявляет — StringBuilder result = new();
1003 Перебор — foreach (string argument in arguments)
1005   Если result.Length > 0
1007     Вызывает result.Append(' ')
1009   Вызывает result.Append(Quote(argument))
1011 Возвращает result.ToString()
```

<a id="sym-10377"></a>

## Split

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1019 · method

```
Split(string commandLine)
```

AST · строки 1019–1057

```
1021 Объявляет — StringBuilder argument = new();
1023 Объявляет — List<string> arguments = [];
1025 Цикл — for (int idx = 0; idx < commandLine.Length; idx++)
1027   Если !Char.IsWhiteSpace(commandLine[idx])
1029     Вызывает argument.Clear()
1030     Цикл — for (bool bInQuotes = false; idx < commandLine.Length; idx++)
1032       Если commandLine[idx] == '\"'
1034         Обновляет bInQuotes операцией ^= с true
1036       Иначе
1036         Если !bInQuotes && Char.IsWhiteSpace(commandLine[idx])
1038           Выходит из ближайшего цикла или switch — break;
1040       Вызывает argument.Append(commandLine[idx])
1042     Вызывает arguments.Add(argument.ToString())
1047 Цикл — for (int idx = 0; idx < arguments.Count; idx++)
1049   Объявляет — string arg = arguments[idx];
1050   Если arg.StartsWith("-Define:", StringComparison.OrdinalIgnoreCase) && !arg.StartsWith("-Define:\"", StringComparison.OrdinalIgnoreCase)
1052     Переходит к следующей итерации — continue;
1054   Записывает в arguments[idx] значение arg.Replace("\"", "", StringComparison.OrdinalIgnoreCase)
1056 Возвращает [.. arguments]
```

<a id="sym-10378"></a>

## Append

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1064 · method

```
Append(IEnumerable<string> appendArguments)
```

AST · строки 1064–1075

```
1066 Объявляет — CommandLineArguments newArguments = new([.. Enumerable.Concat(_arguments, appendArguments)]);
1067 Цикл — for (int idx = 0; idx < _arguments.Length; idx++)
1069   Если HasBeenUsed(idx)
1071     Вызывает newArguments.MarkAsUsed(idx)
1074 Возвращает newArguments
```

<a id="sym-10379"></a>

## Remove

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1083 · method

```
Remove(string prefix, out List<string> values)
```

AST · строки 1083–1115

```
1085 Записывает в values значение []
1088 Объявляет — int[] newArgumentIndex = new int[_arguments.Length];
1089 Объявляет — List<string> newArgumentList = new(_arguments.Length);
1090 Цикл — for (int idx = 0; idx < _arguments.Length; idx++)
1092   Объявляет — string argument = _arguments[idx];
1093   Если argument.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)
1095     Записывает в newArgumentIndex[idx] значение -1
1096     Вызывает values.Add(argument.Substring(prefix.Length))
1099   Иначе
1100     Записывает в newArgumentIndex[idx] значение newArgumentList.Count
1101     Вызывает newArgumentList.Add(argument)
1106 Объявляет — CommandLineArguments newArguments = new([.. newArgumentList]);
1107 Цикл — for (int idx = 0; idx < _arguments.Length; idx++)
1109   Если HasBeenUsed(idx) && newArgumentIndex[idx] != -1
1111     Вызывает newArguments.MarkAsUsed(newArgumentIndex[idx])
1114 Возвращает newArguments
```

<a id="sym-10380"></a>

## CheckAllArgumentsUsed

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1120 · method

```
CheckAllArgumentsUsed()
```

AST · строки 1120–1123

```
1122 Вызывает CheckAllArgumentsUsed(Log.Logger)
```

<a id="sym-10381"></a>

## CheckAllArgumentsUsed

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1128 · method

```
CheckAllArgumentsUsed(ILogger logger)
```

AST · строки 1128–1152

```
1131 Объявляет — List<string> remainingArguments = [];
1132 Цикл — for (int idx = 0; idx < _arguments.Length; idx++)
1134   Если !_usedArguments[idx]
1136     Вызывает remainingArguments.Add(_arguments[idx])
1141 Если remainingArguments.Count > 0
1143   Если remainingArguments.Count == 1
1145     Вызывает logger.LogWarning("Invalid argument: {Argument}", remainingArguments[0])
1148   Иначе
1149     Вызывает logger.LogWarning("Invalid arguments:\n{Arguments}", String.Join("\n", remainingArguments))
```

<a id="sym-10382"></a>

## AreAnyArgumentsUsed

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1158 · method

```
AreAnyArgumentsUsed()
```

AST · строки 1158–1161

```
1160 Возвращает _usedArguments.Cast<bool>().Any(b => b)
```

<a id="sym-10383"></a>

## GetUnusedArguments

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1167 · method

```
GetUnusedArguments()
```

AST · строки 1167–1176

```
1169 Цикл — for (int idx = 0; idx < _arguments.Length; idx++)
1171   Если !_usedArguments[idx]
1173     Передаёт управление итератору — yield return _arguments[idx];
```

<a id="sym-10384"></a>

## CountValueArguments

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1182 · method

```
CountValueArguments()
```

AST · строки 1182–1185

```
1184 Возвращает _flagArguments.Cast<bool>().Count(b => !b)
```

<a id="sym-10385"></a>

## CheckValidPrefix

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1191 · method

```
CheckValidPrefix(string prefix)
```

AST · строки 1191–1205

```
1193 Если prefix.Length == 0
1195   Выбрасывает исключение — throw new ArgumentException("Argument prefix cannot be empty.");
1197 Иначе
1197   Если prefix[0] != '-'
1199     Выбрасывает исключение — throw new ArgumentException("Argument prefix must begin with a hyphen.");
1201   Иначе
1201     Если !s_valueSeparators.Contains(prefix[^1])
1203       Выбрасывает исключение — throw new ArgumentException(String.Format("Argument prefix must end with '{0}'", String.Join("' or '", s_valueSeparators)));
```

<a id="sym-10386"></a>

## ApplyArgument

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1217 · method

```
ApplyArgument(object targetObject, ArgumentTarget target, string argumentText, string valueText, string? previousArgumentText, ILogger logger)
```

AST · строки 1217–1265

```
1219 Объявляет — Type valueType = target.ValueType;
1222 Объявляет — Type? collectionType = null;
1223 Перебор — foreach (Type interfaceType in valueType.GetInterfaces())
1225   Если interfaceType.IsGenericType && interfaceType.GetGenericTypeDefinition() == typeof(ICollection<>)
1227     Записывает в valueType значение interfaceType.GetGenericArguments()[0]
1228     Записывает в collectionType значение interfaceType
1229     Выходит из ближайшего цикла или switch — break;
1234 Объявляет — object? value;
1235 Если !TryParseValue(valueType, valueText, out value)
1237   Вызывает logger.LogWarning("Unable to parse value for argument '{Argument}'.", argumentText)
1238   Возвращает false
1242 Если collectionType == null
1245   Если previousArgumentText != null
1247     Объявляет — object? previousValue = target.GetValue(targetObject);
1248     Если !Equals(previousValue, value)
1250       Вызывает logger.LogWarning("Argument '{Argument}' conflicts with '{PrevArgument}'; ignoring.", argumentText, previousArgumentText)
1252     Возвращает false
1256   Вызывает target.SetValue(targetObject, value)
1257   Возвращает true
1260 Иначе
1262   Вызывает collectionType.InvokeMember("Add", BindingFlags.InvokeMethod, null, target.GetValue(targetObject), [value])
1263   Возвращает true
```

<a id="sym-10387"></a>

## TryParseValue

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1274 · method

```
TryParseValue(Type fieldType, string text, [NotNullWhen(true)] out object? value)
```

AST · строки 1274–1377

```
1276 Если fieldType.IsGenericType && fieldType.GetGenericTypeDefinition() == typeof(Nullable<>)
1279   Возвращает TryParseValue(fieldType.GetGenericArguments()[0], text, out value)
1281 Иначе
1281   Если fieldType.IsEnum
1284     Защищённый блок — try
1286       Записывает в value значение Enum.Parse(fieldType, text, true)
1287       Возвращает true
1289       Обработчик исключения — catch (ArgumentException)
1291         Записывает в value значение null
1292         Возвращает false
1295   Иначе
1295     Если fieldType == typeof(FileReference)
1298       Защищённый блок — try
1300         Записывает в value значение new FileReference(text)
1301         Возвращает true
1303         Обработчик исключения — catch
1305           Записывает в value значение null
1306           Возвращает false
1309     Иначе
1309       Если fieldType == typeof(DirectoryReference)
1312         Защищённый блок — try
1314           Записывает в value значение new DirectoryReference(text)
1315           Возвращает true
1317           Обработчик исключения — catch
1319             Записывает в value значение null
1320             Возвращает false
1323       Иначе
1323         Если fieldType == typeof(TimeSpan)
1326           Объявляет — double floatValue;
1327           Если text.EndsWith("h", StringComparison.OrdinalIgnoreCase) && Double.TryParse(text.Substring(0, text.Length - 1), out floatValue)
1329             Записывает в value значение TimeSpan.FromHours(floatValue)
1330             Возвращает true
1332           Иначе
1332             Если text.EndsWith("m", StringComparison.OrdinalIgnoreCase) && Double.TryParse(text.Substring(0, text.Length - 1), out floatValue)
1334               Записывает в value значение TimeSpan.FromMinutes(floatValue)
1335               Возвращает true
1337             Иначе
1337               Если text.EndsWith("s", StringComparison.OrdinalIgnoreCase) && Double.TryParse(text.Substring(0, text.Length - 1), out floatValue)
1339                 Записывает в value значение TimeSpan.FromSeconds(floatValue)
1340                 Возвращает true
1343           Объявляет — TimeSpan timeSpanValue;
1344           Если TimeSpan.TryParse(text, out timeSpanValue)
1346             Записывает в value значение timeSpanValue
1347             Возвращает true
1350           Иначе
1351             Записывает в value значение null
1352             Возвращает false
1356         Иначе
1358           Объявляет — TypeConverter typeConverter = TypeDescriptor.GetConverter(fieldType);
1359           Если typeConverter.CanConvertFrom(typeof(string))
1361             Записывает в value значение typeConverter.ConvertFrom(text)!
1362             Возвращает true
1366           Защищённый блок — try
1368             Записывает в value значение Convert.ChangeType(text, fieldType)
1369             Возвращает true
1371             Обработчик исключения — catch (InvalidCastException)
1373               Записывает в value значение null
1374               Возвращает false
```

<a id="sym-10388"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1383 · method

```
IEnumerable.GetEnumerator()
```

Границы Ctags · строки 1383–1386

```
1385 Возвращает _arguments.GetEnumerator()
```

<a id="sym-10389"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1392 · method

```
GetEnumerator()
```

AST · строки 1392–1395

```
1394 Возвращает ((IEnumerable<string>)_arguments).GetEnumerator()
```

<a id="sym-10390"></a>

## GetRawArray

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1401 · method

```
GetRawArray()
```

AST · строки 1401–1404

```
1403 Возвращает _arguments
```

<a id="sym-10391"></a>

## Append

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1412 · method

```
Append(StringBuilder commandLine, string argument)
```

AST · строки 1412–1436

```
1414 Если commandLine.Length > 0
1416   Вызывает commandLine.Append(' ')
1419 Объявляет — int spaceIdx = argument.IndexOf(' ', StringComparison.Ordinal);
1420 Если spaceIdx == -1
1422   Вызывает commandLine.Append(argument)
1425 Иначе
1426   Объявляет — int equalsIdx = argument.IndexOf('=', StringComparison.Ordinal);
1427   Если equalsIdx == -1 || equalsIdx > spaceIdx
1429     Вызывает commandLine.AppendFormat("\"{0}\"", argument)
1432   Иначе
1433     Вызывает commandLine.AppendFormat("{0}\"{1}\"", argument.Substring(0, equalsIdx + 1), argument.Substring(equalsIdx + 1))
```

<a id="sym-10392"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1442 · method

```
ToString()
```

AST · строки 1442–1450

```
1444 Объявляет — StringBuilder result = new();
1445 Перебор — foreach (string argument in _arguments)
1447   Вызывает Append(result, argument)
1449 Возвращает result.ToString()
```

<a id="sym-10393"></a>

## Read

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1459 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 1459–1483

```
1461 Объявляет — List<string> arguments = [];
1462 Если reader.TokenType != JsonTokenType.StartArray
1464   Выбрасывает исключение — throw new JsonException();
1466 Цикл с условием — while (reader.Read())
1468   Если reader.TokenType == JsonTokenType.EndArray
1470     Возвращает new CommandLineArguments([.. arguments])
1473   Если reader.TokenType != JsonTokenType.String
1475     Выбрасывает исключение — throw new JsonException();
1478   Объявляет — string argument = reader.GetString()!;
1479   Вызывает arguments.Add(argument)
1482 Выбрасывает исключение — throw new JsonException();
```

<a id="sym-10394"></a>

## Write

Source/Programs/Shared/EpicGames.Core/CommandLineArguments.cs, строка 1486 · method

```
Write(Utf8JsonWriter writer, CommandLineArguments value, JsonSerializerOptions options)
```

AST · строки 1486–1494

```
1488 Вызывает writer.WriteStartArray()
1489 Цикл — for (int i = 0; i < value.Count; ++i)
1491   Вызывает writer.WriteStringValue(value[i])
1493 Вызывает writer.WriteEndArray()
```

<a id="sym-10395"></a>

## CommandLineAttribute

Source/Programs/Shared/EpicGames.Core/CommandLineAttribute.cs, строка 54 · method

```
CommandLineAttribute(string? prefix = null)
```

Границы Ctags · строки 54–62

```
56 Записывает в Prefix значение prefix
58 Если prefix?.StartsWith('-') == false
60   Выбрасывает исключение — throw new Exception($"Command-line argument '{Prefix}' must begin with a '-' character");
```

<a id="sym-10396"></a>

## NeedsEscaping

Source/Programs/Shared/EpicGames.Core/CommandLineExtensions.cs, строка 18 · method

```
NeedsEscaping(string argument)
```

AST · строки 18–21

```
20 Возвращает argument.Contains(' ', StringComparison.Ordinal) || argument.Contains('\"', StringComparison.Ordinal)
```

<a id="sym-10397"></a>

## AppendArgument

Source/Programs/Shared/EpicGames.Core/CommandLineExtensions.cs, строка 28 · method

```
AppendArgument(this StringBuilder builder, string argument)
```

AST · строки 28–47

```
30 Если builder.Length > 0
32   Вызывает builder.Append(' ')
35 Объявляет — int equalsIdx = argument.IndexOf('=', StringComparison.Ordinal);
36 Если equalsIdx != -1
38   Объявляет — string name = argument.Substring(0, equalsIdx + 1);
39   Если !NeedsEscaping(name)
41     Вызывает builder.Append(name)
42     Записывает в argument значение argument.Substring(equalsIdx + 1)
46 Вызывает AppendCommandLineArgumentWithoutSpace(builder, argument)
```

<a id="sym-10398"></a>

## AppendArgument

Source/Programs/Shared/EpicGames.Core/CommandLineExtensions.cs, строка 55 · method

```
AppendArgument(this StringBuilder builder, string name, string value)
```

AST · строки 55–71

```
57 Если builder.Length > 0
59   Вызывает builder.Append(' ')
62 Если NeedsEscaping(name)
64   Вызывает AppendCommandLineArgumentWithoutSpace(builder, name + value)
67 Иначе
68   Вызывает builder.Append(name)
69   Вызывает AppendCommandLineArgumentWithoutSpace(builder, value)
```

<a id="sym-10399"></a>

## AppendCommandLineArgumentWithoutSpace

Source/Programs/Shared/EpicGames.Core/CommandLineExtensions.cs, строка 79 · method

```
AppendCommandLineArgumentWithoutSpace(this StringBuilder builder, string argument)
```

AST · строки 79–134

```
81 Если !NeedsEscaping(argument)
84   Вызывает builder.Append(argument)
87 Иначе
89   Вызывает builder.Append('\"')
90   Цикл — for (int idx = 0; idx < argument.Length; idx++)
92     Объявляет — char character = argument[idx];
93     Если character == '\"'
96       Вызывает builder.Append("\\\"")
98     Иначе
98       Если character == '\\'
101         Объявляет — int startIdx = idx;
102         Цикл — for (; ; )
104           Объявляет — int nextIdx = idx + 1;
105           Если nextIdx == argument.Length
108             Вызывает builder.Append('\\', (nextIdx - startIdx) * 2)
109             Выходит из ближайшего цикла или switch — break;
111           Иначе
111             Если argument[nextIdx] == '\"'
114               Вызывает builder.Append('\\', (nextIdx - startIdx) * 2 + 1)
115               Выходит из ближайшего цикла или switch — break;
117             Иначе
117               Если argument[nextIdx] != '\\'
120                 Вызывает builder.Append('\\', (nextIdx - startIdx))
121                 Выходит из ближайшего цикла или switch — break;
123           Записывает в idx значение nextIdx
127       Иначе
129         Вызывает builder.Append(character)
132   Вызывает builder.Append('\"')
```

<a id="sym-10400"></a>

## CondensedGraphBuilder

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 70 · method

```
CondensedGraphBuilder(List<Tuple<T, T>> edges)
```

Границы Ctags · строки 70–73

```
72 Вызывает CreateGraph(edges)
```

<a id="sym-10401"></a>

## Build

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 82 · method

```
Build()
```

AST · строки 82–272

```
84 Вызывает _resultSCCs.Clear()
85 Вызывает _resultNodeToSCCIndex.Clear()
86 Вызывает _resultCondensedEdges.Clear()
88 Объявляет — int numVertices = _nodes.Count;
89 Если numVertices == 0
91   Возвращает false
97 Объявляет — List<int> postOrder = new(numVertices);
98 Объявляет — bool hasCycle = false;
101 Объявляет — VisitStatus[] status = new VisitStatus[numVertices];
102 Объявляет — List<(int Vertex, int NextEdge)> stack = new(numVertices);
104 Цикл — for (int root = 0; root < numVertices; ++root)
106   Если status[root] != VisitStatus.NotVisited
108     Переходит к следующей итерации — continue;
110   Записывает в status[root] значение VisitStatus.InProgress
111   Вызывает stack.Add((root, 0))
113   Цикл с условием — while (stack.Count > 0)
115     Записывает в (int vertex, int nextEdge) значение stack[stack.Count - 1]
116     Объявляет — List<GraphNode> edges = _nodes[vertex]._links;
117     Объявляет — bool pushed = false;
119     Цикл с условием — while (nextEdge < edges.Count)
121       Объявляет — int edgeVertex = edges[nextEdge]._index;
122       Операция — ++nextEdge
124       Если status[edgeVertex] == VisitStatus.Visited
128       Иначе
128         Если status[edgeVertex] == VisitStatus.NotVisited
130           Записывает в status[edgeVertex] значение VisitStatus.InProgress
131           Записывает в stack[stack.Count - 1] значение (vertex, nextEdge)
132           Вызывает stack.Add((edgeVertex, 0))
133           Записывает в pushed значение true
134           Выходит из ближайшего цикла или switch — break;
137         Иначе
139           Если edgeVertex != vertex
141             Записывает в hasCycle значение true
146     Если !pushed
148       Вызывает postOrder.Add(vertex)
149       Записывает в status[vertex] значение VisitStatus.Visited
150       Вызывает stack.RemoveAt(stack.Count - 1)
159 Если !hasCycle
161   Записывает в _resultSCCs.Capacity значение numVertices
162   Вызывает _resultNodeToSCCIndex.EnsureCapacity(numVertices)
164   Цикл — for (int sCCIndex = 0; sCCIndex < numVertices; ++sCCIndex)
166     Объявляет — T nodeData = _nodes[postOrder[numVertices - 1 - sCCIndex]]._data;
167     Вызывает _resultSCCs.Add([nodeData])
168     Записывает в _resultNodeToSCCIndex[nodeData] значение sCCIndex
171   Возвращает false
179 Объявляет — bool[] assigned = new bool[numVertices];
180 Объявляет — List<(int Vertex, int NextEdge)> stack = new(numVertices);
182 Цикл — for (int i = numVertices - 1; i >= 0; --i)
184   Объявляет — int root = postOrder[i];
185   Если assigned[root]
187     Переходит к следующей итерации — continue;
190   Объявляет — List<int> sCCVertices = [];
191   Записывает в assigned[root] значение true
192   Вызывает sCCVertices.Add(root)
193   Вызывает stack.Add((root, 0))
195   Цикл с условием — while (stack.Count > 0)
197     Записывает в (int vertex, int nextEdge) значение stack[stack.Count - 1]
198     Объявляет — List<GraphNode> transposeEdges = _nodes[vertex]._transposeLinks;
199     Объявляет — bool pushed = false;
201     Цикл с условием — while (nextEdge < transposeEdges.Count)
203       Объявляет — int edgeVertex = transposeEdges[nextEdge]._index;
204       Операция — ++nextEdge
206       Если !assigned[edgeVertex]
208         Записывает в assigned[edgeVertex] значение true
209         Вызывает sCCVertices.Add(edgeVertex)
210         Записывает в stack[stack.Count - 1] значение (vertex, nextEdge)
211         Вызывает stack.Add((edgeVertex, 0))
212         Записывает в pushed значение true
213         Выходит из ближайшего цикла или switch — break;
217     Если !pushed
219       Вызывает stack.RemoveAt(stack.Count - 1)
223   Объявляет — int sCCIndex = _resultSCCs.Count;
224   Объявляет — T[] sCCData = new T[sCCVertices.Count];
225   Цикл — for (int j = 0; j < sCCVertices.Count; ++j)
227     Объявляет — T nodeData = _nodes[sCCVertices[j]]._data;
228     Записывает в sCCData[j] значение nodeData
229     Записывает в _resultNodeToSCCIndex[nodeData] значение sCCIndex
231   Вызывает _resultSCCs.Add(sCCData)
240 Объявляет — int numSCCs = _resultSCCs.Count;
241 Объявляет — bool[] edgeAdded = new bool[numSCCs];
243 Цикл — for (int sCCIndex = 0; sCCIndex < numSCCs; ++sCCIndex)
245   Объявляет — List<int> sCCEdges = [];
247   Перебор — foreach (T inNode in _resultSCCs[sCCIndex])
249     Перебор — foreach (GraphNode neighbor in _nodeMap[inNode]._links)
251       Объявляет — int neighborSCC = _resultNodeToSCCIndex[neighbor._data];
253       Если neighborSCC != sCCIndex && !edgeAdded[neighborSCC]
255         Записывает в edgeAdded[neighborSCC] значение true
256         Вызывает sCCEdges.Add(neighborSCC)
262   Перебор — foreach (int edgeSCC in sCCEdges)
264     Записывает в edgeAdded[edgeSCC] значение false
267   Вызывает _resultCondensedEdges.Add([.. sCCEdges])
271 Возвращает true
```

<a id="sym-10402"></a>

## GetSCCs

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 279 · method

```
GetSCCs()
```

AST · строки 279–279

```
279 Результат выражения — _resultSCCs
```

<a id="sym-10403"></a>

## GetNodeToSCCIndex

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 285 · method

```
GetNodeToSCCIndex()
```

AST · строки 285–285

```
285 Результат выражения — _resultNodeToSCCIndex
```

<a id="sym-10404"></a>

## GetCondensedEdges

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 292 · method

```
GetCondensedEdges()
```

AST · строки 292–292

```
292 Результат выражения — _resultCondensedEdges
```

<a id="sym-10405"></a>

## CreateGraph

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 298 · method

```
CreateGraph(List<Tuple<T, T>> edges)
```

AST · строки 298–329

```
301 Перебор — foreach (Tuple<T, T> edge in edges)
303   Если !_nodeMap.ContainsKey(edge.Item1)
305     Объявляет — GraphNode node = new(edge.Item1, _nodes.Count);
306     Вызывает _nodes.Add(node)
307     Записывает в _nodeMap[edge.Item1] значение node
309   Если !_nodeMap.ContainsKey(edge.Item2)
311     Объявляет — GraphNode node = new(edge.Item2, _nodes.Count);
312     Вызывает _nodes.Add(node)
313     Записывает в _nodeMap[edge.Item2] значение node
318 Перебор — foreach (Tuple<T, T> edge in edges)
320   Объявляет — GraphNode src = _nodeMap[edge.Item1];
321   Объявляет — GraphNode dst = _nodeMap[edge.Item2];
322   Если src == dst
324     Переходит к следующей итерации — continue;
326   Вызывает src._links.Add(dst)
327   Вызывает dst._transposeLinks.Add(src)
```

<a id="sym-10406"></a>

## GraphNode

Source/Programs/Shared/EpicGames.Core/CondensedGraphBuilder.cs, строка 352 · method

```
GraphNode(T data, int index)
```

Границы Ctags · строки 352–356

```
354 Записывает в _data значение data
355 Записывает в _index значение index
```

<a id="sym-10407"></a>

## WriteLineWithWordWrap

Source/Programs/Shared/EpicGames.Core/ConsoleUtils.cs, строка 43 · method

```
WriteLineWithWordWrap(string text)
```

AST · строки 43–46

```
45 Вызывает WriteLineWithWordWrap(text, 0, 0)
```

<a id="sym-10408"></a>

## WriteLineWithWordWrap

Source/Programs/Shared/EpicGames.Core/ConsoleUtils.cs, строка 54 · method

```
WriteLineWithWordWrap(string text, int initialIndent, int hangingIndent)
```

AST · строки 54–60

```
56 Перебор — foreach (string line in StringUtils.WordWrap(text, initialIndent, hangingIndent, WindowWidth))
58   Вызывает Console.WriteLine(line)
```

<a id="sym-10409"></a>

## WriteWarning

Source/Programs/Shared/EpicGames.Core/ConsoleUtils.cs, строка 66 · method

```
WriteWarning(string text)
```

AST · строки 66–71

```
68 Записывает в Console.ForegroundColor значение ConsoleColor.Yellow
69 Вызывает Console.WriteLine(text)
70 Вызывает Console.ResetColor()
```

<a id="sym-10410"></a>

## WriteError

Source/Programs/Shared/EpicGames.Core/ConsoleUtils.cs, строка 77 · method

```
WriteError(string text)
```

AST · строки 77–82

```
79 Записывает в Console.ForegroundColor значение ConsoleColor.Red
80 Вызывает Console.WriteLine(text)
81 Вызывает Console.ResetColor()
```

<a id="sym-10411"></a>

## ContentHash

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 52 · method

```
ContentHash(byte[] bytes)
```

Границы Ctags · строки 52–55

```
54 Записывает в Bytes значение bytes
```

<a id="sym-10412"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 119 · method

```
Compute(byte[] data, HashAlgorithm algorithm)
```

AST · строки 119–122

```
121 Возвращает new ContentHash(algorithm.ComputeHash(data))
```

<a id="sym-10413"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 132 · method

```
Compute(byte[] data, int offset, int count, HashAlgorithm algorithm)
```

AST · строки 132–135

```
134 Возвращает new ContentHash(algorithm.ComputeHash(data, offset, count))
```

<a id="sym-10414"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 143 · method

```
Compute(string text, HashAlgorithm algorithm)
```

AST · строки 143–146

```
145 Возвращает new ContentHash(algorithm.ComputeHash(Encoding.Unicode.GetBytes(text)))
```

<a id="sym-10415"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 154 · method

```
Compute(FileReference location, HashAlgorithm algorithm)
```

AST · строки 154–160

```
156 Область использования — using (FileStream stream = FileReference.Open(location, FileMode.Open, FileAccess.Read, FileShare.Read))
158   Возвращает new ContentHash(algorithm.ComputeHash(stream))
```

<a id="sym-10416"></a>

## MD5

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 167 · method

```
MD5(byte[] data)
```

AST · строки 167–173

```
169 Область использования — using (MD5 algorithm = System.Security.Cryptography.MD5.Create())
171   Возвращает Compute(data, algorithm)
```

<a id="sym-10417"></a>

## MD5

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 182 · method

```
MD5(byte[] data, int offset, int count)
```

AST · строки 182–188

```
184 Область использования — using (MD5 algorithm = System.Security.Cryptography.MD5.Create())
186   Возвращает Compute(data, offset, count, algorithm)
```

<a id="sym-10418"></a>

## MD5

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 195 · method

```
MD5(string text)
```

AST · строки 195–201

```
197 Область использования — using (MD5 algorithm = System.Security.Cryptography.MD5.Create())
199   Возвращает Compute(text, algorithm)
```

<a id="sym-10419"></a>

## MD5

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 208 · method

```
MD5(FileReference location)
```

AST · строки 208–214

```
210 Область использования — using (MD5 algorithm = System.Security.Cryptography.MD5.Create())
212   Возвращает Compute(location, algorithm)
```

<a id="sym-10420"></a>

## SHA1

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 221 · method

```
SHA1(byte[] data)
```

AST · строки 221–227

```
223 Область использования — using (SHA1 algorithm = System.Security.Cryptography.SHA1.Create())
225   Возвращает Compute(data, algorithm)
```

<a id="sym-10421"></a>

## SHA1

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 234 · method

```
SHA1(string text)
```

AST · строки 234–240

```
236 Область использования — using (SHA1 algorithm = System.Security.Cryptography.SHA1.Create())
238   Возвращает Compute(text, algorithm)
```

<a id="sym-10422"></a>

## SHA1

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 247 · method

```
SHA1(FileReference location)
```

AST · строки 247–253

```
249 Область использования — using (SHA1 algorithm = System.Security.Cryptography.SHA1.Create())
251   Возвращает Compute(location, algorithm)
```

<a id="sym-10423"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 260 · method

```
Parse(string text)
```

AST · строки 260–268

```
262 Объявляет — ContentHash? hash;
263 Если !TryParse(text, out hash)
265   Выбрасывает исключение — throw new ArgumentException(String.Format("'{0}' is not a valid content hash", text));
267 Возвращает hash
```

<a id="sym-10424"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 276 · method

```
TryParse(string text, [NotNullWhen(true)] out ContentHash? hash)
```

AST · строки 276–289

```
278 Объявляет — byte[]? bytes;
279 Если StringUtils.TryParseHexString(text, out bytes)
281   Записывает в hash значение new ContentHash(bytes)
282   Возвращает true
285 Иначе
286   Записывает в hash значение null
287   Возвращает false
```

<a id="sym-10425"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 295 · method

```
GetHashCode()
```

AST · строки 295–303

```
297 Объявляет — int hashCode = Bytes[0];
298 Цикл — for (int idx = 1; idx < Bytes.Length; idx++)
300   Записывает в hashCode значение (hashCode * 31) + Bytes[idx]
302 Возвращает hashCode
```

<a id="sym-10426"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 309 · method

```
ToString()
```

AST · строки 309–312

```
311 Возвращает StringUtils.FormatHexString(Bytes)
```

<a id="sym-10427"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 321 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 321–324

```
323 Возвращает ContentHash.Parse(reader.GetString()!)
```

<a id="sym-10428"></a>

## Write

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 327 · method

```
Write(Utf8JsonWriter writer, ContentHash value, JsonSerializerOptions options)
```

AST · строки 327–330

```
329 Вызывает writer.WriteStringValue(value.ToString())
```

<a id="sym-10429"></a>

## WriteContentHash

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 343 · method

```
WriteContentHash(this BinaryArchiveWriter writer, ContentHash? hash)
```

AST · строки 343–353

```
345 Если hash is null
347   Вызывает writer.WriteByteArray(null)
350 Иначе
351   Вызывает writer.WriteByteArray(hash.Bytes)
```

<a id="sym-10430"></a>

## ReadContentHash

Source/Programs/Shared/EpicGames.Core/ContentHash.cs, строка 360 · method

```
ReadContentHash(this BinaryArchiveReader reader)
```

AST · строки 360–371

```
362 Объявляет — byte[]? data = reader.ReadByteArray();
363 Если data == null
365   Возвращает null
368 Иначе
369   Возвращает new ContentHash(data)
```

<a id="sym-10431"></a>

## GetLastWriteTime

Source/Programs/Shared/EpicGames.Core/CsProjBuildHook.cs, строка 26 · method

```
GetLastWriteTime(DirectoryReference basePath, string relativeFilePath)
```

Комментарий исходника

```
<summary>
Test the cache for a given file to get the last write time of the given file
</summary>
<param name="basePath">Base path of the file.</param>
<param name="relativeFilePath">Relative path of the file</param>
<returns>Last write time of the file.</returns>
```

<a id="sym-10432"></a>

## GetLastWriteTime

Source/Programs/Shared/EpicGames.Core/CsProjBuildHook.cs, строка 34 · method

```
GetLastWriteTime(string basePath, string relativeFilePath)
```

Комментарий исходника

```
<summary>
Test the cache for a given file to get the last write time of the given file
</summary>
<param name="basePath">Base path of the file.</param>
<param name="relativeFilePath">Relative path of the file</param>
<returns>Last write time of the file.</returns>
```

<a id="sym-10433"></a>

## GetBuildRecordDirectory

Source/Programs/Shared/EpicGames.Core/CsProjBuildHook.cs, строка 41 · method

```
GetBuildRecordDirectory(DirectoryReference basePath)
```

Комментарий исходника

```
<summary>
Return the build record directory for the given base path (i.e. engine dir or project dir)
</summary>
<param name="basePath">The base path for the directory</param>
<returns>Directory for the build records</returns>
```

<a id="sym-10434"></a>

## ValidateRecursively

Source/Programs/Shared/EpicGames.Core/CsProjBuildHook.cs, строка 48 · method

```
ValidateRecursively(Dictionary<FileReference, CsProjBuildRecordEntry> buildRecords, FileReference projectPath)
```

Комментарий исходника

```
<summary>
Validate the given build records for the project
</summary>
<param name="buildRecords">Build records being validated.  This also includes build records for dependencies.</param>
<param name="projectPath">Path of the project</param>
```

<a id="sym-10435"></a>

## SetValidBuildRecords

Source/Programs/Shared/EpicGames.Core/CsProjBuildHook.cs, строка 54 · method

```
SetValidBuildRecords(IReadOnlyDictionary<FileReference, CsProjBuildRecordEntry> records)
```

Комментарий исходника

```
<summary>
(Optional) Sets of existing build records that are valid
</summary>
<param name="records">The records to set</param>
```

<a id="sym-10436"></a>

## CsProjBuildRecordEntry

Source/Programs/Shared/EpicGames.Core/CsProjBuildRecord.cs, строка 182 · method

```
CsProjBuildRecordEntry(FileReference projectFile, FileReference buildRecordFile, CsProjBuildRecord buildRecord)
```

Границы Ctags · строки 182–187

```
184 Записывает в ProjectFile значение projectFile
185 Записывает в BuildRecordFile значение buildRecordFile
186 Записывает в BuildRecord значение buildRecord
```

<a id="sym-10437"></a>

## Digest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 33 · method

```
Digest(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 33–36

```
35 Записывает в Memory значение memory
```

<a id="sym-10438"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 82 · method

```
Parse(string text)
```

AST · строки 82–85

```
84 Возвращает new Digest(StringUtils.ParseHexString(text))
```

<a id="sym-10439"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 104 · method

```
GetHashCode()
```

AST · строки 104–104

```
104 Результат выражения — BinaryPrimitives.ReadInt32LittleEndian(Span)
```

<a id="sym-10440"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 107 · method

```
ToString()
```

AST · строки 107–107

```
107 Результат выражения — StringUtils.FormatHexString(Memory.Span)
```

<a id="sym-10441"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 115 · method

```
operator ==(Digest a, Digest b)
```

Границы Ctags · строки 115–118

```
117 Возвращает a.Memory.Span.SequenceEqual(b.Memory.Span)
```

<a id="sym-10442"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 126 · method

```
operator !=(Digest a, Digest b)
```

Границы Ctags · строки 126–129

```
128 Возвращает !(a == b)
```

<a id="sym-10443"></a>

## operator Digest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 135 · method

```
operator Digest(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 135–138

```
137 Возвращает new Digest(memory)
```

<a id="sym-10444"></a>

## operator Digest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 144 · method

```
operator Digest(byte[] memory)
```

Границы Ctags · строки 144–147

```
146 Возвращает new Digest(memory)
```

<a id="sym-10445"></a>

## DigestTraits

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 164 · method

```
DigestTraits(int length)
```

Границы Ctags · строки 164–167

```
166 Записывает в Length значение length
```

<a id="sym-10446"></a>

## CreateAlgorithm

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 173 · method

```
CreateAlgorithm()
```

Явное объявление · строки 173–173

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-10447"></a>

## Md5

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 189 · method

```
Md5()
```

Границы Ctags · строки 189–192

```
191 Пустое тело функции.
```

<a id="sym-10448"></a>

## CreateAlgorithm

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 195 · method

```
CreateAlgorithm()
```

AST · строки 195–195

```
195 Результат выражения — MD5.Create()
```

<a id="sym-10449"></a>

## Sha1

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 211 · method

```
Sha1()
```

Границы Ctags · строки 211–214

```
213 Пустое тело функции.
```

<a id="sym-10450"></a>

## CreateAlgorithm

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 217 · method

```
CreateAlgorithm()
```

AST · строки 217–217

```
217 Результат выражения — SHA1.Create()
```

<a id="sym-10451"></a>

## Sha256

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 233 · method

```
Sha256()
```

Границы Ctags · строки 233–236

```
235 Пустое тело функции.
```

<a id="sym-10452"></a>

## CreateAlgorithm

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 239 · method

```
CreateAlgorithm()
```

AST · строки 239–239

```
239 Результат выражения — SHA256.Create()
```

<a id="sym-10453"></a>

## Digest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 276 · method

```
Digest(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 276–279

```
278 Записывает в Memory значение memory
```

<a id="sym-10454"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 285 · method

```
GetHashCode()
```

AST · строки 285–285

```
285 Результат выражения — BinaryPrimitives.ReadInt32LittleEndian(Span)
```

<a id="sym-10455"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 288 · method

```
ToString()
```

AST · строки 288–288

```
288 Результат выражения — StringUtils.FormatHexString(Memory.Span)
```

<a id="sym-10456"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 299 · method

```
operator ==(Digest<T> a, Digest<T> b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
<param name="a"></param>
<param name="b"></param>
<returns></returns>
```

<a id="sym-10457"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 307 · method

```
operator !=(Digest<T> a, Digest<T> b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
<param name="a"></param>
<param name="b"></param>
<returns></returns>
```

<a id="sym-10458"></a>

## operator Digest<T>

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 313 · method

```
operator Digest<T>(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 313–316

```
315 Возвращает new Digest<T>(memory)
```

<a id="sym-10459"></a>

## operator Digest<T>

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 322 · method

```
operator Digest<T>(byte[] memory)
```

Границы Ctags · строки 322–325

```
324 Возвращает new Digest<T>(memory)
```

<a id="sym-10460"></a>

## ReadDigest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 338 · method

```
ReadDigest(this MemoryReader reader)
```

AST · строки 338–341

```
340 Возвращает new Digest(reader.ReadVariableLengthBytesWithInt32Length())
```

<a id="sym-10461"></a>

## WriteDigest

Source/Programs/Shared/EpicGames.Core/Digest.cs, строка 359 · method

```
WriteDigest(this MemoryWriter writer, Digest digest)
```

AST · строки 359–362

```
361 Вызывает writer.WriteVariableLengthBytesWithInt32Length(digest.Span)
```

<a id="sym-10462"></a>

## DirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 38 · method

```
DirectoryReference(string inPath)
```

Границы Ctags · строки 38–41

```
40 Пустое тело функции.
```

<a id="sym-10463"></a>

## DirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 47 · method

```
DirectoryReference(DirectoryInfo inInfo)
```

Границы Ctags · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-10464"></a>

## DirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 57 · method

```
DirectoryReference(string fullName, Sanitize sanitize)
```

Границы Ctags · строки 57–61

```
60 Записывает в _ значение sanitize
```

<a id="sym-10465"></a>

## FixTrailingPathSeparator

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 69 · method

```
FixTrailingPathSeparator(string dirName)
```

AST · строки 69–87

```
71 Если dirName.Length == 2 && dirName[1] == ':'
73   Возвращает dirName + Path.DirectorySeparatorChar
75 Иначе
75   Если dirName.Length == 3 && dirName[1] == ':' && dirName[2] == Path.DirectorySeparatorChar
77     Возвращает dirName
79   Иначе
79     Если dirName.Length > 1 && dirName[^1] == Path.DirectorySeparatorChar
81       Возвращает dirName.TrimEnd(Path.DirectorySeparatorChar)
84     Иначе
85       Возвращает dirName
```

<a id="sym-10466"></a>

## GetDirectoryName

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 93 · method

```
GetDirectoryName()
```

AST · строки 93–93

```
93 Результат выражения — Path.GetFileName(FullName)
```

<a id="sym-10467"></a>

## AddDirectoryToPath

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 128 · method

```
AddDirectoryToPath(DirectoryReference path)
```

AST · строки 128–136

```
130 Объявляет — string pathEnvironmentVariable = Environment.GetEnvironmentVariable("PATH") ?? "";
131 Если !pathEnvironmentVariable.Split(Path.PathSeparator).Any(x => String.Equals(x, path.FullName, StringComparison.Ordinal))
133   Записывает в pathEnvironmentVariable значение $"{path.FullName}{Path.PathSeparator}{pathEnvironmentVariable}"
134   Вызывает Environment.SetEnvironmentVariable("PATH", pathEnvironmentVariable)
```

<a id="sym-10468"></a>

## GetTempPath

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 142 · method

```
GetTempPath()
```

AST · строки 142–142

```
142 Результат выражения — new(Path.GetTempPath())
```

<a id="sym-10469"></a>

## GetSpecialFolder

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 149 · method

```
GetSpecialFolder(Environment.SpecialFolder folder)
```

AST · строки 149–153

```
151 Объявляет — string folderPath = Environment.GetFolderPath(folder);
152 Возвращает String.IsNullOrEmpty(folderPath) ? null : new(folderPath)
```

<a id="sym-10470"></a>

## IsRootDirectory

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 159 · method

```
IsRootDirectory()
```

AST · строки 159–159

```
159 Результат выражения — FullName[^1] == Path.DirectorySeparatorChar
```

<a id="sym-10471"></a>

## Combine

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 167 · method

```
Combine(DirectoryReference baseDirectory, params string[] fragments)
```

AST · строки 167–167

```
167 Результат выражения — fragments.Length == 0 ? baseDirectory : new(CombineStrings(baseDirectory, fragments), Sanitize.None)
```

<a id="sym-10472"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 210 · method

```
GetHashCode()
```

AST · строки 210–210

```
210 Результат выражения — base.GetHashCode()
```

<a id="sym-10473"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 216 · method

```
operator <(DirectoryReference left, DirectoryReference right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-10474"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 225 · method

```
operator >=(DirectoryReference left, DirectoryReference right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-10475"></a>

## Move

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 232 · method

```
Move(DirectoryReference sourceDir, DirectoryReference destinationDir)
```

AST · строки 232–233

```
233 Результат выражения — Directory.Move(sourceDir.FullName, destinationDir.FullName)
```

<a id="sym-10476"></a>

## Copy

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 240 · method

```
Copy(DirectoryReference sourceDir, DirectoryReference destinationDir)
```

AST · строки 240–253

```
242 Вызывает CreateDirectory(destinationDir)
244 Перебор — foreach (string file in Directory.GetFiles(sourceDir.FullName))
246   Вызывает File.Copy(file, Path.Combine(destinationDir.FullName, Path.GetFileName(file)), true)
249 Перебор — foreach (string directory in Directory.GetDirectories(sourceDir.FullName))
251   Вызывает Copy(new(directory), Combine(destinationDir, Path.GetFileName(directory)))
```

<a id="sym-10477"></a>

## GetTotalSize

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 260 · method

```
GetTotalSize(DirectoryReference dirPath)
```

AST · строки 260–273

```
262 Объявляет — long size = 0;
263 Перебор — foreach (FileReference file in EnumerateFiles(dirPath, "*", SearchOption.AllDirectories))
265   Защищённый блок — try
267     Обновляет size операцией += с file.ToFileInfo().Length
269     Обработчик исключения — catch (UnauthorizedAccessException)
270     Обработчик исключения — catch (FileNotFoundException)
272 Возвращает size
```

<a id="sym-10478"></a>

## MakeRemote

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 280 · method

```
MakeRemote(string absolutePath)
```

AST · строки 280–280

```
280 Результат выражения — new(absolutePath, Sanitize.None)
```

<a id="sym-10479"></a>

## FromString

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 295 · method

```
FromString(string? directoryName)
```

AST · строки 295–295

```
295 Результат выражения — String.IsNullOrWhiteSpace(directoryName) ? null : new(directoryName)
```

<a id="sym-10480"></a>

## ToDirectoryInfo

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 308 · method

```
ToDirectoryInfo()
```

AST · строки 308–308

```
308 Результат выражения — new(FullName)
```

<a id="sym-10481"></a>

## GetCurrentDirectory

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 316 · method

```
GetCurrentDirectory()
```

AST · строки 316–316

```
316 Результат выражения — new(Directory.GetCurrentDirectory())
```

<a id="sym-10482"></a>

## Delete

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 335 · method

```
Delete(DirectoryReference location, bool bRecursive)
```

AST · строки 335–335

```
335 Результат выражения — Directory.Delete(location.FullName, bRecursive)
```

<a id="sym-10483"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 357 · method

```
EnumerateFiles(DirectoryReference baseDir, string pattern)
```

AST · строки 357–357

```
357 Результат выражения — Directory.EnumerateFiles(baseDir.FullName, pattern).Select(fileName => new FileReference(fileName, FileReference.Sanitize.None))
```

<a id="sym-10484"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 366 · method

```
EnumerateFiles(DirectoryReference baseDir, string pattern, SearchOption option)
```

AST · строки 366–366

```
366 Результат выражения — Directory.EnumerateFiles(baseDir.FullName, pattern, option).Select(fileName => new FileReference(fileName, FileReference.Sanitize.None))
```

<a id="sym-10485"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 381 · method

```
EnumerateDirectories(DirectoryReference baseDir, string pattern)
```

AST · строки 381–381

```
381 Результат выражения — Directory.EnumerateDirectories(baseDir.FullName, pattern).Select(directoryName => new DirectoryReference(directoryName, Sanitize.None))
```

<a id="sym-10486"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 390 · method

```
EnumerateDirectories(DirectoryReference baseDir, string pattern, SearchOption option)
```

AST · строки 390–390

```
390 Результат выражения — Directory.EnumerateDirectories(baseDir.FullName, pattern, option).Select(directoryName => new DirectoryReference(directoryName, Sanitize.None))
```

<a id="sym-10487"></a>

## SetCurrentDirectory

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 396 · method

```
SetCurrentDirectory(DirectoryReference location)
```

AST · строки 396–405

```
400 Если RuntimePlatform.Current == RuntimePlatform.Type.Windows && Directory.GetCurrentDirectory().Equals(location.FullName, StringComparison.OrdinalIgnoreCase)
402   Вызывает Directory.SetCurrentDirectory(Path.GetTempPath())
404 Вызывает Directory.SetCurrentDirectory(location.FullName)
```

<a id="sym-10488"></a>

## Read

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 450 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 450–454

```
452 Объявляет — string? fullName = reader.GetString();
453 Возвращает fullName is null ? null : new(fullName)
```

<a id="sym-10489"></a>

## ReadAsPropertyName

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 456 · method

```
ReadAsPropertyName(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 456–463

```
458 Если reader.TokenType != JsonTokenType.PropertyName
460   Выбрасывает исключение — throw new JsonException("DirectoryReference keys must be represented as JSON strings");
462 Возвращает new(reader.GetString()!)
```

<a id="sym-10490"></a>

## Write

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 465 · method

```
Write(Utf8JsonWriter writer, DirectoryReference value, JsonSerializerOptions options)
```

AST · строки 465–468

```
467 Вызывает writer.WriteStringValue(value.FullName)
```

<a id="sym-10491"></a>

## WriteAsPropertyName

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 470 · method

```
WriteAsPropertyName(Utf8JsonWriter writer, [DisallowNull] DirectoryReference value, JsonSerializerOptions options)
```

AST · строки 470–473

```
472 Вызывает writer.WritePropertyName(value.FullName)
```

<a id="sym-10492"></a>

## Write

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 486 · method

```
Write(this BinaryWriter writer, DirectoryReference directory)
```

AST · строки 486–486

```
486 Результат выражения — writer.Write((directory == null) ? String.Empty : directory.FullName)
```

<a id="sym-10493"></a>

## ReadDirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 493 · method

```
ReadDirectoryReference(this BinaryReader reader)
```

AST · строки 493–497

```
495 Объявляет — string fullName = reader.ReadString();
496 Возвращает (fullName.Length == 0) ? null : new(fullName, DirectoryReference.Sanitize.None)
```

<a id="sym-10494"></a>

## ReadDirectoryReferenceNotNull

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 504 · method

```
ReadDirectoryReferenceNotNull(this BinaryReader reader)
```

AST · строки 504–504

```
504 Результат выражения — BinaryArchiveReader.NotNull(ReadDirectoryReference(reader))
```

<a id="sym-10495"></a>

## WriteDirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 511 · method

```
WriteDirectoryReference(this BinaryArchiveWriter writer, DirectoryReference? directory)
```

AST · строки 511–511

```
511 Результат выражения — writer.WriteString(directory?.FullName)
```

<a id="sym-10496"></a>

## ReadDirectoryReference

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 518 · method

```
ReadDirectoryReference(this BinaryArchiveReader reader)
```

AST · строки 518–522

```
520 Объявляет — string? fullName = reader.ReadString();
521 Возвращает fullName == null ? null : new(fullName, DirectoryReference.Sanitize.None)
```

<a id="sym-10497"></a>

## ReadDirectoryReferenceNotNull

Source/Programs/Shared/EpicGames.Core/DirectoryReference.cs, строка 529 · method

```
ReadDirectoryReferenceNotNull(this BinaryArchiveReader reader)
```

AST · строки 529–529

```
529 Результат выражения — BinaryArchiveReader.NotNull(ReadDirectoryReference(reader))
```

<a id="sym-10498"></a>

## FindCorrectCase

Source/Programs/Shared/EpicGames.Core/DirectoryUtils.cs, строка 18 · method

```
FindCorrectCase(DirectoryInfo info)
```

AST · строки 18–57

```
20 Объявляет — DirectoryInfo? parentInfo = info.Parent;
21 Если parentInfo == null
23   Объявляет — string fullName = info.FullName;
24   Если fullName.Length >= 2 && (fullName[0] >= 'a' && fullName[0] <= 'z') && fullName[1] == ':'
26     Возвращает new DirectoryInfo(Char.ToUpper(fullName[0]) + fullName.Substring(1))
29   Иначе
30     Возвращает info
34 Иначе
35   Записывает в parentInfo значение FindCorrectCase(parentInfo)
36   Если info.Exists
38     Защищённый блок — try
40       Перебор — foreach (DirectoryInfo childInfo in parentInfo.EnumerateDirectories())
42         Если String.Equals(childInfo.Name, info.Name, FileSystemReference.Comparison)
44           Возвращает childInfo
48       Обработчик исключения — catch (Exception)
55   Возвращает new DirectoryInfo(Path.Combine(parentInfo.FullName, info.Name))
```

<a id="sym-10499"></a>

## DisposeAll

Source/Programs/Shared/EpicGames.Core/EnumerableExtensions.cs, строка 17 · method

```
DisposeAll(this IEnumerable<IDisposable> sequence)
```

AST · строки 17–23

```
19 Перебор — foreach (IDisposable element in sequence)
21   Вызывает element.Dispose()
```

<a id="sym-10500"></a>

## Batch

Source/Programs/Shared/EpicGames.Core/EnumerableExtensions.cs, строка 32 · method

```
Batch(this IEnumerable<TElement> sequence, int batchSize)
```

AST · строки 32–48

```
34 Объявляет — List<TElement> elements = new(batchSize);
35 Перебор — foreach (TElement element in sequence)
37   Вызывает elements.Add(element)
38   Если elements.Count == batchSize
40     Передаёт управление итератору — yield return elements;
41     Вызывает elements.Clear()
44 Если elements.Count > 0
46   Передаёт управление итератору — yield return elements;
```

<a id="sym-10501"></a>

## MinBy

Source/Programs/Shared/EpicGames.Core/EnumerableExtensions.cs, строка 57 · method

```
MinBy(this IEnumerable<TElement> sequence, Func<TElement, int> selector)
```

AST · строки 57–78

```
59 Объявляет — IEnumerator<TElement> enumerator = sequence.GetEnumerator();
60 Если !enumerator.MoveNext()
62   Выбрасывает исключение — throw new Exception("Collection is empty");
65 Объявляет — TElement minElement = enumerator.Current;
67 Объявляет — int minValue = selector(minElement);
68 Цикл с условием — while (enumerator.MoveNext())
70   Объявляет — int value = selector(enumerator.Current);
71   Если value < minValue
73     Записывает в minElement значение enumerator.Current
77 Возвращает minElement
```

<a id="sym-10502"></a>

## MaxBy

Source/Programs/Shared/EpicGames.Core/EnumerableExtensions.cs, строка 87 · method

```
MaxBy(this IEnumerable<TElement> sequence, Func<TElement, int> selector)
```

AST · строки 87–108

```
89 Объявляет — IEnumerator<TElement> enumerator = sequence.GetEnumerator();
90 Если !enumerator.MoveNext()
92   Выбрасывает исключение — throw new Exception("Collection is empty");
95 Объявляет — TElement maxElement = enumerator.Current;
97 Объявляет — int maxValue = selector(maxElement);
98 Цикл с условием — while (enumerator.MoveNext())
100   Объявляет — int value = selector(enumerator.Current);
101   Если value > maxValue
103     Записывает в maxElement значение enumerator.Current
107 Возвращает maxElement
```

<a id="sym-10503"></a>

## AddContext

Source/Programs/Shared/EpicGames.Core/ExceptionUtils.cs, строка 26 · method

```
AddContext(Exception ex, string message)
```

AST · строки 26–35

```
28 Объявляет — List<string>? messages = ex.Data[ContextEntryName] as List<string>;
29 Если messages == null
31   Записывает в messages значение []
32   Записывает в ex.Data[ContextEntryName] значение messages
34 Вызывает messages.Add(message)
```

<a id="sym-10504"></a>

## AddContext

Source/Programs/Shared/EpicGames.Core/ExceptionUtils.cs, строка 44 · method

```
AddContext(Exception ex, string format, params object[] args)
```

AST · строки 44–47

```
46 Вызывает AddContext(ex, String.Format(format, args))
```

<a id="sym-10505"></a>

## GetContext

Source/Programs/Shared/EpicGames.Core/ExceptionUtils.cs, строка 54 · method

```
GetContext(Exception ex)
```

AST · строки 54–64

```
56 Объявляет — List<string>? messages = ex.Data[ContextEntryName] as List<string>;
57 Если messages != null
59   Перебор — foreach (string message in messages)
61     Передаёт управление итератору — yield return message;
```

<a id="sym-10506"></a>

## FormatException

Source/Programs/Shared/EpicGames.Core/ExceptionUtils.cs, строка 71 · method

```
FormatException(Exception ex)
```

AST · строки 71–95

```
73 Объявляет — StringBuilder errorMessage = new();
74 Если ex is AggregateException exAgg
76   Объявляет — Exception? innerException = exAgg.InnerException;
77   Если innerException != null
79     Вызывает errorMessage.Append(innerException.ToString())
80     Перебор — foreach (string line in GetContext(innerException))
82       Вызывает errorMessage.AppendFormat("\n  {0}", line)
87 Иначе
88   Вызывает errorMessage.Append(ex.ToString())
90 Перебор — foreach (string line in GetContext(ex))
92   Вызывает errorMessage.AppendFormat("\n{0}", line)
94 Возвращает errorMessage.Replace("\r\n", "\n").ToString()
```

<a id="sym-10507"></a>

## FormatExceptionDetails

Source/Programs/Shared/EpicGames.Core/ExceptionUtils.cs, строка 102 · method

```
FormatExceptionDetails(Exception ex)
```

AST · строки 102–146

```
104 Объявляет — List<Exception> exceptionStack = [];
105 Цикл — for (Exception? currentEx = ex; currentEx != null; currentEx = currentEx.InnerException)
107   Вызывает exceptionStack.Add(currentEx)
110 Объявляет — StringBuilder message = new();
111 Цикл — for (int idx = exceptionStack.Count - 1; idx >= 0; idx--)
113   Объявляет — Exception currentEx = exceptionStack[idx];
114   Вызывает message.AppendFormat("{0}{1}: {2}\n{3}", (idx == exceptionStack.Count - 1) ? "" : "Wrapped by ", currentEx.GetType().Name, currentEx.Message, currentEx.StackTrace)
116   Если currentEx.Data.Count > 0
118     Перебор — foreach (object? key in currentEx.Data.Keys)
120       Если key == null
122         Переходит к следующей итерации — continue;
125       Объявляет — object? value = currentEx.Data[key];
126       Если value == null
128         Переходит к следующей итерации — continue;
131       Объявляет — string valueString;
132       Если value is List<string> valueList
134         Записывает в valueString значение String.Format("({0})", String.Join(", ", valueList.Select(x => String.Format("\"{0}\"", x))))
137       Иначе
138         Записывает в valueString значение value.ToString() ?? String.Empty
141       Вызывает message.AppendFormat("   data: {0} = {1}", key, valueString)
145 Возвращает message.Replace("\r\n", "\n").ToString()
```

<a id="sym-10508"></a>

## FatalErrorException

Source/Programs/Shared/EpicGames.Core/FatalErrorException.cs, строка 21 · method

```
FatalErrorException(string message)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-10509"></a>

## FatalErrorException

Source/Programs/Shared/EpicGames.Core/FatalErrorException.cs, строка 31 · method

```
FatalErrorException(Exception innerException, string message)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-10510"></a>

## FatalErrorException

Source/Programs/Shared/EpicGames.Core/FatalErrorException.cs, строка 41 · method

```
FatalErrorException(string format, params object[] arguments)
```

Границы Ctags · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-10511"></a>

## FatalErrorException

Source/Programs/Shared/EpicGames.Core/FatalErrorException.cs, строка 52 · method

```
FatalErrorException(Exception innerException, string format, params object[] arguments)
```

Границы Ctags · строки 52–55

```
54 Пустое тело функции.
```

<a id="sym-10512"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/FatalErrorException.cs, строка 61 · method

```
ToString()
```

AST · строки 61–64

```
63 Возвращает Message
```

<a id="sym-10513"></a>

## FileFilter

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 55 · method

```
FileFilter(FileFilterType defaultType = FileFilterType.Exclude)
```

Границы Ctags · строки 55–61

```
57 Записывает в _rootNode значение new FileFilterNode(null, "")
59 Записывает в _defaultNode значение new FileFilterNode(_rootNode, "...")
60 Записывает в _defaultNode.Type значение defaultType
```

<a id="sym-10514"></a>

## FileFilter

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 67 · method

```
FileFilter(FileFilter other)
```

Границы Ctags · строки 67–74

```
70 Перебор — foreach (FileFilterNode otherRule in other._rules)
72   Вызывает AddRule(otherRule.ToString(), otherRule.Type)
```

<a id="sym-10515"></a>

## FileFilter

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 81 · method

```
FileFilter(IEnumerable<string> lines, FileFilterType defaultType = FileFilterType.Exclude)
```

Границы Ctags · строки 81–88

```
84 Перебор — foreach (string line in lines)
86   Вызывает AddRule(line)
```

<a id="sym-10516"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 94 · method

```
Parse(string? text)
```

AST · строки 94–103

```
96 Объявляет — FileFilter? filter = null;
97 Если text != null
99   Объявляет — string[] rules = text.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
100   Записывает в filter значение Parse(rules)
102 Возвращает filter
```

<a id="sym-10517"></a>

## AddRule

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 125 · method

```
AddRule(string rule)
```

AST · строки 125–135

```
127 Если rule.StartsWith('-')
129   Вызывает Exclude(rule.Substring(1).TrimStart())
132 Иначе
133   Вызывает Include(rule)
```

<a id="sym-10518"></a>

## AddRule

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 142 · method

```
AddRule(string rule, params string[] allowTags)
```

AST · строки 142–165

```
144 Объявляет — string cleanRule = rule.Trim();
145 Если cleanRule.StartsWith('{')
148   Объявляет — int conditionEnd = cleanRule.IndexOf('}', StringComparison.Ordinal);
149   Если conditionEnd == -1
151     Выбрасывает исключение — throw new Exception(String.Format("Missing closing parenthesis in rule: {0}", cleanRule));
155   Объявляет — string[] ruleTags = [.. cleanRule.Substring(1, conditionEnd - 1).Split(',').Select(x => x.Trim())];
156   Если !ruleTags.Any(x => allowTags.Contains(x))
158     Завершает вызов без значения
162   Записывает в cleanRule значение cleanRule.Substring(conditionEnd + 1).TrimStart()
164 Вызывает AddRule(cleanRule)
```

<a id="sym-10519"></a>

## AddRules

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 171 · method

```
AddRules(IEnumerable<string> rules)
```

AST · строки 171–177

```
173 Перебор — foreach (string rule in rules)
175   Вызывает AddRule(rule)
```

<a id="sym-10520"></a>

## AddRules

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 184 · method

```
AddRules(IEnumerable<string> rules, FileFilterType type)
```

AST · строки 184–190

```
186 Перебор — foreach (string rule in rules)
188   Вызывает AddRule(rule, type)
```

<a id="sym-10521"></a>

## AddRules

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 198 · method

```
AddRules(IEnumerable<string> rules, params string[] tags)
```

AST · строки 198–204

```
200 Перебор — foreach (string rule in rules)
202   Вызывает AddRule(rule, tags)
```

<a id="sym-10522"></a>

## AddRuleForFile

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 212 · method

```
AddRuleForFile(FileReference file, DirectoryReference baseDirectory, FileFilterType type)
```

AST · строки 212–215

```
214 Вызывает AddRule("/" + file.MakeRelativeTo(baseDirectory), type)
```

<a id="sym-10523"></a>

## AddRuleForFiles

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 223 · method

```
AddRuleForFiles(IEnumerable<FileReference> files, DirectoryReference baseDirectory, FileFilterType type)
```

AST · строки 223–229

```
225 Перебор — foreach (FileReference file in files)
227   Вызывает AddRuleForFile(file, baseDirectory, type)
```

<a id="sym-10524"></a>

## ReadRulesFromFile

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 237 · method

```
ReadRulesFromFile(FileReference fileName, string sectionName, params string[] allowTags)
```

AST · строки 237–255

```
239 Объявляет — bool bInSection = false;
240 Перебор — foreach (string line in File.ReadAllLines(fileName.FullName))
242   Объявляет — string trimLine = line.Trim();
243   Если !trimLine.StartsWith(';') && trimLine.Length > 0
245     Если trimLine.StartsWith('[')
247       Записывает в bInSection значение (trimLine == "[" + sectionName + "]")
249     Иначе
249       Если bInSection
251         Вызывает AddRule(line, allowTags)
```

<a id="sym-10525"></a>

## Include

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 261 · method

```
Include(string pattern)
```

AST · строки 261–264

```
263 Вызывает AddRule(pattern, FileFilterType.Include)
```

<a id="sym-10526"></a>

## Include

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 270 · method

```
Include(IEnumerable<string> patterns)
```

AST · строки 270–276

```
272 Перебор — foreach (string pattern in patterns)
274   Вызывает Include(pattern)
```

<a id="sym-10527"></a>

## Exclude

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 282 · method

```
Exclude(string pattern)
```

AST · строки 282–285

```
284 Вызывает AddRule(pattern, FileFilterType.Exclude)
```

<a id="sym-10528"></a>

## Exclude

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 291 · method

```
Exclude(IEnumerable<string> patterns)
```

AST · строки 291–297

```
293 Перебор — foreach (string pattern in patterns)
295   Вызывает Exclude(pattern)
```

<a id="sym-10529"></a>

## NormalizePath

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 304 · method

```
NormalizePath(string path)
```

AST · строки 304–315

```
306 Объявляет — Match match = Regex.Match(path, @"^\\\\[^\\/]+\\[^\\/]+");
307 Если match.Success
309   Возвращает match.Groups[0].Value + path.Substring(match.Groups[0].Length).Replace('\\', '/')
312 Иначе
313   Возвращает path.Replace('\\', '/')
```

<a id="sym-10530"></a>

## AddRule

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 322 · method

```
AddRule(string pattern, FileFilterType type)
```

AST · строки 322–394

```
324 Объявляет — string normalizedPattern = NormalizePath(pattern);
328 Если normalizedPattern.StartsWith('/')
330   Записывает в normalizedPattern значение normalizedPattern.Substring(1)
332 Иначе
332   Если !normalizedPattern.Contains('/', StringComparison.Ordinal) && !normalizedPattern.StartsWith("...", StringComparison.Ordinal)
334     Записывает в normalizedPattern значение ".../" + normalizedPattern
338 Если normalizedPattern.EndsWith('/')
340   Обновляет normalizedPattern операцией += с "..."
344 Цикл — for (int idx = normalizedPattern.IndexOf("...", StringComparison.Ordinal); idx != -1; idx = normalizedPattern.IndexOf("...", idx, StringComparison.Ordinal))
346   Если idx > 0 && normalizedPattern[idx - 1] != '/'
348     Записывает в normalizedPattern значение normalizedPattern.Insert(idx, "*/")
349     Операция — idx++
352   Обновляет idx операцией += с 3
354   Если idx < normalizedPattern.Length && normalizedPattern[idx] != '/'
356     Записывает в normalizedPattern значение normalizedPattern.Insert(idx, "/*")
357     Обновляет idx операцией += с 2
362 Объявляет — string[] branchPatterns = normalizedPattern.Split('/');
365 Объявляет — FileFilterNode lastNode = _rootNode;
366 Перебор — foreach (string branchPattern in branchPatterns)
368   Объявляет — FileFilterNode? nextNode = lastNode.Branches.FirstOrDefault(x => x.Pattern == branchPattern);
369   Если nextNode == null
371     Записывает в nextNode значение new FileFilterNode(lastNode, branchPattern)
372     Вызывает lastNode.Branches.Add(nextNode)
374   Записывает в lastNode значение nextNode
378 Вызывает _rules.Add(lastNode)
379 Записывает в lastNode.RuleNumber значение _rules.Count - 1
380 Записывает в lastNode.Type значение type
383 Цикл — for (FileFilterNode? updateNode = lastNode; updateNode != null; updateNode = updateNode.Parent)
385   Если type == FileFilterType.Include
387     Записывает в updateNode.MaxIncludeRuleNumber значение lastNode.RuleNumber
390   Иначе
391     Записывает в updateNode.MaxExcludeRuleNumber значение lastNode.RuleNumber
```

<a id="sym-10531"></a>

## Matches

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 401 · method

```
Matches(string fileName)
```

AST · строки 401–408

```
403 Объявляет — string[] tokens = NormalizePath(fileName).TrimStart('/').Split('/');
405 Объявляет — FileFilterNode matchingNode = FindMatchingNode(_rootNode, tokens, 0, _defaultNode);
407 Возвращает matchingNode.Type == FileFilterType.Include
```

<a id="sym-10532"></a>

## PossiblyMatches

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 415 · method

```
PossiblyMatches(string folderName)
```

AST · строки 415–422

```
417 Объявляет — string[] tokens = NormalizePath(folderName).Trim('/').Split('/');
419 Объявляет — FileFilterNode matchingNode = FindMatchingNode(_rootNode, [.. tokens.Union([""])], 0, _defaultNode);
421 Возвращает matchingNode.Type == FileFilterType.Include || HighestPossibleIncludeMatch(_rootNode, tokens, 0, matchingNode.RuleNumber) > matchingNode.RuleNumber
```

<a id="sym-10533"></a>

## ApplyTo

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 429 · method

```
ApplyTo(IEnumerable<string> fileNames)
```

AST · строки 429–432

```
431 Возвращает fileNames.Where(x => Matches(x))
```

<a id="sym-10534"></a>

## ApplyTo

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 440 · method

```
ApplyTo(DirectoryReference baseDirectory, IEnumerable<FileReference> fileNames)
```

AST · строки 440–443

```
442 Возвращает fileNames.Where(x => Matches(x.MakeRelativeTo(baseDirectory)))
```

<a id="sym-10535"></a>

## ApplyToDirectory

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 451 · method

```
ApplyToDirectory(DirectoryReference directoryName, bool bIgnoreSymlinks)
```

AST · строки 451–452

```
452 Результат выражения — ApplyToDirectory(directoryName.ToDirectoryInfo(), bIgnoreSymlinks).ConvertAll(x => new FileReference(x))
```

<a id="sym-10536"></a>

## ApplyToDirectory

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 460 · method

```
ApplyToDirectory(DirectoryInfo directoryInfo, bool bIgnoreSymlinks)
```

AST · строки 460–468

```
462 Объявляет — List<FileInfo> matchingFileNames = [];
463 Если directoryInfo.Exists
465   Вызывает FindMatchesFromDirectory(directoryInfo, "", bIgnoreSymlinks, matchingFileNames)
467 Возвращает matchingFileNames
```

<a id="sym-10537"></a>

## ApplyToDirectory

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 477 · method

```
ApplyToDirectory(DirectoryReference directoryName, string prefixPath, bool bIgnoreSymlinks)
```

AST · строки 477–478

```
478 Результат выражения — ApplyToDirectory(directoryName.ToDirectoryInfo(), prefixPath, bIgnoreSymlinks).ConvertAll(x => new FileReference(x))
```

<a id="sym-10538"></a>

## ApplyToDirectory

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 487 · method

```
ApplyToDirectory(DirectoryInfo directoryInfo, string prefixPath, bool bIgnoreSymlinks)
```

AST · строки 487–495

```
489 Объявляет — List<FileInfo> matchingFileNames = [];
490 Если directoryInfo.Exists
492   Вызывает FindMatchesFromDirectory(directoryInfo, NormalizePath(prefixPath).TrimEnd('/') + "/", bIgnoreSymlinks, matchingFileNames)
494 Возвращает matchingFileNames
```

<a id="sym-10539"></a>

## FindWildcardIndex

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 502 · method

```
FindWildcardIndex(string pattern)
```

AST · строки 502–514

```
504 Объявляет — int result = -1;
505 Цикл — for (int idx = 0; idx < pattern.Length; idx++)
507   Если pattern[idx] == '?' || pattern[idx] == '*' || (pattern[idx] == '.' && idx + 2 < pattern.Length && pattern[idx + 1] == '.' && pattern[idx + 2] == '.')
509     Записывает в result значение idx
510     Выходит из ближайшего цикла или switch — break;
513 Возвращает result
```

<a id="sym-10540"></a>

## ResolveWildcard

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 521 · method

```
ResolveWildcard(string pattern)
```

AST · строки 521–531

```
523 Цикл — for (int idx = FindWildcardIndex(pattern); idx > 0; idx--)
525   Если pattern[idx] == '/' || pattern[idx] == '\\'
527     Возвращает ResolveWildcard(new DirectoryReference(pattern.Substring(0, idx)), pattern.Substring(idx + 1))
530 Возвращает ResolveWildcard(DirectoryReference.GetCurrentDirectory(), pattern)
```

<a id="sym-10541"></a>

## ResolveWildcard

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 539 · method

```
ResolveWildcard(DirectoryReference baseDir, string pattern)
```

AST · строки 539–544

```
541 Объявляет — FileFilter filter = new(FileFilterType.Exclude);
542 Вызывает filter.AddRule(pattern)
543 Возвращает filter.ApplyToDirectory(baseDir, true)
```

<a id="sym-10542"></a>

## FindMatchesFromDirectory

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 554 · method

```
FindMatchesFromDirectory(DirectoryInfo currentDirectory, string namePrefix, bool bIgnoreSymlinks, List<FileInfo> matchingFileNames)
```

AST · строки 554–572

```
556 Перебор — foreach (FileInfo nextFile in currentDirectory.EnumerateFiles())
558   Объявляет — string fileName = namePrefix + nextFile.Name;
559   Если Matches(fileName) && (!bIgnoreSymlinks || !nextFile.Attributes.HasFlag(FileAttributes.ReparsePoint))
561     Вызывает matchingFileNames.Add(nextFile)
564 Перебор — foreach (DirectoryInfo nextDirectory in currentDirectory.EnumerateDirectories())
566   Объявляет — string nextNamePrefix = namePrefix + nextDirectory.Name;
567   Если PossiblyMatches(nextNamePrefix)
569     Вызывает FindMatchesFromDirectory(nextDirectory, nextNamePrefix + "/", bIgnoreSymlinks, matchingFileNames)
```

<a id="sym-10543"></a>

## FindMatchingNode

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 582 · method

```
FindMatchingNode(FileFilterNode currentNode, string[] tokens, int tokenIdx, FileFilterNode currentBestNode)
```

AST · строки 582–616

```
585 Если tokenIdx == tokens.Length
587   Возвращает (currentNode.RuleNumber > currentBestNode.RuleNumber) ? currentNode : currentBestNode
591 Если currentNode.MaxIncludeRuleNumber <= currentBestNode.RuleNumber && currentNode.MaxExcludeRuleNumber <= currentBestNode.RuleNumber
593   Возвращает currentBestNode
597 Объявляет — FileFilterNode bestNode = currentBestNode;
598 Перебор — foreach (FileFilterNode branch in currentNode.Branches)
600   Если branch.Pattern == "..."
602     Цикл — for (int nextTokenIdx = tokens.Length; nextTokenIdx >= tokenIdx; nextTokenIdx--)
604       Записывает в bestNode значение FindMatchingNode(branch, tokens, nextTokenIdx, bestNode)
608   Иначе
609     Если branch.IsMatch(tokens[tokenIdx])
611       Записывает в bestNode значение FindMatchingNode(branch, tokens, tokenIdx + 1, bestNode)
615 Возвращает bestNode
```

<a id="sym-10544"></a>

## HighestPossibleIncludeMatch

Source/Programs/Shared/EpicGames.Core/FileFilter.cs, строка 626 · method

```
HighestPossibleIncludeMatch(FileFilterNode currentNode, string[] tokens, int tokenIdx, int currentBestRuleNumber)
```

AST · строки 626–657

```
629 Если tokenIdx == tokens.Length
631   Возвращает Math.Max(currentBestRuleNumber, currentNode.MaxIncludeRuleNumber)
635 Объявляет — int bestRuleNumber = currentBestRuleNumber;
636 Если currentNode.MaxIncludeRuleNumber > bestRuleNumber
638   Перебор — foreach (FileFilterNode branch in currentNode.Branches)
640     Если branch.Pattern == "..."
642       Если branch.MaxIncludeRuleNumber > bestRuleNumber
644         Записывает в bestRuleNumber значение branch.MaxIncludeRuleNumber
648     Иначе
649       Если branch.IsMatch(tokens[tokenIdx])
651         Записывает в bestRuleNumber значение HighestPossibleIncludeMatch(branch, tokens, tokenIdx + 1, bestRuleNumber)
656 Возвращает bestRuleNumber
```

<a id="sym-10545"></a>

## IsMatch

Source/Programs/Shared/EpicGames.Core/FileFilterNode.cs, строка 62 · method

```
IsMatch(string token)
```

AST · строки 62–72

```
64 Если Pattern.EndsWith('.')
66   Возвращает !token.Contains('.', StringComparison.Ordinal) && IsMatch(token, 0, Pattern.Substring(0, Pattern.Length - 1), 0)
69 Иначе
70   Возвращает IsMatch(token, 0, Pattern, 0)
```

<a id="sym-10546"></a>

## IsMatch

Source/Programs/Shared/EpicGames.Core/FileFilterNode.cs, строка 77 · method

```
IsMatch(string token, int tokenIdx, string pattern, int patternIdx)
```

AST · строки 77–106

```
79 Цикл — for (; ; )
81   Если patternIdx == pattern.Length
83     Возвращает (tokenIdx == token.Length)
85   Иначе
85     Если pattern[patternIdx] == '*'
87       Цикл — for (int nextTokenIdx = token.Length; nextTokenIdx >= tokenIdx; nextTokenIdx--)
89         Если IsMatch(token, nextTokenIdx, pattern, patternIdx + 1)
91           Возвращает true
94       Возвращает false
96     Иначе
96       Если tokenIdx < token.Length && (Char.ToLower(token[tokenIdx]) == Char.ToLower(pattern[patternIdx]) || pattern[patternIdx] == '?')
98         Операция — tokenIdx++
99         Операция — patternIdx++
102       Иначе
103         Возвращает false
```

<a id="sym-10547"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/FileFilterNode.cs, строка 112 · method

```
ToString()
```

AST · строки 112–115

```
114 Возвращает (Parent == null) ? "/" : Parent.ToString().TrimEnd('/') + "/" + Pattern
```

<a id="sym-10548"></a>

## FilePatternException

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 21 · method

```
FilePatternException(string message)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-10549"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 27 · method

```
ToString()
```

AST · строки 27–30

```
29 Возвращает Message
```

<a id="sym-10550"></a>

## FilePatternSourceFileNotUnderBaseDirException

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 41 · method

```
FilePatternSourceFileNotUnderBaseDirException(string message)
```

Границы Ctags · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-10551"></a>

## FilePatternSourceFileMissingException

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 55 · method

```
FilePatternSourceFileMissingException(string message)
```

Границы Ctags · строки 55–58

```
57 Пустое тело функции.
```

<a id="sym-10552"></a>

## FilePattern

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 80 · method

```
FilePattern(FileReference file)
```

Границы Ctags · строки 80–84

```
82 Записывает в BaseDirectory значение file.Directory
83 Записывает в Tokens значение [file.GetFileName()]
```

<a id="sym-10553"></a>

## FilePattern

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 91 · method

```
FilePattern(DirectoryReference rootDirectory, string pattern)
```

Границы Ctags · строки 91–167

```
94 Объявляет — StringBuilder text = new(pattern);
95 Если Path.DirectorySeparatorChar != '\\'
97   Вызывает text.Replace('\\', Path.DirectorySeparatorChar)
99 Если Path.DirectorySeparatorChar != '/'
101   Вызывает text.Replace('/', Path.DirectorySeparatorChar)
105 Объявляет — int baseDirectoryLen = 0;
106 Цикл — for (int idx = 0; idx < text.Length; idx++)
108   Если text[idx] == Path.DirectorySeparatorChar
110     Записывает в baseDirectoryLen значение idx + 1
112   Иначе
112     Если text[idx] == '?' || text[idx] == '*' || (idx + 2 < text.Length && text[idx] == '.' && text[idx + 1] == '.' && text[idx + 2] == '.')
114       Выходит из ближайшего цикла или switch — break;
119 Записывает в BaseDirectory значение DirectoryReference.Combine(rootDirectory, text.ToString(0, baseDirectoryLen))
124 Цикл — for (int idx = baseDirectoryLen; idx < text.Length; idx++)
126   Если text[idx] == '.' && text[idx + 1] == '.' && text[idx + 2] == '.'
129     Если idx > baseDirectoryLen && text[idx - 1] != Path.DirectorySeparatorChar
131       Вызывает text.Insert(idx++, '*')
132       Вызывает text.Insert(idx++, Path.DirectorySeparatorChar)
136     Обновляет idx операцией += с 3
139     Если idx == text.Length || text[idx] != Path.DirectorySeparatorChar
141       Вызывает text.Insert(idx++, Path.DirectorySeparatorChar)
142       Вызывает text.Insert(idx++, '*')
148 Объявляет — List<string> tokens = [];
149 Объявляет — int lastIdx = baseDirectoryLen;
150 Цикл — for (int idx = baseDirectoryLen; idx < text.Length; idx++)
152   Если text[idx] == '?' || text[idx] == '*'
154     Вызывает tokens.Add(text.ToString(lastIdx, idx - lastIdx))
155     Вызывает tokens.Add(text.ToString(idx, 1))
156     Записывает в lastIdx значение idx + 1
158   Иначе
158     Если idx - 3 >= baseDirectoryLen && text[idx] == Path.DirectorySeparatorChar && text[idx - 1] == '.' && text[idx - 2] == '.' && text[idx - 3] == '.'
160       Вызывает tokens.Add(text.ToString(lastIdx, idx - 3 - lastIdx))
161       Вызывает tokens.Add(text.ToString(idx - 3, 4))
162       Записывает в lastIdx значение idx + 1
165 Вызывает tokens.Add(text.ToString(lastIdx, text.Length - lastIdx))
166 Записывает в Tokens значение tokens
```

<a id="sym-10554"></a>

## AsDirectoryPattern

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 173 · method

```
AsDirectoryPattern()
```

AST · строки 173–194

```
175 Если ContainsWildcards()
177   Возвращает this
180 Иначе
181   Объявляет — StringBuilder pattern = new();
182   Перебор — foreach (string token in Tokens)
184     Вызывает pattern.Append(token)
186   Если pattern.Length > 0
188     Вызывает pattern.Append(Path.DirectorySeparatorChar)
190   Вызывает pattern.Append("...")
192   Возвращает new FilePattern(BaseDirectory, pattern.ToString())
```

<a id="sym-10555"></a>

## GetSingleFile

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 200 · method

```
GetSingleFile()
```

AST · строки 200–210

```
202 Если Tokens.Count == 1
204   Возвращает FileReference.Combine(BaseDirectory, Tokens[0])
207 Иначе
208   Выбрасывает исключение — throw new InvalidOperationException("File pattern does not reference a single file");
```

<a id="sym-10556"></a>

## EndsWithDirectorySeparator

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 216 · method

```
EndsWithDirectorySeparator()
```

AST · строки 216–220

```
218 Объявляет — string lastToken = Tokens[^1];
219 Возвращает lastToken.Length > 0 && lastToken[^1] == Path.DirectorySeparatorChar
```

<a id="sym-10557"></a>

## ContainsWildcards

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 226 · method

```
ContainsWildcards()
```

AST · строки 226–229

```
228 Возвращает Tokens.Count > 1
```

<a id="sym-10558"></a>

## IsCompatibleWith

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 236 · method

```
IsCompatibleWith(FilePattern other)
```

AST · строки 236–253

```
239 Если Tokens.Count != other.Tokens.Count
241   Возвращает false
245 Цикл — for (int idx = 1; idx < Tokens.Count; idx += 2)
247   Если Tokens[idx] != other.Tokens[idx]
249     Возвращает false
252 Возвращает true
```

<a id="sym-10559"></a>

## GetRegexPattern

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 259 · method

```
GetRegexPattern()
```

AST · строки 259–284

```
261 Объявляет — StringBuilder pattern = new("^");
262 Вызывает pattern.Append(Regex.Escape(Tokens[0]))
263 Цикл — for (int idx = 1; idx < Tokens.Count; idx += 2)
266   Если Tokens[idx] == "?"
268     Вызывает pattern.Append("([^\\/])")
270   Иначе
270     Если Tokens[idx] == "*"
272       Вызывает pattern.Append("([^\\/]*)")
275     Иначе
276       Вызывает pattern.AppendFormat("((?:.+{0})?)", Regex.Escape(Path.DirectorySeparatorChar.ToString()))
280   Вызывает pattern.Append(Regex.Escape(Tokens[idx + 1]))
282 Вызывает pattern.Append('$')
283 Возвращает pattern.ToString()
```

<a id="sym-10560"></a>

## GetRegexReplacementPattern

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 290 · method

```
GetRegexReplacementPattern()
```

AST · строки 290–308

```
292 Объявляет — StringBuilder pattern = new();
293 Цикл — for (int idx = 0; ; idx += 2)
296   Вызывает pattern.Append(Tokens[idx].Replace("$", "$$", StringComparison.Ordinal))
299   Если idx == Tokens.Count - 1
301     Выходит из ближайшего цикла или switch — break;
305   Вызывает pattern.AppendFormat("${0}", (idx / 2) + 1)
307 Возвращает pattern.ToString()
```

<a id="sym-10561"></a>

## CheckInputFiles

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 436 · method

```
CheckInputFiles(IEnumerable<FileReference> inputFiles, DirectoryReference baseDirectory)
```

AST · строки 436–455

```
438 Объявляет — List<FileReference> files = [];
439 Перебор — foreach (FileReference inputFile in inputFiles)
441   Если !inputFile.IsUnderDirectory(baseDirectory)
443     Выбрасывает исключение — throw new FilePatternSourceFileNotUnderBaseDirException($"Source file '{inputFile}' is not under '{baseDirectory}'");
445   Иначе
445     Если !FileReference.Exists(inputFile)
447       Выбрасывает исключение — throw new FilePatternSourceFileMissingException($"Source file '{inputFile}' does not exist");
450     Иначе
451       Вызывает files.Add(inputFile)
454 Возвращает files
```

<a id="sym-10562"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/FilePattern.cs, строка 461 · method

```
ToString()
```

AST · строки 461–464

```
463 Возвращает BaseDirectory.ToString() + Path.DirectorySeparatorChar + String.Join("", Tokens)
```

<a id="sym-10563"></a>

## FileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 41 · method

```
FileReference(string inPath)
```

Границы Ctags · строки 41–48

```
44 Если FullName[^1] == '\\' || FullName[^1] == '/'
46   Выбрасывает исключение — throw new ArgumentException("File names may not be terminated by a path separator character");
```

<a id="sym-10564"></a>

## FileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 54 · method

```
FileReference(FileInfo inInfo)
```

Границы Ctags · строки 54–57

```
56 Пустое тело функции.
```

<a id="sym-10565"></a>

## FileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 64 · method

```
FileReference(string fullName, Sanitize sanitize)
```

Границы Ctags · строки 64–68

```
67 Записывает в _ значение sanitize
```

<a id="sym-10566"></a>

## FromString

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 75 · method

```
FromString(string? fileName)
```

AST · строки 75–75

```
75 Результат выражения — String.IsNullOrWhiteSpace(fileName) ? null : new(fileName)
```

<a id="sym-10567"></a>

## GetFileName

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 81 · method

```
GetFileName()
```

AST · строки 81–81

```
81 Результат выражения — Path.GetFileName(FullName)
```

<a id="sym-10568"></a>

## GetFileNameWithoutExtension

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 87 · method

```
GetFileNameWithoutExtension()
```

AST · строки 87–87

```
87 Результат выражения — Path.GetFileNameWithoutExtension(FullName)
```

<a id="sym-10569"></a>

## GetFileNameWithoutAnyExtensions

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 93 · method

```
GetFileNameWithoutAnyExtensions()
```

AST · строки 93–106

```
95 Объявляет — int startIdx = FullName.LastIndexOf(Path.DirectorySeparatorChar) + 1;
97 Объявляет — int endIdx = FullName.IndexOf('.', startIdx);
98 Если endIdx < startIdx
100   Возвращает FullName.Substring(startIdx)
103 Иначе
104   Возвращает FullName.Substring(startIdx, endIdx - startIdx)
```

<a id="sym-10570"></a>

## GetExtension

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 112 · method

```
GetExtension()
```

AST · строки 112–112

```
112 Результат выражения — Path.GetExtension(FullName)
```

<a id="sym-10571"></a>

## ChangeExtension

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 119 · method

```
ChangeExtension(string? extension)
```

AST · строки 119–119

```
119 Результат выражения — new(Path.ChangeExtension(FullName, extension), Sanitize.None)
```

<a id="sym-10572"></a>

## Combine

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 153 · method

```
Combine(DirectoryReference baseDirectory, params string[] fragments)
```

AST · строки 153–153

```
153 Результат выражения — new(CombineStrings(baseDirectory, fragments), Sanitize.None)
```

<a id="sym-10573"></a>

## operator +

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 161 · method

```
operator +(FileReference a, string b)
```

Комментарий исходника

```
<summary>
Append a string to the end of a filename
</summary>
<param name="a">The base file reference</param>
<param name="b">Suffix to be appended</param>
<returns>The new file reference</returns>
```

<a id="sym-10574"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 204 · method

```
GetHashCode()
```

AST · строки 204–204

```
204 Результат выражения — base.GetHashCode()
```

<a id="sym-10575"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 210 · method

```
operator <(FileReference left, FileReference right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-10576"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 219 · method

```
operator >=(FileReference left, FileReference right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-10577"></a>

## MakeRemote

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 227 · method

```
MakeRemote(string absolutePath)
```

AST · строки 227–227

```
227 Результат выражения — new(absolutePath, Sanitize.None)
```

<a id="sym-10578"></a>

## MakeWriteable

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 233 · method

```
MakeWriteable(FileReference location)
```

AST · строки 233–243

```
235 Если Exists(location)
237   Объявляет — FileAttributes attributes = GetAttributes(location);
238   Если (attributes & FileAttributes.ReadOnly) != 0
240     Вызывает SetAttributes(location, attributes & ~FileAttributes.ReadOnly)
```

<a id="sym-10579"></a>

## GetEncoding

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 251 · method

```
GetEncoding(FileReference location, out int skipBytes)
```

AST · строки 251–267

```
253 Защищённый блок — try
255   Объявляет — Span<byte> span = stackalloc byte[4];
256   Область использования — using (FileStream stream = Open(location, FileMode.Open, FileAccess.Read, FileShare.Read))
258     Вызывает stream.ReadExactly(span)
260   Возвращает FileUtils.GetEncoding(span, out skipBytes)
262   Обработчик исключения — catch (IOException)
265 Записывает в skipBytes значение 0
266 Возвращает Encoding.Default
```

<a id="sym-10580"></a>

## GetEncodingAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 282 · method

```
GetEncodingAsync(FileReference location, CancellationToken cancellationToken = default)
```

AST · строки 282–297

```
284 Защищённый блок — try
286   Объявляет — byte[] buffer = new byte[4];
287   Область использования — using (FileStream stream = Open(location, FileMode.Open, FileAccess.Read, FileShare.Read))
289     Операция — await stream.ReadExactlyAsync(buffer, 0, 4, cancellationToken)
291   Возвращает FileUtils.GetEncoding(buffer)
293   Обработчик исключения — catch (IOException)
296 Возвращает Encoding.Default
```

<a id="sym-10581"></a>

## ToFileInfo

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 310 · method

```
ToFileInfo()
```

AST · строки 310–310

```
310 Результат выражения — new(FullName)
```

<a id="sym-10582"></a>

## Copy

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 319 · method

```
Copy(FileReference sourceLocation, FileReference targetLocation)
```

AST · строки 319–319

```
319 Результат выражения — File.Copy(sourceLocation.FullName, targetLocation.FullName)
```

<a id="sym-10583"></a>

## Copy

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 327 · method

```
Copy(FileReference sourceLocation, FileReference targetLocation, bool bOverwrite)
```

AST · строки 327–327

```
327 Результат выражения — File.Copy(sourceLocation.FullName, targetLocation.FullName, bOverwrite)
```

<a id="sym-10584"></a>

## Move

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 366 · method

```
Move(FileReference sourceLocation, FileReference targetLocation)
```

AST · строки 366–366

```
366 Результат выражения — File.Move(sourceLocation.FullName, targetLocation.FullName)
```

<a id="sym-10585"></a>

## Move

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 374 · method

```
Move(FileReference sourceLocation, FileReference targetLocation, bool overwrite)
```

AST · строки 374–374

```
374 Результат выражения — File.Move(sourceLocation.FullName, targetLocation.FullName, overwrite)
```

<a id="sym-10586"></a>

## Open

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 382 · method

```
Open(FileReference location, FileMode mode)
```

AST · строки 382–382

```
382 Результат выражения — File.Open(location.FullName, mode)
```

<a id="sym-10587"></a>

## Open

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 391 · method

```
Open(FileReference location, FileMode mode, FileAccess access)
```

AST · строки 391–391

```
391 Результат выражения — File.Open(location.FullName, mode, access)
```

<a id="sym-10588"></a>

## Open

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 401 · method

```
Open(FileReference location, FileMode mode, FileAccess access, FileShare share)
```

AST · строки 401–401

```
401 Результат выражения — File.Open(location.FullName, mode, access, share)
```

<a id="sym-10589"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 416 · method

```
ReadAllBytesAsync(FileReference location, CancellationToken cancellationToken = default)
```

AST · строки 416–416

```
416 Результат выражения — File.ReadAllBytesAsync(location.FullName, cancellationToken)
```

<a id="sym-10590"></a>

## ReadAllText

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 431 · method

```
ReadAllText(FileReference location, Encoding encoding)
```

AST · строки 431–451

```
435 Объявляет — using FileStream fs = new(location.FullName, FileMode.Open, FileAccess.Read, FileShare.Read, 4 * 1024, FileOptions.SequentialScan);
436 Объявляет — int fileLength = (int)Math.Clamp(fs.Length, 0, Int32.MaxValue);
437 Если fileLength == 0
439   Возвращает String.Empty
443 Объявляет — Span<char> buffer = fileLength <= 1024 ? stackalloc char[fileLength] : new char[fileLength];
445 Объявляет — using StreamReader sr = new(fs, encoding);
446 Объявляет — int charsRead = sr.Read(buffer);
448 Возвращает sr.EndOfStream ? buffer[0..charsRead].ToString() : String.Concat(buffer[0..charsRead], sr.ReadToEnd())
```

<a id="sym-10591"></a>

## ReadAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 459 · method

```
ReadAllTextAsync(FileReference location, CancellationToken cancellationToken = default)
```

AST · строки 459–459

```
459 Результат выражения — ReadAllTextAsync(location, Encoding.Default, cancellationToken)
```

<a id="sym-10592"></a>

## ReadAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 468 · method

```
ReadAllTextAsync(FileReference location, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 468–468

```
468 Результат выражения — File.ReadAllTextAsync(location.FullName, encoding, cancellationToken)
```

<a id="sym-10593"></a>

## ReadAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 483 · method

```
ReadAllLines(FileReference location, Encoding encoding)
```

AST · строки 483–483

```
483 Результат выражения — File.ReadAllLines(location.FullName, encoding)
```

<a id="sym-10594"></a>

## ReadAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 491 · method

```
ReadAllLinesAsync(FileReference location, CancellationToken cancellationToken = default)
```

AST · строки 491–491

```
491 Результат выражения — ReadAllLinesAsync(location, Encoding.Default, cancellationToken)
```

<a id="sym-10595"></a>

## ReadAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 500 · method

```
ReadAllLinesAsync(FileReference location, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 500–500

```
500 Результат выражения — File.ReadAllLinesAsync(location.FullName, encoding, cancellationToken)
```

<a id="sym-10596"></a>

## SetAttributes

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 507 · method

```
SetAttributes(FileReference location, FileAttributes attributes)
```

AST · строки 507–507

```
507 Результат выражения — File.SetAttributes(location.FullName, attributes)
```

<a id="sym-10597"></a>

## SetLastWriteTime

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 514 · method

```
SetLastWriteTime(FileReference location, DateTime lastWriteTime)
```

AST · строки 514–514

```
514 Результат выражения — File.SetLastWriteTime(location.FullName, lastWriteTime)
```

<a id="sym-10598"></a>

## SetLastWriteTimeUtc

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 521 · method

```
SetLastWriteTimeUtc(FileReference location, DateTime lastWriteTimeUtc)
```

AST · строки 521–521

```
521 Результат выражения — File.SetLastWriteTimeUtc(location.FullName, lastWriteTimeUtc)
```

<a id="sym-10599"></a>

## SetLastAccessTime

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 528 · method

```
SetLastAccessTime(FileReference location, DateTime lastWriteTime)
```

AST · строки 528–528

```
528 Результат выражения — File.SetLastWriteTime(location.FullName, lastWriteTime)
```

<a id="sym-10600"></a>

## SetLastAccessTimeUtc

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 535 · method

```
SetLastAccessTimeUtc(FileReference location, DateTime lastWriteTimeUtc)
```

AST · строки 535–535

```
535 Результат выражения — File.SetLastWriteTimeUtc(location.FullName, lastWriteTimeUtc)
```

<a id="sym-10601"></a>

## WriteAllBytes

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 542 · method

```
WriteAllBytes(FileReference location, byte[] contents)
```

AST · строки 542–542

```
542 Результат выражения — File.WriteAllBytes(location.FullName, contents)
```

<a id="sym-10602"></a>

## WriteAllBytesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 550 · method

```
WriteAllBytesAsync(FileReference location, byte[] contents, CancellationToken cancellationToken = default)
```

AST · строки 550–550

```
550 Результат выражения — File.WriteAllBytesAsync(location.FullName, contents, cancellationToken)
```

<a id="sym-10603"></a>

## WriteAllBytesIfDifferent

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 558 · method

```
WriteAllBytesIfDifferent(FileReference location, byte[] contents)
```

AST · строки 558–570

```
560 Если Exists(location)
562   Объявляет — ReadOnlySpan<byte> currentContents = ReadAllBytes(location);
563   Если contents.AsSpan().SequenceEqual(currentContents)
565     Возвращает false
568 Вызывает WriteAllBytes(location, contents)
569 Возвращает true
```

<a id="sym-10604"></a>

## WriteAllBytesIfDifferentAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 579 · method

```
WriteAllBytesIfDifferentAsync(FileReference location, byte[] contents, CancellationToken cancellationToken = default)
```

AST · строки 579–591

```
581 Если Exists(location)
583   Объявляет — byte[] currentContents = await ReadAllBytesAsync(location, cancellationToken);
584   Если contents.AsSpan().SequenceEqual(currentContents)
586     Возвращает false
589 Операция — await WriteAllBytesAsync(location, contents, cancellationToken)
590 Возвращает true
```

<a id="sym-10605"></a>

## WriteAllTextIfDifferent

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 599 · method

```
WriteAllTextIfDifferent(FileReference location, string contents)
```

AST · строки 599–611

```
601 Если Exists(location)
603   Объявляет — string currentContents = ReadAllText(location);
604   Если String.Equals(contents, currentContents, StringComparison.Ordinal)
606     Возвращает false
609 Вызывает WriteAllText(location, contents)
610 Возвращает true
```

<a id="sym-10606"></a>

## WriteAllTextIfDifferentAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 620 · method

```
WriteAllTextIfDifferentAsync(FileReference location, string contents, CancellationToken cancellationToken = default)
```

AST · строки 620–632

```
622 Если Exists(location)
624   Объявляет — string currentContents = await ReadAllTextAsync(location, cancellationToken);
625   Если String.Equals(contents, currentContents, StringComparison.Ordinal)
627     Возвращает false
630 Операция — await WriteAllTextAsync(location, contents, cancellationToken)
631 Возвращает true
```

<a id="sym-10607"></a>

## WriteAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 639 · method

```
WriteAllLines(FileReference location, IEnumerable<string> contents)
```

AST · строки 639–639

```
639 Результат выражения — WriteAllLines(location, contents, Encoding.Default)
```

<a id="sym-10608"></a>

## WriteAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 647 · method

```
WriteAllLines(FileReference location, IEnumerable<string> contents, Encoding encoding)
```

AST · строки 647–647

```
647 Результат выражения — File.WriteAllLines(location.FullName, contents, encoding)
```

<a id="sym-10609"></a>

## WriteAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 654 · method

```
WriteAllLines(FileReference location, string[] contents)
```

AST · строки 654–654

```
654 Результат выражения — WriteAllLines(location, contents, Encoding.Default)
```

<a id="sym-10610"></a>

## WriteAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 662 · method

```
WriteAllLines(FileReference location, string[] contents, Encoding encoding)
```

AST · строки 662–662

```
662 Результат выражения — File.WriteAllLines(location.FullName, contents, encoding)
```

<a id="sym-10611"></a>

## WriteAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 670 · method

```
WriteAllLinesAsync(FileReference location, IEnumerable<string> contents, CancellationToken cancellationToken = default)
```

AST · строки 670–670

```
670 Результат выражения — WriteAllLinesAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10612"></a>

## WriteAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 679 · method

```
WriteAllLinesAsync(FileReference location, IEnumerable<string> contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 679–679

```
679 Результат выражения — File.WriteAllLinesAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10613"></a>

## WriteAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 687 · method

```
WriteAllLinesAsync(FileReference location, string[] contents, CancellationToken cancellationToken = default)
```

AST · строки 687–687

```
687 Результат выражения — WriteAllLinesAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10614"></a>

## WriteAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 696 · method

```
WriteAllLinesAsync(FileReference location, string[] contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 696–696

```
696 Результат выражения — File.WriteAllLinesAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10615"></a>

## WriteAllText

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 703 · method

```
WriteAllText(FileReference location, string contents)
```

AST · строки 703–703

```
703 Результат выражения — WriteAllText(location, contents, Encoding.Default)
```

<a id="sym-10616"></a>

## WriteAllText

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 711 · method

```
WriteAllText(FileReference location, string contents, Encoding encoding)
```

AST · строки 711–711

```
711 Результат выражения — File.WriteAllText(location.FullName, contents, encoding)
```

<a id="sym-10617"></a>

## WriteAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 719 · method

```
WriteAllTextAsync(FileReference location, string contents, CancellationToken cancellationToken = default)
```

AST · строки 719–719

```
719 Результат выражения — WriteAllTextAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10618"></a>

## WriteAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 728 · method

```
WriteAllTextAsync(FileReference location, string contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 728–728

```
728 Результат выражения — File.WriteAllTextAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10619"></a>

## AppendAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 735 · method

```
AppendAllLines(FileReference location, IEnumerable<string> contents)
```

AST · строки 735–735

```
735 Результат выражения — AppendAllLines(location, contents, Encoding.Default)
```

<a id="sym-10620"></a>

## AppendAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 743 · method

```
AppendAllLines(FileReference location, IEnumerable<string> contents, Encoding encoding)
```

AST · строки 743–743

```
743 Результат выражения — File.AppendAllLines(location.FullName, contents, encoding)
```

<a id="sym-10621"></a>

## AppendAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 751 · method

```
AppendAllLinesAsync(FileReference location, IEnumerable<string> contents, CancellationToken cancellationToken = default)
```

AST · строки 751–751

```
751 Результат выражения — AppendAllLinesAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10622"></a>

## AppendAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 760 · method

```
AppendAllLinesAsync(FileReference location, IEnumerable<string> contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 760–760

```
760 Результат выражения — File.AppendAllLinesAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10623"></a>

## AppendAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 767 · method

```
AppendAllLines(FileReference location, string[] contents)
```

AST · строки 767–767

```
767 Результат выражения — AppendAllLines(location, contents, Encoding.Default)
```

<a id="sym-10624"></a>

## AppendAllLines

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 775 · method

```
AppendAllLines(FileReference location, string[] contents, Encoding encoding)
```

AST · строки 775–775

```
775 Результат выражения — File.AppendAllLines(location.FullName, contents, encoding)
```

<a id="sym-10625"></a>

## AppendAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 783 · method

```
AppendAllLinesAsync(FileReference location, string[] contents, CancellationToken cancellationToken = default)
```

AST · строки 783–783

```
783 Результат выражения — AppendAllLinesAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10626"></a>

## AppendAllLinesAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 792 · method

```
AppendAllLinesAsync(FileReference location, string[] contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 792–792

```
792 Результат выражения — File.AppendAllLinesAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10627"></a>

## AppendAllText

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 799 · method

```
AppendAllText(FileReference location, string contents)
```

AST · строки 799–799

```
799 Результат выражения — AppendAllText(location, contents, Encoding.Default)
```

<a id="sym-10628"></a>

## AppendAllText

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 807 · method

```
AppendAllText(FileReference location, string contents, Encoding encoding)
```

AST · строки 807–807

```
807 Результат выражения — File.AppendAllText(location.FullName, contents, encoding)
```

<a id="sym-10629"></a>

## AppendAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 815 · method

```
AppendAllTextAsync(FileReference location, string contents, CancellationToken cancellationToken = default)
```

AST · строки 815–815

```
815 Результат выражения — AppendAllTextAsync(location, contents, Encoding.Default, cancellationToken)
```

<a id="sym-10630"></a>

## AppendAllTextAsync

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 824 · method

```
AppendAllTextAsync(FileReference location, string contents, Encoding encoding, CancellationToken cancellationToken = default)
```

AST · строки 824–824

```
824 Результат выражения — File.AppendAllTextAsync(location.FullName, contents, encoding, cancellationToken)
```

<a id="sym-10631"></a>

## Read

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 869 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 869–873

```
871 Объявляет — string? fullName = reader.GetString();
872 Возвращает fullName is null ? null : new(fullName)
```

<a id="sym-10632"></a>

## ReadAsPropertyName

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 875 · method

```
ReadAsPropertyName(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 875–882

```
877 Если reader.TokenType != JsonTokenType.PropertyName
879   Выбрасывает исключение — throw new JsonException("FileReference keys must be represented as JSON strings");
881 Возвращает new(reader.GetString()!)
```

<a id="sym-10633"></a>

## Write

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 884 · method

```
Write(Utf8JsonWriter writer, FileReference value, JsonSerializerOptions options)
```

AST · строки 884–887

```
886 Вызывает writer.WriteStringValue(value.FullName)
```

<a id="sym-10634"></a>

## WriteAsPropertyName

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 889 · method

```
WriteAsPropertyName(Utf8JsonWriter writer, [DisallowNull] FileReference value, JsonSerializerOptions options)
```

AST · строки 889–892

```
891 Вызывает writer.WritePropertyName(value.FullName)
```

<a id="sym-10635"></a>

## Write

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 905 · method

```
Write(this BinaryWriter writer, FileReference file)
```

AST · строки 905–905

```
905 Результат выражения — writer.Write((file == null) ? String.Empty : file.FullName)
```

<a id="sym-10636"></a>

## Write

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 913 · method

```
Write(this BinaryWriter writer, FileReference file, Dictionary<FileReference, int> fileToUniqueId)
```

AST · строки 913–930

```
915 Объявляет — int uniqueId;
916 Если file == null
918   Вызывает writer.Write(-1)
920 Иначе
920   Если fileToUniqueId.TryGetValue(file, out uniqueId)
922     Вызывает writer.Write(uniqueId)
925   Иначе
926     Вызывает writer.Write(fileToUniqueId.Count)
927     Вызывает writer.Write(file)
928     Вызывает fileToUniqueId.Add(file, fileToUniqueId.Count)
```

<a id="sym-10637"></a>

## ReadFileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 937 · method

```
ReadFileReference(this BinaryReader reader)
```

AST · строки 937–937

```
937 Результат выражения — BinaryArchiveReader.NotNull(ReadFileReferenceOrNull(reader))
```

<a id="sym-10638"></a>

## ReadFileReferenceOrNull

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 944 · method

```
ReadFileReferenceOrNull(this BinaryReader reader)
```

AST · строки 944–948

```
946 Объявляет — string fullName = reader.ReadString();
947 Возвращает (fullName.Length == 0) ? null : new(fullName, FileReference.Sanitize.None)
```

<a id="sym-10639"></a>

## ReadFileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 956 · method

```
ReadFileReference(this BinaryReader reader, List<FileReference> uniqueFiles)
```

AST · строки 956–956

```
956 Результат выражения — BinaryArchiveReader.NotNull(ReadFileReferenceOrNull(reader, uniqueFiles))
```

<a id="sym-10640"></a>

## ReadFileReferenceOrNull

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 964 · method

```
ReadFileReferenceOrNull(this BinaryReader reader, List<FileReference> uniqueFiles)
```

AST · строки 964–981

```
966 Объявляет — int uniqueId = reader.ReadInt32();
967 Если uniqueId == -1
969   Возвращает null
971 Иначе
971   Если uniqueId < uniqueFiles.Count
973     Возвращает uniqueFiles[uniqueId]
976   Иначе
977     Объявляет — FileReference result = reader.ReadFileReference();
978     Вызывает uniqueFiles.Add(result)
979     Возвращает result
```

<a id="sym-10641"></a>

## WriteFileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 988 · method

```
WriteFileReference(this BinaryArchiveWriter writer, FileReference? file)
```

AST · строки 988–998

```
990 Если file == null
992   Вызывает writer.WriteString(null)
995 Иначе
996   Вызывает writer.WriteString(file.FullName)
```

<a id="sym-10642"></a>

## ReadFileReference

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 1005 · method

```
ReadFileReference(this BinaryArchiveReader reader)
```

AST · строки 1005–1005

```
1005 Результат выражения — BinaryArchiveReader.NotNull(ReadFileReferenceOrNull(reader))
```

<a id="sym-10643"></a>

## ReadFileReferenceOrNull

Source/Programs/Shared/EpicGames.Core/FileReference.cs, строка 1012 · method

```
ReadFileReferenceOrNull(this BinaryArchiveReader reader)
```

AST · строки 1012–1016

```
1014 Объявляет — string? fullName = reader.ReadString();
1015 Возвращает fullName == null ? null : new(fullName, FileReference.Sanitize.None)
```

<a id="sym-10644"></a>

## FileSet

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 31 · method

```
FileSet(string path)
```

Границы Ctags · строки 31–34

```
33 Записывает в Path значение path
```

<a id="sym-10645"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 40 · method

```
EnumerateFiles()
```

Явное объявление · строки 40–40

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-10646"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 46 · method

```
EnumerateDirectories()
```

Явное объявление · строки 46–46

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-10647"></a>

## FromFile

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 54 · method

```
FromFile(DirectoryReference directory, string file)
```

AST · строки 54–57

```
56 Возвращает FromFiles([(file, FileReference.Combine(directory, file))])
```

<a id="sym-10648"></a>

## FromFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 64 · method

```
FromFiles(IEnumerable<(string, FileReference)> files)
```

AST · строки 64–67

```
66 Возвращает new FileSetFromFiles(files)
```

<a id="sym-10649"></a>

## FromFile

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 75 · method

```
FromFile(DirectoryReference directory, FileReference file)
```

AST · строки 75–78

```
77 Возвращает FromFiles(directory, [file])
```

<a id="sym-10650"></a>

## FromFile

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 85 · method

```
FromFile(FileReference file)
```

AST · строки 85–88

```
87 Возвращает FromFiles([(file.GetFileName(), file)])
```

<a id="sym-10651"></a>

## FromFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 96 · method

```
FromFiles(DirectoryReference directory, IEnumerable<FileReference> files)
```

AST · строки 96–99

```
98 Возвращает new FileSetFromFiles(files.Select(x => (x.MakeRelativeTo(directory), x)))
```

<a id="sym-10652"></a>

## FromDirectory

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 106 · method

```
FromDirectory(DirectoryReference directory)
```

AST · строки 106–109

```
108 Возвращает new FileSetFromDirectory(new DirectoryInfo(directory.FullName))
```

<a id="sym-10653"></a>

## FromDirectory

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 116 · method

```
FromDirectory(DirectoryInfo directoryInfo)
```

AST · строки 116–119

```
118 Возвращает new FileSetFromDirectory(directoryInfo)
```

<a id="sym-10654"></a>

## Filter

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 126 · method

```
Filter(string rules)
```

AST · строки 126–129

```
128 Возвращает Filter(rules.Split(';'))
```

<a id="sym-10655"></a>

## Filter

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 136 · method

```
Filter(params string[] rules)
```

AST · строки 136–139

```
138 Возвращает new FileSetFromFilter(this, new FileFilter(rules))
```

<a id="sym-10656"></a>

## Filter

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 146 · method

```
Filter(params FileFilter[] filters)
```

AST · строки 146–149

```
148 Возвращает new FileSetFromFilter(this, filters)
```

<a id="sym-10657"></a>

## Except

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 156 · method

```
Except(string filter)
```

AST · строки 156–159

```
158 Возвращает Except(filter.Split(';'))
```

<a id="sym-10658"></a>

## Except

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 166 · method

```
Except(params string[] rules)
```

AST · строки 166–169

```
168 Возвращает new FileSetFromFilter(this, new FileFilter(rules.Select(x => $"-{x}"), FileFilterType.Include))
```

<a id="sym-10659"></a>

## Union

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 177 · method

```
Union(FileSet lhs, FileSet rhs)
```

AST · строки 177–180

```
179 Возвращает new FileSetFromUnion(lhs, rhs)
```

<a id="sym-10660"></a>

## Except

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 188 · method

```
Except(FileSet lhs, FileSet rhs)
```

AST · строки 188–191

```
190 Возвращает new FileSetFromExcept(lhs, rhs)
```

<a id="sym-10661"></a>

## operator +

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 194 · method

```
operator +(FileSet lhs, FileSet rhs)
```

Границы Ctags · строки 194–197

```
196 Возвращает Union(lhs, rhs)
```

<a id="sym-10662"></a>

## operator -

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 200 · method

```
operator -(FileSet lhs, FileSet rhs)
```

Границы Ctags · строки 200–203

```
202 Возвращает Except(lhs, rhs)
```

<a id="sym-10663"></a>

## Flatten

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 209 · method

```
Flatten()
```

AST · строки 209–214

```
211 Объявляет — Dictionary<string, FileReference> pathToSourceFile = new(StringComparer.OrdinalIgnoreCase);
212 Вызывает FlattenInternal(String.Empty, pathToSourceFile)
213 Возвращает pathToSourceFile
```

<a id="sym-10664"></a>

## FlattenInternal

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 216 · method

```
FlattenInternal(string pathPrefix, Dictionary<string, FileReference> pathToSourceFile)
```

AST · строки 216–226

```
218 Перебор — foreach ((string path, FileReference file) in EnumerateFiles())
220   Записывает в pathToSourceFile[pathPrefix + path] значение file
222 Перебор — foreach ((string path, FileSet fileSet) in EnumerateDirectories())
224   Вызывает fileSet.FlattenInternal(pathPrefix + path + "/", pathToSourceFile)
```

<a id="sym-10665"></a>

## Flatten

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 232 · method

```
Flatten(DirectoryReference outputDir)
```

AST · строки 232–241

```
234 Объявляет — Dictionary<FileReference, FileReference> targetToSourceFile = [];
235 Перебор — foreach ((string path, FileReference sourceFile) in Flatten())
237   Объявляет — FileReference targetFile = FileReference.Combine(outputDir, path);
238   Записывает в targetToSourceFile[targetFile] значение sourceFile
240 Возвращает targetToSourceFile
```

<a id="sym-10666"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 244 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-10667"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 247 · method

```
GetEnumerator()
```

AST · строки 247–247

```
247 Результат выражения — Flatten().Values.GetEnumerator()
```

<a id="sym-10668"></a>

## FileSetFromFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 263 · method

```
FileSetFromFiles(string path)
```

Границы Ctags · строки 263–266

```
265 Пустое тело функции.
```

<a id="sym-10669"></a>

## FileSetFromFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 272 · method

```
FileSetFromFiles(IEnumerable<(string, FileReference)> inputFiles)
```

Границы Ctags · строки 272–293

```
275 Перебор — foreach ((string path, FileReference file) in inputFiles)
277   Объявляет — string[] fragments = path.Split(Separator, StringSplitOptions.RemoveEmptyEntries);
279   Объявляет — FileSetFromFiles current = this;
280   Цикл — for (int idx = 0; idx < fragments.Length - 1; idx++)
282     Объявляет — FileSetFromFiles? next;
283     Если !current._subTrees.TryGetValue(fragments[idx], out next)
285       Записывает в next значение new FileSetFromFiles(current.Path + fragments[idx] + "/")
286       Вызывает current._subTrees.Add(fragments[idx], next)
288     Записывает в current значение next
291   Вызывает current._files.Add(fragments[^1], file)
```

<a id="sym-10670"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 296 · method

```
EnumerateFiles()
```

AST · строки 296–296

```
296 Результат выражения — _files
```

<a id="sym-10671"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 299 · method

```
EnumerateDirectories()
```

AST · строки 299–299

```
299 Результат выражения — _subTrees.Select(x => new KeyValuePair<string, FileSet>(x.Key, x.Value))
```

<a id="sym-10672"></a>

## FileSetFromDirectory

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 312 · method

```
FileSetFromDirectory(DirectoryInfo directoryInfo)
```

Границы Ctags · строки 312–315

```
314 Пустое тело функции.
```

<a id="sym-10673"></a>

## FileSetFromDirectory

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 320 · method

```
FileSetFromDirectory(DirectoryInfo directoryInfo, string path)
```

Границы Ctags · строки 320–324

```
323 Записывает в _directoryInfo значение directoryInfo
```

<a id="sym-10674"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 327 · method

```
EnumerateFiles()
```

AST · строки 327–327

```
327 Результат выражения — _directoryInfo.EnumerateFiles().Select(x => new KeyValuePair<string, FileReference>(x.Name, new FileReference(x)))
```

<a id="sym-10675"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 330 · method

```
EnumerateDirectories()
```

AST · строки 330–330

```
330 Результат выражения — _directoryInfo.EnumerateDirectories().Select(x => KeyValuePair.Create<string, FileSet>(x.Name, new FileSetFromDirectory(x, $"{Path}{x.Name}/")))
```

<a id="sym-10676"></a>

## FileSetFromUnion

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 346 · method

```
FileSetFromUnion(FileSet lhs, FileSet rhs)
```

Границы Ctags · строки 346–351

```
349 Записывает в _lhs значение lhs
350 Записывает в _rhs значение rhs
```

<a id="sym-10677"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 354 · method

```
EnumerateFiles()
```

AST · строки 354–370

```
356 Объявляет — Dictionary<string, FileReference> files = new(_lhs.EnumerateFiles(), StringComparer.OrdinalIgnoreCase);
357 Перебор — foreach ((string name, FileReference file) in _rhs.EnumerateFiles())
359   Объявляет — FileReference? existingFile;
360   Если !files.TryGetValue(name, out existingFile)
362     Вызывает files.Add(name, file)
364   Иначе
364     Если existingFile == null || !existingFile.Equals(file)
366       Выбрасывает исключение — throw new InvalidOperationException($"Conflict for contents of {Path}{name} - could be {existingFile} or {file}");
369 Возвращает files
```

<a id="sym-10678"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 373 · method

```
EnumerateDirectories()
```

AST · строки 373–389

```
375 Объявляет — Dictionary<string, FileSet> nameToSubTree = new(_lhs.EnumerateDirectories(), StringComparer.OrdinalIgnoreCase);
376 Перебор — foreach ((string name, FileSet subTree) in _rhs.EnumerateDirectories())
378   Объявляет — FileSet? existingSubTree;
379   Если nameToSubTree.TryGetValue(name, out existingSubTree)
381     Записывает в nameToSubTree[name] значение new FileSetFromUnion(existingSubTree, subTree)
384   Иначе
385     Записывает в nameToSubTree[name] значение subTree
388 Возвращает nameToSubTree
```

<a id="sym-10679"></a>

## FileSetFromExcept

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 405 · method

```
FileSetFromExcept(FileSet lhs, FileSet rhs)
```

Границы Ctags · строки 405–410

```
408 Записывает в _lhs значение lhs
409 Записывает в _rhs значение rhs
```

<a id="sym-10680"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 413 · method

```
EnumerateFiles()
```

AST · строки 413–417

```
415 Объявляет — HashSet<string> rhsFiles = new(_rhs.EnumerateFiles().Select(x => x.Key), StringComparer.OrdinalIgnoreCase);
416 Возвращает _lhs.EnumerateFiles().Where(x => !rhsFiles.Contains(x.Key))
```

<a id="sym-10681"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 420 · method

```
EnumerateDirectories()
```

AST · строки 420–435

```
422 Объявляет — Dictionary<string, FileSet> rhsDirs = new(_rhs.EnumerateDirectories(), StringComparer.OrdinalIgnoreCase);
423 Перебор — foreach ((string name, FileSet lhsSet) in _lhs.EnumerateDirectories())
425   Объявляет — FileSet? rhsSet;
426   Если rhsDirs.TryGetValue(name, out rhsSet)
428     Передаёт управление итератору — yield return KeyValuePair.Create<string, FileSet>(name, new FileSetFromExcept(lhsSet, rhsSet));
431   Иначе
432     Передаёт управление итератору — yield return KeyValuePair.Create(name, lhsSet);
```

<a id="sym-10682"></a>

## FileSetFromFilter

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 451 · method

```
FileSetFromFilter(FileSet inner, params FileFilter[] filters)
```

Границы Ctags · строки 451–456

```
454 Записывает в _inner значение inner
455 Записывает в _filters значение filters
```

<a id="sym-10683"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 459 · method

```
EnumerateFiles()
```

AST · строки 459–469

```
461 Перебор — foreach (KeyValuePair<string, FileReference> item in _inner.EnumerateFiles())
463   Объявляет — string filterName = _inner.Path + item.Key;
464   Если _filters.Any(x => x.Matches(filterName))
466     Передаёт управление итератору — yield return item;
```

<a id="sym-10684"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Core/FileSet.cs, строка 472 · method

```
EnumerateDirectories()
```

AST · строки 472–485

```
474 Перебор — foreach (KeyValuePair<string, FileSet> item in _inner.EnumerateDirectories())
476   Объявляет — string filterName = _inner.Path + item.Key;
478   Объявляет — FileFilter[] possibleFilters = [.. _filters.Where(x => x.PossiblyMatches(filterName))];
479   Если possibleFilters.Length > 0
481     Объявляет — FileSetFromFilter subTreeFilter = new(item.Value, possibleFilters);
482     Передаёт управление итератору — yield return new KeyValuePair<string, FileSet>(item.Key, subTreeFilter);
```

<a id="sym-10685"></a>

## FileSystemReference

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 36 · method

```
FileSystemReference(string fullName)
```

Границы Ctags · строки 36–39

```
38 Записывает в FullName значение fullName
```

<a id="sym-10686"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 42 · method

```
GetHashCode()
```

AST · строки 42–59

```
44 Объявляет — int h = _hashCode;
45 Если h != 0
47   Возвращает h
50 Записывает в h значение Comparer.GetHashCode(FullName)
52 Если h != 0
54   Вызывает Interlocked.CompareExchange(ref _hashCode, h, 0)
55   Возвращает _hashCode
58 Возвращает 0
```

<a id="sym-10687"></a>

## CombineStrings

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 76 · method

```
CombineStrings(DirectoryReference baseDirectory, params string[] fragments)
```

AST · строки 76–170

```
78 Объявляет — char sep = Path.DirectorySeparatorChar;
79 Объявляет — char alt = Path.AltDirectorySeparatorChar;
81 Объявляет — Span<char> initial = stackalloc char[512];
82 Объявляет — using StackStringBuilder sb = new(initial);
84 Перебор — foreach (string? fragment in fragments)
87   Если (fragment.Length >= 2 && fragment[1] == ':') || (fragment.Length >= 1 && (fragment[0] == '\\' || fragment[0] == '/'))
90     Вызывает sb.Resize(0)
91     Объявляет — ReadOnlySpan<char> abs = Path.GetFullPath(fragment).AsSpan();
92     Если abs.Length == 3 && abs[2] == ':'
94       Вызывает sb.Append(abs.Slice(0, 2))
97     Иначе
98       Вызывает sb.Append(abs)
100     Переходит к следующей итерации — continue;
102   Иначе
102     Если sb.Length == 0
104       Объявляет — ReadOnlySpan<char> baseSpan = baseDirectory.FullName.AsSpan();
107       Если baseSpan.Length == 3 && baseSpan[2] == ':'
109         Вызывает sb.Append(baseSpan.Slice(0, 2))
112       Иначе
113         Вызывает sb.Append(baseSpan)
118   Объявляет — ReadOnlySpan<char> span = fragment.AsSpan();
119   Объявляет — int idx = 0;
121   Цикл с условием — while (idx <= span.Length)
123     Объявляет — int rel = (idx < span.Length) ? span.Slice(idx).IndexOfAny(sep, alt) : -1;
124     Объявляет — int segLen = (rel < 0) ? (span.Length - idx) : rel;
126     Если segLen == 0
130     Иначе
130       Если segLen == 1 && span[idx] == '.'
134       Иначе
134         Если segLen == 2 && span[idx] == '.' && span[idx + 1] == '.'
137           Цикл — for (int i = sb.Length - 1; i >= 0; i--)
139             Если sb[i] == sep
141               Вызывает sb.Resize(i)
142               Выходит из ближайшего цикла или switch — break;
147         Иначе
149           Если sb.Length > 0
151             Если sb[sb.Length - 1] != sep
153               Вызывает sb.Append(sep)
158           Вызывает sb.Append(span.Slice(idx, segLen))
161     Если rel < 0
163       Выходит из ближайшего цикла или switch — break;
166     Обновляет idx операцией += с rel + 1
169 Возвращает sb.ToString()
```

<a id="sym-10688"></a>

## HasExtension

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 177 · method

```
HasExtension(string extension)
```

AST · строки 177–179

```
177 Результат выражения — extension.Length > 0 && extension[0] != '.' ? FullName.Length >= extension.Length + 1 && FullName[FullName.Length - extension.Length - 1] == '.' && FullName.EndsWith(extension, Comparison) : FullName.EndsWith(extension, Comparison)
```

<a id="sym-10689"></a>

## ContainsName

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 202 · method

```
ContainsName(string name, int offset)
```

AST · строки 202–202

```
202 Результат выражения — ContainsName(name, offset, FullName.Length - offset)
```

<a id="sym-10690"></a>

## ContainsName

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 211 · method

```
ContainsName(string name, int offset, int length)
```

AST · строки 211–249

```
214 Если length < name.Length
216   Возвращает false
224 Объявляет — int originalOffset = offset;
225 Записывает в offset значение Math.Max(offset, 1)
226 Обновляет length операцией -= с offset - originalOffset
229 Объявляет — int matchIdx = offset;
230 Цикл — for (; ; )
233   Записывает в matchIdx значение FullName.IndexOf(name, matchIdx, offset + length - matchIdx, Comparison)
234   Если matchIdx == -1
236     Возвращает false
240   Объявляет — int matchEndIdx = matchIdx + name.Length;
241   Если FullName[matchIdx - 1] == Path.DirectorySeparatorChar && (matchEndIdx == FullName.Length || FullName[matchEndIdx] == Path.DirectorySeparatorChar)
243     Возвращает true
247   Обновляет matchIdx операцией += с name.Length
```

<a id="sym-10691"></a>

## ContainsName

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 257 · method

```
ContainsName(string name, DirectoryReference baseDir)
```

AST · строки 257–257

```
257 Результат выражения — IsUnderDirectory(baseDir) && ContainsName(name, baseDir.FullName.Length)
```

<a id="sym-10692"></a>

## ContainsAnyNames

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 265 · method

```
ContainsAnyNames(IEnumerable<string> names, DirectoryReference baseDir)
```

AST · строки 265–265

```
265 Результат выражения — IsUnderDirectory(baseDir) && names.Any(x => ContainsName(x, baseDir.FullName.Length))
```

<a id="sym-10693"></a>

## MakeRelativeTo

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 273 · method

```
MakeRelativeTo(DirectoryReference directory)
```

AST · строки 273–285

```
275 Если String.Equals(FullName, directory.FullName, Comparison)
277   Возвращает "."
279 Объявляет — Span<char> initial = stackalloc char[512];
280 Объявляет — StackStringBuilder sb = new(initial);
281 Вызывает MakeRelativeTo(ref sb, directory)
282 Объявляет — string result = sb.ToString();
283 Вызывает sb.Dispose()
284 Возвращает result
```

<a id="sym-10694"></a>

## MakeRelativeTo

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 294 · method

```
MakeRelativeTo(ref StackStringBuilder outBuilder, DirectoryReference directory)
```

AST · строки 294–388

```
296 Объявляет — string targetDir = FullName;
297 Объявляет — int targetLength = targetDir.Length;
298 Объявляет — string baseDir = directory.FullName;
299 Объявляет — int baseLength = baseDir.Length;
300 Объявляет — char sep = Path.DirectorySeparatorChar;
303 Объявляет — int ti = 0;
304 Объявляет — int bi = 0;
305 Объявляет — int common = -1;
307 Цикл с условием — while (true)
310   Объявляет — int tn = ti;
311   Цикл с условием — while (tn < targetLength && targetDir[tn] != sep)
313     Операция — tn++
316   Объявляет — int bn = bi;
317   Цикл с условием — while (bn < baseLength && baseDir[bn] != sep)
319     Операция — bn++
322   Объявляет — int tlen = tn - ti;
323   Объявляет — int blen = bn - bi;
325   Если tlen != blen || String.Compare(targetDir, ti, baseDir, bi, tlen, Comparison) != 0
327     Выходит из ближайшего цикла или switch — break;
330   Записывает в common значение tn
332   Если tn == targetLength || bn == baseLength
334     Выходит из ближайшего цикла или switch — break;
337   Записывает в ti значение tn + 1
338   Записывает в bi значение bn + 1
341 Если common == -1
343   Вызывает outBuilder.Append(targetDir)
344   Завершает вызов без значения
348 Объявляет — int ups = 0;
349 Объявляет — int scan = (common < baseLength && baseDir[common] == sep) ? common + 1 : common;
350 Цикл с условием — while (scan < baseLength)
352   Операция — ups++
353   Объявляет — int next = baseDir.IndexOf(sep, scan);
354   Если next < 0
356     Выходит из ближайшего цикла или switch — break;
358   Записывает в scan значение next + 1
362 Объявляет — int tailStart = (common < targetLength && targetDir[common] == sep) ? common + 1 : common;
363 Объявляет — int tailLen = targetLength - tailStart;
365 Объявляет — bool needSep = false;
366 Цикл — for (int i = 0; i < ups; i++)
368   Если needSep
370     Вызывает outBuilder.Append(sep)
372   Вызывает outBuilder.Append("..")
373   Записывает в needSep значение true
376 Если tailLen > 0
378   Если needSep
380     Вызывает outBuilder.Append(sep)
382   Вызывает outBuilder.Append(targetDir.AsSpan(tailStart, tailLen))
384 Иначе
384   Если targetLength == baseLength
386     Вызывает outBuilder.Append('.')
```

<a id="sym-10695"></a>

## ToNormalizedPath

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 395 · method

```
ToNormalizedPath()
```

AST · строки 395–395

```
395 Результат выражения — FullName.Replace("\\", "/", StringComparison.Ordinal)
```

<a id="sym-10696"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/FileSystemReference.cs, строка 401 · method

```
ToString()
```

AST · строки 401–401

```
401 Результат выражения — FullName
```

<a id="sym-10697"></a>

## OpenRead

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 21 · method

```
OpenRead(FileReference file)
```

AST · строки 21–52

```
23 Если !FileReference.Exists(file)
25   Объявляет — FileReference incomingFile = GetIncomingFile(file);
26   Если !FileReference.Exists(incomingFile)
28     Возвращает null
31   Защищённый блок — try
33     Вызывает FileReference.Move(incomingFile, file, false)
35     Обработчик исключения — catch (IOException) when (FileReference.Exists(file))
38     Обработчик исключения — catch
40       Возвращает null
44 Защищённый блок — try
46   Возвращает FileReference.Open(file, FileMode.Open, FileAccess.Read, FileShare.Read | FileShare.Delete)
48   Обработчик исключения — catch (FileNotFoundException)
50     Возвращает null
```

<a id="sym-10698"></a>

## ReadAllBytes

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 59 · method

```
ReadAllBytes(FileReference file)
```

AST · строки 59–71

```
61 Область использования — using (Stream? stream = OpenRead(file))
63   Если stream != null
65     Объявляет — byte[] data = new byte[stream.Length];
66     Вызывает stream.ReadFixedLengthBytes(data)
67     Возвращает data
70 Возвращает null
```

<a id="sym-10699"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 78 · method

```
ReadAllBytesAsync(FileReference file)
```

AST · строки 78–90

```
80 Область использования — using (Stream? stream = OpenRead(file))
82   Если stream != null
84     Объявляет — byte[] data = new byte[stream.Length];
85     Операция — await stream.ReadExactlyAsync(data)
86     Возвращает data
89 Возвращает null
```

<a id="sym-10700"></a>

## OpenWrite

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 97 · method

```
OpenWrite(FileReference file)
```

AST · строки 97–102

```
99 Объявляет — FileReference incomingFile = GetIncomingFile(file);
100 Объявляет — Stream stream = FileReference.Open(incomingFile, FileMode.Create, FileAccess.ReadWrite, FileShare.Read);
101 Возвращает new FileTransactionStream(stream, incomingFile, file)
```

<a id="sym-10701"></a>

## WriteAllBytesAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 110 · method

```
WriteAllBytesAsync(FileReference file, ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 110–110

```
110 Результат выражения — WriteAllBytesAsync(file, new ReadOnlySequence<byte>(data), cancellationToken)
```

<a id="sym-10702"></a>

## WriteAllBytesAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 118 · method

```
WriteAllBytesAsync(FileReference file, ReadOnlySequence<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 118–128

```
120 Область использования — using (FileTransactionStream stream = OpenWrite(file))
122   Перебор — foreach (ReadOnlyMemory<byte> memory in data)
124     Операция — await stream.WriteAsync(memory, cancellationToken)
126   Вызывает stream.CompleteTransaction()
```

<a id="sym-10703"></a>

## GetIncomingFile

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 135 · method

```
GetIncomingFile(FileReference file)
```

AST · строки 135–138

```
137 Возвращает FileReference.Combine(file.Directory, file.GetFileName() + ".incoming")
```

<a id="sym-10704"></a>

## FileTransactionStream

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 150 · method

```
FileTransactionStream(Stream inner, FileReference outputFile, FileReference finalFile)
```

Границы Ctags · строки 150–155

```
152 Записывает в _inner значение inner
153 Записывает в _file значение outputFile
154 Записывает в _finalFile значение finalFile
```

<a id="sym-10705"></a>

## CompleteTransaction

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 160 · method

```
CompleteTransaction()
```

AST · строки 160–174

```
162 Если _finalFile == null
164   Выбрасывает исключение — throw new InvalidOperationException("Stream cannot be written to");
167 Объявляет — FileReference finalFile = _finalFile;
168 Вызывает Close()
170 Вызывает FileReference.Delete(finalFile)
171 Вызывает FileReference.Move(_file, finalFile)
173 Записывает в _finalFile значение null
```

<a id="sym-10706"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 177 · method

```
Dispose(bool disposing)
```

AST · строки 177–185

```
179 Вызывает base.Dispose(disposing)
181 Если disposing
183   Вызывает _inner.Dispose()
```

<a id="sym-10707"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 188 · method

```
DisposeAsync()
```

AST · строки 188–193

```
190 Вызывает GC.SuppressFinalize(this)
191 Операция — await base.DisposeAsync()
192 Операция — await _inner.DisposeAsync()
```

<a id="sym-10708"></a>

## Close

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 220 · method

```
Close()
```

AST · строки 220–224

```
222 Вызывает _inner.Close()
223 Записывает в _finalFile значение null
```

<a id="sym-10709"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 227 · method

```
CopyTo(Stream destination, int bufferSize)
```

AST · строки 227–227

```
227 Результат выражения — _inner.CopyTo(destination, bufferSize)
```

<a id="sym-10710"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 230 · method

```
CopyToAsync(Stream destination, int bufferSize, CancellationToken cancellationToken)
```

AST · строки 230–230

```
230 Результат выражения — _inner.CopyToAsync(destination, bufferSize, cancellationToken)
```

<a id="sym-10711"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 233 · method

```
Flush()
```

AST · строки 233–233

```
233 Результат выражения — _inner.Flush()
```

<a id="sym-10712"></a>

## Read

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 236 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 236–236

```
236 Результат выражения — _inner.Read(buffer, offset, count)
```

<a id="sym-10713"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 239 · method

```
ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
```

AST · строки 239–239

```
239 Результат выражения — _inner.ReadAsync(buffer, offset, count, cancellationToken)
```

<a id="sym-10714"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 242 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 242–242

```
242 Результат выражения — _inner.ReadAsync(buffer, cancellationToken)
```

<a id="sym-10715"></a>

## ReadByte

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 245 · method

```
ReadByte()
```

AST · строки 245–245

```
245 Результат выражения — _inner.ReadByte()
```

<a id="sym-10716"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 248 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 248–248

```
248 Результат выражения — _inner.Seek(offset, origin)
```

<a id="sym-10717"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 251 · method

```
SetLength(long value)
```

AST · строки 251–251

```
251 Результат выражения — _inner.SetLength(value)
```

<a id="sym-10718"></a>

## Write

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 254 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 254–254

```
254 Результат выражения — _inner.Write(buffer, offset, count)
```

<a id="sym-10719"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 260 · method

```
WriteAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
```

AST · строки 260–260

```
260 Результат выражения — _inner.WriteAsync(buffer, offset, count, cancellationToken)
```

<a id="sym-10720"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Core/FileTransaction.cs, строка 263 · method

```
WriteAsync(ReadOnlyMemory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 263–263

```
263 Результат выражения — _inner.WriteAsync(buffer, cancellationToken)
```

<a id="sym-10721"></a>

## WrappedFileOrDirectoryException

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 23 · method

```
WrappedFileOrDirectoryException(Exception inner, string message)
```

Границы Ctags · строки 23–27

```
26 Вложенное определение — public override string ToString() => Message;
```

<a id="sym-10722"></a>

## FileLockInfoWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 40 · method

```
FileLockInfoWin32( int processId, string? fileName, string appName, DateTime startTime, string? commandLine, int parentProcessId, string? parentFileName, string? parentCommandLine)
```

Границы Ctags с фрагментами · строки 40–122

```
53 Объявляет — public int ProcessId => processId;
58 Объявляет — public string? FileName => fileName;
63 Объявляет — public string AppName => appName;
68 Объявляет — public DateTime StartTime => startTime;
73 Объявляет — public string? CommandLine => commandLine;
78 Объявляет — public int ParentProcessId => parentProcessId;
83 Объявляет — public string? ParentFileName => parentFileName;
88 Объявляет — public string? ParentCommandLine => parentCommandLine;
91 Вложенное определение — public override string ToString()
```

<a id="sym-10723"></a>

## ReadAllText

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 144 · method

```
ReadAllText(FileReference file)
```

AST · строки 144–162

```
146 Защищённый блок — try
148   Возвращает FileReference.ReadAllText(file)
150   Обработчик исключения — catch (DirectoryNotFoundException ex)
152     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, $"Unable to read file '{file}'. The directory does not exist.");
154   Обработчик исключения — catch (FileNotFoundException ex)
156     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, $"Unable to read file '{file}'. The file does not exist.");
158   Обработчик исключения — catch (Exception ex)
160     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, $"Unable to read file '{file}'");
```

<a id="sym-10724"></a>

## FindCorrectCase

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 169 · method

```
FindCorrectCase(FileInfo info)
```

AST · строки 169–183

```
171 Объявляет — DirectoryInfo parentInfo = DirectoryUtils.FindCorrectCase(info.Directory!);
172 Если info.Exists
174   Перебор — foreach (FileInfo childInfo in parentInfo.EnumerateFiles())
176     Если String.Equals(childInfo.Name, info.Name, FileSystemReference.Comparison)
178       Возвращает childInfo
182 Возвращает new FileInfo(Path.Combine(parentInfo.FullName, info.Name))
```

<a id="sym-10725"></a>

## CreateDirectoryTree

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 189 · method

```
CreateDirectoryTree(DirectoryReference directory)
```

AST · строки 189–200

```
191 Если !DirectoryReference.Exists(directory)
193   Объявляет — DirectoryReference? parentDirectory = directory.ParentDirectory;
194   Если parentDirectory != null
196     Вызывает CreateDirectoryTree(parentDirectory)
198   Вызывает DirectoryReference.CreateDirectory(directory)
```

<a id="sym-10726"></a>

## GetFileLockInfo

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 207 · method

```
GetFileLockInfo(string fileName)
```

AST · строки 207–232

```
209 Если OperatingSystem.IsWindows()
211   Объявляет — List<FileLockInfoWin32>? lockInfoList;
212   Защищённый блок — try
214     Записывает в lockInfoList значение GetFileLockInfoWin32(fileName)
216     Обработчик исключения — catch (Exception ex)
218       Возвращает $"Failed to query file lock info: {ex.Message}"
221   Если lockInfoList != null && lockInfoList.Count > 0
223     Объявляет — StringBuilder message = new("Processes with open handles to file:");
224     Перебор — foreach (FileLockInfoWin32 lockInfo in lockInfoList)
226       Вызывает message.Append($"\n  {lockInfo}")
228     Возвращает message.ToString()
231 Возвращает null
```

<a id="sym-10727"></a>

## ForceDeleteFile

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 238 · method

```
ForceDeleteFile(string fileName)
```

AST · строки 238–248

```
240 Если OperatingSystem.IsWindows()
242   Вызывает ForceDeleteFileWin32(fileName)
245 Иначе
246   Вызывает ForceDeleteFile(new FileInfo(fileName))
```

<a id="sym-10728"></a>

## ForceDeleteFile

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 254 · method

```
ForceDeleteFile(FileInfo file)
```

AST · строки 254–276

```
256 Если OperatingSystem.IsWindows()
258   Вызывает ForceDeleteFileWin32(file.FullName)
259   Вызывает file.Refresh()
262 Иначе
263   Защищённый блок — try
265     Если file.Exists
267       Записывает в file.Attributes значение FileAttributes.Normal
268       Вызывает file.Delete()
271     Обработчик исключения — catch (Exception ex)
273       Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, String.Format("Unable to delete '{0}': {1}", file.FullName, ex.Message.TrimEnd()));
```

<a id="sym-10729"></a>

## ForceDeleteFile

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 282 · method

```
ForceDeleteFile(FileReference location)
```

AST · строки 282–292

```
284 Если OperatingSystem.IsWindows()
286   Вызывает ForceDeleteFileWin32(location.FullName)
289 Иначе
290   Вызывает ForceDeleteFile(new FileInfo(location.FullName))
```

<a id="sym-10730"></a>

## ForceDeleteDirectory

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 298 · method

```
ForceDeleteDirectory(string directoryName)
```

AST · строки 298–308

```
300 Если OperatingSystem.IsWindows()
302   Вызывает ForceDeleteLongDirectoryWin32("\\\\?\\" + directoryName)
305 Иначе
306   Вызывает ForceDeleteDirectory(new DirectoryInfo(directoryName))
```

<a id="sym-10731"></a>

## ForceDeleteDirectory

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 314 · method

```
ForceDeleteDirectory(DirectoryInfo directory)
```

AST · строки 314–328

```
316 Если directory.Exists
318   Если OperatingSystem.IsWindows()
320     Вызывает ForceDeleteLongDirectoryWin32("\\\\?\\" + directory.FullName)
323   Иначе
324     Вызывает ForceDeleteDirectoryContents(directory)
325     Вызывает ForceDeleteDirectoryInternal(directory)
```

<a id="sym-10732"></a>

## ForceDeleteDirectory

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 334 · method

```
ForceDeleteDirectory(DirectoryReference location)
```

AST · строки 334–337

```
336 Вызывает ForceDeleteDirectory(location.FullName)
```

<a id="sym-10733"></a>

## ForceDeleteDirectoryInternal

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 343 · method

```
ForceDeleteDirectoryInternal(DirectoryInfo directory)
```

AST · строки 343–357

```
345 Защищённый блок — try
347   Вызывает directory.Delete(true)
349   Обработчик исключения — catch (DirectoryNotFoundException)
353   Обработчик исключения — catch (Exception ex)
355     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, String.Format("Unable to delete '{0}': {1}", directory.FullName, ex.Message.TrimEnd()));
```

<a id="sym-10734"></a>

## ForceDeleteDirectoryContents

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 363 · method

```
ForceDeleteDirectoryContents(string directory)
```

AST · строки 363–366

```
365 Вызывает ForceDeleteDirectoryContents(new DirectoryInfo(directory))
```

<a id="sym-10735"></a>

## ForceDeleteDirectoryContents

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 372 · method

```
ForceDeleteDirectoryContents(DirectoryInfo directory)
```

AST · строки 372–406

```
374 Если OperatingSystem.IsWindows()
376   Вызывает ForceDeleteLongDirectoryContentsWin32(directory.FullName)
379 Иначе
380   Если directory.Exists
382     Защищённый блок — try
384       Перебор — foreach (FileInfo file in directory.EnumerateFiles())
386         Вызывает ForceDeleteFile(file)
388       Перебор — foreach (DirectoryInfo subDirectory in directory.EnumerateDirectories())
390         Если subDirectory.Attributes.HasFlag(FileAttributes.ReparsePoint)
392           Вызывает ForceDeleteDirectoryInternal(subDirectory)
395         Иначе
396           Вызывает ForceDeleteDirectory(subDirectory)
400       Обработчик исключения — catch (DirectoryNotFoundException)
```

<a id="sym-10736"></a>

## ForceDeleteDirectoryContents

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 412 · method

```
ForceDeleteDirectoryContents(DirectoryReference directory)
```

AST · строки 412–415

```
414 Вызывает ForceDeleteDirectoryContents(new DirectoryInfo(directory.FullName))
```

<a id="sym-10737"></a>

## ForceMoveFile

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 422 · method

```
ForceMoveFile(string sourceFileName, string targetFileName)
```

AST · строки 422–425

```
424 Вызывает ForceMoveFile(new FileReference(sourceFileName), new FileReference(targetFileName))
```

<a id="sym-10738"></a>

## ForceMoveFile

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 432 · method

```
ForceMoveFile(FileReference sourceLocation, FileReference targetLocation)
```

AST · строки 432–473

```
435 Защищённый блок — try
437   Вызывает FileReference.Move(sourceLocation, targetLocation)
438   Завершает вызов без значения
440   Обработчик исключения — catch (Exception ex)
443     Защищённый блок — try
445       Если !DirectoryReference.Exists(targetLocation.Directory)
447         Вызывает CreateDirectoryTree(targetLocation.Directory)
450       Обработчик исключения — catch
455     Защищённый блок — try
457       Если FileReference.Exists(targetLocation)
459         Вызывает FileReference.SetAttributes(targetLocation, FileAttributes.Normal)
460         Вызывает FileReference.Delete(targetLocation)
461         Вызывает FileReference.Move(sourceLocation, targetLocation)
462         Завершает вызов без значения
465       Обработчик исключения — catch (Exception deleteEx)
467         Выбрасывает исключение — throw new WrappedFileOrDirectoryException(new AggregateException(ex, deleteEx), $"Unable to move {sourceLocation} to {targetLocation} (also tried delete/move): {ex.Message}");
471     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, $"Unable to move {sourceLocation} to {targetLocation}: {ex.Message}");
```

<a id="sym-10739"></a>

## GetEncoding

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 481 · method

```
GetEncoding(ReadOnlySpan<byte> bytes, out int skipBytes)
```

AST · строки 481–512

```
484 Выбор ветви — switch (bytes.Length)
485   Операция — { // UTF-32, little-endian case >= 4 when bytes[0] == 0xff && bytes[1] == 0xfe && bytes[2] == 0x00 && bytes[3] == 0x00: skipBytes = 4; return Encoding.UTF32; // UTF-32, big-endian case >= 4 when bytes[0] == 0x00 && bytes[1] == 0x00 && bytes[2] == 0xfe && bytes[3] == 0xff: skipBytes = 4; // Encoding.BigEndianUTF32 is private, use GetEncoding() to return the static Encoding to prevent additional allocation return Encoding.GetEncoding(12001); // UTF-8 with BOM case >= 3 when bytes[0] == 0xef && bytes[1] == 0xbb && bytes[2] == 0xbf: skipBytes = 3; return Encoding.UTF8; // UTF-16, little-endian case >= 2 when bytes[0] == 0xff && bytes[1] == 0xfe: skipBytes = 2; return Encoding.Unicode; // UTF-16, big-endian case >= 2 when bytes[0] == 0xfe && bytes[1] == 0xff: skipBytes = 2; return Encoding.BigEndianUnicode; // Default to UTF-8 default: skipBytes = 0; return Encoding.UTF8; }
```

<a id="sym-10740"></a>

## GetEncoding

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 527 · method

```
GetEncoding(string filePath, out int skipBytes)
```

AST · строки 527–543

```
529 Защищённый блок — try
531   Объявляет — byte[] bytes = new byte[4];
532   Область использования — using (FileStream stream = File.Open(filePath, FileMode.Open, FileAccess.Read, FileShare.Read))
534     Вызывает stream.ReadExactly(bytes, 0, 4)
536   Возвращает GetEncoding(bytes, out skipBytes)
538   Обработчик исключения — catch (IOException)
541 Записывает в skipBytes значение 0
542 Возвращает Encoding.UTF8
```

<a id="sym-10741"></a>

## GetEncoding

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 550 · method

```
GetEncoding(string filePath)
```

AST · строки 550–550

```
550 Результат выражения — GetEncoding(filePath, out int _)
```

<a id="sym-10742"></a>

## GetFileMode_Mac

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 557 · method

```
GetFileMode_Mac(string fileName)
```

AST · строки 557–562

```
559 Объявляет — stat64_t stat = new();
560 Объявляет — int result = stat64(fileName, stat);
561 Возвращает (result >= 0) ? stat.st_mode : -1
```

<a id="sym-10743"></a>

## SetFileMode_Mac

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 569 · method

```
SetFileMode_Mac(string fileName, ushort mode)
```

AST · строки 569–572

```
571 Вызывает chmod(fileName, mode)
```

<a id="sym-10744"></a>

## GetFileMode_Linux

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 579 · method

```
GetFileMode_Linux(string fileName)
```

AST · строки 579–584

```
581 Объявляет — stat64_linux_t stat = new();
582 Объявляет — int result = stat64_linux(1, fileName, stat);
583 Возвращает (result >= 0) ? (int)stat.st_mode : -1
```

<a id="sym-10745"></a>

## SetFileMode_Linux

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 591 · method

```
SetFileMode_Linux(string fileName, ushort mode)
```

AST · строки 591–594

```
593 Вызывает chmod_linux(fileName, mode)
```

<a id="sym-10746"></a>

## FindFirstFileW

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 621 · method

```
FindFirstFileW(string FileName, ref WIN32_FIND_DATA FindData)
```

Явное объявление · строки 621–621

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10747"></a>

## FindNextFileW

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 625 · method

```
FindNextFileW(IntPtr FindHandle, ref WIN32_FIND_DATA FindData)
```

Явное объявление · строки 625–625

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10748"></a>

## FindClose

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 629 · method

```
FindClose(IntPtr findHandle)
```

Явное объявление · строки 629–629

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10749"></a>

## DeleteFileW

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 633 · method

```
DeleteFileW(string lpFileName)
```

Явное объявление · строки 633–633

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10750"></a>

## RemoveDirectory

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 637 · method

```
RemoveDirectory(string lpPathName)
```

Явное объявление · строки 637–637

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10751"></a>

## SetFileAttributesW

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 641 · method

```
SetFileAttributesW(string lpFileName, uint dwFileAttributes)
```

Явное объявление · строки 641–641

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10752"></a>

## ForceDeleteLongDirectoryContentsWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 653 · method

```
ForceDeleteLongDirectoryContentsWin32(string dirName)
```

AST · строки 653–706

```
655 Объявляет — WIN32_FIND_DATA findData = new();
657 Объявляет — const string RawPathPrefix = "\\\\?\\";
658 Если !dirName.StartsWith(RawPathPrefix, StringComparison.Ordinal)
660   Записывает в dirName значение RawPathPrefix + dirName
662 Если !dirName.EndsWith('\\')
664   Обновляет dirName операцией += с "\\"
667 Объявляет — IntPtr hFind = FindFirstFileW(dirName + "*", ref findData);
668 Если hFind != INVALID_HANDLE_VALUE
670   Защищённый блок — try
672     Цикл — for (; ; )
674       Объявляет — string fullName = dirName + findData.cFileName;
675       Если (findData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0
677         Если findData.cFileName != "." && findData.cFileName != ".."
679           Если (findData.dwFileAttributes & FILE_ATTRIBUTE_READONLY) != 0
681             Вызывает SetFileAttributesW(fullName, (uint)(findData.dwFileAttributes & ~FILE_ATTRIBUTE_READONLY))
683           Вызывает ForceDeleteLongDirectoryWin32(fullName)
687       Иначе
688         Если (findData.dwFileAttributes & FILE_ATTRIBUTE_READONLY) != 0
690           Вызывает SetFileAttributesW(fullName, FILE_ATTRIBUTE_NORMAL)
692         Вызывает ForceDeleteFileWin32(fullName)
695       Если !FindNextFileW(hFind, ref findData)
697         Выходит из ближайшего цикла или switch — break;
701   finally
703     Вызывает FindClose(hFind)
```

<a id="sym-10753"></a>

## ForceDeleteLongDirectoryWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 709 · method

```
ForceDeleteLongDirectoryWin32(string dirName)
```

AST · строки 709–741

```
711 Вызывает ForceDeleteLongDirectoryContentsWin32(dirName)
714 Объявляет — int attrs = GetFileAttributesW(dirName);
715 Если attrs != -1 && (attrs & FILE_ATTRIBUTE_READONLY) != 0
717   Вызывает SetFileAttributesW(dirName, (uint)(attrs & ~FILE_ATTRIBUTE_READONLY))
720 Если !RemoveDirectory(dirName)
722   Объявляет — int errorCode = Marshal.GetLastWin32Error();
723   Если errorCode != ERROR_FILE_NOT_FOUND && errorCode != ERROR_PATH_NOT_FOUND
725     Объявляет — Win32Exception ex = new(errorCode);
726     Объявляет — StringBuilder message = new($"Unable to delete {dirName} - {ex.Message}");
728     Если errorCode is ERROR_ACCESS_DENIED or ERROR_SHARING_VIOLATION or ERROR_DIR_NOT_EMPTY
730       Объявляет — string? lockInfo = GetDirectoryLockInfo(dirName);
731       Если lockInfo != null
733         Вызывает message.Append('\n')
734         Вызывает message.Append(lockInfo)
738     Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, message.ToString());
```

<a id="sym-10754"></a>

## GetDirectoryLockInfo

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 748 · method

```
GetDirectoryLockInfo(string dirName)
```

AST · строки 748–850

```
750 Объявляет — const string RawPathPrefix = "\\\\?\\";
751 Объявляет — const int MaxFiles = 10;
752 Объявляет — const int MaxDirs = 5;
754 Защищённый блок — try
756   Объявляет — string searchPath = dirName;
757   Если !searchPath.StartsWith(RawPathPrefix, StringComparison.Ordinal)
759     Записывает в searchPath значение RawPathPrefix + searchPath
761   Если !searchPath.EndsWith('\\')
763     Обновляет searchPath операцией += с "\\"
766   Объявляет — WIN32_FIND_DATA findData = new();
767   Объявляет — IntPtr hFind = FindFirstFileW(searchPath + "*", ref findData);
768   Если hFind == INVALID_HANDLE_VALUE
770     Возвращает null
773   Объявляет — List<string> remainingFiles = [];
774   Объявляет — List<string> remainingDirs = [];
775   Защищённый блок — try
777     Цикл — for (; ; )
779       Если findData.cFileName != "." && findData.cFileName != ".."
781         Объявляет — string fullName = searchPath + findData.cFileName;
782         Если (findData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0
784           Если remainingDirs.Count < MaxDirs
786             Вызывает remainingDirs.Add(fullName)
790         Иначе
791           Если remainingFiles.Count < MaxFiles
793             Вызывает remainingFiles.Add(fullName)
798       Если !FindNextFileW(hFind, ref findData)
800         Выходит из ближайшего цикла или switch — break;
804   finally
806     Вызывает FindClose(hFind)
809   Если remainingFiles.Count == 0 && remainingDirs.Count == 0
811     Возвращает "Directory is empty but could not be removed; a process may be holding a handle to the directory itself."
814   Объявляет — StringBuilder message = new();
815   Если remainingDirs.Count > 0
817     Вызывает message.Append($"Directory still contains {remainingDirs.Count} subdirector{(remainingDirs.Count == 1 ? "y" : "ies")}:")
818     Перебор — foreach (string dir in remainingDirs)
820       Вызывает message.Append($"\n  {dir}")
824   Перебор — foreach (string file in remainingFiles)
827     Объявляет — string fileForLockInfo = file;
828     Если fileForLockInfo.StartsWith(RawPathPrefix, StringComparison.Ordinal)
830       Записывает в fileForLockInfo значение fileForLockInfo.Substring(RawPathPrefix.Length)
833     Объявляет — string? lockInfo = GetFileLockInfo(fileForLockInfo);
834     Если lockInfo != null
836       Если message.Length > 0
838         Вызывает message.Append('\n')
840       Вызывает message.Append($"File: {file}\n{lockInfo}")
844   Возвращает message.Length > 0 ? message.ToString() : null
846   Обработчик исключения — catch (Exception ex)
848     Возвращает $"Failed to gather lock diagnostics: {ex.Message}"
```

<a id="sym-10755"></a>

## GetFileAttributesW

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 853 · method

```
GetFileAttributesW(string lpFileName)
```

Явное объявление · строки 853–853

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10756"></a>

## ForceDeleteFileWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 860 · method

```
ForceDeleteFileWin32(string fileName)
```

AST · строки 860–893

```
862 Если TryDeleteFileWin32(fileName, out int errorCode)
864   Завершает вызов без значения
868 Объявляет — int attributes = GetFileAttributesW(fileName);
869 Если attributes != -1 && (attributes & (int)FileAttributes.ReadOnly) != 0
871   Вызывает SetFileAttributesW(fileName, FILE_ATTRIBUTE_NORMAL)
872   Если TryDeleteFileWin32(fileName, out errorCode)
874     Завершает вызов без значения
879 Объявляет — Win32Exception ex = new(errorCode);
880 Объявляет — StringBuilder message = new($"Unable to delete {fileName} (error {errorCode}) - {ex.Message}");
882 Если errorCode is ERROR_ACCESS_DENIED or ERROR_SHARING_VIOLATION
884   Объявляет — string? lockInfo = GetFileLockInfo(fileName);
885   Если lockInfo != null
887     Вызывает message.Append('\n')
888     Вызывает message.Append(lockInfo)
892 Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, message.ToString());
```

<a id="sym-10757"></a>

## TryDeleteFileWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 899 · method

```
TryDeleteFileWin32(string fileName, out int errorCode)
```

AST · строки 899–909

```
901 Если DeleteFileW(fileName)
903   Записывает в errorCode значение 0
904   Возвращает true
907 Записывает в errorCode значение Marshal.GetLastWin32Error()
908 Возвращает errorCode is ERROR_FILE_NOT_FOUND or ERROR_PATH_NOT_FOUND
```

<a id="sym-10758"></a>

## RmRegisterResources

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 958 · method

```
RmRegisterResources(uint pSessionHandle, uint nFiles, string[] rgsFilenames, uint nApplications, [In] RM_UNIQUE_PROCESS[]? rgApplications, uint nServices, string[]? rgsServiceNames)
```

Явное объявление · строки 958–958

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10759"></a>

## RmStartSession

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 962 · method

```
RmStartSession(out uint pSessionHandle, int dwSessionFlags, StringBuilder strSessionKey)
```

Явное объявление · строки 962–962

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10760"></a>

## RmEndSession

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 966 · method

```
RmEndSession(uint pSessionHandle)
```

Явное объявление · строки 966–966

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10761"></a>

## RmGetList

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 969 · method

```
RmGetList(uint dwSessionHandle, out uint pnProcInfoNeeded, ref uint pnProcInfo, [In, Out] RM_PROCESS_INFO[] rgAffectedApps, ref uint lpdwRebootReasons)
```

Явное объявление · строки 969–969

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10762"></a>

## OpenProcess

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 976 · method

```
OpenProcess( int processAccess, bool bInheritHandle, int processId )
```

Явное объявление · строки 976–976

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10763"></a>

## GetProcessTimes

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 984 · method

```
GetProcessTimes(SafeProcessHandle hProcess, out FILETIME lpCreationTime, out FILETIME lpExitTime, out FILETIME lpKernelTime, out FILETIME lpUserTime)
```

Явное объявление · строки 984–984

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10764"></a>

## GetFileLockInfoWin32

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 995 · method

```
GetFileLockInfoWin32(string fileName)
```

AST · строки 995–1085

```
997 Объявляет — uint sessionHandle = 0;
998 Защищённый блок — try
1000   Объявляет — StringBuilder sessionKey = new(CCH_RM_SESSION_KEY + 1);
1002   Объявляет — int result = RmStartSession(out sessionHandle, 0, sessionKey);
1003   Если result != 0
1005     Выбрасывает исключение — throw new Win32Exception(result, "Unable to open restart manager session");
1008   Записывает в result значение RmRegisterResources(sessionHandle, 1, [fileName], 0, null, 0, null)
1009   Если result != 0
1011     Выбрасывает исключение — throw new Win32Exception(result, "Unable to register resource with restart manager");
1014   Объявляет — uint nProcInfoNeeded = 0;
1015   Объявляет — uint nProcInfo = 10;
1016   Объявляет — uint reason = 0;
1017   Объявляет — RM_PROCESS_INFO[] processInfoArray = new RM_PROCESS_INFO[nProcInfo];
1018   Записывает в result значение RmGetList(sessionHandle, out nProcInfoNeeded, ref nProcInfo, processInfoArray, ref reason)
1021   Если result == 234
1023     Записывает в nProcInfo значение Math.Min(nProcInfoNeeded, 256)
1024     Записывает в processInfoArray значение new RM_PROCESS_INFO[nProcInfo]
1025     Записывает в result значение RmGetList(sessionHandle, out nProcInfoNeeded, ref nProcInfo, processInfoArray, ref reason)
1028   Если result != 0
1030     Выбрасывает исключение — throw new Win32Exception(result, $"(error {result}) - Unable to query processes with file handle open");
1033   Объявляет — List<FileLockInfoWin32> fileLocks = [];
1034   Цикл — for (int idx = 0; idx < nProcInfo; idx++)
1036     Объявляет — RM_PROCESS_INFO processInfo = processInfoArray[idx];
1037     Объявляет — long startTimeTicks = FileTimeToTicks(processInfo.Process.ProcessStartTime);
1039     Объявляет — string? imageName = null;
1040     Объявляет — string? commandLine = null;
1041     Объявляет — int parentPid = 0;
1042     Объявляет — string? parentFileName = null;
1043     Объявляет — string? parentCommandLine = null;
1045     Область использования — using (SafeProcessHandle hProcess = OpenProcess(ProcessUtils.PROCESS_QUERY_LIMITED_INFORMATION | ProcessUtils.PROCESS_VM_READ, false, processInfo.Process.dwProcessId))
1047       Если hProcess is { IsInvalid: false }
1049         Объявляет — FILETIME createTime, exitTime, kernelTime, userTime;
1050         Если GetProcessTimes(hProcess, out createTime, out exitTime, out kernelTime, out userTime) && FileTimeToTicks(createTime) == startTimeTicks
1052           Записывает в imageName значение ProcessUtils.GetProcessImageName(hProcess)
1053           Записывает в commandLine значение ProcessUtils.GetProcessCommandLine(hProcess)
1054           Записывает в parentPid значение ProcessUtils.GetParentProcessId(hProcess)
1057           Если parentPid > 0
1059             Записывает в parentFileName значение ProcessUtils.GetProcessImageName(parentPid)
1060             Записывает в parentCommandLine значение ProcessUtils.GetProcessCommandLine(parentPid)
1066     Вызывает fileLocks.Add(new FileLockInfoWin32( processInfo.Process.dwProcessId, imageName, processInfo.strAppName, DateTime.FromFileTime(startTimeTicks), commandLine, parentPid, parentFileName, parentCommandLine))
1076   Возвращает fileLocks
1078 finally
1080   Если sessionHandle != 0
1082     Вызывает RmEndSession(sessionHandle)
```

<a id="sym-10765"></a>

## FileTimeToTicks

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 1087 · method

```
FileTimeToTicks(FILETIME fileTime)
```

AST · строки 1087–1090

```
1089 Возвращает (long)(uint)fileTime.dwLowDateTime | ((long)(uint)fileTime.dwHighDateTime << 32)
```

<a id="sym-10766"></a>

## stat64

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 1128 · method

```
stat64(string pathname, stat64_t stat)
```

Явное объявление · строки 1128–1128

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10767"></a>

## chmod

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 1131 · method

```
chmod(string path, ushort mode)
```

Явное объявление · строки 1131–1131

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10768"></a>

## stat64_linux

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 1165 · method

```
stat64_linux(int ver, string pathname, stat64_linux_t stat)
```

Явное объявление · строки 1165–1165

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10769"></a>

## chmod_linux

Source/Programs/Shared/EpicGames.Core/FileUtils.cs, строка 1168 · method

```
chmod_linux(string path, ushort mode)
```

Явное объявление · строки 1168–1168

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-10770"></a>

## ReadGuidUnrealOrder

Source/Programs/Shared/EpicGames.Core/GuidUtils.cs, строка 20 · method

```
ReadGuidUnrealOrder(ReadOnlySpan<byte> span)
```

AST · строки 20–42

```
22 Объявляет — Span<byte> buffer = [ span[0x0], span[0x1], span[0x2], span[0x3], span[0x6], span[0x7], span[0x4], span[0x5], span[0xb], span[0xa], span[0x9], span[0x8], span[0xf], span[0xe], span[0xd], span[0xc], ];
41 Возвращает new Guid(buffer)
```

<a id="sym-10771"></a>

## WriteGuidUnrealOrder

Source/Programs/Shared/EpicGames.Core/GuidUtils.cs, строка 47 · method

```
WriteGuidUnrealOrder(Span<byte> span, Guid guid)
```

AST · строки 47–74

```
49 Объявляет — Span<byte> buffer = stackalloc byte[16];
50 Если !guid.TryWriteBytes(buffer)
52   Выбрасывает исключение — throw new InvalidOperationException("Unable to write guid to buffer");
55 Записывает в span[0x0] значение buffer[0x0]
56 Записывает в span[0x1] значение buffer[0x1]
57 Записывает в span[0x2] значение buffer[0x2]
58 Записывает в span[0x3] значение buffer[0x3]
60 Записывает в span[0x4] значение buffer[0x6]
61 Записывает в span[0x5] значение buffer[0x7]
62 Записывает в span[0x6] значение buffer[0x4]
63 Записывает в span[0x7] значение buffer[0x5]
65 Записывает в span[0x8] значение buffer[0xb]
66 Записывает в span[0x9] значение buffer[0xa]
67 Записывает в span[0xa] значение buffer[0x9]
68 Записывает в span[0xb] значение buffer[0x8]
70 Записывает в span[0xc] значение buffer[0xf]
71 Записывает в span[0xd] значение buffer[0xe]
72 Записывает в span[0xe] значение buffer[0xd]
73 Записывает в span[0xf] значение buffer[0xc]
```

<a id="sym-10772"></a>

## PrintHelp

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 27 · method

```
PrintHelp(string title, Type type)
```

AST · строки 27–30

```
29 Вызывает PrintHelp(title, GetDescription(type), CommandLineArguments.GetParameters(type))
```

<a id="sym-10773"></a>

## PrintHelp

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 38 · method

```
PrintHelp(string? title, string? description, List<KeyValuePair<string, string>> parameters)
```

AST · строки 38–67

```
40 Объявляет — bool bFirstLine = true;
41 Если !String.IsNullOrEmpty(title)
43   Вызывает PrintParagraph(title)
44   Записывает в bFirstLine значение false
47 Если !String.IsNullOrEmpty(description)
49   Если !bFirstLine
51     Вызывает Console.WriteLine("")
53   Вызывает PrintParagraph(description)
54   Записывает в bFirstLine значение false
57 Если parameters.Count > 0
59   Если !bFirstLine
61     Вызывает Console.WriteLine("")
64   Вызывает Console.WriteLine("Parameters:")
65   Вызывает PrintTable(parameters, 4, 24)
```

<a id="sym-10774"></a>

## GetDescription

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 74 · method

```
GetDescription(Type type)
```

AST · строки 74–86

```
76 Объявляет — StringBuilder descriptionText = new();
77 Перебор — foreach (DescriptionAttribute attribute in type.GetCustomAttributes(typeof(DescriptionAttribute), false).OfType<DescriptionAttribute>())
79   Если descriptionText.Length > 0
81     Вызывает descriptionText.AppendLine()
83   Вызывает descriptionText.AppendLine(attribute.Description)
85 Возвращает descriptionText.ToString()
```

<a id="sym-10775"></a>

## PrintParagraph

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 92 · method

```
PrintParagraph(string text)
```

AST · строки 92–95

```
94 Вызывает PrintParagraph(text, WindowWidth - 1)
```

<a id="sym-10776"></a>

## PrintParagraph

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 102 · method

```
PrintParagraph(string text, int maxWidth)
```

AST · строки 102–109

```
104 Объявляет — IEnumerable<string> lines = StringUtils.WordWrap(text, maxWidth);
105 Перебор — foreach (string line in lines)
107   Вызывает Console.WriteLine(line)
```

<a id="sym-10777"></a>

## PrintTable

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 118 · method

```
PrintTable(List<KeyValuePair<string, string>> items, int indent, int minFirstColumnWidth)
```

AST · строки 118–127

```
120 Объявляет — List<string> lines = [];
121 Вызывает FormatTable(items, indent, minFirstColumnWidth, WindowWidth - 1, lines)
123 Перебор — foreach (string line in lines)
125   Вызывает Console.WriteLine(line)
```

<a id="sym-10778"></a>

## PrintTable

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 137 · method

```
PrintTable(List<KeyValuePair<string, string>> items, int indent, int minFirstColumnWidth, int maxWidth, ILogger logger)
```

AST · строки 137–146

```
139 Объявляет — List<string> lines = [];
140 Вызывает FormatTable(items, indent, minFirstColumnWidth, maxWidth, lines)
142 Перебор — foreach (string line in lines)
144   Вызывает logger.LogInformation("{Line}", line)
```

<a id="sym-10779"></a>

## FormatTable

Source/Programs/Shared/EpicGames.Core/HelpUtils.cs, строка 163 · method

```
FormatTable(IReadOnlyList<KeyValuePair<string, string>> items, int indent, int minFirstColumnWidth, int maxWidth, List<string> lines)
```

AST · строки 163–193

```
165 Если items.Count > 0
168   Объявляет — string indentString = new(' ', indent);
171   Объявляет — int rightPadding = Math.Max(minFirstColumnWidth, items.Max(x => x.Key.Length + 2));
174   Перебор — foreach (KeyValuePair<string, string> item in items)
177     Объявляет — string paramString = indentString + item.Key.PadRight(rightPadding);
180     Объявляет — IEnumerable<string> descriptionLines = StringUtils.WordWrap(item.Value, maxWidth - paramString.Length);
182     Перебор — foreach (string descriptionLine in descriptionLines)
186       Вызывает lines.Add(paramString + descriptionLine)
189       Записывает в paramString значение String.Empty.PadRight(indentString.Length + rightPadding)
```

<a id="sym-10780"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 34 · method

```
GetAsync(this HttpClient client, string url, CancellationToken cancellationToken)
```

AST · строки 34–41

```
36 Область использования — using (HttpResponseMessage response = await client.GetAsync(url, cancellationToken))
38   Вызывает response.EnsureSuccessStatusCode()
39   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10781"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 44 · method

```
GetAsync(this HttpClient client, Uri url, CancellationToken cancellationToken)
```

AST · строки 44–51

```
46 Область использования — using (HttpResponseMessage response = await client.GetAsync(url, cancellationToken))
48   Вызывает response.EnsureSuccessStatusCode()
49   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10782"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 62 · method

```
PostAsync(this HttpClient client, string url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 62–66

```
64 Объявляет — using HttpContent content = ToJsonContent(request);
65 Возвращает await client.PostAsync(url, content, cancellationToken)
```

<a id="sym-10783"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 69 · method

```
PostAsync(this HttpClient client, Uri url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 69–73

```
71 Объявляет — using HttpContent content = ToJsonContent(request);
72 Возвращает await client.PostAsync(url, content, cancellationToken)
```

<a id="sym-10784"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 85 · method

```
PostAsync(this HttpClient client, string url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 85–92

```
87 Область использования — using (HttpResponseMessage response = await PostAsync(client, url, request, cancellationToken))
89   Вызывает response.EnsureSuccessStatusCode()
90   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10785"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 95 · method

```
PostAsync(this HttpClient client, Uri url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 95–102

```
97 Область использования — using (HttpResponseMessage response = await PostAsync(client, url, request, cancellationToken))
99   Вызывает response.EnsureSuccessStatusCode()
100   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10786"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 113 · method

```
PutAsync(this HttpClient client, string url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 113–117

```
115 Объявляет — using HttpContent content = ToJsonContent(request);
116 Возвращает await client.PutAsync(url, content, cancellationToken)
```

<a id="sym-10787"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 120 · method

```
PutAsync(this HttpClient client, Uri url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 120–124

```
122 Объявляет — using HttpContent content = ToJsonContent(request);
123 Возвращает await client.PutAsync(url, content, cancellationToken)
```

<a id="sym-10788"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 136 · method

```
PutAsync(this HttpClient client, string url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 136–143

```
138 Область использования — using (HttpResponseMessage response = await PutAsync(client, url, request, cancellationToken))
140   Вызывает response.EnsureSuccessStatusCode()
141   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10789"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 146 · method

```
PutAsync(this HttpClient client, Uri url, TRequest request, CancellationToken cancellationToken)
```

AST · строки 146–153

```
148 Область использования — using (HttpResponseMessage response = await PutAsync(client, url, request, cancellationToken))
150   Вызывает response.EnsureSuccessStatusCode()
151   Возвращает await ParseJsonContentAsync<TResponse>(response, cancellationToken)
```

<a id="sym-10790"></a>

## ToJsonContent

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 161 · method

```
ToJsonContent(T obj)
```

AST · строки 161–164

```
163 Возвращает new StringContent(JsonSerializer.Serialize<T>(obj), Encoding.UTF8, "application/json")
```

<a id="sym-10791"></a>

## ParseJsonContentAsync

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 173 · method

```
ParseJsonContentAsync(HttpResponseMessage message, CancellationToken cancellationToken)
```

AST · строки 173–177

```
175 Объявляет — byte[] bytes = await message.Content.ReadAsByteArrayAsync(cancellationToken);
176 Возвращает JsonSerializer.Deserialize<T>(bytes, new JsonSerializerOptions { PropertyNameCaseInsensitive = true })!
```

<a id="sym-10792"></a>

## RedactedRequestUri

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 195 · method

```
RedactedRequestUri(this HttpRequestMessage request)
```

AST · строки 195–211

```
197 Объявляет — Uri? uri = request?.RequestUri;
198 Если uri?.Query is not { Length: > 0 }
200   Возвращает uri
203 Объявляет — NameValueCollection queryParams = HttpUtility.ParseQueryString(uri.Query);
204 Перебор — foreach (string key in queryParams.AllKeys.OfType<string>())
206   Объявляет — string value = s_sensitiveKeys.Contains(key) ? "redacted" : queryParams[key] ?? String.Empty;
207   Записывает в queryParams[key] значение value
210 Возвращает new UriBuilder(uri) { Query = String.Join("&", queryParams) }.Uri
```

<a id="sym-10793"></a>

## CreateDefaultHandler

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 227 · method

```
CreateDefaultHandler()
```

AST · строки 227–237

```
229 Если UseIpv6DnsResolving
231   Возвращает new NonOwningHandler(s_defaultHandler.Value)
234 Иначе
235   Возвращает new NonOwningHandler(s_ipv4OnlyHandler.Value)
```

<a id="sym-10794"></a>

## CreateIpv4OnlyHandler

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 243 · method

```
CreateIpv4OnlyHandler()
```

AST · строки 243–246

```
245 Возвращает new NonOwningHandler(s_ipv4OnlyHandler.Value)
```

<a id="sym-10795"></a>

## InternalCreateDefaultHandler

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 248 · method

```
InternalCreateDefaultHandler()
```

AST · строки 248–256

```
250 Возвращает new SocketsHttpHandler { ConnectTimeout = TimeSpan.FromSeconds(25), PooledConnectionLifetime = TimeSpan.FromMinutes(15), PooledConnectionIdleTimeout = TimeSpan.FromMinutes(5), }
```

<a id="sym-10796"></a>

## InternalCreateIpv4OnlyHandler

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 258 · method

```
InternalCreateIpv4OnlyHandler()
```

AST · строки 258–303

```
260 Объявляет — SocketsHttpHandler socketHandler = InternalCreateDefaultHandler();
261 Записывает в socketHandler.ConnectCallback значение async (ctx, ct) => { string host = ctx.DnsEndPoint.Host; int port = ctx.DnsEndPoint.Port; // v4-only resolution (NET 8 overload) IPAddress[] addrs = await Dns.GetHostAddressesAsync(host, AddressFamily.InterNetwork, ct); if (addrs.Length == 0) { throw new SocketException((int)SocketError.HostNotFound); } Exception? last = null; foreach (IPAddress ip in addrs) { Socket sock = new(AddressFamily.InterNetwork, SocketType.Stream, ProtocolType.Tcp) { NoDelay = true }; using (ct.Register(() => { try { sock.Dispose(); } catch { } })) { } try { await sock.ConnectAsync(new IPEndPoint(ip, port), ct); return new NetworkStream(sock, ownsSocket: true); } catch (Exception ex) { last = ex; } } throw last ?? new SocketException((int)SocketError.HostUnreachable); }
302 Возвращает socketHandler
```

<a id="sym-10797"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/HttpClientExtensions.cs, строка 310 · method

```
Dispose(bool disposing)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-10798"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 24 · method

```
Alloc(int minSize, object? tag)
```

Комментарий исходника

```
<summary>
Allocate a block of memory of the given minimum size
</summary>
<param name="minSize">Minimum size for the allocated data</param>
<param name="tag">Tag for tracking this allocation</param>
<returns>Reference counted block of memory</returns>
```

<a id="sym-10799"></a>

## MemoryOwner

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 39 · method

```
MemoryOwner(ManagedHeapAllocator outer, int size)
```

Границы Ctags · строки 39–44

```
41 Записывает в _outer значение outer
42 Вызывает Interlocked.Add(ref _outer._allocatedSize, size)
43 Записывает в Memory значение new byte[size]
```

<a id="sym-10800"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 46 · method

```
Dispose()
```

AST · строки 46–54

```
48 Ветка препроцессора — #if DEBUG
49   Вызывает Memory.Span.Fill(0xfe)
52 Вызывает Interlocked.Add(ref _outer._allocatedSize, -Memory.Length)
53 Записывает в Memory значение Memory<byte>.Empty
```

<a id="sym-10801"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 70 · method

```
Alloc(int minSize, object? tag)
```

AST · строки 70–70

```
70 Результат выражения — new MemoryOwner(this, minSize)
```

<a id="sym-10802"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 91 · method

```
Alloc(int minSize, object? tag)
```

AST · строки 91–91

```
91 Результат выражения — _pool.Rent(minSize)
```

<a id="sym-10803"></a>

## Allocation

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 105 · method

```
Allocation(GlobalHeapAllocator outer, int size)
```

Границы Ctags · строки 105–112

```
107 Записывает в _outer значение outer
108 Записывает в _handle значение Marshal.AllocHGlobal(size)
109 Записывает в _length значение size
111 Вызывает Interlocked.Add(ref _outer._allocatedSize, _length)
```

<a id="sym-10804"></a>

## GetPointer

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 114 · method

```
GetPointer()
```

AST · строки 114–114

```
114 Результат выражения — (byte*)_handle.ToPointer()
```

<a id="sym-10805"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 117 · method

```
GetSpan()
```

AST · строки 117–117

```
117 Результат выражения — new(GetPointer(), _length)
```

<a id="sym-10806"></a>

## Pin

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 120 · method

```
Pin(int elementIndex)
```

AST · строки 120–120

```
120 Результат выражения — new(GetPointer() + elementIndex)
```

<a id="sym-10807"></a>

## Unpin

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 123 · method

```
Unpin()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-10808"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 126 · method

```
Dispose(bool disposing)
```

AST · строки 126–137

```
128 Если _handle != IntPtr.Zero
130   Вызывает Marshal.FreeHGlobal(_handle)
131   Записывает в _handle значение IntPtr.Zero
133   Вызывает Interlocked.Add(ref _outer._allocatedSize, -_length)
136 Записывает в _length значение -1
```

<a id="sym-10809"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 153 · method

```
Alloc(int minSize, object? tag)
```

AST · строки 153–153

```
153 Результат выражения — new Allocation(this, minSize)
```

<a id="sym-10810"></a>

## Allocation

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 168 · method

```
Allocation(int length)
```

Границы Ctags · строки 168–174

```
170 Записывает в _file значение MemoryMappedFile.CreateNew(null, length, MemoryMappedFileAccess.ReadWrite)
171 Записывает в _viewAccessor значение _file.CreateViewAccessor()
172 Вызывает _viewAccessor.SafeMemoryMappedViewHandle.AcquirePointer(ref _pointer)
173 Записывает в _length значение length
```

<a id="sym-10811"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 177 · method

```
GetSpan()
```

AST · строки 177–177

```
177 Результат выражения — new(_pointer, _length)
```

<a id="sym-10812"></a>

## Pin

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 180 · method

```
Pin(int elementIndex)
```

AST · строки 180–180

```
180 Результат выражения — new(_pointer + elementIndex)
```

<a id="sym-10813"></a>

## Unpin

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 183 · method

```
Unpin()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-10814"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 186 · method

```
Dispose(bool disposing)
```

AST · строки 186–201

```
188 Если disposing
190   Если _pointer != null
192     Вызывает _viewAccessor!.SafeMemoryMappedViewHandle.ReleasePointer()
193     Записывает в _pointer значение null
196   Вызывает _viewAccessor?.Dispose()
197   Записывает в _viewAccessor значение null
198   Вызывает _file?.Dispose()
199   Записывает в _file значение null
```

<a id="sym-10815"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 205 · method

```
Alloc(int minSize, object? tag)
```

AST · строки 205–205

```
205 Результат выражения — new Allocation(minSize)
```

<a id="sym-10816"></a>

## MemoryAllocation

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 223 · method

```
MemoryAllocation(TrackingMemoryAllocator allocator, IMemoryOwner<byte> allocation, object? tag)
```

Границы Ctags · строки 223–234

```
225 Записывает в _allocator значение allocator
226 Записывает в _allocation значение allocation
227 Записывает в _tag значение tag
229 Под блокировкой — lock (allocator._lockObject)
231   Обновляет _allocator._allocatedSize операцией += с allocation.Memory.Length
232   Записывает в _node значение allocator._allocations.AddLast(this)
```

<a id="sym-10817"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 237 · method

```
Dispose()
```

AST · строки 237–250

```
239 Если _allocation != null
241   Под блокировкой — lock (_allocator._lockObject)
243     Обновляет _allocator._allocatedSize операцией -= с _allocation.Memory.Length
244     Вызывает _allocator._allocations.Remove(_node)
247   Вызывает _allocation.Dispose()
248   Записывает в _allocation значение null!
```

<a id="sym-10818"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 253 · method

```
ToString()
```

AST · строки 253–254

```
254 Результат выражения — $"{_tag ?? "???"} ({_allocation?.Memory.Length ?? 0} bytes)"
```

<a id="sym-10819"></a>

## Alloc

Source/Programs/Shared/EpicGames.Core/IMemoryAllocator.cs, строка 274 · method

```
Alloc(int minSize, object? tag)
```

AST · строки 274–275

```
275 Результат выражения — new MemoryAllocation(this, _inner.Alloc(minSize, tag), tag)
```

<a id="sym-10820"></a>

## DefaultReadOnlyMemoryOwner

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 31 · method

```
DefaultReadOnlyMemoryOwner(ReadOnlyMemory<T> memory, IDisposable? owner)
```

Границы Ctags · строки 31–35

```
33 Записывает в _memory значение memory
34 Записывает в _owner значение owner
```

<a id="sym-10821"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 37 · method

```
Dispose()
```

AST · строки 37–42

```
39 Записывает в _memory значение null
40 Вызывает _owner?.Dispose()
41 Записывает в _owner значение null
```

<a id="sym-10822"></a>

## Create

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 48 · method

```
Create(T[] memory, IDisposable? owner = null)
```

AST · строки 48–51

```
50 Возвращает new DefaultReadOnlyMemoryOwner<T>(memory, owner)
```

<a id="sym-10823"></a>

## Create

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 56 · method

```
Create(ReadOnlyMemory<T> memory, IDisposable? owner = null)
```

AST · строки 56–59

```
58 Возвращает new DefaultReadOnlyMemoryOwner<T>(memory, owner)
```

<a id="sym-10824"></a>

## ReadOnlyMemoryOwnerStream

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 66 · method

```
ReadOnlyMemoryOwnerStream(IReadOnlyMemoryOwner<byte> owner)
```

AST файла · строки 66–67

```
67 Инициализирует — : base(owner.Memory)
67 Результат выражения — _owner = owner
```

<a id="sym-10825"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 69 · method

```
Dispose(bool disposing)
```

AST · строки 69–77

```
71 Вызывает base.Dispose(disposing)
73 Если disposing
75   Вызывает _owner.Dispose()
```

<a id="sym-10826"></a>

## AsStream

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 85 · method

```
AsStream(this IReadOnlyMemoryOwner<byte> owner)
```

AST · строки 85–85

```
85 Результат выражения — new ReadOnlyMemoryOwnerStream(owner)
```

<a id="sym-10827"></a>

## ReadOnlyMemoryOwnerSlice

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 94 · method

```
ReadOnlyMemoryOwnerSlice(IReadOnlyMemoryOwner<T> inner, ReadOnlyMemory<T> memory)
```

Границы Ctags · строки 94–98

```
96 Записывает в _inner значение inner
97 Записывает в Memory значение memory
```

<a id="sym-10828"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 100 · method

```
Dispose()
```

AST · строки 100–100

```
100 Результат выражения — _inner.Dispose()
```

<a id="sym-10829"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/IReadOnlyMemoryOwner.cs, строка 110 · method

```
Slice(this IReadOnlyMemoryOwner<T> owner, int offset, int? length)
```

AST · строки 110–122

```
112 Объявляет — int maxLength = owner.Memory.Length - offset;
113 Объявляет — int actualLength = length.HasValue ? Math.Min(length.Value, maxLength) : maxLength;
114 Если offset == 0 && actualLength == owner.Memory.Length
116   Возвращает owner
119 Иначе
120   Возвращает new ReadOnlyMemoryOwnerSlice<T>(owner, owner.Memory.Slice(offset, actualLength))
```

<a id="sym-10830"></a>

## HasStringProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 22 · method

```
HasStringProperty(this JsonElement element, ReadOnlySpan<byte> name, string value)
```

AST · строки 22–26

```
24 Объявляет — JsonElement property;
25 Возвращает element.ValueKind == JsonValueKind.Object && element.TryGetProperty(name, out property) && property.ValueEquals(value)
```

<a id="sym-10831"></a>

## HasStringProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 35 · method

```
HasStringProperty(this JsonElement element, string name, string value)
```

AST · строки 35–39

```
37 Объявляет — JsonElement property;
38 Возвращает element.ValueKind == JsonValueKind.Object && element.TryGetProperty(name, out property) && property.ValueEquals(value)
```

<a id="sym-10832"></a>

## TryGetProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 49 · method

```
TryGetProperty(this JsonElement element, ReadOnlySpan<byte> name, JsonValueKind valueKind, [NotNullWhen(true)] out JsonElement value)
```

AST · строки 49–62

```
51 Объявляет — JsonElement property;
52 Если element.TryGetProperty(name, out property) && property.ValueKind == valueKind
54   Записывает в value значение property
55   Возвращает true
58 Иначе
59   Записывает в value значение new JsonElement()
60   Возвращает false
```

<a id="sym-10833"></a>

## TryGetProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 72 · method

```
TryGetProperty(this JsonElement element, string name, JsonValueKind valueKind, [NotNullWhen(true)] out JsonElement value)
```

AST · строки 72–85

```
74 Объявляет — JsonElement property;
75 Если element.TryGetProperty(name, out property) && property.ValueKind == valueKind
77   Записывает в value значение property
78   Возвращает true
81 Иначе
82   Записывает в value значение new JsonElement()
83   Возвращает false
```

<a id="sym-10834"></a>

## TryGetStringProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 94 · method

```
TryGetStringProperty(this JsonElement element, ReadOnlySpan<byte> name, [NotNullWhen(true)] out string? value)
```

AST · строки 94–107

```
96 Объявляет — JsonElement property;
97 Если element.TryGetProperty(name, out property) && property.ValueKind == JsonValueKind.String
99   Записывает в value значение property.GetString()!
100   Возвращает true
103 Иначе
104   Записывает в value значение null
105   Возвращает false
```

<a id="sym-10835"></a>

## TryGetStringProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 116 · method

```
TryGetStringProperty(this JsonElement element, string name, [NotNullWhen(true)] out string? value)
```

AST · строки 116–119

```
118 Возвращает TryGetStringProperty(element, Encoding.UTF8.GetBytes(name).AsSpan(), out value)
```

<a id="sym-10836"></a>

## TryGetNestedProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 128 · method

```
TryGetNestedProperty(this JsonElement element, ReadOnlySpan<byte> name, [NotNullWhen(true)] out JsonElement outElement)
```

AST · строки 128–144

```
130 Объявляет — int dotIdx = name.IndexOf((byte)'.');
131 Если dotIdx == -1
133   Возвращает element.TryGetProperty(name, out outElement)
136 Объявляет — JsonElement docValue;
137 Если element.TryGetProperty(name.Slice(0, dotIdx), out docValue) && docValue.ValueKind == JsonValueKind.Object
139   Возвращает TryGetNestedProperty(docValue, name.Slice(dotIdx + 1), out outElement)
142 Записывает в outElement значение new JsonElement()
143 Возвращает false
```

<a id="sym-10837"></a>

## TryGetNestedProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 153 · method

```
TryGetNestedProperty(this JsonElement element, string name, [NotNullWhen(true)] out JsonElement outElement)
```

AST · строки 153–156

```
155 Возвращает TryGetNestedProperty(element, Encoding.UTF8.GetBytes(name).AsSpan(), out outElement)
```

<a id="sym-10838"></a>

## TryGetNestedProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 165 · method

```
TryGetNestedProperty(this JsonElement element, string name, out int outValue)
```

AST · строки 165–178

```
167 Объявляет — JsonElement value;
168 Если element.TryGetNestedProperty(name, out value) && value.ValueKind == JsonValueKind.Number
170   Записывает в outValue значение value.GetInt32()
171   Возвращает true
174 Иначе
175   Записывает в outValue значение 0
176   Возвращает false
```

<a id="sym-10839"></a>

## TryGetNestedProperty

Source/Programs/Shared/EpicGames.Core/JsonElementExtensions.cs, строка 187 · method

```
TryGetNestedProperty(this JsonElement element, string name, [NotNullWhen(true)] out string? outValue)
```

AST · строки 187–200

```
189 Объявляет — JsonElement value;
190 Если element.TryGetNestedProperty(name, out value) && value.ValueKind == JsonValueKind.String
192   Записывает в outValue значение value.GetString()
193   Возвращает outValue != null
196 Иначе
197   Записывает в outValue значение null
198   Возвращает false
```

<a id="sym-10840"></a>

## TryReadNextPropertyName

Source/Programs/Shared/EpicGames.Core/JsonExtensions.cs, строка 23 · method

```
TryReadNextPropertyName(scoped ref Utf8JsonReader reader, out ReadOnlySpan<byte> propertyName)
```

AST · строки 23–35

```
25 Если reader.Read() && reader.TokenType == JsonTokenType.PropertyName
27   Записывает в propertyName значение reader.GetUtf8String()
28   Возвращает reader.Read()
31 Иначе
32   Записывает в propertyName значение []
33   Возвращает false
```

<a id="sym-10841"></a>

## GetUtf8String

Source/Programs/Shared/EpicGames.Core/JsonExtensions.cs, строка 42 · method

```
GetUtf8String(this Utf8JsonReader reader)
```

AST · строки 42–168

```
44 Объявляет — ReadOnlySpan<byte> span;
46 Если reader.HasValueSequence
48   Объявляет — ReadOnlySequence<byte> sequence = reader.ValueSequence;
49   Объявляет — byte[] buffer = new byte[checked((int)sequence.Length)];
50   Вызывает sequence.CopyTo(buffer)
51   Записывает в span значение buffer
54 Иначе
55   Записывает в span значение reader.ValueSpan
59 Цикл — for (int firstIdx = 0; firstIdx < span.Length; firstIdx++)
61   Если span[firstIdx] == '\\'
64     Объявляет — int length = span.Length;
65     Цикл — for (int idx = firstIdx; idx < span.Length; idx++)
67       Если span[idx] == '\\'
69         Выбор ветви — switch (span[idx + 1])
70           Операция — { case (byte)'"': case (byte)'\\': case (byte)'/': case (byte)'b': case (byte)'f': case (byte)'n': case (byte)'r': case (byte)'t': idx += 2 - 1; length--; break; case (byte)'u': int c = (StringUtils.GetHexDigit(span[idx + 2]) << 12) + (StringUtils.GetHexDigit(span[idx + 3]) << 8) + (StringUtils.GetHexDigit(span[idx + 4]) << 4) + StringUtils.GetHexDigit(span[idx + 5]); idx += 6 - 1; length += GetUtf8ByteCount(c) - 6; break; }
92     Объявляет — byte[] result = new byte[length];
93     Вызывает span.Slice(0, firstIdx).CopyTo(result)
96     Объявляет — ReadOnlySpan<byte> input = span.Slice(firstIdx);
97     Объявляет — Span<byte> output = result.AsSpan(firstIdx);
100     Цикл — for (; ; )
102       Выбор ветви — switch (input[1])
103         Операция — { case (byte)'"': input = input.Slice(2); output[0] = (byte)'\"'; output = output.Slice(1); break; case (byte)'\\': input = input.Slice(2); output[0] = (byte)'\\'; output = output.Slice(1); break; case (byte)'/': input = input.Slice(2); output[0] = (byte)'/'; output = output.Slice(1); break; case (byte)'b': input = input.Slice(2); output[0] = (byte)'\b'; output = output.Slice(1); break; case (byte)'f': input = input.Slice(2); output[0] = (byte)'\f'; output = output.Slice(1); break; case (byte)'n': input = input.Slice(2); output[0] = (byte)'\n'; output = output.Slice(1); break; case (byte)'r': input = input.Slice(2); output[0] = (byte)'\r'; output = output.Slice(1); break; case (byte)'t': input = input.Slice(2); output[0] = (byte)'\t'; output = output.Slice(1); break; case (byte)'u': int c = (StringUtils.GetHexDigit(input[2]) << 12) + (StringUtils.GetHexDigit(input[3]) << 8) + (StringUtils.GetHexDigit(input[4]) << 4) + StringUtils.GetHexDigit(input[5]); input = input.Slice(6); int len = GetUtf8Bytes(c, output); output = output.Slice(len); break; }
152       Объявляет — int escapeIdx = input.IndexOf((byte)'\\');
153       Если escapeIdx == -1
155         Вызывает Debug.Assert(input.Length == output.Length)
156         Вызывает input.CopyTo(output)
157         Возвращает result
160       Вызывает input.Slice(0, escapeIdx).CopyTo(output)
161       Записывает в input значение input.Slice(escapeIdx)
162       Записывает в output значение output.Slice(escapeIdx)
167 Возвращает span
```

<a id="sym-10842"></a>

## GetUtf8Bytes

Source/Programs/Shared/EpicGames.Core/JsonExtensions.cs, строка 170 · method

```
GetUtf8Bytes(int c, Span<byte> output)
```

AST · строки 170–198

```
172 Если c <= 0x7f
174   Записывает в output[0] значение (byte)c
175   Возвращает 1
177 Иначе
177   Если c <= 0x7ff
179     Записывает в output[0] значение (byte)(0b11000000 | (c >> 6))
180     Записывает в output[1] значение (byte)(0b10000000 | (c & 0x1f))
181     Возвращает 2
183   Иначе
183     Если c <= 0xffff
185       Записывает в output[0] значение (byte)(0b11100000 | (c >> 12))
186       Записывает в output[1] значение (byte)(0b10000000 | ((c >> 6) & 0x1f))
187       Записывает в output[2] значение (byte)(0b10000000 | (c & 0x1f))
188       Возвращает 3
191     Иначе
192       Записывает в output[0] значение (byte)(0b11110000 | (c >> 18))
193       Записывает в output[1] значение (byte)(0b10000000 | ((c >> 12) & 0x1f))
194       Записывает в output[2] значение (byte)(0b10000000 | ((c >> 6) & 0x1f))
195       Записывает в output[3] значение (byte)(0b10000000 | (c & 0x1f))
196       Возвращает 4
```

<a id="sym-10843"></a>

## GetUtf8ByteCount

Source/Programs/Shared/EpicGames.Core/JsonExtensions.cs, строка 200 · method

```
GetUtf8ByteCount(int c)
```

AST · строки 200–218

```
202 Если c <= 0x7f
204   Возвращает 1
206 Иначе
206   Если c <= 0x7ff
208     Возвращает 2
210   Иначе
210     Если c <= 0xffff
212       Возвращает 3
215     Иначе
216       Возвращает 4
```

<a id="sym-10844"></a>

## JsonDiscriminatorAttribute

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 26 · method

```
JsonDiscriminatorAttribute(string name)
```

Границы Ctags · строки 26–29

```
28 Записывает в Name значение name
```

<a id="sym-10845"></a>

## JsonKnownTypesAttribute

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 47 · method

```
JsonKnownTypesAttribute(params Type[] types)
```

Границы Ctags · строки 47–50

```
49 Записывает в Types значение types
```

<a id="sym-10846"></a>

## JsonKnownTypesConverter

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 77 · method

```
JsonKnownTypesConverter(IEnumerable<Type> knownTypes)
```

Границы Ctags · строки 77–93

```
79 Записывает в _discriminatorToType значение new Dictionary<string, Type>(StringComparer.OrdinalIgnoreCase)
80 Перебор — foreach (Type knownType in knownTypes)
82   Если !typeof(T).IsAssignableFrom(knownType)
84     Выбрасывает исключение — throw new InvalidOperationException($"{knownType} is not derived from {typeof(T)}");
86   Перебор — foreach (JsonDiscriminatorAttribute discriminatorAttribute in knownType.GetCustomAttributes(typeof(JsonDiscriminatorAttribute), true).OfType<JsonDiscriminatorAttribute>())
88     Вызывает _discriminatorToType.Add(discriminatorAttribute.Name, knownType)
92 Записывает в _typeToDiscriminator значение _discriminatorToType.ToDictionary(x => x.Value, x => JsonEncodedText.Encode(x.Key))
```

<a id="sym-10847"></a>

## CanConvert

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 100 · method

```
CanConvert(Type typeToConvert)
```

AST · строки 100–103

```
102 Возвращает typeToConvert == typeof(T) || _typeToDiscriminator.ContainsKey(typeToConvert)
```

<a id="sym-10848"></a>

## Read

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 112 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 112–132

```
114 Область использования — using (JsonDocument document = JsonDocument.ParseValue(ref reader))
116   Объявляет — JsonElement element;
117   Если !TryGetPropertyRespectingCase(document.RootElement, TypePropertyName, options, out element)
119     Выбрасывает исключение — throw new JsonException($"Missing '{TypePropertyName}' field for serializing {typeToConvert.Name}");
122   Объявляет — Type? targetType;
123   Если !_discriminatorToType.TryGetValue(element.GetString()!, out targetType)
125     Выбрасывает исключение — throw new JsonException($"Invalid '{TypePropertyName}' field ('{element.GetString()}') for serializing {typeToConvert.Name}");
128   Объявляет — string text = document.RootElement.GetRawText();
129   Объявляет — T result = (T)JsonSerializer.Deserialize(text, targetType, options)!;
130   Возвращает result
```

<a id="sym-10849"></a>

## TryGetPropertyRespectingCase

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 142 · method

```
TryGetPropertyRespectingCase(JsonElement element, string propertyName, JsonSerializerOptions options, out JsonElement outElement)
```

AST · строки 142–165

```
144 Объявляет — JsonElement newElement;
145 Если element.TryGetProperty(propertyName, out newElement)
147   Записывает в outElement значение newElement
148   Возвращает true
151 Если options.PropertyNameCaseInsensitive
153   Перебор — foreach (JsonProperty property in element.EnumerateObject())
155     Если String.Equals(property.Name, propertyName, StringComparison.OrdinalIgnoreCase)
157       Записывает в outElement значение property.Value
158       Возвращает true
163 Записывает в outElement значение new JsonElement()
164 Возвращает false
```

<a id="sym-10850"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 173 · method

```
Write(Utf8JsonWriter writer, T value, JsonSerializerOptions options)
```

AST · строки 173–197

```
175 Если value == null
177   Вызывает writer.WriteNullValue()
180 Иначе
181   Объявляет — Type valueType = value.GetType();
183   Вызывает writer.WriteStartObject()
184   Вызывает writer.WriteString(options.PropertyNamingPolicy?.ConvertName(TypePropertyName) ?? TypePropertyName, _typeToDiscriminator[valueType])
186   Объявляет — byte[] bytes = JsonSerializer.SerializeToUtf8Bytes(value, valueType, options);
187   Область использования — using (JsonDocument document = JsonDocument.Parse(bytes))
189     Перебор — foreach (JsonProperty property in document.RootElement.EnumerateObject())
191       Вызывает property.WriteTo(writer)
195   Вызывает writer.WriteEndObject()
```

<a id="sym-10851"></a>

## CanConvert

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 210 · method

```
CanConvert(Type typeToConvert)
```

AST · строки 210–214

```
212 Объявляет — object[] attributes = typeToConvert.GetCustomAttributes(typeof(JsonKnownTypesAttribute), false);
213 Возвращает attributes.Length > 0
```

<a id="sym-10852"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Core/JsonKnownTypes.cs, строка 222 · method

```
CreateConverter(Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 222–227

```
224 Объявляет — object[] attributes = typeToConvert.GetCustomAttributes(typeof(JsonKnownTypesAttribute), false);
225 Объявляет — Type genericType = typeof(JsonKnownTypesConverter<>).MakeGenericType(typeToConvert);
226 Возвращает (JsonConverter)Activator.CreateInstance(genericType, attributes.SelectMany(x => ((JsonKnownTypesAttribute)x).Types))!
```

<a id="sym-10853"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 34 · method

```
TryGetValue(this OrderedDictionary dictionary, object key, [NotNullWhen(true)] out object? value)
```

AST · строки 34–43

```
36 Если dictionary.Contains(key)
38   Записывает в value значение dictionary[key]!
39   Возвращает true
41 Записывает в value значение null
42 Возвращает false
```

<a id="sym-10854"></a>

## CreateDeepCopy

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 79 · method

```
CreateDeepCopy(this OrderedDictionary dictionary)
```

AST · строки 79–87

```
81 Объявляет — OrderedDictionary copy = new(StringComparer.InvariantCultureIgnoreCase);
82 Перебор — foreach (DictionaryEntry entry in dictionary)
84   Вызывает copy.Add(entry.Key, DeepCopyHelper(entry.Value))
86 Возвращает copy
```

<a id="sym-10855"></a>

## JsonObject

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 100 · method

```
JsonObject()
```

Границы Ctags · строки 100–103

```
102 Записывает в _rawOrderedObject значение new OrderedDictionary(StringComparer.InvariantCultureIgnoreCase)
```

<a id="sym-10856"></a>

## JsonObject

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 110 · method

```
JsonObject(OrderedDictionary inRawObject, bool createCopy)
```

Границы Ctags · строки 110–120

```
112 Если createCopy
114   Записывает в _rawOrderedObject значение inRawObject.CreateDeepCopy()
117 Иначе
118   Записывает в _rawOrderedObject значение inRawObject
```

<a id="sym-10857"></a>

## JsonObject

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 126 · method

```
JsonObject(JsonElement element)
```

Границы Ctags · строки 126–133

```
128 Записывает в _rawOrderedObject значение new OrderedDictionary(StringComparer.InvariantCultureIgnoreCase)
129 Перебор — foreach (JsonProperty property in element.EnumerateObject())
131   Записывает в _rawOrderedObject[property.Name] значение ParseElement(property.Value)
```

<a id="sym-10858"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 171 · method

```
GetHashCode()
```

AST · строки 171–174

```
173 Возвращает HashCode.Combine(_rawOrderedObject)
```

<a id="sym-10859"></a>

## ParseElement

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 181 · method

```
ParseElement(JsonElement element)
```

AST · строки 181–216

```
183 Выбор ветви — switch (element.ValueKind)
184   Операция — { case JsonValueKind.Array: { int len = element.GetArrayLength(); object?[] elementArray = new object[len]; int index = 0; foreach (JsonElement x in element.EnumerateArray()) { elementArray[index++] = ParseElement(x); } return elementArray; } case JsonValueKind.Number: return element.GetDouble(); case JsonValueKind.Object: OrderedDictionary dictionary = new(StringComparer.InvariantCultureIgnoreCase); foreach (JsonProperty property in element.EnumerateObject()) { dictionary.Add(property.Name, ParseElement(property.Value)); } return dictionary; case JsonValueKind.String: return element.GetString(); case JsonValueKind.False: return false; case JsonValueKind.True: return true; case JsonValueKind.Null: return null; default: throw new NotImplementedException(); }
```

<a id="sym-10860"></a>

## ToSystemJsonObject

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 248 · method

```
ToSystemJsonObject()
```

AST · строки 248–256

```
250 Объявляет — SystemJsonObject returnObject = [];
251 Перебор — foreach (DictionaryEntry entry in _rawOrderedObject)
253   Вызывает returnObject.Add((string)entry.Key, ToJsonNode(entry.Value))
255 Возвращает returnObject
```

<a id="sym-10861"></a>

## ParseUtf8File

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 258 · method

```
ParseUtf8File(string path)
```

AST · строки 258–289

```
260 Объявляет — using FileStream fs = new(path, FileMode.Open, FileAccess.Read, FileShare.Read, bufferSize: 1, FileOptions.SequentialScan);
262 Объявляет — int len = checked((int)fs.Length);
263 Объявляет — byte[] buf = len <= 128 * 1024 ? new byte[len] : ArrayPool<byte>.Shared.Rent(len);
264 Защищённый блок — try
266   Вызывает fs.ReadExactly(buf.AsSpan(0, len))
267   Объявляет — int off = (len >= 3 && buf[0] == 0xEF && buf[1] == 0xBB && buf[2] == 0xBF) ? 3 : 0;
269   Защищённый блок — try
271     Возвращает JsonDocument.Parse(new ReadOnlyMemory<byte>(buf, off, len - off), new() { AllowTrailingCommas = true, CommentHandling = JsonCommentHandling.Skip })
273     Обработчик исключения — catch (JsonException)
275       Выбрасывает исключение — throw;
277     Обработчик исключения — catch (Exception ex)
279       Выбрасывает исключение — throw new JsonException($"Unable to parse {path}: {ex.Message}", path, null, null, ex);
282 finally
284   Если buf.Length > 128 * 1024
286     Вызывает ArrayPool<byte>.Shared.Return(buf)
```

<a id="sym-10862"></a>

## Read

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 295 · method

```
Read(FileReference file)
```

AST · строки 295–306

```
297 Объявляет — JsonDocument doc = ParseUtf8File(file.FullName);
298 Защищённый блок — try
300   Возвращает new JsonObject(doc.RootElement)
302   Обработчик исключения — catch (Exception ex)
304     Выбрасывает исключение — throw new JsonException($"Unable to parse {file}: {ex.Message}", file.FullName, null, null, ex);
```

<a id="sym-10863"></a>

## TryRead

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 314 · method

```
TryRead(FileReference fileName, [NotNullWhen(true)] out JsonObject? result)
```

AST · строки 314–333

```
316 Записывает в result значение null
318 Если !FileReference.Exists(fileName)
320   Возвращает false
323 Защищённый блок — try
325   Объявляет — JsonDocument doc = ParseUtf8File(fileName.FullName);
326   Записывает в result значение new JsonObject(doc.RootElement)
327   Возвращает true
329   Обработчик исключения — catch (Exception)
331     Возвращает false
```

<a id="sym-10864"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 340 · method

```
Parse(string text)
```

AST · строки 340–355

```
342 Защищённый блок — try
344   Объявляет — JsonDocument document = JsonDocument.Parse(text, new JsonDocumentOptions { AllowTrailingCommas = true });
345   Возвращает new JsonObject(document.RootElement)
347   Обработчик исключения — catch (JsonException)
349     Выбрасывает исключение — throw;
351   Обработчик исключения — catch (Exception ex)
353     Выбрасывает исключение — throw new JsonException($"Failed to parse json text '{text}'. {ex.Message}", ex);
```

<a id="sym-10865"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 363 · method

```
TryParse(string text, [NotNullWhen(true)] out JsonObject? result)
```

AST · строки 363–375

```
365 Защищённый блок — try
367   Записывает в result значение Parse(text)
368   Возвращает true
370   Обработчик исключения — catch (Exception)
372     Записывает в result значение null
373     Возвращает false
```

<a id="sym-10866"></a>

## GetStringField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 387 · method

```
GetStringField(string fieldName)
```

AST · строки 387–395

```
389 Объявляет — string? stringValue;
390 Если !TryGetStringField(fieldName, out stringValue)
392   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
394 Возвращает stringValue
```

<a id="sym-10867"></a>

## TryGetStringField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 403 · method

```
TryGetStringField(string fieldName, [NotNullWhen(true)] out string? result)
```

AST · строки 403–416

```
405 Объявляет — object? rawValue;
406 Если _rawOrderedObject.TryGetValue(fieldName, out rawValue) && (rawValue is string strValue)
408   Записывает в result значение strValue
409   Возвращает true
412 Иначе
413   Записывает в result значение null
414   Возвращает false
```

<a id="sym-10868"></a>

## GetStringArrayField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 423 · method

```
GetStringArrayField(string fieldName)
```

AST · строки 423–431

```
425 Объявляет — string[]? stringValues;
426 Если !TryGetStringArrayField(fieldName, out stringValues)
428   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
430 Возвращает stringValues
```

<a id="sym-10869"></a>

## TryGetStringArrayField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 439 · method

```
TryGetStringArrayField(string fieldName, [NotNullWhen(true)] out string[]? result)
```

AST · строки 439–452

```
441 Объявляет — object? rawValue;
442 Если _rawOrderedObject.TryGetValue(fieldName, out rawValue) && (rawValue is IEnumerable<object> enumValue) && enumValue.All(x => x is string)
444   Записывает в result значение [.. enumValue.Select(x => (string)x)]
445   Возвращает true
448 Иначе
449   Записывает в result значение null
450   Возвращает false
```

<a id="sym-10870"></a>

## GetBoolField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 459 · method

```
GetBoolField(string fieldName)
```

AST · строки 459–467

```
461 Объявляет — bool boolValue;
462 Если !TryGetBoolField(fieldName, out boolValue)
464   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
466 Возвращает boolValue
```

<a id="sym-10871"></a>

## TryGetBoolField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 475 · method

```
TryGetBoolField(string fieldName, out bool result)
```

AST · строки 475–488

```
477 Объявляет — object? rawValue;
478 Если _rawOrderedObject.TryGetValue(fieldName, out rawValue) && (rawValue is bool boolValue)
480   Записывает в result значение boolValue
481   Возвращает true
484 Иначе
485   Записывает в result значение false
486   Возвращает false
```

<a id="sym-10872"></a>

## GetIntegerField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 495 · method

```
GetIntegerField(string fieldName)
```

AST · строки 495–503

```
497 Объявляет — int integerValue;
498 Если !TryGetIntegerField(fieldName, out integerValue)
500   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
502 Возвращает integerValue
```

<a id="sym-10873"></a>

## TryGetIntegerField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 511 · method

```
TryGetIntegerField(string fieldName, out int result)
```

AST · строки 511–520

```
513 Объявляет — object? rawValue;
514 Если !_rawOrderedObject.TryGetValue(fieldName, out rawValue) || !Int32.TryParse(rawValue?.ToString(), out result)
516   Записывает в result значение 0
517   Возвращает false
519 Возвращает true
```

<a id="sym-10874"></a>

## TryGetUnsignedIntegerField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 528 · method

```
TryGetUnsignedIntegerField(string fieldName, out uint result)
```

AST · строки 528–537

```
530 Объявляет — object? rawValue;
531 Если !_rawOrderedObject.TryGetValue(fieldName, out rawValue) || !UInt32.TryParse(rawValue?.ToString(), out result)
533   Записывает в result значение 0
534   Возвращает false
536 Возвращает true
```

<a id="sym-10875"></a>

## GetDoubleField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 544 · method

```
GetDoubleField(string fieldName)
```

AST · строки 544–552

```
546 Объявляет — double doubleValue;
547 Если !TryGetDoubleField(fieldName, out doubleValue)
549   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
551 Возвращает doubleValue
```

<a id="sym-10876"></a>

## TryGetDoubleField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 560 · method

```
TryGetDoubleField(string fieldName, out double result)
```

AST · строки 560–569

```
562 Объявляет — object? rawValue;
563 Если !_rawOrderedObject.TryGetValue(fieldName, out rawValue) || !Double.TryParse(rawValue?.ToString(), out result)
565   Записывает в result значение 0.0
566   Возвращает false
568 Возвращает true
```

<a id="sym-10877"></a>

## GetObjectField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 668 · method

```
GetObjectField(string fieldName)
```

AST · строки 668–676

```
670 Объявляет — JsonObject? result;
671 Если !TryGetObjectField(fieldName, out result)
673   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
675 Возвращает result
```

<a id="sym-10878"></a>

## TryGetObjectField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 684 · method

```
TryGetObjectField(string fieldName, [NotNullWhen(true)] out JsonObject? result)
```

AST · строки 684–697

```
686 Объявляет — object? rawValue;
687 Если _rawOrderedObject.TryGetValue(fieldName, out rawValue) && (rawValue is OrderedDictionary orderedDictValue)
689   Записывает в result значение new JsonObject(orderedDictValue, false)
690   Возвращает true
693 Иначе
694   Записывает в result значение null
695   Возвращает false
```

<a id="sym-10879"></a>

## GetObjectArrayField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 704 · method

```
GetObjectArrayField(string fieldName)
```

AST · строки 704–712

```
706 Объявляет — JsonObject[]? result;
707 Если !TryGetObjectArrayField(fieldName, out result)
709   Выбрасывает исключение — throw new JsonException($"Missing or invalid '{fieldName}' field");
711 Возвращает result
```

<a id="sym-10880"></a>

## TryGetObjectArrayField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 720 · method

```
TryGetObjectArrayField(string fieldName, [NotNullWhen(true)] out JsonObject[]? result)
```

AST · строки 720–733

```
722 Объявляет — object? rawValue;
723 Если _rawOrderedObject.TryGetValue(fieldName, out rawValue) && (rawValue is IEnumerable<object> enumValue) && enumValue.All(x => x is OrderedDictionary)
725   Записывает в result значение [.. enumValue.Select(x => new JsonObject((OrderedDictionary)x, false))]
726   Возвращает true
729 Иначе
730   Записывает в result значение null
731   Возвращает false
```

<a id="sym-10881"></a>

## ContainsField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 740 · method

```
ContainsField(string fieldName)
```

AST · строки 740–743

```
742 Возвращает _rawOrderedObject.Contains(fieldName)
```

<a id="sym-10882"></a>

## RemoveField

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 749 · method

```
RemoveField(string fieldName)
```

AST · строки 749–759

```
751 Если String.IsNullOrEmpty(fieldName)
753   Завершает вызов без значения
755 Если ContainsField(fieldName)
757   Вызывает _rawOrderedObject.Remove(fieldName)
```

<a id="sym-10883"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 766 · method

```
AddOrSetFieldValue(string fieldName, int value)
```

AST · строки 766–773

```
768 Если String.IsNullOrEmpty(fieldName)
770   Завершает вызов без значения
772 Записывает в _rawOrderedObject[fieldName] значение Convert.ToDouble(value)
```

<a id="sym-10884"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 780 · method

```
AddOrSetFieldValue(string fieldName, uint value)
```

AST · строки 780–787

```
782 Если String.IsNullOrEmpty(fieldName)
784   Завершает вызов без значения
786 Записывает в _rawOrderedObject[fieldName] значение Convert.ToDouble(value)
```

<a id="sym-10885"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 794 · method

```
AddOrSetFieldValue(string fieldName, double value)
```

AST · строки 794–801

```
796 Если String.IsNullOrEmpty(fieldName)
798   Завершает вызов без значения
800 Записывает в _rawOrderedObject[fieldName] значение value
```

<a id="sym-10886"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 808 · method

```
AddOrSetFieldValue(string fieldName, bool value)
```

AST · строки 808–815

```
810 Если String.IsNullOrEmpty(fieldName)
812   Завершает вызов без значения
814 Записывает в _rawOrderedObject[fieldName] значение value
```

<a id="sym-10887"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 823 · method

```
AddOrSetFieldValue(string fieldName, string? value)
```

AST · строки 823–832

```
825 Если String.IsNullOrEmpty(fieldName)
827   Завершает вызов без значения
830 Обновляет value операцией ??= с ""
831 Записывает в _rawOrderedObject[fieldName] значение value
```

<a id="sym-10888"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 854 · method

```
AddOrSetFieldValue(string fieldName, JsonObject? value)
```

AST · строки 854–862

```
856 Если String.IsNullOrEmpty(fieldName)
858   Завершает вызов без значения
861 Записывает в _rawOrderedObject[fieldName] значение value?._rawOrderedObject.CreateDeepCopy()
```

<a id="sym-10889"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 869 · method

```
AddOrSetFieldValue(string fieldName, string?[]? value)
```

AST · строки 869–883

```
871 Если String.IsNullOrEmpty(fieldName)
873   Завершает вызов без значения
875 Если value is null
877   Записывает в _rawOrderedObject[fieldName] значение value
878   Завершает вызов без значения
881 Объявляет — string[] stringArray = [.. value.Select(x => x ?? "")];
882 Записывает в _rawOrderedObject[fieldName] значение stringArray
```

<a id="sym-10890"></a>

## AddOrSetFieldValue

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 890 · method

```
AddOrSetFieldValue(string fieldName, JsonObject[]? value)
```

AST · строки 890–907

```
892 Если String.IsNullOrEmpty(fieldName)
894   Завершает вызов без значения
896 Если value is null
898   Записывает в _rawOrderedObject[fieldName] значение null
899   Завершает вызов без значения
901 Объявляет — List<OrderedDictionary?> objList = [];
902 Перебор — foreach (JsonObject? obj in value)
904   Вызывает objList.Add(obj?._rawOrderedObject.CreateDeepCopy())
906 Записывает в _rawOrderedObject[fieldName] значение objList.ToArray()
```

<a id="sym-10891"></a>

## ToJsonString

Source/Programs/Shared/EpicGames.Core/JsonObject.cs, строка 935 · method

```
ToJsonString()
```

AST · строки 935–965

```
937 Объявляет — SystemJsonObject jsonObjectToWrite = ToSystemJsonObject();
938 Объявляет — JsonWriterOptions options = new();
939 Записывает в options.Indented значение true
944 Записывает в options.Encoder значение JavaScriptEncoder.UnsafeRelaxedJsonEscaping
945 Объявляет — using MemoryStream jsonMemoryStream = new();
946 Область использования — using (Utf8JsonWriter writer = new(jsonMemoryStream, options))
948   Вызывает jsonObjectToWrite.WriteTo(writer)
949   Вызывает writer.Flush()
952 Объявляет — string jsonString = Encoding.UTF8.GetString(jsonMemoryStream.ToArray());
953 Объявляет — string[] lines = jsonString.Split([Environment.NewLine], StringSplitOptions.None);
954 Объявляет — StringBuilder jsonStringBuilder = new();
955 Перебор — foreach (string line in lines)
958   Объявляет — int numLeadingSpaces = line.TakeWhile(x => x == ' ').Count();
959   Объявляет — int numLeadingTabs = numLeadingSpaces / 2;
960   Вызывает jsonStringBuilder.Append('\t', numLeadingTabs)
961   Вызывает jsonStringBuilder.AppendLine(line.Substring(numLeadingSpaces))
964 Возвращает jsonStringBuilder.ToString()
```

<a id="sym-10892"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 16 · method

```
WriteStartObject()
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteStartObject()"/>
```

<a id="sym-10893"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 19 · method

```
WriteStartObject(string name)
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteStartObject(String)"/>
```

<a id="sym-10894"></a>

## WriteEndObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 22 · method

```
WriteEndObject()
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteEndObject()"/>
```

<a id="sym-10895"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 25 · method

```
WriteStartArray()
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteStartArray()"/>
```

<a id="sym-10896"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 28 · method

```
WriteStartArray(string name)
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteStartArray(String)"/>
```

<a id="sym-10897"></a>

## WriteEndArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 31 · method

```
WriteEndArray()
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteEndObject()"/>
```

<a id="sym-10898"></a>

## WriteBoolean

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 34 · method

```
WriteBoolean(string name, bool value)
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteBoolean(String, Boolean)"/>
```

<a id="sym-10899"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 37 · method

```
WriteString(string key, string value)
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteString(String, String)"/>
```

<a id="sym-10900"></a>

## WriteStringValue

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 40 · method

```
WriteStringValue(string name)
```

Комментарий исходника

```
<inheritdoc cref="Utf8JsonWriter.WriteStringValue(String)"/>
```

<a id="sym-10901"></a>

## WriteType

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 46 · method

```
WriteType(JsonSchemaType type)
```

Комментарий исходника

```
<summary>
Serialize a type to JSON
</summary>
<param name="type"></param>
```

<a id="sym-10902"></a>

## WriteBoolean

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 62 · method

```
WriteBoolean(string name, bool value)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-10903"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 65 · method

```
WriteString(string key, string value)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-10904"></a>

## WriteStringValue

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 68 · method

```
WriteStringValue(string name)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-10905"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 71 · method

```
WriteStartObject()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-10906"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 74 · method

```
WriteStartObject(string name)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-10907"></a>

## WriteEndObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 77 · method

```
WriteEndObject()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-10908"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 80 · method

```
WriteStartArray()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-10909"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 83 · method

```
WriteStartArray(string name)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-10910"></a>

## WriteEndArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 86 · method

```
WriteEndArray()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-10911"></a>

## WriteType

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 89 · method

```
WriteType(JsonSchemaType type)
```

AST · строки 89–103

```
91 Если type is not JsonSchemaPrimitiveType
93   Вызывает TypeRefCount.TryGetValue(type, out int refCount)
94   Если refCount < 2
96     Записывает в TypeRefCount[type] значение ++refCount
98   Если refCount < 2
100     Вызывает type.Write(this)
```

<a id="sym-10912"></a>

## JsonSchemaWriter

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 126 · method

```
JsonSchemaWriter(Utf8JsonWriter writer, Dictionary<JsonSchemaType, string> typeToDefinition)
```

Границы Ctags · строки 126–130

```
128 Записывает в _jsonWriter значение writer
129 Записывает в _typeToDefinition значение typeToDefinition
```

<a id="sym-10913"></a>

## WriteBoolean

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 133 · method

```
WriteBoolean(string name, bool value)
```

AST · строки 133–133

```
133 Результат выражения — _jsonWriter.WriteBoolean(name, value)
```

<a id="sym-10914"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 136 · method

```
WriteString(string key, string value)
```

AST · строки 136–136

```
136 Результат выражения — _jsonWriter.WriteString(key, value)
```

<a id="sym-10915"></a>

## WriteStringValue

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 139 · method

```
WriteStringValue(string name)
```

AST · строки 139–139

```
139 Результат выражения — _jsonWriter.WriteStringValue(name)
```

<a id="sym-10916"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 142 · method

```
WriteStartObject()
```

AST · строки 142–142

```
142 Результат выражения — _jsonWriter.WriteStartObject()
```

<a id="sym-10917"></a>

## WriteStartObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 145 · method

```
WriteStartObject(string name)
```

AST · строки 145–145

```
145 Результат выражения — _jsonWriter.WriteStartObject(name)
```

<a id="sym-10918"></a>

## WriteEndObject

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 148 · method

```
WriteEndObject()
```

AST · строки 148–148

```
148 Результат выражения — _jsonWriter.WriteEndObject()
```

<a id="sym-10919"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 151 · method

```
WriteStartArray()
```

AST · строки 151–151

```
151 Результат выражения — _jsonWriter.WriteStartArray()
```

<a id="sym-10920"></a>

## WriteStartArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 154 · method

```
WriteStartArray(string name)
```

AST · строки 154–154

```
154 Результат выражения — _jsonWriter.WriteStartArray(name)
```

<a id="sym-10921"></a>

## WriteEndArray

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 157 · method

```
WriteEndArray()
```

AST · строки 157–157

```
157 Результат выражения — _jsonWriter.WriteEndArray()
```

<a id="sym-10922"></a>

## WriteType

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 163 · method

```
WriteType(JsonSchemaType type)
```

AST · строки 163–173

```
165 Если _typeToDefinition.TryGetValue(type, out string? definition)
167   Вызывает _jsonWriter.WriteString("$ref", $"#/definitions/{definition}")
170 Иначе
171   Вызывает type.Write(this)
```

<a id="sym-10923"></a>

## JsonSchema

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 191 · method

```
JsonSchema(string? id, JsonSchemaType rootType)
```

Границы Ctags · строки 191–195

```
193 Записывает в Id значение id
194 Записывает в RootType значение rootType
```

<a id="sym-10924"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 201 · method

```
Write(Utf8JsonWriter writer)
```

AST · строки 201–250

```
204 Объявляет — JsonTypeRefCollector refCollector = new();
205 Вызывает refCollector.WriteType(RootType)
208 Объявляет — HashSet<string> definitionNames = [];
209 Объявляет — Dictionary<JsonSchemaType, string> typeToDefinition = [];
210 Перебор — foreach ((JsonSchemaType type, int refCount) in refCollector.TypeRefCount)
212   Если refCount > 1
214     Объявляет — string baseName = type.Name ?? "unnamed";
216     Объявляет — string name = baseName;
217     Цикл — for (int idx = 1; !definitionNames.Add(name); idx++)
219       Записывает в name значение $"{baseName}{idx}"
222     Записывает в typeToDefinition[type] значение name
227 Вызывает writer.WriteStartObject()
228 Вызывает writer.WriteString("$schema", "http://json-schema.org/draft-04/schema#")
229 Если Id != null
231   Вызывает writer.WriteString("$id", Id)
234 Объявляет — JsonSchemaWriter schemaWriter = new(writer, typeToDefinition);
235 Вызывает RootType.Write(schemaWriter)
237 Если typeToDefinition.Count > 0
239   Вызывает writer.WriteStartObject("definitions")
240   Перебор — foreach ((JsonSchemaType type, string refName) in typeToDefinition)
242     Вызывает writer.WriteStartObject(refName)
243     Вызывает type.Write(schemaWriter)
244     Вызывает writer.WriteEndObject()
246   Вызывает writer.WriteEndObject()
249 Вызывает writer.WriteEndObject()
```

<a id="sym-10925"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 256 · method

```
Write(Stream stream)
```

AST · строки 256–262

```
258 Область использования — using (Utf8JsonWriter writer = new(stream, new JsonWriterOptions { Indented = true }))
260   Вызывает Write(writer)
```

<a id="sym-10926"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 268 · method

```
Write(FileReference file)
```

AST · строки 268–274

```
270 Область использования — using (FileStream stream = FileReference.Open(file, FileMode.Create))
272   Вызывает Write(stream)
```

<a id="sym-10927"></a>

## FromType

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 282 · method

```
FromType(Type type, XmlDocReader? xmlDocReader)
```

AST · строки 282–286

```
284 Объявляет — JsonSchemaFactory factory = new(xmlDocReader);
285 Возвращает factory.CreateSchema(type)
```

<a id="sym-10928"></a>

## CreateSchema

Source/Programs/Shared/EpicGames.Core/JsonSchema.cs, строка 291 · method

```
CreateSchema(Type type, XmlDocReader? xmlDocReader)
```

AST · строки 291–295

```
293 Объявляет — JsonSchemaFactory factory = new(xmlDocReader);
294 Возвращает factory.CreateSchema(type)
```

<a id="sym-10929"></a>

## JsonSchemaAttribute

Source/Programs/Shared/EpicGames.Core/JsonSchemaAttributes.cs, строка 22 · method

```
JsonSchemaAttribute(string id)
```

Границы Ctags · строки 22–25

```
24 Записывает в Id значение id
```

<a id="sym-10930"></a>

## JsonSchemaCatalogAttribute

Source/Programs/Shared/EpicGames.Core/JsonSchemaAttributes.cs, строка 56 · method

```
JsonSchemaCatalogAttribute(string name, string description, string? fileMatch)
```

Границы Ctags · строки 56–60

```
59 Пустое тело функции.
```

<a id="sym-10931"></a>

## JsonSchemaCatalogAttribute

Source/Programs/Shared/EpicGames.Core/JsonSchemaAttributes.cs, строка 68 · method

```
JsonSchemaCatalogAttribute(string name, string description, string[]? fileMatch)
```

Границы Ctags · строки 68–73

```
70 Записывает в Name значение name
71 Записывает в Description значение description
72 Записывает в FileMatch значение fileMatch
```

<a id="sym-10932"></a>

## CreateSchema

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 36 · method

```
CreateSchema(Type type)
```

AST · строки 36–40

```
38 Объявляет — JsonSchemaAttribute? schemaAttribute = type.GetCustomAttribute<JsonSchemaAttribute>();
39 Возвращает new JsonSchema(schemaAttribute?.Id, CreateSchemaType(type))
```

<a id="sym-10933"></a>

## CreateSchemaType

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 45 · method

```
CreateSchemaType(PropertyInfo propertyInfo)
```

AST · строки 45–57

```
47 Если propertyInfo.GetCustomAttribute<JsonSchemaAnyAttribute>() != null
49   Возвращает new JsonSchemaAny()
51 Если propertyInfo.GetCustomAttribute<JsonSchemaStringAttribute>() != null
53   Возвращает new JsonSchemaString()
56 Возвращает CreateSchemaType(propertyInfo.PropertyType)
```

<a id="sym-10934"></a>

## CreateSchemaType

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 62 · method

```
CreateSchemaType(Type type)
```

AST · строки 62–165

```
64 Выбор ветви — switch (Type.GetTypeCode(type))
65   Операция — { case TypeCode.Boolean: return new JsonSchemaBoolean(); case TypeCode.Byte: case TypeCode.SByte: case TypeCode.Int16: case TypeCode.UInt16: case TypeCode.Int32: case TypeCode.UInt32: case TypeCode.Int64: case TypeCode.UInt64: if (type.IsEnum) { return CreateEnumSchemaType(type); } else { return new JsonSchemaInteger(); } case TypeCode.Single: case TypeCode.Double: return new JsonSchemaNumber(); case TypeCode.String: return new JsonSchemaString(); }
91 Объявляет — JsonSchemaTypeAttribute? attribute = type.GetCustomAttribute<JsonSchemaTypeAttribute>();
92 Выбор ветви — switch (attribute)
93   Операция — { case JsonSchemaAnyAttribute _: return new JsonSchemaAny(); case JsonSchemaStringAttribute str: return new JsonSchemaString(str.Format); }
100 Если type.IsGenericType && type.GetGenericTypeDefinition() == typeof(Nullable<>)
102   Возвращает CreateSchemaType(type.GetGenericArguments()[0])
104 Если type == typeof(DateTime) || type == typeof(DateTimeOffset)
106   Возвращает new JsonSchemaString(JsonSchemaStringFormat.DateTime)
108 Если type == typeof(TimeSpan)
110   Возвращает new JsonSchemaString()
112 Если type == typeof(Uri)
114   Возвращает new JsonSchemaString(JsonSchemaStringFormat.Uri)
116 Если type == typeof(System.Text.Json.Nodes.JsonObject)
118   Возвращает new JsonSchemaObject()
121 Если type.IsClass
123   Если TypeCache.TryGetValue(type, out JsonSchemaType? schemaType)
125     Возвращает schemaType
128   Объявляет — Type[] interfaceTypes = type.GetInterfaces();
129   Перебор — foreach (Type interfaceType in interfaceTypes)
131     Если interfaceType.IsGenericType
133       Объявляет — Type[] arguments = interfaceType.GetGenericArguments();
134       Если interfaceType.GetGenericTypeDefinition() == typeof(IList<>)
136         Возвращает new JsonSchemaArray(CreateSchemaType(arguments[0]))
138       Если interfaceType.GetGenericTypeDefinition() == typeof(IDictionary<,>)
140         Объявляет — JsonSchemaObject obj = new();
141         Записывает в obj.AdditionalProperties значение CreateSchemaType(arguments[1])
142         Возвращает obj
147   Объявляет — JsonKnownTypesAttribute? knownTypes = type.GetCustomAttribute<JsonKnownTypesAttribute>(false);
148   Если knownTypes != null
150     Объявляет — JsonSchemaOneOf obj = new();
151     Записывает в TypeCache[type] значение obj
152     Вызывает SetOneOfProperties(obj, type, knownTypes.Types)
153     Возвращает obj
156   Иначе
157     Объявляет — JsonSchemaObject obj = new();
158     Записывает в TypeCache[type] значение obj
159     Вызывает SetObjectProperties(obj, type)
160     Возвращает obj
164 Выбрасывает исключение — throw new Exception($"Unknown type for schema generation: {type}");
```

<a id="sym-10935"></a>

## CreateEnumSchemaType

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 170 · method

```
CreateEnumSchemaType(Type type)
```

AST · строки 170–182

```
172 Объявляет — string[] names = Enum.GetNames(type);
173 Объявляет — string[] descriptions = new string[names.Length];
175 Цикл — for (int idx = 0; idx < names.Length; idx++)
177   Записывает в descriptions[idx] значение XmlDocReader?.GetDescription(type, names[idx]) ?? String.Empty
180 Объявляет — string? enumDescription = XmlDocReader?.GetDescription(type);
181 Возвращает new JsonSchemaEnum(names, descriptions) { Name = type.Name, Description = enumDescription }
```

<a id="sym-10936"></a>

## SetOneOfProperties

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 187 · method

```
SetOneOfProperties(JsonSchemaOneOf obj, Type type, Type[] knownTypes)
```

AST · строки 187–202

```
189 Записывает в obj.Name значение type.Name
191 Перебор — foreach (Type knownType in knownTypes)
193   Объявляет — JsonDiscriminatorAttribute? attribute = knownType.GetCustomAttribute<JsonDiscriminatorAttribute>();
194   Если attribute != null
196     Объявляет — JsonSchemaObject knownObject = new();
197     Вызывает knownObject.Properties.Add(new JsonSchemaProperty("type", "Type discriminator", new JsonSchemaEnum([attribute.Name], ["Identifier for the derived type"])))
198     Вызывает SetObjectProperties(knownObject, knownType)
199     Вызывает obj.Types.Add(knownObject)
```

<a id="sym-10937"></a>

## SetObjectProperties

Source/Programs/Shared/EpicGames.Core/JsonSchemaFactory.cs, строка 207 · method

```
SetObjectProperties(JsonSchemaObject obj, Type type)
```

AST · строки 207–222

```
209 Записывает в obj.Name значение type.Name
210 Записывает в obj.Description значение XmlDocReader?.GetDescription(type)
212 Объявляет — PropertyInfo[] properties = type.GetProperties(BindingFlags.Instance | BindingFlags.Public);
213 Перебор — foreach (PropertyInfo property in properties)
215   Если property.GetCustomAttribute<JsonIgnoreAttribute>() == null
217     Объявляет — string? description = XmlDocReader?.GetDescription(property);
218     Объявляет — JsonSchemaType propertyType = CreateSchemaType(property);
219     Вызывает obj.Properties.Add(new JsonSchemaProperty(property.Name, description, propertyType))
```

<a id="sym-10938"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 27 · method

```
Write(IJsonSchemaWriter writer)
```

Явное объявление · строки 27–27

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-10939"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 43 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-10940"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 54 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 54–57

```
56 Вызывает writer.WriteString("type", "boolean")
```

<a id="sym-10941"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 66 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 66–69

```
68 Вызывает writer.WriteString("type", "integer")
```

<a id="sym-10942"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 78 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 78–81

```
80 Вызывает writer.WriteString("type", "integer")
```

<a id="sym-10943"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 147 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 147–160

```
149 Вызывает writer.WriteString("type", "string")
150 Если Format != null
152   Операция — #pragma warning disable CA1308 // Normalize strings to uppercase
153   Вызывает writer.WriteString("format", Format.Value.ToString().ToLowerInvariant())
154   Операция — #pragma warning restore CA1308 // Normalize strings to uppercase
156 Если Pattern != null
158   Вызывает writer.WriteString("pattern", Pattern)
```

<a id="sym-10944"></a>

## JsonSchemaEnum

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 181 · method

```
JsonSchemaEnum(IEnumerable<string> values, IEnumerable<string> descriptions)
```

Границы Ctags · строки 181–185

```
183 Вызывает Values.AddRange(values)
184 Вызывает Descriptions.AddRange(descriptions)
```

<a id="sym-10945"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 188 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 188–196

```
190 Вызывает writer.WriteStartArray("enum")
191 Перебор — foreach (string value in Values)
193   Вызывает writer.WriteStringValue(value)
195 Вызывает writer.WriteEndArray()
```

<a id="sym-10946"></a>

## JsonSchemaArray

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 212 · method

```
JsonSchemaArray(JsonSchemaType itemType)
```

Границы Ctags · строки 212–215

```
214 Записывает в ItemType значение itemType
```

<a id="sym-10947"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 218 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 218–224

```
220 Вызывает writer.WriteString("type", "array")
221 Вызывает writer.WriteStartObject("items")
222 Вызывает writer.WriteType(ItemType)
223 Вызывает writer.WriteEndObject()
```

<a id="sym-10948"></a>

## JsonSchemaProperty

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 255 · method

```
JsonSchemaProperty(string name, string? description, JsonSchemaType type)
```

Границы Ctags · строки 255–260

```
257 Записывает в Name значение name
258 Записывает в Description значение description
259 Записывает в Type значение type
```

<a id="sym-10949"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 266 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 266–275

```
268 Вызывает writer.WriteStartObject(CamelCaseName)
269 Вызывает writer.WriteType(Type)
270 Если Description != null
272   Вызывает writer.WriteString("description", Description)
274 Вызывает writer.WriteEndObject()
```

<a id="sym-10950"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 294 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 294–317

```
296 Вызывает writer.WriteString("type", "object")
297 Если Properties.Count > 0
299   Вызывает writer.WriteStartObject("properties")
300   Перебор — foreach (JsonSchemaProperty property in Properties)
302     Вызывает property.Write(writer)
304   Вызывает writer.WriteEndObject()
307 Если AdditionalProperties == null
309   Вызывает writer.WriteBoolean("additionalProperties", false)
312 Иначе
313   Вызывает writer.WriteStartObject("additionalProperties")
314   Вызывает AdditionalProperties.Write(writer)
315   Вызывает writer.WriteEndObject()
```

<a id="sym-10951"></a>

## Write

Source/Programs/Shared/EpicGames.Core/JsonSchemaType.cs, строка 331 · method

```
Write(IJsonSchemaWriter writer)
```

AST · строки 331–341

```
333 Вызывает writer.WriteStartArray("oneOf")
334 Перебор — foreach (JsonSchemaType type in Types)
336   Вызывает writer.WriteStartObject()
337   Вызывает type.Write(writer)
338   Вызывает writer.WriteEndObject()
340 Вызывает writer.WriteEndArray()
```

<a id="sym-10952"></a>

## GetBaggageItems

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 22 · method

```
GetBaggageItems()
```

AST · строки 22–25

```
24 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-10953"></a>

## JsonTracerSpanContext

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 30 · method

```
JsonTracerSpanContext(string traceId, string spanId)
```

Границы Ctags · строки 30–34

```
32 Записывает в TraceId значение traceId
33 Записывает в SpanId значение spanId
```

<a id="sym-10954"></a>

## NextId

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 52 · method

```
NextId()
```

AST · строки 52–55

```
54 Возвращает s_processGuidStr + "." + Interlocked.Increment(ref s_nextIdCounter).ToString(CultureInfo.InvariantCulture)
```

<a id="sym-10955"></a>

## JsonTracerSpan

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 101 · method

```
JsonTracerSpan(JsonTracer jsonTracer, string operationName, DateTimeOffset startTimestamp, Dictionary<string, object>? initialTags, List<Reference>? references)
```

Границы Ctags · строки 101–128

```
103 Записывает в _tracer значение jsonTracer
104 Записывает в OperationName значение operationName
105 Записывает в StartTimestamp значение startTimestamp
107 Записывает в _tags значение initialTags == null ? [] : new Dictionary<string, object>(initialTags)
111 Записывает в _references значение references == null ? [] : [.. references]
115 Объявляет — JsonTracerSpanContext? parentContext = FindPreferredParentRef(_references);
116 Если parentContext == null
119   Записывает в _jsonTracerContext значение new JsonTracerSpanContext(NextId(), NextId())
120   Записывает в ParentId значение null
123 Иначе
125   Записывает в _jsonTracerContext значение new JsonTracerSpanContext(parentContext.TraceId, NextId())
126   Записывает в ParentId значение parentContext.SpanId
```

<a id="sym-10956"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 130 · method

```
SetTag(string key, string value)
```

AST · строки 130–130

```
130 Результат выражения — SetObjectTag(key, value)
```

<a id="sym-10957"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 131 · method

```
SetTag(string key, bool value)
```

AST · строки 131–131

```
131 Результат выражения — SetObjectTag(key, value)
```

<a id="sym-10958"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 132 · method

```
SetTag(string key, int value)
```

AST · строки 132–132

```
132 Результат выражения — SetObjectTag(key, value)
```

<a id="sym-10959"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 133 · method

```
SetTag(string key, double value)
```

AST · строки 133–133

```
133 Результат выражения — SetObjectTag(key, value)
```

<a id="sym-10960"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 135 · method

```
SetTag(BooleanTag tag, bool value)
```

AST · строки 135–139

```
137 Вызывает SetObjectTag(tag.Key, value)
138 Возвращает this
```

<a id="sym-10961"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 141 · method

```
SetTag(IntOrStringTag tag, string value)
```

AST · строки 141–145

```
143 Вызывает SetObjectTag(tag.Key, value)
144 Возвращает this
```

<a id="sym-10962"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 147 · method

```
SetTag(IntTag tag, int value)
```

AST · строки 147–151

```
149 Вызывает SetObjectTag(tag.Key, value)
150 Возвращает this
```

<a id="sym-10963"></a>

## SetTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 153 · method

```
SetTag(StringTag tag, string value)
```

AST · строки 153–157

```
155 Вызывает SetObjectTag(tag.Key, value)
156 Возвращает this
```

<a id="sym-10964"></a>

## SetObjectTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 159 · method

```
SetObjectTag(string key, object value)
```

AST · строки 159–167

```
161 Под блокировкой — lock (_lock)
163   Вызывает CheckForFinished("Setting tag [{0}:{1}] on already finished span", key, value)
164   Записывает в _tags[key] значение value
165   Возвращает this
```

<a id="sym-10965"></a>

## Log

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 169 · method

```
Log(IEnumerable<KeyValuePair<string, object>> fields)
```

AST · строки 169–169

```
169 Выбрасывает исключение — throw new NotSupportedException("Log() calls are not supported in JsonTracerSpans");
```

<a id="sym-10966"></a>

## Log

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 170 · method

```
Log(DateTimeOffset timestamp, IEnumerable<KeyValuePair<string, object>> fields)
```

AST · строки 170–170

```
170 Выбрасывает исключение — throw new NotSupportedException("Log() calls are not supported in JsonTracerSpans");
```

<a id="sym-10967"></a>

## Log

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 171 · method

```
Log(string message)
```

AST · строки 171–171

```
171 Выбрасывает исключение — throw new NotSupportedException("Log() calls are not supported in JsonTracerSpans");
```

<a id="sym-10968"></a>

## Log

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 172 · method

```
Log(DateTimeOffset timestamp, string message)
```

AST · строки 172–172

```
172 Выбрасывает исключение — throw new NotSupportedException("Log() calls are not supported in JsonTracerSpans");
```

<a id="sym-10969"></a>

## SetBaggageItem

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 174 · method

```
SetBaggageItem(string key, string value)
```

AST · строки 174–174

```
174 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-10970"></a>

## GetBaggageItem

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 175 · method

```
GetBaggageItem(string key)
```

AST · строки 175–175

```
175 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-10971"></a>

## SetOperationName

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 177 · method

```
SetOperationName(string operationName)
```

AST · строки 177–182

```
179 Вызывает CheckForFinished("Setting operationName [{0}] on already finished span", operationName)
180 Записывает в OperationName значение operationName
181 Возвращает this
```

<a id="sym-10972"></a>

## Finish

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 184 · method

```
Finish()
```

AST · строки 184–187

```
186 Вызывает Finish(DateTimeOffset.UtcNow)
```

<a id="sym-10973"></a>

## Finish

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 189 · method

```
Finish(DateTimeOffset finishTimestamp)
```

AST · строки 189–198

```
191 Под блокировкой — lock (_lock)
193   Вызывает CheckForFinished("Tried to finish already finished span")
194   Записывает в _finishTimestamp значение finishTimestamp
195   Вызывает _tracer.AppendFinishedSpan(this)
196   Записывает в _finished значение true
```

<a id="sym-10974"></a>

## FindPreferredParentRef

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 200 · method

```
FindPreferredParentRef(IList<Reference> references)
```

AST · строки 200–218

```
202 Если !references.Any()
204   Возвращает null
208 Перебор — foreach (Reference reference in references)
210   Если References.ChildOf.Equals(reference.ReferenceType, StringComparison.Ordinal)
212     Возвращает reference.Context
217 Возвращает references.First().Context
```

<a id="sym-10975"></a>

## CheckForFinished

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 220 · method

```
CheckForFinished(string format, params object[] args)
```

AST · строки 220–226

```
222 Если _finished
224   Выбрасывает исключение — throw new InvalidOperationException(String.Format(format, args));
```

<a id="sym-10976"></a>

## Reference

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 239 · method

```
Reference(JsonTracerSpanContext context, string referenceType)
```

Границы Ctags · строки 239–243

```
241 Записывает в Context значение context ?? throw new ArgumentNullException(nameof(context))
242 Записывает в ReferenceType значение referenceType ?? throw new ArgumentNullException(nameof(referenceType))
```

<a id="sym-10977"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 258 · method

```
GetHashCode()
```

AST · строки 258–264

```
260 Объявляет — int hashCode = 2083322454;
261 Записывает в hashCode значение hashCode * -1521134295 + EqualityComparer<JsonTracerSpanContext>.Default.GetHashCode(Context)
262 Записывает в hashCode значение hashCode * -1521134295 + StringComparer.Ordinal.GetHashCode(ReferenceType)
263 Возвращает hashCode
```

<a id="sym-10978"></a>

## JsonTracerSpanBuilder

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 278 · method

```
JsonTracerSpanBuilder(JsonTracer tracer, string operationName)
```

Границы Ctags · строки 278–282

```
280 Записывает в _tracer значение tracer
281 Записывает в _operationName значение operationName
```

<a id="sym-10979"></a>

## AddReference

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 304 · method

```
AddReference(string referenceType, ISpanContext? referencedContext)
```

AST · строки 304–312

```
306 Если referencedContext != null
308   Вызывает _references.Add(new JsonTracerSpan.Reference((JsonTracerSpanContext)referencedContext, referenceType))
311 Возвращает this
```

<a id="sym-10980"></a>

## IgnoreActiveSpan

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 314 · method

```
IgnoreActiveSpan()
```

AST · строки 314–318

```
316 Записывает в _ignoreActiveSpan значение true
317 Возвращает this
```

<a id="sym-10981"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 320 · method

```
WithTag(string key, string value)
```

AST · строки 320–324

```
322 Записывает в _tags[key] значение value
323 Возвращает this
```

<a id="sym-10982"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 326 · method

```
WithTag(string key, bool value)
```

AST · строки 326–330

```
328 Записывает в _tags[key] значение value
329 Возвращает this
```

<a id="sym-10983"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 332 · method

```
WithTag(string key, int value)
```

AST · строки 332–336

```
334 Записывает в _tags[key] значение value
335 Возвращает this
```

<a id="sym-10984"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 338 · method

```
WithTag(string key, double value)
```

AST · строки 338–342

```
340 Записывает в _tags[key] значение value
341 Возвращает this
```

<a id="sym-10985"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 344 · method

```
WithTag(BooleanTag tag, bool value)
```

AST · строки 344–348

```
346 Записывает в _tags[tag.Key] значение value
347 Возвращает this
```

<a id="sym-10986"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 350 · method

```
WithTag(IntOrStringTag tag, string value)
```

AST · строки 350–354

```
352 Записывает в _tags[tag.Key] значение value
353 Возвращает this
```

<a id="sym-10987"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 356 · method

```
WithTag(IntTag tag, int value)
```

AST · строки 356–360

```
358 Записывает в _tags[tag.Key] значение value
359 Возвращает this
```

<a id="sym-10988"></a>

## WithTag

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 362 · method

```
WithTag(StringTag tag, string value)
```

AST · строки 362–366

```
364 Записывает в _tags[tag.Key] значение value
365 Возвращает this
```

<a id="sym-10989"></a>

## WithStartTimestamp

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 368 · method

```
WithStartTimestamp(DateTimeOffset timestamp)
```

AST · строки 368–372

```
370 Записывает в _startTimestamp значение timestamp
371 Возвращает this
```

<a id="sym-10990"></a>

## StartActive

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 374 · method

```
StartActive()
```

AST · строки 374–377

```
376 Возвращает StartActive(true)
```

<a id="sym-10991"></a>

## StartActive

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 379 · method

```
StartActive(bool finishSpanOnDispose)
```

AST · строки 379–383

```
381 Объявляет — ISpan span = Start();
382 Возвращает _tracer.ScopeManager.Activate(span, finishSpanOnDispose)
```

<a id="sym-10992"></a>

## Start

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 385 · method

```
Start()
```

AST · строки 385–399

```
387 Если _startTimestamp == DateTimeOffset.MinValue
389   Записывает в _startTimestamp значение DateTimeOffset.UtcNow
392 Объявляет — ISpanContext? activeSpanContext = _tracer.ActiveSpan?.Context;
393 Если _references.Count == 0 && !_ignoreActiveSpan && activeSpanContext != null
395   Вызывает _references.Add(new JsonTracerSpan.Reference((JsonTracerSpanContext)activeSpanContext, References.ChildOf))
398 Возвращает new JsonTracerSpan(_tracer, _operationName, _startTimestamp, _tags, _references)
```

<a id="sym-10993"></a>

## TryRegisterAsGlobalTracer

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 417 · method

```
TryRegisterAsGlobalTracer()
```

AST · строки 417–427

```
419 Объявляет — string? telemetryDir = Environment.GetEnvironmentVariable("UE_TELEMETRY_DIR");
420 Если telemetryDir != null
422   Объявляет — JsonTracer tracer = new(new DirectoryReference(telemetryDir));
423   Возвращает GlobalTracer.RegisterIfAbsent(tracer) ? tracer : null
426 Возвращает null
```

<a id="sym-10994"></a>

## BuildSpan

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 429 · method

```
BuildSpan(string operationName)
```

AST · строки 429–432

```
431 Возвращает new JsonTracerSpanBuilder(this, operationName)
```

<a id="sym-10995"></a>

## Inject

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 434 · method

```
Inject(ISpanContext spanContext, IFormat<TCarrier> format, TCarrier carrier)
```

AST · строки 434–437

```
436 Выбрасывает исключение — throw new NotSupportedException(String.Format("Tracer.Inject is not implemented for {0} by JsonTracer", format));
```

<a id="sym-10996"></a>

## Extract

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 439 · method

```
Extract(IFormat<TCarrier> format, TCarrier carrier)
```

AST · строки 439–442

```
441 Выбрасывает исключение — throw new NotSupportedException(String.Format("Tracer.Extract is not implemented for {0} by JsonTracer", format));
```

<a id="sym-10997"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 444 · method

```
Flush()
```

AST · строки 444–464

```
446 Если _telemetryDir != null
448   Объявляет — string telemetryScopeId = Environment.GetEnvironmentVariable("UE_TELEMETRY_SCOPE_ID") ?? "noscope";
450   Объявляет — FileReference file;
451   Область использования — using (System.Diagnostics.Process process = System.Diagnostics.Process.GetCurrentProcess())
453     Вызывает DirectoryReference.CreateDirectory(_telemetryDir)
455     Объявляет — string fileName = String.Format("{0}.{1}.{2}.opentracing.json", Path.GetFileName(Assembly.GetEntryAssembly()!.Location), telemetryScopeId, process.Id);
456     Записывает в file значение FileReference.Combine(_telemetryDir, fileName)
459   Область использования — using (JsonWriter writer = new(file))
461     Вызывает GetFinishedSpansAsJson(writer)
```

<a id="sym-10998"></a>

## GetFinishedSpans

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 466 · method

```
GetFinishedSpans()
```

AST · строки 466–472

```
468 Под блокировкой — lock (_lock)
470   Возвращает [.. _finishedSpans]
```

<a id="sym-10999"></a>

## GetFinishedSpansAsJson

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 474 · method

```
GetFinishedSpansAsJson(JsonWriter writer)
```

AST · строки 474–505

```
476 Вызывает writer.WriteObjectStart()
477 Вызывает writer.WriteArrayStart("Spans")
478 Перебор — foreach (JsonTracerSpan span in GetFinishedSpans())
480   Вызывает writer.WriteObjectStart()
481   Вызывает writer.WriteValue("Name", span.OperationName)
482   Объявляет — Dictionary<string, object> tags = span.Tags;
483   Если tags.TryGetValue("Resource", out object? resource) && resource is string resourceString
485     Вызывает writer.WriteValue("Resource", resourceString)
487   Если tags.TryGetValue("Service", out object? service) && service is string serviceString
489     Вызывает writer.WriteValue("Service", serviceString)
491   Вызывает writer.WriteValue("StartTime", span.StartTimestamp.ToString("o", CultureInfo.InvariantCulture))
492   Вызывает writer.WriteValue("FinishTime", span.FinishTimestamp.ToString("o", CultureInfo.InvariantCulture))
493   Вызывает writer.WriteValue("SpanId", span.Context.SpanId)
494   Если span.ParentId != null
496     Вызывает writer.WriteValue("ParentId", span.ParentId)
498   Вызывает writer.WriteObjectStart("Metadata")
500   Вызывает writer.WriteObjectEnd()
501   Вызывает writer.WriteObjectEnd()
503 Вызывает writer.WriteArrayEnd()
504 Вызывает writer.WriteObjectEnd()
```

<a id="sym-11000"></a>

## AppendFinishedSpan

Source/Programs/Shared/EpicGames.Core/JsonTracer.cs, строка 507 · method

```
AppendFinishedSpan(JsonTracerSpan jsonTracerSpan)
```

AST · строки 507–513

```
509 Под блокировкой — lock (_lock)
511   Вызывает _finishedSpans.Add(jsonTracerSpan)
```

