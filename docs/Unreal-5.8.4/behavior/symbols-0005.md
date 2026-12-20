# Записи 4001–5000

[По модулям](README.md) · [Предыдущий том](symbols-0004.md) · [Следующий том](symbols-0006.md)

<a id="sym-4001"></a>

## P4

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1268 · method

```
P4(string ExtraGlobalOptions, string CommandLine, string Input, bool AllowSpew = true, bool WithClient = true, bool SpewIsVerbose = false)
```

AST · строки 1268–1321

```
1270 Записывает в CommandLine значение CommandLine.Trim()
1273 Если CommandLine.StartsWith("-")
1275   Выбрасывает исключение — throw new AutomationException("Fix your call to P4 to put global options into the GlobalOptions parameter. The first token should be a p4 command: {0}", CommandLine);
1278 Объявляет — CommandUtils.ERunOptions RunOptions = AllowSpew ? CommandUtils.ERunOptions.AllowSpew : CommandUtils.ERunOptions.NoLoggingOfRunCommand;
1279 Если SpewIsVerbose
1281   Обновляет RunOptions операцией |= с CommandUtils.ERunOptions.SpewIsVerbose
1284 Объявляет — ProcessResult.SpewFilterCallbackType SpewDelegate = AllowSpew ? null : new ProcessResult.SpewFilterCallbackType(NoSpewFilter);
1286 Объявляет — IProcessResult Result;
1290 Если CommandLine.Contains("*")
1300   Объявляет — string CommandToken = CommandLine.Trim().Split(" ".ToCharArray())[0];
1303   Объявляет — string ParamsFile = Path.Combine(Path.GetTempPath(), Path.GetTempFileName());
1304   Вызывает File.WriteAllText(ParamsFile, CommandLine.Substring(CommandToken.Length + 1))
1307   Объявляет — string FinalCommandline = string.Format("{0} {1} -x \"{3}\" {2}", (WithClient ? GlobalOptions : GlobalOptionsWithoutClient), ExtraGlobalOptions, CommandToken, ParamsFile).Trim();
1308   Записывает в Result значение CommandUtils.Run(HostPlatform.Current.P4Exe, FinalCommandline, Input, Options: RunOptions, SpewFilterCallback: SpewDelegate)
1311   Вызывает File.Delete(ParamsFile)
1314 Иначе
1315   Объявляет — string FinalCommandline = string.Format("{0} {1} {2}", (WithClient ? GlobalOptions : GlobalOptionsWithoutClient), ExtraGlobalOptions, CommandLine);
1316   Записывает в Result значение CommandUtils.Run(HostPlatform.Current.P4Exe, FinalCommandline, Input, Options: RunOptions, SpewFilterCallback: SpewDelegate)
1320 Возвращает Result
```

<a id="sym-4002"></a>

## P4Output

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1333 · method

```
P4Output(out string Output, string ExtraGlobalOptions, string CommandLine, string Input = null, bool AllowSpew = true, bool WithClient = true)
```

AST · строки 1333–1341

```
1335 Записывает в Output значение ""
1337 Объявляет — IProcessResult Result = P4(ExtraGlobalOptions, CommandLine, Input, AllowSpew, WithClient);
1339 Записывает в Output значение Result.Output
1340 Возвращает Result.ExitCode == 0
```

<a id="sym-4003"></a>

## P4Output

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1353 · method

```
P4Output(out string[] OutputLines, string ExtraGlobalOptions, string CommandLine, string Input = null, bool AllowSpew = true, bool WithClient = true)
```

AST · строки 1353–1382

```
1355 Объявляет — string Output;
1356 Объявляет — bool bResult = P4Output(out Output, ExtraGlobalOptions, CommandLine, Input, AllowSpew, WithClient);
1358 Объявляет — List<string> Lines = new List<string>();
1359 Цикл — for(int Idx = 0; Idx < Output.Length; )
1361   Объявляет — int EndIdx = Output.IndexOf('\n', Idx);
1362   Если EndIdx == -1
1364     Вызывает Lines.Add(Output.Substring(Idx))
1365     Выходит из ближайшего цикла или switch — break;
1368   Если EndIdx > Idx && Output[EndIdx - 1] == '\r'
1370     Вызывает Lines.Add(Output.Substring(Idx, EndIdx - Idx - 1))
1373   Иначе
1374     Вызывает Lines.Add(Output.Substring(Idx, EndIdx - Idx))
1377   Записывает в Idx значение EndIdx + 1
1379 Записывает в OutputLines значение Lines.ToArray()
1381 Возвращает bResult
```

<a id="sym-4004"></a>

## LogP4

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1393 · method

```
LogP4(string ExtraGlobalOptions, string CommandLine, string Input = null, bool AllowSpew = true, bool WithClient = true, bool SpewIsVerbose = false)
```

AST · строки 1393–1400

```
1395 Объявляет — string Output;
1396 Если !LogP4Output(out Output, ExtraGlobalOptions, CommandLine, Input, AllowSpew, WithClient, SpewIsVerbose:SpewIsVerbose)
1398   Выбрасывает исключение — throw new P4Exception("p4.exe {0} failed. {1}", CommandLine, Output);
```

<a id="sym-4005"></a>

## LogP4Output

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1413 · method

```
LogP4Output(out string Output, string ExtraGlobalOptions, string CommandLine, string Input = null, bool AllowSpew = true, bool WithClient = true, bool SpewIsVerbose = false)
```

AST · строки 1413–1429

```
1415 Записывает в Output значение ""
1417 Если String.IsNullOrEmpty(LogPath)
1419   Вызывает Logger.LogError("P4Utils.SetupP4() must be called before issuing Peforce commands")
1420   Возвращает false
1423 Объявляет — IProcessResult Result = P4(ExtraGlobalOptions, CommandLine, Input, AllowSpew, WithClient, SpewIsVerbose:SpewIsVerbose);
1425 Вызывает CommandUtils.WriteToFile(LogPath, CommandLine + "\n")
1426 Вызывает CommandUtils.WriteToFile(LogPath, Result.Output)
1427 Записывает в Output значение Result.Output
1428 Возвращает Result.ExitCode == 0
```

<a id="sym-4006"></a>

## P4TaggedOutput

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1437 · method

```
P4TaggedOutput(string CommandLine, bool WithClient = true)
```

AST · строки 1437–1517

```
1440 Объявляет — MemoryStream MemoryStream = new MemoryStream();
1441 Область использования — using (Process Process = new Process())
1443   Записывает в Process.StartInfo.FileName значение HostPlatform.Current.P4Exe
1444   Записывает в Process.StartInfo.Arguments значение String.Format("-G {0} {1}", WithClient? GlobalOptions : GlobalOptionsWithoutClient, CommandLine)
1446   Записывает в Process.StartInfo.RedirectStandardError значение true
1447   Записывает в Process.StartInfo.RedirectStandardOutput значение true
1448   Записывает в Process.StartInfo.RedirectStandardInput значение false
1449   Записывает в Process.StartInfo.UseShellExecute значение false
1450   Записывает в Process.StartInfo.CreateNoWindow значение true
1452   Вызывает Process.Start()
1454   Вызывает Process.StandardOutput.BaseStream.CopyTo(MemoryStream)
1455   Вызывает Process.WaitForExit()
1459 Записывает в MemoryStream.Position значение 0
1462 Объявляет — List<Dictionary<string, string>> Records = new List<Dictionary<string, string>>();
1463 Область использования — using (BinaryReader Reader = new BinaryReader(MemoryStream, Encoding.UTF8))
1465   Цикл с условием — while(Reader.BaseStream.Position < Reader.BaseStream.Length)
1468     Объявляет — byte Temp = Reader.ReadByte();
1469     Если Temp != '{'
1471       Выбрасывает исключение — throw new P4Exception("Unexpected data while parsing marshalled output - expected '{'");
1475     Объявляет — Dictionary<string, string> Record = new Dictionary<string, string>();
1476     Цикл — for(;;)
1479       Объявляет — byte KeyFieldType = Reader.ReadByte();
1480       Если KeyFieldType == '0'
1482         Выходит из ближайшего цикла или switch — break;
1484       Иначе
1484         Если KeyFieldType != 's'
1486           Выбрасывает исключение — throw new P4Exception("Unexpected key field type while parsing marshalled output ({0}) - expected 's'", (int)KeyFieldType);
1490       Объявляет — int KeyLength = Reader.ReadInt32();
1491       Объявляет — string Key = Encoding.UTF8.GetString(Reader.ReadBytes(KeyLength));
1494       Объявляет — byte ValueFieldType = Reader.ReadByte();
1495       Если ValueFieldType == 'i'
1498         Объявляет — string Value = Reader.ReadInt32().ToString();
1499         Вызывает Record.Add(Key, Value)
1501       Иначе
1501         Если ValueFieldType == 's'
1504           Объявляет — int ValueLength = Reader.ReadInt32();
1505           Объявляет — string Value = Encoding.UTF8.GetString(Reader.ReadBytes(ValueLength));
1506           Вызывает Record.Add(Key, Value)
1509         Иначе
1510           Выбрасывает исключение — throw new P4Exception("Unexpected value field type while parsing marshalled output ({0}) - expected 's'", (int)ValueFieldType);
1513     Вызывает Records.Add(Record)
1516 Возвращает Records
```

<a id="sym-4007"></a>

## VerifyReturnCode

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1525 · method

```
VerifyReturnCode(Dictionary<string, string> RawRecord, string ExpectedCode, out P4ReturnCode OtherReturnCode)
```

AST · строки 1525–1563

```
1528 Объявляет — string Code;
1529 Если !RawRecord.TryGetValue("code", out Code)
1531   Записывает в Code значение "unknown"
1535 Если Code == ExpectedCode
1537   Записывает в OtherReturnCode значение null
1538   Возвращает true
1541 Иначе
1542   Объявляет — string Severity;
1543   Если !RawRecord.TryGetValue("severity", out Severity)
1545     Записывает в Severity значение ((int)P4SeverityCode.Empty).ToString()
1548   Объявляет — string Generic;
1549   Если !RawRecord.TryGetValue("generic", out Generic)
1551     Записывает в Generic значение ((int)P4GenericCode.None).ToString()
1554   Объявляет — string Message;
1555   Если !RawRecord.TryGetValue("data", out Message)
1557     Записывает в Message значение "No description available."
1560   Записывает в OtherReturnCode значение new P4ReturnCode(Code, (P4SeverityCode)int.Parse(Severity), (P4GenericCode)int.Parse(Generic), Message.TrimEnd())
1561   Возвращает false
```

<a id="sym-4008"></a>

## GetAuthenticationToken

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1568 · method

```
GetAuthenticationToken()
```

AST · строки 1568–1595

```
1570 Объявляет — string AuthenticationToken = null;
1572 Объявляет — string Output;
1573 Объявляет — string P4Passwd = InternalUtils.GetEnvironmentVariable("uebp_PASS", "", true);
1574 Если Automation.IsBuildMachine && string.IsNullOrEmpty(P4Passwd)
1576   Возвращает AuthenticationToken
1579 Вызывает P4Output(out Output, "", "login -a -p", P4Passwd + '\n')
1582 Объявляет — const string PasswordPromptString = "Enter password: \r\n";
1583 Если Output.Substring(0, PasswordPromptString.Length) == PasswordPromptString
1585   Объявляет — int AuthenticationResultStartIndex = PasswordPromptString.Length;
1586   Объявляет — Regex TokenRegex = new Regex("[0-9A-F]{32}");
1587   Объявляет — Match TokenMatch = TokenRegex.Match(Output, AuthenticationResultStartIndex);
1588   Если TokenMatch.Success
1590     Записывает в AuthenticationToken значение Output.Substring(TokenMatch.Index, TokenMatch.Length)
1594 Возвращает AuthenticationToken
```

<a id="sym-4009"></a>

## Compare

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1606 · method

```
Compare(ChangeRecord A, ChangeRecord B)
```

AST · строки 1606–1609

```
1608 Возвращает (A.CL < B.CL) ? -1 : (A.CL > B.CL) ? 1 : 0
```

<a id="sym-4010"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1611 · method

```
ToString()
```

AST · строки 1611–1614

```
1613 Возвращает String.Format("CL {0}: {1}", CL, Summary)
```

<a id="sym-4011"></a>

## UserToEmail

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1617 · method

```
UserToEmail(string User)
```

AST · строки 1617–1642

```
1619 Если UserToEmailCache.ContainsKey(User)
1621   Возвращает UserToEmailCache[User]
1623 Объявляет — string Result = "";
1624 Защищённый блок — try
1626   Объявляет — IProcessResult P4Result = P4(String.Format("user -o {0}", User), AllowSpew: false);
1627   Если P4Result.ExitCode == 0
1629     Объявляет — Dictionary<string, string> Tags = ParseTaggedP4Output(P4Result.Output);
1630     Вызывает Tags.TryGetValue("Email", out Result)
1633   Обработчик исключения — catch(Exception)
1636 Если Result == ""
1638   Вызывает Logger.LogWarning("Could not find email for P4 user {User}", User)
1640 Вызывает UserToEmailCache.Add(User, Result)
1641 Возвращает Result
```

<a id="sym-4012"></a>

## Changes

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1644 · method

```
Changes(out List<ChangeRecord> ChangeRecords, string CommandLine, bool AllowSpew = true, bool UseCaching = false, bool LongComment = false, bool WithClient = false)
```

AST · строки 1644–1785

```
1647 Объявляет — bool ContainsDashL = CommandLine.StartsWith("-L ", StringComparison.InvariantCultureIgnoreCase) || CommandLine.IndexOf(" -L ", StringComparison.InvariantCultureIgnoreCase) > 0;
1649 Объявляет — bool bSummaryIsOnSameLine = !ContainsDashL;
1650 Если bSummaryIsOnSameLine && LongComment
1652   Записывает в CommandLine значение "-L " + CommandLine
1653   Записывает в bSummaryIsOnSameLine значение false
1655 Если UseCaching && ChangesCache.ContainsKey(CommandLine)
1657   Записывает в ChangeRecords значение ChangesCache[CommandLine]
1658   Возвращает true
1660 Записывает в ChangeRecords значение new List<ChangeRecord>()
1661 Защищённый блок — try
1665   Объявляет — string Output;
1666   Если !LogP4Output(out Output, "", "changes " + CommandLine, null, AllowSpew, WithClient: WithClient)
1668     Выбрасывает исключение — throw new AutomationException("P4 returned failure.");
1671   Объявляет — var Lines = Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.None);
1672   Цикл — for(int LineIndex = 0; LineIndex < Lines.Length; ++LineIndex)
1674     Объявляет — var Line = Lines[ LineIndex ];
1677     Если String.IsNullOrEmpty( Line )
1679       Выходит из ближайшего цикла или switch — break;
1682     Объявляет — ChangeRecord Change = new ChangeRecord();
1683     Объявляет — string MatchChange = "Change ";
1684     Объявляет — string MatchOn = " on ";
1685     Объявляет — string MatchBy = " by ";
1687     Объявляет — int ChangeAt = Line.IndexOf(MatchChange);
1688     Объявляет — int OnAt = Line.IndexOf(MatchOn);
1689     Объявляет — int ByAt = Line.IndexOf(MatchBy);
1690     Если ChangeAt == 0 && OnAt > ChangeAt && ByAt > OnAt
1692       Объявляет — var ChangeString = Line.Substring(ChangeAt + MatchChange.Length, OnAt - ChangeAt - MatchChange.Length);
1693       Записывает в Change.CL значение int.Parse(ChangeString)
1695       Объявляет — int AtAt = Line.IndexOf("@");
1696       Записывает в Change.User значение Line.Substring(ByAt + MatchBy.Length, AtAt - ByAt - MatchBy.Length)
1698       Если bSummaryIsOnSameLine
1700         Объявляет — int TickAt = Line.IndexOf("'");
1701         Объявляет — int EndTick = Line.LastIndexOf("'");
1702         Если TickAt > ByAt && EndTick > TickAt
1704           Записывает в Change.Summary значение Line.Substring(TickAt + 1, EndTick - TickAt - 1)
1708       Иначе
1709         Операция — ++LineIndex
1710         Если LineIndex >= Lines.Length
1712           Выбрасывает исключение — throw new AutomationException("Was expecting a change summary to appear after Change header output from P4, but there were no more lines to read");
1715         Записывает в Line значение Lines[ LineIndex ]
1716         Если !String.IsNullOrEmpty( Line )
1718           Выбрасывает исключение — throw new AutomationException("Was expecting blank line after Change header output from P4, got {0}", Line);
1721         Операция — ++LineIndex
1722         Цикл — for( ; LineIndex < Lines.Length; ++LineIndex )
1724           Записывает в Line значение Lines[ LineIndex ]
1726           Объявляет — int SummaryChangeAt = Line.IndexOf(MatchChange);
1727           Объявляет — int SummaryOnAt = Line.IndexOf(MatchOn);
1728           Объявляет — int SummaryByAt = Line.IndexOf(MatchBy);
1729           Если SummaryChangeAt == 0 && SummaryOnAt > SummaryChangeAt && SummaryByAt > SummaryOnAt
1733             Операция — --LineIndex
1734             Выходит из ближайшего цикла или switch — break;
1738           Если !String.IsNullOrEmpty( Line ) && Line[0] != '\t'
1740             Выбрасывает исключение — throw new AutomationException("Was expecting every line of the P4 changes summary to start with a tab character or be totally empty");
1744           Объявляет — var SummaryLine = Line;
1745           Если Line.StartsWith( "\t" )
1747             Записывает в SummaryLine значение Line.Substring( 1 )
1751           Если !String.IsNullOrEmpty( Change.Summary )
1753             Обновляет Change.Summary операцией += с "\n"
1757           Обновляет Change.Summary операцией += с SummaryLine
1760       Записывает в Change.UserEmail значение UserToEmail(Change.User)
1761       Вызывает ChangeRecords.Add(Change)
1764     Иначе
1765       Выбрасывает исключение — throw new AutomationException("Output of 'p4 changes' was not formatted how we expected.  Could not find 'Change', 'on' and 'by' in the output line: " + Line);
1769   Обработчик исключения — catch (Exception Ex)
1771     Вызывает Logger.LogWarning("Unable to get P4 changes with {CommandLine}", CommandLine)
1772     Вызывает Logger.LogWarning(" Exception was {Arg0}", LogUtils.FormatException(Ex))
1773     Возвращает false
1775 Вызывает ChangeRecords.Sort((A, B) => ChangeRecord.Compare(A, B))
1776 Если ChangesCache.ContainsKey(CommandLine)
1778   Записывает в ChangesCache[CommandLine] значение ChangeRecords
1781 Иначе
1782   Вызывает ChangesCache.Add(CommandLine, ChangeRecords)
1784 Возвращает true
```

<a id="sym-4013"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1802 · method

```
ToString()
```

AST · строки 1802–1805

```
1804 Возвращает String.Format("{0}#{1} ({2})", File, Revision, ChangeType)
```

<a id="sym-4014"></a>

## Compare

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1809 · method

```
Compare(DescribeRecord A, DescribeRecord B)
```

AST · строки 1809–1812

```
1811 Возвращает (A.CL < B.CL) ? -1 : (A.CL > B.CL) ? 1 : 0
```

<a id="sym-4015"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1814 · method

```
ToString()
```

AST · строки 1814–1817

```
1816 Возвращает String.Format("CL {0}: {1}", CL, Summary)
```

<a id="sym-4016"></a>

## DescribeChangelist

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1828 · method

```
DescribeChangelist(int Changelist, out DescribeRecord DescribeRecord, bool AllowSpew = true, bool bShelvedFiles = false)
```

AST · строки 1828–1846

```
1830 Объявляет — List<DescribeRecord> DescribeRecords;
1831 Если !DescribeChangelists(new List<int>{ Changelist }, out DescribeRecords, AllowSpew, bShelvedFiles)
1833   Записывает в DescribeRecord значение null
1834   Возвращает false
1836 Иначе
1836   Если DescribeRecords.Count != 1
1838     Записывает в DescribeRecord значение null
1839     Возвращает false
1842   Иначе
1843     Записывает в DescribeRecord значение DescribeRecords[0]
1844     Возвращает true
```

<a id="sym-4017"></a>

## DescribeChangelists

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1856 · method

```
DescribeChangelists(List<int> Changelists, out List<DescribeRecord> DescribeRecords, bool AllowSpew = true, bool bShelvedFiles = false)
```

AST · строки 1856–2041

```
1858 Записывает в DescribeRecords значение new List<DescribeRecord>()
1859 Защищённый блок — try
1871   Объявляет — string Output;
1872   Объявляет — string CommandLine = "-s";
1873   Если bShelvedFiles
1875     Обновляет CommandLine операцией += с " -S"
1879   Перебор — foreach( var Changelist in Changelists )
1881     Обновляет CommandLine операцией += с " " + Changelist.ToString()
1884   Если !LogP4Output(out Output, "", "describe " + CommandLine, null, AllowSpew)
1886     Возвращает false
1889   Объявляет — int ChangelistIndex = 0;
1890   Объявляет — var Lines = Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.None);
1891   Цикл — for (var LineIndex = 0; LineIndex < Lines.Length; ++LineIndex)
1893     Объявляет — var Line = Lines[ LineIndex ];
1896     Если String.IsNullOrEmpty( Line )
1898       Выходит из ближайшего цикла или switch — break;
1901     Объявляет — string MatchChange = "Change ";
1902     Объявляет — string MatchOn = " on ";
1903     Объявляет — string MatchBy = " by ";
1905     Объявляет — int ChangeAt = Line.IndexOf(MatchChange);
1906     Объявляет — int OnAt = Line.IndexOf(MatchOn);
1907     Объявляет — int ByAt = Line.IndexOf(MatchBy);
1908     Объявляет — int AtAt = Line.IndexOf("@");
1909     Если ChangeAt == 0 && OnAt > ChangeAt && ByAt < OnAt
1911       Объявляет — var ChangeString = Line.Substring(ChangeAt + MatchChange.Length, ByAt - ChangeAt - MatchChange.Length);
1913       Объявляет — var CurrentChangelist = Changelists[ ChangelistIndex++ ];
1915       Если !ChangeString.Equals( CurrentChangelist.ToString())
1917         Выбрасывает исключение — throw new AutomationException("Was expecting changelists to be reported back in the same order we asked for them (CL {0} != {1})", ChangeString, CurrentChangelist.ToString());
1920       Объявляет — DescribeRecord DescribeRecord = new DescribeRecord();
1921       Вызывает DescribeRecords.Add( DescribeRecord )
1923       Записывает в DescribeRecord.CL значение CurrentChangelist
1924       Записывает в DescribeRecord.User значение Line.Substring(ByAt + MatchBy.Length, AtAt - ByAt - MatchBy.Length)
1925       Записывает в DescribeRecord.Header значение Line
1927       Операция — ++LineIndex
1928       Если LineIndex >= Lines.Length
1930         Выбрасывает исключение — throw new AutomationException("Was expecting a change summary to appear after Change header output from P4, but there were no more lines to read");
1933       Записывает в Line значение Lines[ LineIndex ]
1934       Если !String.IsNullOrEmpty( Line )
1936         Выбрасывает исключение — throw new AutomationException("Was expecting blank line after Change header output from P4");
1940       Операция — ++LineIndex
1941       Цикл — for( ; LineIndex < Lines.Length; ++LineIndex )
1943         Записывает в Line значение Lines[ LineIndex ]
1944         Если Line.Length > 0
1948           Если Line[0] != '\t'
1950             Выходит из ближайшего цикла или switch — break;
1954           Объявляет — var SummaryLine = Line.Substring( 1 );
1957           Если !String.IsNullOrEmpty( DescribeRecord.Summary )
1959             Обновляет DescribeRecord.Summary операцией += с "\n"
1963           Обновляет DescribeRecord.Summary операцией += с SummaryLine
1968       Записывает в DescribeRecord.Summary значение DescribeRecord.Summary.TrimEnd('\n')
1970       Записывает в Line значение Lines[ LineIndex ]
1972       Объявляет — string MatchAffectedFiles = bShelvedFiles? "Shelved files" : "Affected files";
1973       Объявляет — int AffectedFilesAt = Line.IndexOf(MatchAffectedFiles);
1974       Если AffectedFilesAt == 0
1976         Операция — ++LineIndex
1977         Если LineIndex >= Lines.Length
1979           Выбрасывает исключение — throw new AutomationException("Was expecting a list of files to appear after Affected Files header output from P4, but there were no more lines to read");
1982         Записывает в Line значение Lines[ LineIndex ]
1983         Если !String.IsNullOrEmpty( Line )
1985           Выбрасывает исключение — throw new AutomationException("Was expecting blank line after Affected Files header output from P4");
1989         Операция — ++LineIndex
1990         Цикл — for( ; LineIndex < Lines.Length; ++LineIndex )
1992           Записывает в Line значение Lines[ LineIndex ]
1994           Если String.IsNullOrEmpty( Line )
1997             Выходит из ближайшего цикла или switch — break;
2001           Если !Line.StartsWith( "... " )
2003             Выбрасывает исключение — throw new AutomationException("Was expecting every line of the P4 describe files to start with a tab character");
2007           Объявляет — var FilesLine = Line.Substring( 4 );
2009           Объявляет — DescribeRecord.DescribeFile DescribeFile = new DescribeRecord.DescribeFile();
2010           Вызывает DescribeRecord.Files.Add( DescribeFile )
2013           Объявляет — var RevisionNumberAt = FilesLine.LastIndexOf( "#" ) + 1;
2014           Объявляет — var ChangeTypeAt = 1 + FilesLine.IndexOf( " ", RevisionNumberAt );
2016           Записывает в DescribeFile.File значение FilesLine.Substring( 0, RevisionNumberAt - 1 )
2017           Объявляет — string RevisionString = FilesLine.Substring( RevisionNumberAt, ChangeTypeAt - RevisionNumberAt );
2018           Записывает в DescribeFile.Revision значение int.Parse( RevisionString )
2019           Записывает в DescribeFile.ChangeType значение FilesLine.Substring( ChangeTypeAt )
2023       Иначе
2024         Выбрасывает исключение — throw new AutomationException("Output of 'p4 describe' was not formatted how we expected.  Could not find 'Affected files' in the output line: " + Line);
2027       Записывает в DescribeRecord.UserEmail значение UserToEmail(DescribeRecord.User)
2030     Иначе
2031       Выбрасывает исключение — throw new AutomationException("Output of 'p4 describe' was not formatted how we expected.  Could not find 'Change', 'on' and 'by' in the output line: " + Line);
2035   Обработчик исключения — catch (Exception)
2037     Возвращает false
2039 Вызывает DescribeRecords.Sort((A, B) => DescribeRecord.Compare(A, B))
2040 Возвращает true
```

<a id="sym-4018"></a>

## Sync

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2051 · method

```
Sync(string CommandLine, bool AllowSpew = true, bool SpewIsVerbose = false, int Retries=0, int MaxWait=0)
```

AST · строки 2051–2067

```
2053 Объявляет — string SyncCommandLine = "sync " + CommandLine;
2055 Объявляет — string ExtraGlobalOptions = "";
2056 Если MaxWait > 0
2058   Записывает в ExtraGlobalOptions значение string.Format("-vnet.maxwait={0} {1}", MaxWait, ExtraGlobalOptions)
2061 Если Retries > 0
2063   Записывает в ExtraGlobalOptions значение string.Format("-r{0} {1}", Retries, ExtraGlobalOptions)
2066 Вызывает LogP4(ExtraGlobalOptions, SyncCommandLine, null, AllowSpew, SpewIsVerbose:SpewIsVerbose)
```

<a id="sym-4019"></a>

## PreviewSync

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2077 · method

```
PreviewSync(out List<string> FilesPreviewSynced, string CommandLine, bool AllowSpew = true, bool SpewIsVerbose = false)
```

AST · строки 2077–2111

```
2079 Записывает в FilesPreviewSynced значение new List<string>()
2081 Защищённый блок — try
2083   Объявляет — string Output;
2084   Вызывает LogP4Output(out Output, "", "sync -n " + CommandLine, null, AllowSpew, SpewIsVerbose: SpewIsVerbose)
2086   Объявляет — string UpToDateOutput = String.Format("{0} - file(s) up-to-date.\r\n", CommandLine);
2087   Если Output == UpToDateOutput
2089     Возвращает true
2092   Объявляет — var Lines = Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.RemoveEmptyEntries);
2093   Перебор — foreach(var line in Lines)
2096     Объявляет — var splittedLine = line.Split(new char[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
2097     Если splittedLine.Length > 3
2099       Вызывает FilesPreviewSynced.Add(splittedLine[3])
2103   Обработчик исключения — catch (Exception Ex)
2105     Вызывает Logger.LogWarning("Unable to preview sync P4 changes with {CommandLine}", CommandLine)
2106     Вызывает Logger.LogWarning(" Exception was {Arg0}", LogUtils.FormatException(Ex))
2107     Возвращает false
2110 Возвращает true
```

<a id="sym-4020"></a>

## Unshelve

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2120 · method

```
Unshelve(int FromCL, int ToCL, string CommandLine = "", bool SpewIsVerbose = false)
```

AST · строки 2120–2123

```
2122 Вызывает LogP4("", "unshelve " + String.Format("-s {0} ", FromCL) + String.Format("-c {0} ", ToCL) + CommandLine, SpewIsVerbose: SpewIsVerbose)
```

<a id="sym-4021"></a>

## Shelve

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2131 · method

```
Shelve(int FromCL, string CommandLine = "", bool AllowSpew = true)
```

AST · строки 2131–2134

```
2133 Вызывает LogP4("", "shelve " + String.Format("-r -c {0} ", FromCL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4022"></a>

## ShelveNoRevert

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2143 · method

```
ShelveNoRevert(int FromCL, string CommandLine = "", bool AllowSpew = true)
```

AST · строки 2143–2146

```
2145 Вызывает LogP4("", "shelve " + String.Format("-f -c {0} ", FromCL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4023"></a>

## DeleteShelvedFiles

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2153 · method

```
DeleteShelvedFiles(int FromCL, bool AllowSpew = true)
```

AST · строки 2153–2160

```
2155 Объявляет — string Output;
2156 Если !LogP4Output(out Output, "", String.Format("shelve -d -c {0}", FromCL), AllowSpew: AllowSpew) && !Output.StartsWith("No shelved files in changelist to delete.")
2158   Выбрасывает исключение — throw new P4Exception("Couldn't unshelve files: {0}", Output);
```

<a id="sym-4024"></a>

## BatchedCommand

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2168 · method

```
BatchedCommand(string Command, List<string> Files, bool AllowSpew = true)
```

AST · строки 2168–2187

```
2171 Объявляет — int MaxCommandLineLength = 32699 - Command.Length - GlobalOptions.Length - 2;
2173 Объявляет — StringBuilder CommandLine = new StringBuilder();
2174 Цикл — for (int Idx = 0; Idx < Files.Count; Idx++)
2176   Если CommandLine.Length + Files[Idx].Length + 3 > MaxCommandLineLength
2178     Вызывает LogP4("", Command + CommandLine.ToString(), AllowSpew:AllowSpew)
2179     Вызывает CommandLine.Clear()
2181   Вызывает CommandLine.AppendFormat(" \"{0}\"", Files[Idx])
2183 Если CommandLine.Length > 0
2185   Вызывает LogP4("", Command + CommandLine.ToString(), AllowSpew: AllowSpew)
```

<a id="sym-4025"></a>

## Reopen

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2196 · method

```
Reopen(int CL, string CommandLine, bool AllowSpew = true)
```

AST · строки 2196–2199

```
2198 Вызывает LogP4("", $"reopen -c {CL} {CommandLine}", AllowSpew: AllowSpew)
```

<a id="sym-4026"></a>

## Reopen

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2210 · method

```
Reopen(int CL, List<string> Files, bool AllowSpew = true)
```

AST · строки 2210–2213

```
2212 Вызывает BatchedCommand($"reopen -c {CL}", Files, AllowSpew: AllowSpew)
```

<a id="sym-4027"></a>

## Edit

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2221 · method

```
Edit(int CL, string CommandLine, bool AllowSpew = true)
```

AST · строки 2221–2224

```
2223 Вызывает LogP4("", "edit " + String.Format("-c {0} ", CL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4028"></a>

## Edit

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2232 · method

```
Edit(int CL, List<string> Files, bool AllowSpew = true)
```

AST · строки 2232–2235

```
2234 Вызывает BatchedCommand($"edit -c {CL}", Files, AllowSpew: AllowSpew)
```

<a id="sym-4029"></a>

## Edit_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2242 · method

```
Edit_NoExceptions(int CL, string CommandLine)
```

AST · строки 2242–2261

```
2244 Защищённый блок — try
2246   Объявляет — string Output;
2247   Если !LogP4Output(out Output, "", "edit " + String.Format("-c {0} ", CL) + CommandLine, null, true)
2249     Возвращает false
2251   Если Output.IndexOf("- opened for edit") < 0
2253     Возвращает false
2255   Возвращает true
2257   Обработчик исключения — catch (Exception)
2259     Возвращает false
```

<a id="sym-4030"></a>

## Add

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2268 · method

```
Add(int CL, string CommandLine)
```

AST · строки 2268–2271

```
2270 Вызывает LogP4("", "add " + String.Format("-c {0} ", CL) + CommandLine)
```

<a id="sym-4031"></a>

## Add

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2279 · method

```
Add(int CL, List<string> Files, bool AllowSpew = true)
```

AST · строки 2279–2282

```
2281 Вызывает BatchedCommand($"add -c {CL}", Files, AllowSpew: AllowSpew)
```

<a id="sym-4032"></a>

## Delete

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2289 · method

```
Delete(int CL, string CommandLine)
```

AST · строки 2289–2292

```
2291 Вызывает LogP4("", "delete " + String.Format("-c {0} ", CL) + CommandLine)
```

<a id="sym-4033"></a>

## Delete

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2300 · method

```
Delete(int CL, List<string> Files, bool AllowSpew = true)
```

AST · строки 2300–2303

```
2302 Вызывает BatchedCommand($"delete -c {CL}", Files, AllowSpew: AllowSpew)
```

<a id="sym-4034"></a>

## Reconcile

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2311 · method

```
Reconcile(int CL, string CommandLine, bool AllowSpew = true)
```

AST · строки 2311–2314

```
2313 Вызывает LogP4("", "reconcile " + String.Format("-c {0} -ead -f ", CL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4035"></a>

## ReconcilePreview

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2320 · method

```
ReconcilePreview(string CommandLine)
```

AST · строки 2320–2323

```
2322 Вызывает LogP4("", "reconcile " + String.Format("-ead -n ") + CommandLine)
```

<a id="sym-4036"></a>

## ReconcileNoDeletes

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2332 · method

```
ReconcileNoDeletes(int CL, string CommandLine, bool AllowSpew = true)
```

AST · строки 2332–2335

```
2334 Вызывает LogP4("", "reconcile " + String.Format("-c {0} -ea ", CL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4037"></a>

## Resolve

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2343 · method

```
Resolve(int CL, string CommandLine)
```

AST · строки 2343–2346

```
2345 Вызывает LogP4("", "resolve -ay " + String.Format("-c {0} ", CL) + CommandLine)
```

<a id="sym-4038"></a>

## Revert

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2353 · method

```
Revert(string CommandLine, bool AllowSpew = true)
```

AST · строки 2353–2356

```
2355 Вызывает LogP4("", "revert " + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4039"></a>

## Revert

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2364 · method

```
Revert(int CL, string CommandLine = "", bool AllowSpew = true)
```

AST · строки 2364–2367

```
2366 Вызывает LogP4("", "revert " + String.Format("-c {0} ", CL) + CommandLine, AllowSpew: AllowSpew)
```

<a id="sym-4040"></a>

## Revert

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2375 · method

```
Revert(int CL, List<string> Files, bool AllowSpew = true)
```

AST · строки 2375–2378

```
2377 Вызывает BatchedCommand($"revert -c {CL}", Files, AllowSpew: AllowSpew)
```

<a id="sym-4041"></a>

## RevertUnchanged

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2384 · method

```
RevertUnchanged(int CL)
```

AST · строки 2384–2388

```
2387 Вызывает LogP4("", "revert -a " + String.Format("-c {0} ", CL))
```

<a id="sym-4042"></a>

## RevertAll

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2395 · method

```
RevertAll(int CL, bool SpewIsVerbose = false)
```

AST · строки 2395–2398

```
2397 Вызывает LogP4("", "revert " + String.Format("-c {0} //...", CL), SpewIsVerbose: SpewIsVerbose)
```

<a id="sym-4043"></a>

## Submit

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2406 · method

```
Submit(int CL, bool Force = false, bool RevertIfFail = false)
```

AST · строки 2406–2410

```
2408 Объявляет — int SubmittedCL;
2409 Вызывает Submit(CL, out SubmittedCL, Force, RevertIfFail)
```

<a id="sym-4044"></a>

## Submit

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2419 · method

```
Submit(int CL, out int SubmittedCL, bool Force = false, bool RevertIfFail = false)
```

AST · строки 2419–2567

```
2421 Если !CommandUtils.AllowSubmit
2423   Выбрасывает исключение — throw new P4Exception("Submit is not allowed currently. Please use the -Submit switch to override that.");
2426 Записывает в SubmittedCL значение 0
2427 Объявляет — int Retry = 0;
2428 Объявляет — string LastCmdOutput = "none?";
2429 Цикл с условием — while (Retry++ < 48)
2431   Объявляет — bool Pending;
2432   Если !ChangeExists(CL, out Pending)
2434     Выбрасывает исключение — throw new P4Exception("Change {0} does not exist.", CL);
2436   Если !Pending
2438     Выбрасывает исключение — throw new P4Exception("Change {0} was not pending.", CL);
2440   Объявляет — bool isClPending = false;
2441   Если ChangeFiles(CL, out isClPending, false).Count == 0
2443     Вызывает Logger.LogInformation("No edits left to commit after brutal submit resolve. Assuming another build committed same changes already and exiting as success.")
2444     Вызывает DeleteChange(CL)
2446     Завершает вызов без значения
2448   Объявляет — string CmdOutput;
2449   Если !LogP4Output(out CmdOutput, "", String.Format("submit -c {0} -f submitunchanged", CL))
2451     Если !Force
2453       Выбрасывает исключение — throw new P4Exception("Change {0} failed to submit.\n{1}", CL, CmdOutput);
2455     Вызывает Logger.LogInformation("**** P4 Returned\n{CmdOutput}\n*******", CmdOutput)
2457     Записывает в LastCmdOutput значение CmdOutput
2458     Объявляет — bool DidSomething = false;
2460     Объявляет — string[] KnownProblems = { " - must resolve", " - already locked by", " - add of added file", " - edit of deleted file", };
2468     Объявляет — bool AnyIssue = false;
2469     Перебор — foreach (var ProblemString in KnownProblems)
2471       Объявляет — int ThisIndex = CmdOutput.IndexOf(ProblemString);
2472       Если ThisIndex > 0
2474         Записывает в AnyIssue значение true
2475         Выходит из ближайшего цикла или switch — break;
2479     Если AnyIssue
2481       Объявляет — string Work = CmdOutput;
2482       Объявляет — HashSet<string> AlreadyDone = new HashSet<string>();
2483       Цикл с условием — while (Work.Length > 0)
2485         Объявляет — string SlashSlashStr = "//";
2486         Объявляет — int SlashSlash = Work.IndexOf(SlashSlashStr);
2487         Если SlashSlash < 0
2489           Выходит из ближайшего цикла или switch — break;
2491         Записывает в Work значение Work.Substring(SlashSlash)
2492         Объявляет — int MinMatch = Work.Length + 1;
2493         Перебор — foreach (var ProblemString in KnownProblems)
2495           Объявляет — int ThisIndex = Work.IndexOf(ProblemString);
2496           Если ThisIndex >= 0 && ThisIndex < MinMatch
2498             Записывает в MinMatch значение ThisIndex
2501         Если MinMatch > Work.Length
2503           Выходит из ближайшего цикла или switch — break;
2505         Объявляет — string File = Work.Substring(0, MinMatch).Trim();
2506         Если File.IndexOf(SlashSlashStr) != File.LastIndexOf(SlashSlashStr)
2509           Записывает в Work значение Work.Substring(SlashSlashStr.Length)
2512         Иначе
2513           Записывает в Work значение Work.Substring(MinMatch)
2514           Если AlreadyDone.Contains(File)
2516             Переходит к следующей итерации — continue;
2518           Вызывает Logger.LogInformation("Brutal 'resolve' on {File} to force submit.\n", File)
2519           Вызывает Revert(CL, "-k " + CommandUtils.MakePathSafeToUseWithCommandLine(File))
2520           Вызывает Sync("-f -k " + CommandUtils.MakePathSafeToUseWithCommandLine(File + "#head"), false)
2521           Вызывает ReconcileNoDeletes(CL, CommandUtils.MakePathSafeToUseWithCommandLine(File))
2522           Записывает в DidSomething значение true
2523           Вызывает AlreadyDone.Add(File)
2527     Если !DidSomething
2529       Вызывает Logger.LogInformation("Change {CL} failed to submit for reasons we do not recognize.\n{CmdOutput}\nWaiting and retrying.", CL, CmdOutput)
2531     Вызывает System.Threading.Thread.Sleep(30000)
2534   Иначе
2535     Записывает в LastCmdOutput значение CmdOutput
2537     Объявляет — Regex SubmitRegex = new Regex(@"Change \d+ renamed change (?<number>\d+) and submitted");
2538     Объявляет — Match SubmitMatch = SubmitRegex.Match(CmdOutput);
2539     Если !SubmitMatch.Success
2541       Записывает в SubmitRegex значение new Regex(@"Change (?<number>\d+) submitted")
2542       Записывает в SubmitMatch значение SubmitRegex.Match(CmdOutput)
2545     Если SubmitMatch.Success
2547       Записывает в SubmittedCL значение int.Parse(SubmitMatch.Groups["number"].Value)
2548       Вызывает Logger.LogInformation("Submitted CL {CL} which became CL {SubmittedCL}\n", CL, SubmittedCL)
2551     Если SubmittedCL < CL
2553       Выбрасывает исключение — throw new P4Exception("Change {0} submission seemed to succeed, but did not look like it.\n{1}", CL, CmdOutput);
2557     Завершает вызов без значения
2560 Если RevertIfFail
2562   Вызывает Logger.LogError("Submit CL {CL} failed, reverting files\n", CL)
2563   Вызывает RevertAll(CL)
2564   Вызывает Logger.LogError("Submit CL {CL} failed, reverting files\n", CL)
2566 Выбрасывает исключение — throw new P4Exception("Change {0} failed to submit after 48 retries??.\n{1}", CL, LastCmdOutput);
```

<a id="sym-4045"></a>

## CreateChange

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2578 · method

```
CreateChange(string Owner = null, string Description = null, string User = null, string Type = null, bool AllowSpew = false)
```

AST · строки 2578–2617

```
2580 Объявляет — var ChangeSpec = "Change: new" + "\n";
2581 Обновляет ChangeSpec операцией += с "Client: " + ((Owner != null) ? Owner : "") + "\n"
2582 Если User != null
2584   Обновляет ChangeSpec операцией += с "User: " + User + "\n"
2586 Если Type != null
2588   Обновляет ChangeSpec операцией += с "Type: " + Type + "\n"
2590 Обновляет ChangeSpec операцией += с "Description: " + ((Description != null) ? Description.Replace("\n", "\n\t") : "(none)") + "\n"
2591 Объявляет — string CmdOutput;
2592 Объявляет — int CL = 0;
2593 Если AllowSpew
2595   Вызывает Logger.LogInformation("Creating Change\n {ChangeSpec}\n", ChangeSpec)
2597 Если LogP4Output(out CmdOutput, "", "change -i", Input: ChangeSpec, AllowSpew: AllowSpew)
2599   Объявляет — string EndStr = " created.";
2600   Объявляет — string ChangeStr = "Change ";
2601   Объявляет — int Offset = CmdOutput.LastIndexOf(ChangeStr);
2602   Объявляет — int EndOffset = CmdOutput.LastIndexOf(EndStr);
2603   Если Offset >= 0 && Offset < EndOffset
2605     Записывает в CL значение int.Parse(CmdOutput.Substring(Offset + ChangeStr.Length, EndOffset - Offset - ChangeStr.Length))
2608 Если CL <= 0
2610   Выбрасывает исключение — throw new P4Exception("Failed to create Changelist. Owner: {0} Desc: {1}", Owner, Description);
2612 Иначе
2612   Если AllowSpew
2614     Вызывает Logger.LogInformation("Returned CL {CL}\n", CL)
2616 Возвращает CL
```

<a id="sym-4046"></a>

## UpdateChange

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2627 · method

```
UpdateChange(int CL, string NewClient, string NewDescription, bool SpewIsVerbose = false)
```

AST · строки 2627–2630

```
2629 Вызывает UpdateChange(CL, null, NewClient, NewDescription, SpewIsVerbose)
```

<a id="sym-4047"></a>

## UpdateChange

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2640 · method

```
UpdateChange(int CL, string NewUser, string NewClient, string NewDescription, bool SpewIsVerbose = false)
```

AST · строки 2640–2670

```
2642 Объявляет — string CmdOutput;
2643 Если !LogP4Output(out CmdOutput, "", String.Format("change -o {0}", CL), SpewIsVerbose: SpewIsVerbose)
2645   Выбрасывает исключение — throw new P4Exception("Couldn't describe changelist {0}", CL);
2648 Объявляет — P4Spec Spec = P4Spec.FromString(CmdOutput);
2649 Если NewUser != null
2651   Вызывает Spec.SetField("User", NewUser)
2653 Если NewClient != null
2655   Вызывает Spec.SetField("Client", NewClient)
2657 Если NewDescription != null
2659   Вызывает Spec.SetField("Description", NewDescription)
2662 Если !LogP4Output(out CmdOutput, "", "change -i", Input: Spec.ToString(), SpewIsVerbose: SpewIsVerbose)
2664   Выбрасывает исключение — throw new P4Exception("Failed to update spec for changelist {0}", CL);
2666 Если !CmdOutput.TrimEnd().EndsWith(String.Format("Change {0} updated.", CL))
2668   Выбрасывает исключение — throw new P4Exception("Unexpected output from p4 change -i: {0}", CmdOutput);
```

<a id="sym-4048"></a>

## DeleteChange

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2679 · method

```
DeleteChange(int CL, bool RevertFiles = true, bool SpewIsVerbose = false, bool AllowSpew = true)
```

AST · строки 2679–2699

```
2681 Если RevertFiles
2683   Вызывает RevertAll(CL, SpewIsVerbose: SpewIsVerbose)
2686 Объявляет — string CmdOutput;
2687 Если LogP4Output(out CmdOutput, "", String.Format("change -d {0}", CL), SpewIsVerbose: SpewIsVerbose, AllowSpew: AllowSpew)
2689   Объявляет — string EndStr = " deleted.";
2690   Объявляет — string ChangeStr = "Change ";
2691   Объявляет — int Offset = CmdOutput.LastIndexOf(ChangeStr);
2692   Объявляет — int EndOffset = CmdOutput.LastIndexOf(EndStr);
2693   Если Offset == 0 && Offset < EndOffset
2695     Завершает вызов без значения
2698 Выбрасывает исключение — throw new P4Exception("Could not delete change {0} output follows\n{1}", CL, CmdOutput);
```

<a id="sym-4049"></a>

## TryDeleteEmptyChange

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2706 · method

```
TryDeleteEmptyChange(int CL)
```

AST · строки 2706–2722

```
2708 Объявляет — string CmdOutput;
2709 Если LogP4Output(out CmdOutput, "", String.Format("change -d {0}", CL))
2711   Объявляет — string EndStr = " deleted.";
2712   Объявляет — string ChangeStr = "Change ";
2713   Объявляет — int Offset = CmdOutput.LastIndexOf(ChangeStr);
2714   Объявляет — int EndOffset = CmdOutput.LastIndexOf(EndStr);
2715   Если Offset == 0 && Offset < EndOffset && !CmdOutput.Contains("can't be deleted.")
2717     Возвращает true
2721 Возвращает false
```

<a id="sym-4050"></a>

## ChangeOutput

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2730 · method

```
ChangeOutput(int CL, bool AllowSpew = true)
```

AST · строки 2730–2738

```
2732 Объявляет — string CmdOutput;
2733 Если LogP4Output(out CmdOutput, "", String.Format("change -o {0}", CL), AllowSpew: AllowSpew)
2735   Возвращает CmdOutput
2737 Выбрасывает исключение — throw new P4Exception("ChangeOutput failed {0} output follows\n{1}", CL, CmdOutput);
```

<a id="sym-4051"></a>

## ChangeExists

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2747 · method

```
ChangeExists(int CL, out bool Pending, bool AllowSpew = true)
```

AST · строки 2747–2785

```
2749 Объявляет — string CmdOutput = ChangeOutput(CL, AllowSpew);
2750 Записывает в Pending значение false
2751 Если CmdOutput.Length > 0
2753   Объявляет — string EndStr = " unknown.";
2754   Объявляет — string ChangeStr = "Change ";
2755   Объявляет — int Offset = CmdOutput.LastIndexOf(ChangeStr);
2756   Объявляет — int EndOffset = CmdOutput.LastIndexOf(EndStr);
2757   Если Offset == 0 && Offset < EndOffset
2759     Если AllowSpew
2761       Вызывает Logger.LogInformation("Change {CL} does not exist", CL)
2763     Возвращает false
2766   Объявляет — string StatusStr = "Status:";
2767   Объявляет — int StatusOffset = CmdOutput.LastIndexOf(StatusStr);
2769   Если StatusOffset < 1
2771     Вызывает Logger.LogError("Change {CL} could not be parsed\n{CmdOutput}", CL, CmdOutput)
2772     Возвращает false
2775   Объявляет — string Status = CmdOutput.Substring(StatusOffset + StatusStr.Length).TrimStart().Split('\n')[0].TrimEnd();
2776   Если AllowSpew
2778     Вызывает Logger.LogInformation("Change {CL} exists ({Status})", CL, Status)
2780   Записывает в Pending значение (Status == "pending")
2781   Возвращает true
2783 Вызывает Logger.LogError("Change exists failed {CL} no output?", CL)
2784 Возвращает false
```

<a id="sym-4052"></a>

## ChangeFiles

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2794 · method

```
ChangeFiles(int CL, out bool Pending, bool AllowSpew = true)
```

AST · строки 2794–2841

```
2796 Объявляет — List<string> Result = new List<string>();
2798 Если ChangeExists(CL, out Pending, AllowSpew)
2800   Объявляет — string CmdOutput = ChangeOutput(CL, AllowSpew);
2801   Если CmdOutput.Length > 0
2804     Объявляет — string FilesStr = "Files:";
2805     Объявляет — int FilesOffset = CmdOutput.LastIndexOf(FilesStr);
2806     Если FilesOffset < 0
2808       Выбрасывает исключение — throw new P4Exception("Change {0} returned bad output\n{1}", CL, CmdOutput);
2811     Иначе
2812       Записывает в CmdOutput значение CmdOutput.Substring(FilesOffset + FilesStr.Length)
2813       Цикл с условием — while (CmdOutput.Length > 0)
2815         Объявляет — string SlashSlashStr = "//";
2816         Объявляет — int SlashSlash = CmdOutput.IndexOf(SlashSlashStr);
2817         Если SlashSlash < 0
2819           Выходит из ближайшего цикла или switch — break;
2821         Записывает в CmdOutput значение CmdOutput.Substring(SlashSlash)
2822         Объявляет — string HashStr = "#";
2823         Объявляет — int Hash = CmdOutput.IndexOf(HashStr);
2824         Если Hash < 0
2826           Выходит из ближайшего цикла или switch — break;
2828         Объявляет — string File = CmdOutput.Substring(0, Hash).Trim();
2829         Записывает в CmdOutput значение CmdOutput.Substring(Hash)
2831         Вызывает Result.Add(File)
2837 Иначе
2838   Выбрасывает исключение — throw new P4Exception("Change {0} did not exist.", CL);
2840 Возвращает Result
```

<a id="sym-4053"></a>

## OpenedOutput

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2847 · method

```
OpenedOutput()
```

AST · строки 2847–2855

```
2849 Объявляет — string CmdOutput;
2850 Если LogP4Output(out CmdOutput, "", "opened")
2852   Возвращает CmdOutput
2854 Выбрасывает исключение — throw new P4Exception("OpenedOutput failed, output follows\n{0}", CmdOutput);
```

<a id="sym-4054"></a>

## DeleteLabel

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2861 · method

```
DeleteLabel(string LabelName, bool AllowSpew = true)
```

AST · строки 2861–2871

```
2863 Объявляет — var CommandLine = "label -d " + LabelName;
2866 Объявляет — string Output;
2867 Если !LogP4Output(out Output, "", CommandLine, null, AllowSpew)
2869   Вызывает Logger.LogInformation("Couldn't delete label '{LabelName}'.  It may not have existed in the first place.", LabelName)
```

<a id="sym-4055"></a>

## CreateLabel

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2883 · method

```
CreateLabel(string Name, string Options, string View, string Owner = null, string Description = null, string Date = null, string Time = null)
```

AST · строки 2883–2902

```
2885 Объявляет — var LabelSpec = "Label: " + Name + "\n";
2886 Обновляет LabelSpec операцией += с "Owner: " + ((Owner != null) ? Owner : "") + "\n"
2887 Обновляет LabelSpec операцией += с "Description: " + ((Description != null) ? Description : "") + "\n"
2888 Если Date != null
2890   Обновляет LabelSpec операцией += с " Date: " + Date + "\n"
2892 Если Time != null
2894   Обновляет LabelSpec операцией += с " Time: " + Time + "\n"
2896 Обновляет LabelSpec операцией += с "Options: " + Options + "\n"
2897 Обновляет LabelSpec операцией += с "View: \n"
2898 Обновляет LabelSpec операцией += с " " + View
2900 Вызывает Logger.LogInformation("Creating Label\n {LabelSpec}\n", LabelSpec)
2901 Вызывает LogP4("", "label -i", Input: LabelSpec)
```

<a id="sym-4056"></a>

## Tag

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2911 · method

```
Tag(string LabelName, string FilePath, bool AllowSpew = true)
```

AST · строки 2911–2914

```
2913 Вызывает LogP4("", "tag -l " + LabelName + " " + FilePath, null, AllowSpew)
```

<a id="sym-4057"></a>

## LabelSync

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2922 · method

```
LabelSync(string LabelName, bool AllowSpew = true, string FileToLabel = "")
```

AST · строки 2922–2937

```
2924 Объявляет — string Quiet = "";
2925 Если !AllowSpew
2927   Записывает в Quiet значение "-q "
2929 Если FileToLabel == ""
2931   Вызывает LogP4("", "labelsync " + Quiet + "-l " + LabelName)
2934 Иначе
2935   Вызывает LogP4("", "labelsync " + Quiet + "-l" + LabelName + " " + FileToLabel)
```

<a id="sym-4058"></a>

## LabelToLabelSync

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2945 · method

```
LabelToLabelSync(string FromLabelName, string ToLabelName, bool AllowSpew = true)
```

AST · строки 2945–2953

```
2947 Объявляет — string Quiet = "";
2948 Если !AllowSpew
2950   Записывает в Quiet значение "-q "
2952 Вызывает LogP4("", "labelsync -a " + Quiet + "-l " + ToLabelName + " //...@" + FromLabelName)
```

<a id="sym-4059"></a>

## LabelExistsAndHasFiles

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2960 · method

```
LabelExistsAndHasFiles(string Name)
```

AST · строки 2960–2964

```
2962 Объявляет — string Output;
2963 Возвращает LogP4Output(out Output, "", "files -m 1 //...@" + Name)
```

<a id="sym-4060"></a>

## LabelDescription

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 2973 · method

```
LabelDescription(string Name, out string Description, bool AllowSpew = true)
```

AST · строки 2973–2994

```
2975 Объявляет — string Output;
2976 Записывает в Description значение ""
2977 Если LogP4Output(out Output, "", "label -o " + Name, AllowSpew: AllowSpew)
2979   Объявляет — string Desc = "Description:";
2980   Объявляет — int Start = Output.LastIndexOf(Desc);
2981   Если Start > 0
2983     Обновляет Start операцией += с Desc.Length
2985   Объявляет — int End = Output.LastIndexOf("Options:");
2986   Если Start > 0 && End > 0 && End > Start
2988     Записывает в Description значение Output.Substring(Start, End - Start).Replace("\n\t", "\n")
2989     Записывает в Description значение Description.Trim()
2990     Возвращает true
2993 Возвращает false
```

<a id="sym-4061"></a>

## ReadLabelSpec

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3001 · method

```
ReadLabelSpec(string Name, bool AllowSpew = true)
```

AST · строки 3001–3009

```
3003 Объявляет — string LabelSpec;
3004 Если !LogP4Output(out LabelSpec, "", "label -o " + Name, AllowSpew: AllowSpew)
3006   Выбрасывает исключение — throw new P4Exception("Couldn't describe existing label '{0}', output was:\n", Name, LabelSpec);
3008 Возвращает P4Spec.FromString(LabelSpec)
```

<a id="sym-4062"></a>

## UpdateLabelSpec

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3016 · method

```
UpdateLabelSpec(P4Spec Spec, bool AllowSpew = true)
```

AST · строки 3016–3019

```
3018 Вызывает LogP4("", "label -i", Input: Spec.ToString(), AllowSpew: AllowSpew)
```

<a id="sym-4063"></a>

## UpdateLabelDescription

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3027 · method

```
UpdateLabelDescription(string Name, string NewDescription, bool AllowSpew = true)
```

AST · строки 3027–3058

```
3029 Объявляет — string LabelSpec;
3030 Если !LogP4Output(out LabelSpec, "", "label -o " + Name, AllowSpew: AllowSpew)
3032   Выбрасывает исключение — throw new P4Exception("Couldn't describe existing label '{0}', output was:\n", Name, LabelSpec);
3034 Объявляет — List<string> Lines = new List<string>(LabelSpec.Split('\n').Select(x => x.TrimEnd()));
3037 Объявляет — int Idx = 0;
3038 Цикл — for(; Idx < Lines.Count; Idx++)
3040   Если Lines[Idx].StartsWith("Description:")
3042     Объявляет — int EndIdx = Idx + 1;
3043     Цикл с условием — while(EndIdx < Lines.Count && (Lines[EndIdx].Length == 0 || Char.IsWhiteSpace(Lines[EndIdx][0]) || Lines[EndIdx].IndexOf(':') == -1))
3045       Операция — EndIdx++
3047     Вызывает Lines.RemoveRange(Idx, EndIdx - Idx)
3048     Выходит из ближайшего цикла или switch — break;
3053 Вызывает Lines.Insert(Idx, "Description:  " + NewDescription.Replace("\n", "\n\t"))
3054 Записывает в LabelSpec значение String.Join("\n", Lines)
3057 Вызывает LogP4("", "label -i", Input: LabelSpec, AllowSpew: AllowSpew)
```

<a id="sym-4064"></a>

## GetLatestCLNumber

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3067 · method

```
GetLatestCLNumber()
```

AST · строки 3067–3083

```
3069 Объявляет — string Output;
3070 Если !LogP4Output(out Output, "", "changes -s submitted -m1") || string.IsNullOrWhiteSpace(Output)
3072   Выбрасывает исключение — throw new InvalidOperationException("The depot should have at least one submitted changelist. Brand new depot?");
3075 Объявляет — Match Match = ChangesListOutputPattern.Match(Output);
3077 Если !Match.Success
3079   Выбрасывает исключение — throw new InvalidOperationException("The Perforce output is not in the expected format provided by 2014.1 documentation.");
3082 Возвращает Int32.Parse(Match.Groups["number"].Value)
```

<a id="sym-4065"></a>

## GetLabels

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3094 · method

```
GetLabels(string Filter, bool bCaseSensitive = true)
```

AST · строки 3094–3112

```
3096 Объявляет — List<P4Label> LabelList = new List<P4Label>();
3098 Объявляет — string Output;
3099 Если P4Output(out Output, "", "labels -t " + (bCaseSensitive ? "-e" : "-E") + Filter, null, false)
3101   Перебор — foreach (Match LabelMatch in LabelsListOutputPattern.Matches(Output))
3103     Вызывает LabelList.Add(new P4Label(LabelMatch.Groups["name"].Value, DateTime.ParseExact( LabelMatch.Groups["date"].Value, "yyyy/MM/dd HH:mm:ss", System.Globalization.CultureInfo.InvariantCulture) ))
3111 Возвращает LabelList.ToArray()
```

<a id="sym-4066"></a>

## ValidateLabelContent

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3118 · method

```
ValidateLabelContent(string LabelName)
```

AST · строки 3118–3135

```
3120 Объявляет — string Output;
3121 Если P4Output(out Output, "", "files -m 1 @" + LabelName, null, false)
3123   Если Output.StartsWith("//depot")
3126     Возвращает true
3130 Иначе
3131   Выбрасывает исключение — throw new InvalidOperationException("For some reason P4 files failed.");
3134 Возвращает false
```

<a id="sym-4067"></a>

## DepotToLocalPath

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3143 · method

```
DepotToLocalPath(string DepotFile, bool AllowSpew = true)
```

AST · строки 3143–3165

```
3146 Объявляет — string Command = String.Format("fstat \"{0}\"", DepotFile);
3149 Объявляет — string[] Lines;
3150 Если !P4Output(out Lines, "-z tag", Command, AllowSpew: AllowSpew)
3152   Выбрасывает исключение — throw new P4Exception("p4.exe {0} failed.", Command);
3156 Объявляет — const string ClientFilePrefix = "... clientFile ";
3157 Перебор — foreach(string Line in Lines)
3159   Если Line.StartsWith(ClientFilePrefix)
3161     Возвращает Line.Substring(ClientFilePrefix.Length)
3164 Возвращает null
```

<a id="sym-4068"></a>

## DepotToLocalPaths

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3173 · method

```
DepotToLocalPaths(string[] DepotFiles, bool AllowSpew = true)
```

AST · строки 3173–3243

```
3175 Объявляет — const int BatchSize = 20;
3178 Объявляет — List<string> Lines = new List<string>();
3179 Цикл — for(int Idx = 0; Idx < DepotFiles.Length; Idx += BatchSize)
3182   Объявляет — StringBuilder Command = new StringBuilder("fstat ");
3183   Цикл — for(int ArgIdx = Idx; ArgIdx < Idx + BatchSize && ArgIdx < DepotFiles.Length; ArgIdx++)
3185     Вызывает Command.AppendFormat(" {0}", CommandUtils.MakePathSafeToUseWithCommandLine(DepotFiles[ArgIdx]))
3189   Объявляет — string[] Output;
3190   Если !P4Output(out Output, "-z tag", Command.ToString(), AllowSpew: AllowSpew)
3192     Выбрасывает исключение — throw new P4Exception("p4.exe {0} failed.", Command);
3196   Вызывает Lines.AddRange(Output)
3200 Цикл — for(int LineIdx = 0; LineIdx < Lines.Count; LineIdx++)
3202   Если Lines[LineIdx].Length > 0 && !Lines[LineIdx].StartsWith("... ")
3204     Выбрасывает исключение — throw new AutomationException("Unexpected output from p4.exe fstat: {0}", Lines[LineIdx]);
3209 Объявляет — string[] LocalFiles = new string[DepotFiles.Length];
3210 Цикл — for(int FileIdx = 0, LineIdx = 0; FileIdx < DepotFiles.Length; FileIdx++)
3212   Объявляет — string DepotFile = DepotFiles[FileIdx];
3213   Если LineIdx == Lines.Count
3215     Выбрасывает исключение — throw new AutomationException("Unexpected end of output looking for file record for {0}", DepotFile);
3218   Иначе
3220     Цикл — for(; LineIdx < Lines.Count && Lines[LineIdx].Length > 0; LineIdx++)
3222       Объявляет — const string DepotFilePrefix = "... depotFile ";
3223       Если Lines[LineIdx].StartsWith(DepotFilePrefix) && !Lines[LineIdx].Substring(DepotFilePrefix.Length).Equals(DepotFile, StringComparison.InvariantCultureIgnoreCase)
3225         Выбрасывает исключение — throw new AutomationException("Expected file record for '{0}'; received output '{1}'", DepotFile, Lines[LineIdx]);
3228       Объявляет — const string ClientFilePrefix = "... clientFile ";
3229       Если Lines[LineIdx].StartsWith(ClientFilePrefix)
3231         Записывает в LocalFiles[FileIdx] значение Lines[LineIdx].Substring(ClientFilePrefix.Length)
3236     Цикл с условием — while(LineIdx < Lines.Count && Lines[LineIdx].Length == 0)
3238       Операция — LineIdx++
3242 Возвращает LocalFiles
```

<a id="sym-4069"></a>

## Where

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3253 · method

```
Where(string DepotFile, bool AllowSpew = true)
```

AST · строки 3253–3315

```
3256 Объявляет — string Command = String.Format("where \"{0}\"", DepotFile);
3259 Объявляет — string Output;
3260 Если !LogP4Output(out Output, "-z tag", Command, AllowSpew: AllowSpew)
3262   Выбрасывает исключение — throw new P4Exception("p4.exe {0} failed.", Command);
3266 Объявляет — string[] Lines = Output.Split(new char[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries);
3269 Если Lines.Length == 1 && Lines[0].EndsWith(" - file(s) not in client view.")
3271   Возвращает null
3275 Объявляет — List<P4WhereRecord> Records = new List<P4WhereRecord>();
3276 Цикл — for (int LineIdx = 0; LineIdx < Lines.Length; )
3278   Объявляет — P4WhereRecord Record = new P4WhereRecord();
3281   Если Lines[LineIdx].Trim() == "... unmap"
3283     Записывает в Record.bUnmap значение true
3284     Операция — LineIdx++
3288   Объявляет — const string DepotFilePrefix = "... depotFile ";
3289   Если LineIdx >= Lines.Length || !Lines[LineIdx].StartsWith(DepotFilePrefix)
3291     Выбрасывает исключение — throw new AutomationException("Unexpected output from p4 where: {0}", String.Join("\n", Lines.Skip(LineIdx)));
3293   Записывает в Record.DepotFile значение Lines[LineIdx++].Substring(DepotFilePrefix.Length).Trim()
3296   Объявляет — const string ClientFilePrefix = "... clientFile ";
3297   Если LineIdx >= Lines.Length || !Lines[LineIdx].StartsWith(ClientFilePrefix)
3299     Выбрасывает исключение — throw new AutomationException("Unexpected output from p4 where: {0}", String.Join("\n", Lines.Skip(LineIdx)));
3301   Записывает в Record.ClientFile значение Lines[LineIdx++].Substring(ClientFilePrefix.Length).Trim()
3304   Объявляет — const string PathPrefix = "... path ";
3305   Если LineIdx >= Lines.Length || !Lines[LineIdx].StartsWith(PathPrefix)
3307     Выбрасывает исключение — throw new AutomationException("Unexpected output from p4 where: {0}", String.Join("\n", Lines.Skip(LineIdx)));
3309   Записывает в Record.Path значение Lines[LineIdx++].Substring(PathPrefix.Length).Trim()
3312   Вызывает Records.Add(Record)
3314 Возвращает Records.ToArray()
```

<a id="sym-4070"></a>

## FileExistsInDepot

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3323 · method

```
FileExistsInDepot(string DepotFile, bool AllowSpew = false)
```

AST · строки 3323–3334

```
3325 Объявляет — string CommandLine = String.Format("fstat {0}", CommandUtils.MakePathSafeToUseWithCommandLine(DepotFile));
3327 Объявляет — string Output;
3328 Если !LogP4Output(out Output, "-z tag", CommandLine, AllowSpew: AllowSpew) || !Output.Contains("headRev") || Output.Contains("headAction delete")
3330   Возвращает false
3333 Возвращает true
```

<a id="sym-4071"></a>

## FStat

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3341 · method

```
FStat(string Filename)
```

AST · строки 3341–3389

```
3343 Объявляет — string Output;
3344 Объявляет — string Command = "fstat " + CommandUtils.MakePathSafeToUseWithCommandLine(Filename);
3345 Если !LogP4Output(out Output, "", Command)
3347   Выбрасывает исключение — throw new P4Exception("p4.exe {0} failed.", Command);
3350 Объявляет — P4FileStat Stat = P4FileStat.Invalid;
3352 Если Output.Contains("no such file(s)") == false
3354   Записывает в Output значение Output.Replace("\r", "")
3355   Объявляет — var FormLines = Output.Split('\n');
3356   Перебор — foreach (var Line in FormLines)
3358     Объявляет — var StatAttribute = Line.StartsWith("... ") ? Line.Substring(4) : Line;
3359     Объявляет — var StatPair = StatAttribute.Split(' ');
3360     Если StatPair.Length == 2 && !String.IsNullOrEmpty(StatPair[1])
3362       Выбор ветви — switch (StatPair[0])
3363         Операция — { case "type": // Use type (current CL if open) if possible ParseFileType(StatPair[1], ref Stat); break; case "headType": if (Stat.Type == P4FileType.Unknown) { ParseFileType(StatPair[1], ref Stat); } break; case "action": Stat.Action = ParseAction(StatPair[1]); break; case "change": Stat.Change = StatPair[1]; break; }
3383   Если Stat.IsValid == false
3385     Выбрасывает исключение — throw new AutomationException("Unable to parse fstat result for {0} (unknown file type).", Filename);
3388 Возвращает Stat
```

<a id="sym-4072"></a>

## ChangeFileType

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3397 · method

```
ChangeFileType(string Filename, P4FileAttributes Attributes, string Changelist = null)
```

AST · строки 3397–3414

```
3399 Вызывает Logger.LogDebug("ChangeFileType({Filename}, {Attributes}, {Arg2})", Filename, Attributes, String.IsNullOrEmpty(Changelist) ? "null" : Changelist)
3401 Объявляет — P4FileStat Stat = FStat(Filename);
3402 Если String.IsNullOrEmpty(Changelist)
3404   Записывает в Changelist значение (Stat.Action != P4Action.None) ? Stat.Change : "default"
3407 Если (Stat.Attributes & Attributes) != Attributes
3409   Объявляет — var CmdLine = String.Format("{0} -c {1} -t {2} {3}", (Stat.Action != P4Action.None) ? "reopen" : "open", Changelist, FileAttributesToString(Attributes | Stat.Attributes), CommandUtils.MakePathSafeToUseWithCommandLine(Filename));
3412   Вызывает LogP4("", CmdLine)
```

<a id="sym-4073"></a>

## ParseTaggedP4Output

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3421 · method

```
ParseTaggedP4Output(string Output)
```

AST · строки 3421–3477

```
3423 Объявляет — Dictionary<string, string> Tags = new Dictionary<string, string>(StringComparer.InvariantCultureIgnoreCase);
3424 Объявляет — var Lines = Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.RemoveEmptyEntries);
3425 Объявляет — string DelayKey = "";
3426 Объявляет — int DelayIndex = 0;
3427 Перебор — foreach (var Line in Lines)
3429   Объявляет — var TrimmedLine = Line.Trim();
3430   Если TrimmedLine.StartsWith("#") == false
3432     Если DelayKey != ""
3434       Если Line.StartsWith("\t")
3436         Если DelayIndex > 0
3438           Вызывает Tags.Add(String.Format("{0}{1}", DelayKey, DelayIndex), TrimmedLine)
3441         Иначе
3442           Вызывает Tags.Add(DelayKey, TrimmedLine)
3444         Операция — DelayIndex++
3445         Переходит к следующей итерации — continue;
3447       Записывает в DelayKey значение ""
3448       Записывает в DelayIndex значение 0
3450     Объявляет — var KeyEndIndex = TrimmedLine.IndexOf(':');
3451     Если KeyEndIndex >= 0
3453       Объявляет — var BaseKey = TrimmedLine.Substring(0, KeyEndIndex);
3456       Записывает в DelayIndex значение 0
3457       Объявляет — var Key = BaseKey;
3458       Цикл с условием — while(Tags.ContainsKey(Key))
3460         Операция — DelayIndex++
3461         Записывает в Key значение String.Format("{0}{1}", BaseKey, DelayIndex)
3464       Объявляет — var Value = TrimmedLine.Substring(KeyEndIndex + 1).Trim();
3465       Если Value == ""
3467         Записывает в DelayKey значение BaseKey
3470       Иначе
3471         Вызывает Tags.Add(Key, Value)
3476 Возвращает Tags
```

<a id="sym-4074"></a>

## FormatTaggedOutput

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3484 · method

```
FormatTaggedOutput(Dictionary<string, string> Record)
```

AST · строки 3484–3496

```
3486 Объявляет — StringBuilder Result = new StringBuilder();
3487 Перебор — foreach (KeyValuePair<string, string> Pair in Record)
3489   Если Result.Length > 0
3491     Вызывает Result.Append('\n')
3493   Вызывает Result.AppendFormat("{0}: {1}", Pair.Key, Pair.Value)
3495 Возвращает Result.ToString()
```

<a id="sym-4075"></a>

## DoesClientExist

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3504 · method

```
DoesClientExist(string ClientName, bool Quiet = false)
```

AST · строки 3504–3513

```
3506 Если !Quiet
3508   Вызывает Logger.LogDebug("Checking if client {ClientName} exists", ClientName)
3511 Объявляет — IProcessResult P4Result = P4(String.Format("-c {0}", ClientName), "where //...", Input: null, AllowSpew: false, WithClient: false);
3512 Возвращает P4Result.Output.IndexOf("unknown - use 'client' command", StringComparison.InvariantCultureIgnoreCase) < 0 && P4Result.Output.IndexOf("doesn't exist", StringComparison.InvariantCultureIgnoreCase) < 0
```

<a id="sym-4076"></a>

## GetClientInfo

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3521 · method

```
GetClientInfo(string ClientName, bool Quiet = false)
```

AST · строки 3521–3533

```
3523 Если !Quiet
3525   Вызывает Logger.LogDebug("Getting info for client {ClientName}", ClientName)
3527 Если !DoesClientExist(ClientName, Quiet)
3529   Возвращает null
3532 Возвращает GetClientInfoInternal(ClientName)
```

<a id="sym-4077"></a>

## ParseEnumValues

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3540 · method

```
ParseEnumValues(string ValueText, Type EnumType)
```

AST · строки 3540–3544

```
3542 Записывает в ValueText значение new Regex("[+ ]").Replace(ValueText, ",")
3543 Возвращает Enum.Parse(EnumType, ValueText, true)
```

<a id="sym-4078"></a>

## GetClientInfoInternal

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3551 · method

```
GetClientInfoInternal(string ClientName)
```

AST · строки 3551–3617

```
3553 Объявляет — P4ClientInfo Info = new P4ClientInfo();
3554 Объявляет — IProcessResult P4Result = P4(String.Format("client -o {0}", ClientName), AllowSpew: false, WithClient: false);
3555 Если P4Result.ExitCode == 0
3557   Объявляет — Dictionary<string, string> Tags = ParseTaggedP4Output(P4Result.Output);
3558   Записывает в Info.Name значение ClientName
3559   Вызывает Tags.TryGetValue("Host", out Info.Host)
3560   Вызывает Tags.TryGetValue("Root", out Info.RootPath)
3561   Если !String.IsNullOrEmpty(Info.RootPath)
3563     Записывает в Info.RootPath значение CommandUtils.ConvertSeparators(PathSeparator.Default, Info.RootPath)
3565   Вызывает Tags.TryGetValue("Owner", out Info.Owner)
3566   Вызывает Tags.TryGetValue("Stream", out Info.Stream)
3567   Объявляет — string AccessTime;
3568   Вызывает Tags.TryGetValue("Access", out AccessTime)
3569   Если !String.IsNullOrEmpty(AccessTime)
3571     Вызывает DateTime.TryParse(AccessTime, out Info.Access)
3574   Иначе
3575     Записывает в Info.Access значение DateTime.MinValue
3577   Объявляет — string LineEnd;
3578   Вызывает Tags.TryGetValue("LineEnd", out LineEnd)
3579   Если !String.IsNullOrEmpty(LineEnd)
3581     Записывает в Info.LineEnd значение (P4LineEnd)ParseEnumValues(LineEnd, typeof(P4LineEnd))
3583   Объявляет — string ClientOptions;
3584   Вызывает Tags.TryGetValue("Options", out ClientOptions)
3585   Если !String.IsNullOrEmpty(ClientOptions)
3587     Записывает в Info.Options значение (P4ClientOption)ParseEnumValues(ClientOptions, typeof(P4ClientOption))
3589   Объявляет — string SubmitOptions;
3590   Вызывает Tags.TryGetValue("SubmitOptions", out SubmitOptions)
3591   Если !String.IsNullOrEmpty(SubmitOptions)
3593     Записывает в Info.SubmitOptions значение (P4SubmitOption)ParseEnumValues(SubmitOptions, typeof(P4SubmitOption))
3595   Объявляет — string ClientMappingRoot = "//" + ClientName;
3596   Перебор — foreach (KeyValuePair<string, string> Pair in Tags)
3598     Если Pair.Key.StartsWith("View", StringComparison.InvariantCultureIgnoreCase)
3600       Объявляет — string Mapping = Pair.Value;
3601       Объявляет — int ClientStartIndex = Mapping.IndexOf(ClientMappingRoot, StringComparison.InvariantCultureIgnoreCase);
3602       Если ClientStartIndex > 0
3604         Объявляет — KeyValuePair<string, string> ViewPair = new KeyValuePair<string, string>( Mapping.Substring(0, ClientStartIndex - 1), Mapping.Substring(ClientStartIndex + ClientMappingRoot.Length));
3607         Вызывает Info.View.Add(ViewPair)
3613 Иначе
3614   Выбрасывает исключение — throw new AutomationException("p4 client -o {0} failed!", ClientName);
3616 Возвращает Info
```

<a id="sym-4079"></a>

## GetClientsForUser

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3626 · method

```
GetClientsForUser(string UserName, string PathUnderClientRoot = null, string AllowedStream = null)
```

AST · строки 3626–3670

```
3628 Объявляет — List<P4ClientInfo> ClientList = new List<P4ClientInfo>();
3631 Объявляет — string P4Command = String.Format("clients -u {0}", UserName);
3634 Если AllowedStream != null
3636   Обновляет P4Command операцией += с " -S " + AllowedStream
3639 Объявляет — string Output;
3640 Если !P4Output(out Output, "-ztag -F \"Client %client% Root %Root%\"", P4Command, AllowSpew: false, WithClient: false)
3642   Выбрасывает исключение — throw new AutomationException("p4 clients -u {0} failed.", UserName);
3646 Объявляет — Regex OutputSplitter = new Regex(@"Client (?<client>.+) Root (?<root>.*)");
3647 Объявляет — var Lines = Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.RemoveEmptyEntries);
3648 Перебор — foreach (string Line in Lines)
3650   Объявляет — Match RegexMatch = OutputSplitter.Match(Line);
3651   Объявляет — string ClientName = RegexMatch.Groups["client"].Value;
3652   Объявляет — string RootPath = RegexMatch.Groups["root"].Value;
3654   Если String.IsNullOrEmpty(ClientName) || String.IsNullOrEmpty(RootPath)
3656     Выбрасывает исключение — throw new AutomationException("Failed to retrieve p4 client info for user {0}. Unable to set up local environment", UserName);
3659   Если IsValidRootPathForFile(RootPath, PathUnderClientRoot)
3661     Объявляет — P4ClientInfo Info = GetClientInfoInternal(ClientName);
3662     Если Info == null
3664       Выбрасывает исключение — throw new AutomationException("Failed to retrieve p4 client info for user {0}. Unable to set up local environment", UserName);
3666     Вызывает ClientList.Add(Info)
3669 Возвращает ClientList.ToArray()
```

<a id="sym-4080"></a>

## IsValidClientForFile

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3672 · method

```
IsValidClientForFile(P4ClientInfo Info, string PathUnderClientRoot)
```

AST · строки 3672–3675

```
3674 Возвращает IsValidRootPathForFile(Info.RootPath, PathUnderClientRoot)
```

<a id="sym-4081"></a>

## IsValidRootPathForFile

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3677 · method

```
IsValidRootPathForFile(string RootPath, string PathUnderClientRoot)
```

AST · строки 3677–3691

```
3680 Объявляет — bool bAddClient = true;
3681 Если !String.IsNullOrEmpty(PathUnderClientRoot) && !String.IsNullOrEmpty(RootPath)
3683   Объявляет — var ClientRootPathWithSlash = RootPath;
3684   Если !ClientRootPathWithSlash.EndsWith("\\") && !ClientRootPathWithSlash.EndsWith("/")
3686     Записывает в ClientRootPathWithSlash значение CommandUtils.ConvertSeparators(PathSeparator.Default, ClientRootPathWithSlash + "/")
3688   Записывает в bAddClient значение PathUnderClientRoot.StartsWith(ClientRootPathWithSlash, StringComparison.CurrentCultureIgnoreCase)
3690 Возвращает bAddClient
```

<a id="sym-4082"></a>

## DeleteClient

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3699 · method

```
DeleteClient(string Name, bool Force = false, bool AllowSpew = true)
```

AST · строки 3699–3702

```
3701 Вызывает LogP4("", String.Format("client -d {0} {1}", (Force ? "-f" : ""), Name), WithClient: false, AllowSpew: AllowSpew)
```

<a id="sym-4083"></a>

## CreateClient

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3710 · method

```
CreateClient(P4ClientInfo ClientSpec, bool AllowSpew = true)
```

AST · строки 3710–3737

```
3712 Объявляет — string SpecInput = "Client: " + ClientSpec.Name + Environment.NewLine;
3713 Обновляет SpecInput операцией += с "Owner: " + ClientSpec.Owner + Environment.NewLine
3714 Обновляет SpecInput операцией += с "Host: " + ClientSpec.Host + Environment.NewLine
3715 Обновляет SpecInput операцией += с "Root: " + ClientSpec.RootPath + Environment.NewLine
3716 Если ClientSpec.Options != P4ClientOption.None
3718   Обновляет SpecInput операцией += с "Options: " + ClientSpec.Options.ToString().ToLowerInvariant().Replace(",", "") + Environment.NewLine
3720 Обновляет SpecInput операцией += с "SubmitOptions: " + ClientSpec.SubmitOptions.ToString().ToLowerInvariant().Replace(", ", "+") + Environment.NewLine
3721 Обновляет SpecInput операцией += с "LineEnd: " + ClientSpec.LineEnd.ToString().ToLowerInvariant() + Environment.NewLine
3722 Если ClientSpec.Stream != null
3724   Обновляет SpecInput операцией += с "Stream: " + ClientSpec.Stream + Environment.NewLine
3727 Иначе
3728   Обновляет SpecInput операцией += с "View:" + Environment.NewLine
3729   Перебор — foreach (KeyValuePair<string, string> Mapping in ClientSpec.View)
3731     Обновляет SpecInput операцией += с "\t" + Mapping.Key + " //" + ClientSpec.Name + Mapping.Value + Environment.NewLine
3734 Вызывает Logger.LogDebug("{Text}", SpecInput)
3735 Вызывает LogP4("", "client -i", SpecInput, AllowSpew: AllowSpew, WithClient: false)
3736 Возвращает ClientSpec
```

<a id="sym-4084"></a>

## Dirs

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3745 · method

```
Dirs(string CommandLine)
```

AST · строки 3745–3763

```
3747 Объявляет — var DirsCmdLine = String.Format("dirs {0}", CommandLine);
3748 Объявляет — IProcessResult P4Result = P4(DirsCmdLine, AllowSpew: false);
3749 Если P4Result.ExitCode != 0
3751   Выбрасывает исключение — throw new AutomationException("{0} failed.", DirsCmdLine);
3753 Объявляет — List<string> Result = new List<string>();
3754 Объявляет — var Lines = P4Result.Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.RemoveEmptyEntries);
3755 Перебор — foreach (string Line in Lines)
3757   Если !Line.Contains("no such file")
3759     Вызывает Result.Add(Line)
3762 Возвращает Result
```

<a id="sym-4085"></a>

## MapFileOutputToActions

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3770 · method

```
MapFileOutputToActions(string P4Output)
```

AST · строки 3770–3789

```
3772 Объявляет — Dictionary<string, string> Results = new Dictionary<string, string>();
3774 Объявляет — string[] Lines = P4Output.Split(new string[] { Environment.NewLine }, StringSplitOptions.RemoveEmptyEntries);
3776 Объявляет — Regex OutputSplitter = new Regex(@"(?<filename>.+)#(?<have>\d+|none) \- (?<action>[a-zA-Z/]+) .+");
3777 Перебор — foreach (string Line in Lines)
3779   Если !Line.Contains("no such file") && OutputSplitter.IsMatch(Line)
3781     Объявляет — Match RegexMatch = OutputSplitter.Match(Line);
3782     Объявляет — string Filename = RegexMatch.Groups["filename"].Value;
3783     Объявляет — string Action = RegexMatch.Groups["action"].Value;
3784     Вызывает Results.Add(Filename, Action)
3788 Возвращает Results
```

<a id="sym-4086"></a>

## Files

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3796 · method

```
Files(string CommandLine)
```

AST · строки 3796–3816

```
3798 Объявляет — List<string> DeleteActions = new List<string> { "delete", "move/delete", "archive", "purge" };
3799 Объявляет — string FilesCmdLine = String.Format("files {0}", CommandLine);
3800 Объявляет — IProcessResult P4Result = P4(FilesCmdLine, AllowSpew: false);
3801 Если P4Result.ExitCode != 0
3803   Выбрасывает исключение — throw new AutomationException("{0} failed.", FilesCmdLine);
3805 Объявляет — List<string> Result = new List<string>();
3806 Объявляет — Dictionary<string, string> FileActions = MapFileOutputToActions(P4Result.Output);
3808 Перебор — foreach (KeyValuePair<string, string> KV in FileActions)
3810   Если !DeleteActions.Contains(KV.Value)
3812     Вызывает Result.Add(KV.Key)
3815 Возвращает Result
```

<a id="sym-4087"></a>

## Opened

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3823 · method

```
Opened(string CommandLine)
```

AST · строки 3823–3844

```
3825 Объявляет — List<string> DeleteActions = new List<string> { "delete", "move/delete", "archive", "purge" };
3826 Объявляет — string FilesCmdLine = String.Format("opened {0}", CommandLine);
3827 Объявляет — IProcessResult P4Result = P4(FilesCmdLine, AllowSpew: false);
3828 Если P4Result.ExitCode != 0
3830   Выбрасывает исключение — throw new AutomationException("{0} failed.", FilesCmdLine);
3833 Объявляет — List<string> Result = new List<string>();
3834 Объявляет — Dictionary<string, string> FileActions = MapFileOutputToActions(P4Result.Output);
3836 Перебор — foreach (KeyValuePair<string, string> KV in FileActions)
3838   Если !DeleteActions.Contains(KV.Value)
3840     Вызывает Result.Add(KV.Key)
3843 Возвращает Result
```

<a id="sym-4088"></a>

## Print

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3852 · method

```
Print(string DepotPath, bool AllowSpew = true)
```

AST · строки 3852–3864

```
3854 Объявляет — string Output;
3855 Если !P4Output(out Output, "", "print -q " + DepotPath, AllowSpew: AllowSpew, WithClient: false)
3857   Выбрасывает исключение — throw new AutomationException("p4 print {0} failed", DepotPath);
3859 Если !Output.Trim().Contains("\n") && Output.Contains("no such file(s)")
3861   Выбрасывает исключение — throw new AutomationException("p4 print {0} failed", DepotPath);
3863 Возвращает Output
```

<a id="sym-4089"></a>

## PrintToFile

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3872 · method

```
PrintToFile(string DepotPath, string FileName, bool AllowSpew = true)
```

AST · строки 3872–3883

```
3874 Объявляет — string Output;
3875 Если !P4Output(out Output, "", "print -q -o \"" + FileName + "\" " + DepotPath, AllowSpew: AllowSpew, WithClient: false)
3877   Выбрасывает исключение — throw new AutomationException("p4 print {0} failed{1}{2}", DepotPath, Environment.NewLine, Output);
3879 Если !Output.Trim().Contains("\n") && Output.Contains("no such file(s)")
3881   Выбрасывает исключение — throw new AutomationException("p4 print {0} failed{1}{2}", DepotPath, Environment.NewLine, Output);
```

<a id="sym-4090"></a>

## StreamInterchanges

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3891 · method

```
StreamInterchanges(string StreamName, bool bReverse)
```

AST · строки 3891–3917

```
3893 Объявляет — string Output;
3894 Если !P4Output(out Output, "", String.Format("interchanges {0}-S {1} -F", bReverse? "-r " : "", StreamName), Input:null, AllowSpew:false)
3896   Выбрасывает исключение — throw new AutomationException("Couldn't get unintegrated stream changes from {0}", StreamName);
3899 Объявляет — List<int> Changelists = new List<int>();
3900 Если !Output.StartsWith("All revision(s) already integrated")
3902   Перебор — foreach(string Line in Output.Split('\n'))
3904     Объявляет — string[] Tokens = Line.Split(new char[]{ ' ' }, StringSplitOptions.RemoveEmptyEntries);
3905     Если Tokens.Length > 0
3907       Объявляет — int Changelist;
3908       Если Tokens[0] != "Change" || !int.TryParse(Tokens[1], out Changelist)
3910         Выбрасывает исключение — throw new AutomationException("Unexpected output from p4 interchanges: {0}", Line);
3912       Вызывает Changelists.Add(Changelist)
3916 Возвращает Changelists
```

<a id="sym-4091"></a>

## FileLog

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3925 · method

```
FileLog(P4FileLogOptions Options, params string[] FileSpecs)
```

AST · строки 3925–3928

```
3927 Возвращает FileLog(-1, -1, Options, FileSpecs)
```

<a id="sym-4092"></a>

## FileLog

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3937 · method

```
FileLog(int MaxChanges, P4FileLogOptions Options, params string[] FileSpecs)
```

AST · строки 3937–3940

```
3939 Возвращает FileLog(-1, MaxChanges, Options, FileSpecs)
```

<a id="sym-4093"></a>

## FileLog

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3950 · method

```
FileLog(int ChangeNumber, int MaxChanges, P4FileLogOptions Options, params string[] FileSpecs)
```

AST · строки 3950–3966

```
3952 Объявляет — P4FileRecord[] Records;
3953 Объявляет — P4ReturnCode ReturnCode = TryFileLog(ChangeNumber, MaxChanges, Options, FileSpecs, out Records);
3954 Если ReturnCode != null
3956   Если ReturnCode.Generic == P4GenericCode.Empty
3958     Возвращает new P4FileRecord[0]
3961   Иначе
3962     Выбрасывает исключение — throw new P4Exception(ReturnCode.ToString());
3965 Возвращает Records
```

<a id="sym-4094"></a>

## TryFileLog

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 3977 · method

```
TryFileLog(int ChangeNumber, int MaxChanges, P4FileLogOptions Options, string[] FileSpecs, out P4FileRecord[] OutRecords)
```

AST · строки 3977–4098

```
3980 Объявляет — List<string> Arguments = new List<string>();
3981 Если ChangeNumber > 0
3983   Вызывает Arguments.Add(String.Format("-c {0}", ChangeNumber))
3985 Если (Options & P4FileLogOptions.ContentHistory) != 0
3987   Вызывает Arguments.Add("-h")
3989 Если (Options & P4FileLogOptions.FollowAcrossBranches) != 0
3991   Вызывает Arguments.Add("-i")
3993 Если (Options & P4FileLogOptions.FullDescriptions) != 0
3995   Вызывает Arguments.Add("-l")
3997 Если (Options & P4FileLogOptions.LongDescriptions) != 0
3999   Вызывает Arguments.Add("-L")
4001 Если MaxChanges > 0
4003   Вызывает Arguments.Add(String.Format("-m {0}", MaxChanges))
4005 Если (Options & P4FileLogOptions.DoNotFollowPromotedTaskStreams) != 0
4007   Вызывает Arguments.Add("-p")
4009 Если (Options & P4FileLogOptions.IgnoreNonContributoryIntegrations) != 0
4011   Вызывает Arguments.Add("-s")
4015 Вызывает Arguments.Add("-t")
4018 Перебор — foreach(string FileSpec in FileSpecs)
4020   Вызывает Arguments.Add(CommandUtils.MakePathSafeToUseWithCommandLine(FileSpec))
4024 Объявляет — string CommandLine = String.Format("filelog {0}", String.Join(" ", Arguments));
4027 Объявляет — List<Dictionary<string, string>> RawRecords = P4TaggedOutput(CommandLine);
4030 Объявляет — List<P4FileRecord> Records = new List<P4FileRecord>();
4031 Перебор — foreach(Dictionary<string, string> RawRecord in RawRecords)
4034   Объявляет — P4ReturnCode OtherReturnCode;
4035   Если !VerifyReturnCode(RawRecord, "stat", out OtherReturnCode)
4037     Записывает в OutRecords значение null
4038     Возвращает OtherReturnCode
4042   Объявляет — string DepotPath = RawRecord["depotFile"];
4045   Объявляет — List<P4RevisionRecord> Revisions = new List<P4RevisionRecord>();
4046   Цикл — for(;;)
4048     Объявляет — string RevisionSuffix = String.Format("{0}", Revisions.Count);
4050     Объявляет — string RevisionNumberText;
4051     Если !RawRecord.TryGetValue("rev" + RevisionSuffix, out RevisionNumberText)
4053       Выходит из ближайшего цикла или switch — break;
4056     Объявляет — int RevisionNumber = int.Parse(RevisionNumberText);
4057     Объявляет — int RevisionChangeNumber = int.Parse(RawRecord["change" + RevisionSuffix]);
4058     Объявляет — P4Action Action = ParseActionText(RawRecord["action" + RevisionSuffix]);
4059     Объявляет — DateTime DateTime = UnixEpoch + TimeSpan.FromSeconds(long.Parse(RawRecord["time" + RevisionSuffix]));
4060     Объявляет — string Type = RawRecord["type" + RevisionSuffix];
4061     Объявляет — string UserName = RawRecord["user" + RevisionSuffix];
4062     Объявляет — string ClientName = RawRecord["client" + RevisionSuffix];
4063     Объявляет — long FileSize = RawRecord.ContainsKey("fileSize" + RevisionSuffix)? long.Parse(RawRecord["fileSize" + RevisionSuffix]) : -1;
4064     Объявляет — string Digest = RawRecord.ContainsKey("digest" + RevisionSuffix)? RawRecord["digest" + RevisionSuffix] : null;
4065     Объявляет — string Description = RawRecord["desc" + RevisionSuffix];
4068     Объявляет — List<P4IntegrationRecord> Integrations = new List<P4IntegrationRecord>();
4069     Цикл — for(;;)
4071       Объявляет — string IntegrationSuffix = String.Format("{0},{1}", Revisions.Count, Integrations.Count);
4073       Объявляет — string HowText;
4074       Если !RawRecord.TryGetValue("how" + IntegrationSuffix, out HowText)
4076         Выходит из ближайшего цикла или switch — break;
4079       Объявляет — P4IntegrateAction IntegrateAction = ParseIntegrateActionText(HowText);
4080       Объявляет — string OtherFile = RawRecord["file" + IntegrationSuffix];
4081       Объявляет — string StartRevisionText = RawRecord["srev" + IntegrationSuffix];
4082       Объявляет — string EndRevisionText = RawRecord["erev" + IntegrationSuffix];
4083       Объявляет — int StartRevisionNumber = (StartRevisionText == "#none")? 0 : int.Parse(StartRevisionText.Substring(1));
4084       Объявляет — int EndRevisionNumber = int.Parse(EndRevisionText.Substring(1));
4086       Вызывает Integrations.Add(new P4IntegrationRecord(IntegrateAction, OtherFile, StartRevisionNumber, EndRevisionNumber))
4090     Вызывает Revisions.Add(new P4RevisionRecord(RevisionNumber, RevisionChangeNumber, Action, Type, DateTime, UserName, ClientName, FileSize, Digest, Description, Integrations.ToArray()))
4094   Вызывает Records.Add(new P4FileRecord(DepotPath, Revisions.ToArray()))
4096 Записывает в OutRecords значение Records.ToArray()
4097 Возвращает null
```

<a id="sym-4095"></a>

## Streams

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4107 · method

```
Streams(string StreamPath)
```

AST · строки 4107–4110

```
4109 Возвращает Streams(StreamPath, -1, null, false)
```

<a id="sym-4096"></a>

## Streams

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4120 · method

```
Streams(string StreamPath, int MaxResults, string Filter, bool bUnloaded)
```

AST · строки 4120–4171

```
4123 Объявляет — StringBuilder CommandLine = new StringBuilder("streams");
4124 Если bUnloaded
4126   Вызывает CommandLine.Append(" -U")
4128 Если Filter != null
4130   Вызывает CommandLine.AppendFormat(" -F \"{0}\"", Filter)
4132 Если MaxResults > 0
4134   Вызывает CommandLine.AppendFormat(" -m {0}", MaxResults)
4136 Вызывает CommandLine.AppendFormat(" \"{0}\"", StreamPath)
4139 Объявляет — List<Dictionary<string, string>> RawRecords = P4TaggedOutput(CommandLine.ToString(), false);
4142 Объявляет — List<P4StreamRecord> Records = new List<P4StreamRecord>();
4143 Перебор — foreach(Dictionary<string, string> RawRecord in RawRecords)
4146   Объявляет — P4ReturnCode OtherReturnCode;
4147   Если !VerifyReturnCode(RawRecord, "stat", out OtherReturnCode)
4149     Выбрасывает исключение — throw new P4Exception(OtherReturnCode.ToString());
4153   Объявляет — string Stream = RawRecord["Stream"];
4154   Объявляет — DateTime Update = UnixEpoch + TimeSpan.FromSeconds(long.Parse(RawRecord["Update"]));
4155   Объявляет — DateTime Access = UnixEpoch + TimeSpan.FromSeconds(long.Parse(RawRecord["Access"]));
4156   Объявляет — string Owner = RawRecord["Owner"];
4157   Объявляет — string Name = RawRecord["Name"];
4158   Объявляет — string Parent = RawRecord["Parent"];
4159   Объявляет — P4StreamType Type = (P4StreamType)Enum.Parse(typeof(P4StreamType), RawRecord["Type"], true);
4160   Объявляет — string Description = RawRecord["desc"];
4161   Объявляет — P4StreamOptions Options = ParseStreamOptions(RawRecord["Options"]);
4162   Объявляет — Nullable<bool> FirmerThanParent = ParseNullableBool(RawRecord["firmerThanParent"]);
4163   Объявляет — bool ChangeFlowsToParent = bool.Parse(RawRecord["changeFlowsToParent"]);
4164   Объявляет — bool ChangeFlowsFromParent = bool.Parse(RawRecord["changeFlowsFromParent"]);
4165   Объявляет — string BaseParent = RawRecord["baseParent"];
4168   Вызывает Records.Add(new P4StreamRecord(Stream, Update, Access, Owner, Name, Parent, Type, Description, Options, FirmerThanParent, ChangeFlowsToParent, ChangeFlowsFromParent, BaseParent))
4170 Возвращает Records
```

<a id="sym-4097"></a>

## HaveFiles

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4181 · method

```
HaveFiles(string Pattern)
```

AST · строки 4181–4223

```
4183 Объявляет — List<P4HaveRecord> Files = new ();
4185 Объявляет — string CommandToRun = $"have \"{Pattern}\"";
4186 Объявляет — string CommandLine = $"{GlobalOptions} {CommandToRun}";
4191 Объявляет — Process Process = new Process();
4193 Записывает в Process.StartInfo.FileName значение HostPlatform.Current.P4Exe
4194 Записывает в Process.StartInfo.Arguments значение CommandLine
4195 Записывает в Process.StartInfo.UseShellExecute значение false
4196 Записывает в Process.StartInfo.RedirectStandardOutput значение true
4197 Записывает в Process.StartInfo.StandardOutputEncoding значение Encoding.UTF8
4198 Записывает в Process.StartInfo.RedirectStandardError значение false
4199 Записывает в Process.StartInfo.RedirectStandardInput значение false
4200 Записывает в Process.StartInfo.CreateNoWindow значение true
4201 Обновляет Process.OutputDataReceived операцией += с (s, e) => { if (e.Data != null) { Match Match = HaveFilesOutputPattern.Match(e.Data); if (Match.Success) { Files.Add(new P4HaveRecord(Match.Groups["depot"].Value, Match.Groups["client"].Value, Int32.Parse(Match.Groups["revision"].Value))); } } }
4213 Вызывает Process.Start()
4214 Вызывает Process.BeginOutputReadLine()
4215 Вызывает Process.WaitForExit()
4217 Если Process.ExitCode != 0
4219   Выбрасывает исключение — throw new P4Exception($"p4.exe {CommandLine} failed with code {Process.ExitCode}.");
4222 Возвращает Files
```

<a id="sym-4098"></a>

## ParseNullableBool

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4230 · method

```
ParseNullableBool(string Text)
```

AST · строки 4230–4243

```
4232 Выбор ветви — switch(Text)
4233   Операция — { case "true": return true; case "false": return false; case "n/a": return null; default: throw new P4Exception("Invalid value for nullable bool: {0}", Text); }
```

<a id="sym-4099"></a>

## ParseStreamOptions

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4250 · method

```
ParseStreamOptions(string Text)
```

AST · строки 4250–4283

```
4252 Объявляет — P4StreamOptions Options = 0;
4253 Перебор — foreach(string Option in Text.Split(' '))
4255   Выбор ветви — switch(Option)
4256     Операция — { case "locked": Options |= P4StreamOptions.Locked; break; case "ownersubmit": Options |= P4StreamOptions.OwnerSubmit; break; case "toparent": Options |= P4StreamOptions.ToParent; break; case "fromparent": Options |= P4StreamOptions.FromParent; break; case "mergedown": Options |= P4StreamOptions.MergeDown; break; case "unlocked": case "allsubmit": case "notoparent": case "nofromparent": case "mergeany": break; default: throw new P4Exception("Unknown stream option '{0}'", Option); }
4282 Возвращает Options
```

<a id="sym-4100"></a>

## GetEnumLookup

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4285 · method

```
GetEnumLookup()
```

AST · строки 4285–4297

```
4287 Объявляет — Dictionary<string, T> Lookup = new Dictionary<string, T>();
4288 Перебор — foreach(T Value in Enum.GetValues(typeof(T)))
4290   Перебор — foreach(MemberInfo Member in typeof(T).GetMember(Value.ToString()))
4292     Объявляет — string Description = Member.GetCustomAttribute<DescriptionAttribute>().Description;
4293     Вызывает Lookup.Add(Description, Value)
4296 Возвращает Lookup
```

<a id="sym-4101"></a>

## ParseActionText

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4301 · method

```
ParseActionText(string ActionText)
```

AST · строки 4301–4309

```
4303 Объявляет — P4Action Action;
4304 Если !DescriptionToAction.Value.TryGetValue(ActionText, out Action)
4306   Выбрасывает исключение — throw new P4Exception("Invalid action '{0}'", Action);
4308 Возвращает Action
```

<a id="sym-4102"></a>

## ParseIntegrateActionText

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4313 · method

```
ParseIntegrateActionText(string ActionText)
```

AST · строки 4313–4321

```
4315 Объявляет — P4IntegrateAction Action;
4316 Если !DescriptionToIntegrationAction.Value.TryGetValue(ActionText, out Action)
4318   Выбрасывает исключение — throw new P4Exception("Invalid integration action '{0}'", ActionText);
4320 Возвращает Action
```

<a id="sym-4103"></a>

## ParseDateTime

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4323 · method

```
ParseDateTime(string DateTimeText)
```

AST · строки 4323–4326

```
4325 Возвращает DateTime.ParseExact(DateTimeText, "yyyy/MM/dd HH:mm:ss", System.Globalization.CultureInfo.InvariantCulture)
```

<a id="sym-4104"></a>

## GetIntegrationSource

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4333 · method

```
GetIntegrationSource(string DepotPath)
```

AST · строки 4333–4360

```
4335 Объявляет — string Output;
4336 Если P4Output(out Output, "", "filelog -m 1 \"" + DepotPath + "\"", Input:null, AllowSpew:false)
4338   Перебор — foreach(string Line in Output.Split('\n').Select(x => x.Trim()))
4340     Объявляет — const string MergePrefix = "... ... merge from ";
4341     Если Line.StartsWith(MergePrefix)
4343       Возвращает Line.Substring(MergePrefix.Length, Line.LastIndexOf('#') - MergePrefix.Length)
4346     Объявляет — const string CopyPrefix = "... ... copy from ";
4347     Если Line.StartsWith(CopyPrefix)
4349       Возвращает Line.Substring(CopyPrefix.Length, Line.LastIndexOf('#') - CopyPrefix.Length)
4352     Объявляет — const string EditPrefix = "... ... edit from ";
4353     Если Line.StartsWith(EditPrefix)
4355       Возвращает Line.Substring(EditPrefix.Length, Line.LastIndexOf('#') - EditPrefix.Length)
4359 Возвращает null
```

<a id="sym-4105"></a>

## ParseFileType

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4370 · method

```
ParseFileType(string Filetype, ref P4FileStat Stat)
```

AST · строки 4370–4422

```
4372 Объявляет — KeyValuePair<object, string>[] AllFileTypes = GetEnumValuesAndKeywords(typeof(P4FileType));
4373 Объявляет — KeyValuePair<object, string>[] AllAttributes = GetEnumValuesAndKeywords(typeof(P4FileAttributes));
4375 Записывает в Stat.Type значение P4FileType.Unknown
4376 Записывает в Stat.Attributes значение P4FileAttributes.None
4379 Объявляет — KeyValuePair<object, string>[] OldFileFlags = GetEnumValuesAndKeywords(typeof(P4FileAttributes), OldStyleBinaryFlags);
4380 Перебор — foreach (KeyValuePair<object, string> FileTypeFlag in OldFileFlags)
4382   Если (!String.IsNullOrEmpty(FileTypeFlag.Value) && Char.ToLowerInvariant(FileTypeFlag.Value[0]) == Char.ToLowerInvariant(Filetype[0])) // @todo: This is a nasty hack to get .ipa files to work - RobM plz fix? || (FileTypeFlag.Value == "F" && Filetype == "ubinary")
4386     Записывает в Stat.IsOldType значение true
4387     Обновляет Stat.Attributes операцией |= с (P4FileAttributes)FileTypeFlag.Key
4388     Выходит из ближайшего цикла или switch — break;
4391 Если Stat.IsOldType
4393   Записывает в Filetype значение Filetype.Substring(1)
4396 Объявляет — var TypeAndAttributes = Filetype.Split('+');
4397 Перебор — foreach (KeyValuePair<object, string> FileType in AllFileTypes)
4399   Если FileType.Value == TypeAndAttributes[0]
4401     Записывает в Stat.Type значение (P4FileType)FileType.Key
4402     Выходит из ближайшего цикла или switch — break;
4406 Если TypeAndAttributes.Length > 1 && !String.IsNullOrEmpty(TypeAndAttributes[1])
4408   Объявляет — var FileAttributes = TypeAndAttributes[1];
4409   Цикл — for (int AttributeIndex = 0; AttributeIndex < FileAttributes.Length; ++AttributeIndex)
4411     Объявляет — char Attr = FileAttributes[AttributeIndex];
4412     Перебор — foreach (KeyValuePair<object, string> FileAttribute in AllAttributes)
4414       Если !String.IsNullOrEmpty(FileAttribute.Value) && FileAttribute.Value[0] == Attr
4416         Обновляет Stat.Attributes операцией |= с (P4FileAttributes)FileAttribute.Key
4417         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-4106"></a>

## ParseAction

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4424 · method

```
ParseAction(string Action)
```

AST · строки 4424–4437

```
4426 Объявляет — P4Action Result = P4Action.Unknown;
4427 Объявляет — KeyValuePair<object, string>[] AllActions = GetEnumValuesAndKeywords(typeof(P4Action));
4428 Перебор — foreach (KeyValuePair<object, string> ActionKeyword in AllActions)
4430   Если ActionKeyword.Value == Action
4432     Записывает в Result значение (P4Action)ActionKeyword.Key
4433     Выходит из ближайшего цикла или switch — break;
4436 Возвращает Result
```

<a id="sym-4107"></a>

## GetEnumValuesAndKeywords

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4439 · method

```
GetEnumValuesAndKeywords(Type EnumType)
```

AST · строки 4439–4449

```
4441 Объявляет — Array Values = Enum.GetValues(EnumType);
4442 Объявляет — KeyValuePair<object, string>[] ValuesAndKeywords = new KeyValuePair<object, string>[Values.Length];
4443 Объявляет — int ValueIndex = 0;
4444 Перебор — foreach (var Value in Values)
4446   Записывает в ValuesAndKeywords[ValueIndex++] значение new KeyValuePair<object, string>(Value, GetEnumDescription(EnumType, Value))
4448 Возвращает ValuesAndKeywords
```

<a id="sym-4108"></a>

## GetEnumValuesAndKeywords

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4451 · method

```
GetEnumValuesAndKeywords(Type EnumType, object[] Values)
```

AST · строки 4451–4460

```
4453 Объявляет — KeyValuePair<object, string>[] ValuesAndKeywords = new KeyValuePair<object, string>[Values.Length];
4454 Объявляет — int ValueIndex = 0;
4455 Перебор — foreach (var Value in Values)
4457   Записывает в ValuesAndKeywords[ValueIndex++] значение new KeyValuePair<object, string>(Value, GetEnumDescription(EnumType, Value))
4459 Возвращает ValuesAndKeywords
```

<a id="sym-4109"></a>

## GetEnumDescription

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4462 · method

```
GetEnumDescription(Type EnumType, object Value)
```

AST · строки 4462–4467

```
4464 Объявляет — MemberInfo[] MemberInfo = EnumType.GetMember(Value.ToString());
4465 Объявляет — var Atributes = MemberInfo[0].GetCustomAttributes(typeof(DescriptionAttribute), false);
4466 Возвращает ((DescriptionAttribute)Atributes[0]).Description
```

<a id="sym-4110"></a>

## FileAttributesToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4469 · method

```
FileAttributesToString(P4FileAttributes Attributes)
```

AST · строки 4469–4486

```
4471 Объявляет — KeyValuePair<object, string>[] AllAttributes = GetEnumValuesAndKeywords(typeof(P4FileAttributes));
4472 Объявляет — string Text = "";
4473 Перебор — foreach (KeyValuePair<object, string> Attr in AllAttributes)
4475   Объявляет — P4FileAttributes AttrValue = (P4FileAttributes)Attr.Key;
4476   Если (Attributes & AttrValue) == AttrValue
4478     Обновляет Text операцией += с Attr.Value
4481 Если String.IsNullOrEmpty(Text) == false
4483   Записывает в Text значение "+" + Text
4485 Возвращает Text
```

<a id="sym-4111"></a>

## CheckClientHasPendingChanges

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 4488 · method

```
CheckClientHasPendingChanges(string P4Client = null)
```

AST · строки 4488–4508

```
4490 Если P4Client == null
4492   Записывает в P4Client значение P4Env.Client
4495 Если String.IsNullOrEmpty(P4Client)
4497   Вызывает Logger.LogWarning("No Perforce client found.")
4498   Возвращает false
4501 Объявляет — List<ChangeRecord> PendingChanges;
4502 Объявляет — string P4GetPendingChangesArgs = $"-s pending -c {P4Client}";
4504 Вызывает Logger.LogInformation("Checking for pending changes...")
4505 Вызывает Changes(out PendingChanges, P4GetPendingChangesArgs)
4507 Возвращает PendingChanges.Count > 0
```

<a id="sym-4112"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/P4WriteConfig.cs, строка 22 · method

```
Execute()
```

AST · строки 22–103

```
24 Вызывает Logger.LogInformation("Setting up Perforce environment.")
27 Объявляет — string Port = ParseParamValue("p4port", "");
28 Объявляет — string User = ParseParamValue("p4user", "");
30 Объявляет — bool SetIgnore = ParseParam("setignore");
31 Объявляет — bool ListOnly = ParseParam("listonly");
34 Если !string.IsNullOrEmpty(Port)
36   Вызывает Environment.SetEnvironmentVariable(EnvVarNames.P4Port, Port)
39 Если !string.IsNullOrEmpty(User)
41   Вызывает Environment.SetEnvironmentVariable(EnvVarNames.User, User)
45 Защищённый блок — try
47   Вызывает CommandUtils.InitP4Environment()
48   Вызывает CommandUtils.InitDefaultP4Connection()
50   Обработчик исключения — catch (Exception Ex)
52     Вызывает Logger.LogError("Unable to find matching Perforce info. If the below does not help try P4WriteConfig -p4port=<server:port> and -p4user=<username> to supply more info")
53     Вызывает Logger.LogError(Ex, "{Message}", Ex.Message)
54     Возвращает ExitCode.Error_Arguments
58 Объявляет — StringBuilder P4Config = new StringBuilder();
60 Вызывает P4Config.AppendLine($"P4PORT={P4Env.ServerAndPort}")
61 Вызывает P4Config.AppendLine($"P4USER={P4Env.User}")
62 Вызывает P4Config.AppendLine($"P4CLIENT={P4Env.Client}")
64 Если SetIgnore
67   Объявляет — string IgnorePath = Directory.EnumerateFiles(Unreal.RootDirectory.FullName, "*p4ignore*", SearchOption.TopDirectoryOnly).FirstOrDefault();
68   Если string.IsNullOrEmpty(IgnorePath)
70     Записывает в IgnorePath значение Path.Combine(Unreal.EngineDirectory.ToString(), "Extras", "Perforce", "p4ignore")
73   Иначе
75     Записывает в IgnorePath значение Path.GetFileName(IgnorePath)
77   Вызывает P4Config.AppendLine($"P4IGNORE={IgnorePath}")
80 Объявляет — string P4Settings = P4Config.ToString();
82 Записывает в (string P4ConfigDirectory, string P4ConfigFilename) значение GenerateP4ConfigPath()
84 Объявляет — string FullP4ConfigPath = Path.Combine(P4ConfigDirectory, P4ConfigFilename);
86 Вызывает Logger.LogInformation("***\nWriting\n----------\n{Settings}----------\nto '{OutputPath}'\n***", P4Settings.Replace("\r\n", "\n"), FullP4ConfigPath)
88 Если !ListOnly
90   Вызывает File.WriteAllText(FullP4ConfigPath, P4Settings)
92   Вызывает Logger.LogInformation("Wrote P4 settings to {OutputPath}", FullP4ConfigPath)
94   Вызывает P4.P4(string.Format("set P4CONFIG={0}", P4ConfigFilename))
95   Вызывает Logger.LogInformation("set P4CONFIG={Filename}", P4ConfigFilename)
98 Иначе
99   Вызывает Logger.LogInformation("Skipped write")
102 Возвращает ExitCode.Success
```

<a id="sym-4113"></a>

## GenerateP4ConfigPath

Source/Programs/AutomationTool/AutomationUtils/P4WriteConfig.cs, строка 111 · method

```
GenerateP4ConfigPath()
```

AST · строки 111–153

```
113 Объявляет — bool ReplaceEnv = ParseParam("replaceenv");
115 Записывает в (string OutputDirectory, string Filename) значение ParseCmdlinePath()
117 Если string.IsNullOrEmpty(OutputDirectory)
120   Записывает в OutputDirectory значение Environment.CurrentDirectory
123 Если string.IsNullOrEmpty(Filename)
127   Записывает в Filename значение FindP4ConfigEnvValue()
128   Если string.IsNullOrEmpty(Filename)
130     Записывает в Filename значение DefaultFilename
134 Иначе
136   Объявляет — string EnvFilename = FindP4ConfigEnvValue();
138   Если !string.IsNullOrEmpty(EnvFilename) && Filename != EnvFilename
140     Если ReplaceEnv
142       Вызывает Logger.LogWarning("Changing P4CONFIG from '{CurrentName} to '{NewName}'", EnvFilename, Filename)
145     Иначе
146       Выбрасывает исключение — throw new AutomationException("The provided filename '{0}' will not work with the current environment setting 'P4CONFIG={1}'" + "\nEither update the -path parameter or use '-ReplaceEnv' to change the environment setting", Filename, EnvFilename);
152 Возвращает (OutputDirectory, Filename)
```

<a id="sym-4114"></a>

## ParseCmdlinePath

Source/Programs/AutomationTool/AutomationUtils/P4WriteConfig.cs, строка 160 · method

```
ParseCmdlinePath()
```

AST · строки 160–186

```
162 Объявляет — string CmdlinePath = ParseParamValue("path", "");
164 Объявляет — string Directory = "";
165 Объявляет — string Filename = "";
167 Если !string.IsNullOrEmpty(CmdlinePath)
169   Если Path.HasExtension(CmdlinePath)
171     Записывает в Directory значение Path.GetDirectoryName(CmdlinePath)
172     Записывает в Filename значение Path.GetFileName(CmdlinePath)
175   Иначе
176     Записывает в Directory значение CmdlinePath
179   Если !string.IsNullOrEmpty(Directory) && !DirectoryExists(Directory)
181     Выбрасывает исключение — throw new AutomationException("Directory {0} does not exist, please create it before calling the script", Directory);
185 Возвращает (Directory, Filename)
```

<a id="sym-4115"></a>

## FindP4ConfigEnvValue

Source/Programs/AutomationTool/AutomationUtils/P4WriteConfig.cs, строка 192 · method

```
FindP4ConfigEnvValue()
```

AST · строки 192–207

```
194 Объявляет — string Filename = DefaultFilename;
196 Объявляет — IProcessResult P4SetResult = P4.P4("set -q P4CONFIG");
197 Если P4SetResult.ExitCode == 0
199   Объявляет — string[] Tokens = P4SetResult.Output.Trim().Split("=");
200   Если Tokens.Length == 2
202     Записывает в Filename значение Tokens[1]
206 Возвращает Filename
```

<a id="sym-4116"></a>

## UnpakBuild

Source/Programs/AutomationTool/AutomationUtils/PackageUtils.cs, строка 25 · method

```
UnpakBuild(FileReference ProjectFile, string SourceDirectory, List<string> PakFiles, string TargetDirectory, string CryptoFilename, string AdditionalArgs)
```

AST · строки 25–46

```
27 Если !CommandUtils.DirectoryExists(SourceDirectory)
29   Вызывает Logger.LogError("Pak file directory {SourceDirectory} doesn't exist.", SourceDirectory)
30   Завершает вызов без значения
33 Объявляет — string UnrealPakExe = CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, "Engine/Binaries/Win64/UnrealPak.exe");
34 Вызывает CommandUtils.CreateDirectory(TargetDirectory)
36 Объявляет — string ProjectArg = ProjectFile != null ? ProjectFile.FullName : "";
38 Вызывает Parallel.ForEach(PakFiles, pakFile => { string PathFileFullPath = CommandUtils.CombinePaths(SourceDirectory, pakFile); string UnrealPakCommandLine = string.Format("{0} {1} -Extract {2} -ExtractToMountPoint -cryptokeys=\"{3}\" {4}", ProjectArg, PathFileFullPath, TargetDirectory, CryptoFilename, AdditionalArgs); CommandUtils.RunAndLog(CommandUtils.CmdEnv, UnrealPakExe, UnrealPakCommandLine, Options: CommandUtils.ERunOptions.Default | CommandUtils.ERunOptions.UTF8Output | CommandUtils.ERunOptions.SpewIsVerbose); //CommandUtils.Log(UnrealPakCommandLine); })
```

<a id="sym-4117"></a>

## SortFilesByPatchLayers

Source/Programs/AutomationTool/AutomationUtils/PackageUtils.cs, строка 48 · method

```
SortFilesByPatchLayers(FileInfo[] FileInfoList)
```

AST · строки 48–75

```
50 Объявляет — int NumLevels = 0;
51 Объявляет — bool FoundFilesInLevel = true;
53 Цикл с условием — while (FoundFilesInLevel)
55   Записывает в FoundFilesInLevel значение false
56   Объявляет — string PatchPakSuffix = String.Format("_{0}_P", NumLevels);
57   Если FileInfoList.Any(fileInfo => Path.GetFileNameWithoutExtension(fileInfo.Name).EndsWith(PatchPakSuffix))
59     Операция — NumLevels++
60     Записывает в FoundFilesInLevel значение true
64 Объявляет — List<FileInfo>[] FileList = new List<FileInfo>[NumLevels + 1];
66 Записывает в FileList[0] значение FileInfoList.Where(fileInfo => !Path.GetFileNameWithoutExtension(fileInfo.Name).EndsWith("_P")).ToList()
68 Цикл — for (int PatchLevel = 0; PatchLevel < NumLevels; PatchLevel++)
70   Объявляет — string PatchPakSuffix = String.Format("_{0}_P", NumLevels);
71   Записывает в FileList[PatchLevel + 1] значение FileInfoList.Where(fileInfo => Path.GetFileNameWithoutExtension(fileInfo.Name).EndsWith(PatchPakSuffix)).ToList()
74 Возвращает FileList
```

<a id="sym-4118"></a>

## GetFileListByPatchLayers

Source/Programs/AutomationTool/AutomationUtils/PackageUtils.cs, строка 77 · method

```
GetFileListByPatchLayers(FileInfo[] PakFiles, out List<string>[] PatchLayers)
```

AST · строки 77–82

```
79 Объявляет — List<FileInfo>[] SortedLayers = SortFilesByPatchLayers(PakFiles);
81 Записывает в PatchLayers значение SortedLayers.Select(patchLayer => patchLayer.Select(fileInfo => fileInfo.Name).ToList()).ToArray()
```

<a id="sym-4119"></a>

## ExtractPakFiles

Source/Programs/AutomationTool/AutomationUtils/PackageUtils.cs, строка 95 · method

```
ExtractPakFiles(DirectoryInfo SourceDirectory, string TargetDirectory, string CryptoKeysFilename, string AdditionalArgs, bool bExtractByLayers, FileReference ProjectFile=null)
```

AST · строки 95–116

```
97 Объявляет — FileInfo[] PakFiles = SourceDirectory.GetFiles("*.pak", SearchOption.TopDirectoryOnly);
99 Если bExtractByLayers
101   Объявляет — List<string>[] PatchLayers;
103   Вызывает GetFileListByPatchLayers(PakFiles, out PatchLayers)
105   Объявляет — int NumLayers = PatchLayers.Length;
107   Цикл — for (int layerIndex = 0; layerIndex < NumLayers; layerIndex++)
109     Вызывает UnpakBuild(ProjectFile, SourceDirectory.FullName, PatchLayers[layerIndex], TargetDirectory, CryptoKeysFilename, AdditionalArgs)
113 Иначе
114   Вызывает UnpakBuild(ProjectFile, SourceDirectory.FullName, PakFiles.Select(file => file.Name).ToList(), TargetDirectory, CryptoKeysFilename, AdditionalArgs)
```

<a id="sym-4120"></a>

## RetrieveFileSource

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 21 · method

```
RetrieveFileSource(string Name, string InType = "Misc", string InPlatform = null, string SubType = null)
```

Явное объявление · строки 21–21

```
21 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4121"></a>

## RetrieveFileSource

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 22 · method

```
RetrieveFileSource(object HintObject)
```

Явное объявление · строки 22–22

```
22 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4122"></a>

## GetVariable

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 23 · method

```
GetVariable(string VariableName)
```

Явное объявление · строки 23–23

```
23 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4123"></a>

## RunExternalCommand

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 24 · method

```
RunExternalCommand(string Command, string Params, bool bRequiresPrivilegeElevation, bool bUnattended, bool bCreateWindow)
```

Явное объявление · строки 24–24

```
24 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4124"></a>

## Log

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 25 · method

```
Log(string Message)
```

Явное объявление · строки 25–25

```
25 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4125"></a>

## ReportError

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 26 · method

```
ReportError(string Message)
```

Явное объявление · строки 26–26

```
26 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4126"></a>

## PauseForUser

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 27 · method

```
PauseForUser(string Message)
```

Явное объявление · строки 27–27

```
27 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4127"></a>

## ReadInputInt

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 28 · method

```
ReadInputInt(string Prompt, List<string> Options, bool bIsCancellable, int DefaultValue = -1)
```

Явное объявление · строки 28–28

```
28 Объявляет член интерфейса ITurnkeyContext. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4128"></a>

## DeviceInfo

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 45 · method

```
DeviceInfo(UnrealTargetPlatform Platform)
```

Границы Ctags · строки 45–48

```
47 Записывает в this.Platform значение Platform
```

<a id="sym-4129"></a>

## DeviceInfo

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 50 · method

```
DeviceInfo(UnrealTargetPlatform Platform, string Name, string Id, string SoftwareVersion, string Type, bool bIsDefault, bool bCanConnect, Dictionary<string, string> PlatformValues = null, AutoSoftwareUpdateMode AutoSoftwareUpdates = AutoSoftwareUpdateMode.Unknown)
```

Границы Ctags · строки 50–64

```
52 Записывает в this.Platform значение Platform
53 Записывает в this.Name значение Name
54 Записывает в this.Id значение Id
55 Записывает в this.SoftwareVersion значение SoftwareVersion
56 Записывает в this.Type значение Type
57 Записывает в this.bIsDefault значение bIsDefault
58 Записывает в this.bCanConnect значение bCanConnect
59 Записывает в this.AutoSoftwareUpdates значение AutoSoftwareUpdates
60 Если PlatformValues != null
62   Записывает в this.PlatformValues значение new Dictionary<string, string>(PlatformValues)
```

<a id="sym-4130"></a>

## TargetPlatformDescriptor

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 89 · method

```
TargetPlatformDescriptor(UnrealTargetPlatform InType)
```

Границы Ctags · строки 89–93

```
91 Записывает в Type значение InType
92 Записывает в CookFlavor значение ""
```

<a id="sym-4131"></a>

## TargetPlatformDescriptor

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 94 · method

```
TargetPlatformDescriptor(UnrealTargetPlatform InType, string InCookFlavor)
```

Границы Ctags · строки 94–98

```
96 Записывает в Type значение InType
97 Записывает в CookFlavor значение InCookFlavor ?? ""
```

<a id="sym-4132"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 100 · method

```
ToString()
```

AST · строки 100–103

```
102 Возвращает Type.ToString()
```

<a id="sym-4133"></a>

## InitializePlatforms

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 112 · method

```
InitializePlatforms(HashSet<Assembly> AssembliesWithPlatforms)
```

AST · строки 112–132

```
114 Вызывает Logger.LogDebug("Creating platforms.")
117 Перебор — foreach (Assembly ScriptAssembly in AssembliesWithPlatforms)
119   Вызывает CreatePlatformsFromAssembly(ScriptAssembly)
122 Перебор — foreach (UnrealTargetPlatform PlatformType in UnrealTargetPlatform.GetValidPlatforms())
124   Объявляет — TargetPlatformDescriptor TargetDesc = new TargetPlatformDescriptor(PlatformType);
125   Объявляет — Platform ExistingInstance;
126   Если AllPlatforms.TryGetValue(TargetDesc, out ExistingInstance) == false
128     Вызывает Logger.LogDebug("Creating placeholder platform for target: {TargetType}", TargetDesc.Type)
129     Вызывает AllPlatforms.Add(TargetDesc, new Platform(TargetDesc.Type))
```

<a id="sym-4134"></a>

## CreatePlatformsFromAssembly

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 134 · method

```
CreatePlatformsFromAssembly(Assembly ScriptAssembly)
```

AST · строки 134–186

```
136 Вызывает Logger.LogDebug("Looking for platforms in {Location}", ScriptAssembly.Location)
137 Объявляет — Type[] AllTypes = null;
138 Защищённый блок — try
140   Записывает в AllTypes значение ScriptAssembly.GetTypes()
142   Обработчик исключения — catch (Exception Ex)
144     Вызывает Logger.LogError("Failed to get assembly types for {Location}", ScriptAssembly.Location)
145     Если Ex is ReflectionTypeLoadException
147       Объявляет — ReflectionTypeLoadException TypeLoadException = (ReflectionTypeLoadException)Ex;
148       Если !IsNullOrEmpty(TypeLoadException.LoaderExceptions)
150         Вызывает Logger.LogError("Loader Exceptions:")
151         Перебор — foreach (Exception LoaderException in TypeLoadException.LoaderExceptions)
153           Вызывает Logger.LogError(LoaderException, "{Text}", LogUtils.FormatException(LoaderException))
157       Иначе
158         Вызывает Logger.LogError("No Loader Exceptions available.")
162     Выбрасывает исключение — throw;
164 Перебор — foreach (Type PotentialPlatformType in AllTypes)
166   Если PotentialPlatformType != typeof(Platform) && typeof(Platform).IsAssignableFrom(PotentialPlatformType) && !PotentialPlatformType.IsAbstract
168     Вызывает Logger.LogDebug("Creating platform {Platform} from {Location}.", PotentialPlatformType.Name, ScriptAssembly.Location)
169     Объявляет — Platform PlatformInstance = Activator.CreateInstance(PotentialPlatformType) as Platform;
170     Объявляет — TargetPlatformDescriptor PlatformDesc = PlatformInstance.GetTargetPlatformDescriptor();
172     Объявляет — Platform ExistingInstance;
173     Если !AllPlatforms.TryGetValue(PlatformDesc, out ExistingInstance)
175       Вызывает AllPlatforms.Add(PlatformDesc, PlatformInstance)
178     Иначе
179       Если ExistingInstance.GetType() != PlatformInstance.GetType()
181         Вызывает Logger.LogWarning("Platform {Platform} already exists", PotentialPlatformType.Name)
```

<a id="sym-4135"></a>

## Platform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 191 · method

```
Platform(UnrealTargetPlatform PlatformType)
```

Границы Ctags · строки 191–197

```
193 Записывает в TargetPlatformType значение PlatformType
194 Записывает в TargetIniPlatformType значение PlatformType
196 Вызывает Encoding.RegisterProvider(CodePagesEncodingProvider.Instance)
```

<a id="sym-4136"></a>

## PlatformSetupParams

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 203 · method

```
PlatformSetupParams(ref ProjectParams ProjParams)
```

AST · строки 203–206

```
204 Пустое тело функции.
```

<a id="sym-4137"></a>

## GetTargetPlatformDescriptor

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 208 · method

```
GetTargetPlatformDescriptor()
```

AST · строки 208–211

```
210 Возвращает new TargetPlatformDescriptor(TargetPlatformType, "")
```

<a id="sym-4138"></a>

## GetPlatformUATDependencies

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 218 · method

```
GetPlatformUATDependencies(DirectoryReference ProjectDirectory, List<FileReference> Dependencies)
```

AST · строки 218–221

```
219 Пустое тело функции.
```

<a id="sym-4139"></a>

## GetDevices

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 226 · method

```
GetDevices()
```

AST · строки 226–229

```
228 Возвращает null
```

<a id="sym-4140"></a>

## GetDeviceByName

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 231 · method

```
GetDeviceByName( string DeviceName )
```

AST · строки 231–247

```
233 Объявляет — DeviceInfo[] Devices = GetDevices();
234 Если Devices == null
236   Возвращает null
239 Объявляет — DeviceInfo Device = Array.Find(Devices, x => string.Compare(x.Id, DeviceName, true) == 0);
241 Если Device == null
243   Записывает в Device значение Array.Find(Devices, x => string.Compare(x.Name, DeviceName, true) == 0)
245 Возвращает Device
```

<a id="sym-4141"></a>

## InstallSDK

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 249 · method

```
InstallSDK(BuildCommand BuildCommand, ITurnkeyContext TurnkeyContext, DeviceInfo Device, bool bUnattended, bool bSdkAlreadyInstalled)
```

AST · строки 249–267

```
251 Объявляет — string Command, Params;
253 Объявляет — bool bRequiresPrivilegeElevation = false;
254 Объявляет — bool bCreateWindow = false;
255 Если Device != null && GetDeviceUpdateSoftwareCommand(out Command, out Params, ref bRequiresPrivilegeElevation, ref bCreateWindow, TurnkeyContext, Device)
257   Объявляет — int ExitCode = TurnkeyContext.RunExternalCommand(Command, Params, bRequiresPrivilegeElevation, bUnattended, bCreateWindow);
258   Возвращает OnSDKInstallComplete(ExitCode, TurnkeyContext, Device)
260 Иначе
260   Если Device == null && GetSDKInstallCommand(out Command, out Params, ref bRequiresPrivilegeElevation, ref bCreateWindow, TurnkeyContext, bSdkAlreadyInstalled)
262     Объявляет — int ExitCode = TurnkeyContext.RunExternalCommand(Command, Params, bRequiresPrivilegeElevation, bUnattended, bCreateWindow);
263     Возвращает OnSDKInstallComplete(ExitCode, TurnkeyContext, null)
266 Возвращает false
```

<a id="sym-4142"></a>

## PostSDKSetup

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 269 · method

```
PostSDKSetup(ITurnkeyContext TurnkeyContext, bool bUnattended)
```

AST · строки 269–272

```
271 Возвращает true
```

<a id="sym-4143"></a>

## GetCodeSpecifiedSdkVersions

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 279 · method

```
GetCodeSpecifiedSdkVersions()
```

AST · строки 279–282

```
281 Возвращает new string[] { }
```

<a id="sym-4144"></a>

## GetCodeSpecifiedDeviceSoftwareUpdateVersions

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 288 · method

```
GetCodeSpecifiedDeviceSoftwareUpdateVersions()
```

AST · строки 288–291

```
290 Возвращает new string[] { }
```

<a id="sym-4145"></a>

## GetSDKInstallCommand

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 293 · method

```
GetSDKInstallCommand(out string Command, out string Params, ref bool bRequiresPrivilegeElevation, ref bool bCreateWindow, ITurnkeyContext TurnkeyContext)
```

AST · строки 293–298

```
295 Записывает в Command значение null
296 Записывает в Params значение null
297 Возвращает false
```

<a id="sym-4146"></a>

## GetSDKInstallCommand

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 300 · method

```
GetSDKInstallCommand(out string Command, out string Params, ref bool bRequiresPrivilegeElevation, ref bool bCreateWindow, ITurnkeyContext TurnkeyContext, bool bSdkAlreadyInstalled)
```

AST · строки 300–303

```
302 Возвращает GetSDKInstallCommand(out Command, out Params, ref bRequiresPrivilegeElevation, ref bCreateWindow, TurnkeyContext)
```

<a id="sym-4147"></a>

## GetDeviceUpdateSoftwareCommand

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 305 · method

```
GetDeviceUpdateSoftwareCommand(out string Command, out string Params, ref bool bRequiresPrivilegeElevation, ref bool bCreateWindow, ITurnkeyContext TurnkeyContext, DeviceInfo Device = null)
```

AST · строки 305–310

```
307 Записывает в Command значение null
308 Записывает в Params значение null
309 Возвращает false
```

<a id="sym-4148"></a>

## OnSDKInstallComplete

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 319 · method

```
OnSDKInstallComplete(int ExitCode, ITurnkeyContext TurnkeyContext, DeviceInfo Device)
```

AST · строки 319–322

```
321 Возвращает ExitCode == 0
```

<a id="sym-4149"></a>

## PersistSdkRootVar

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 324 · method

```
PersistSdkRootVar()
```

AST · строки 324–326

```
325 Пустое тело функции.
```

<a id="sym-4150"></a>

## GetSDKCreationHelp

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 328 · method

```
GetSDKCreationHelp()
```

AST · строки 328–331

```
330 Возвращает null
```

<a id="sym-4151"></a>

## UpdateHostPrerequisites

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 333 · method

```
UpdateHostPrerequisites(BuildCommand Command, ITurnkeyContext TurnkeyContext, bool bVerifyOnly)
```

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-4152"></a>

## UpdateDevicePrerequisites

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 338 · method

```
UpdateDevicePrerequisites(DeviceInfo Device, BuildCommand Command, ITurnkeyContext TurnkeyContext, bool bVerifyOnly)
```

AST · строки 338–341

```
340 Возвращает true
```

<a id="sym-4153"></a>

## SetDeviceAutoSoftwareUpdateMode

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 343 · method

```
SetDeviceAutoSoftwareUpdateMode(DeviceInfo Device, bool bEnableAutoSoftwareUpdates)
```

AST · строки 343–347

```
345 Вызывает Logger.LogWarning("{PlatformType} does not implement SetDeviceAutoSoftwareUpdateMode", PlatformType)
346 Возвращает false
```

<a id="sym-4154"></a>

## Package

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 357 · method

```
Package(ProjectParams Params, DeploymentContext SC, int WorkingCL)
```

AST · строки 357–360

```
359 Выбрасывает исключение — throw new AutomationException("{0} does not yet implement Packaging.", PlatformType);
```

<a id="sym-4155"></a>

## ExtractPackage

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 368 · method

```
ExtractPackage(ProjectParams Params, string SourcePath, string DestinationPath)
```

AST · строки 368–371

```
370 Выбрасывает исключение — throw new AutomationException("{0} does not yet implement ExtractPackage.", PlatformType);
```

<a id="sym-4156"></a>

## ProcessArchivedProject

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 378 · method

```
ProcessArchivedProject(ProjectParams Params, DeploymentContext SC)
```

AST · строки 378–380

```
379 Пустое тело функции.
```

<a id="sym-4157"></a>

## GetConnectedDevices

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 387 · method

```
GetConnectedDevices(ProjectParams Params, out List<string> Devices)
```

AST · строки 387–391

```
389 Записывает в Devices значение null
390 Вызывает Logger.LogWarning("{PlatformType} does not implement GetConnectedDevices", PlatformType)
```

<a id="sym-4158"></a>

## PreStage

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 398 · method

```
PreStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 398–401

```
399 Пустое тело функции.
```

<a id="sym-4159"></a>

## Deploy

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 409 · method

```
Deploy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 409–412

```
411 Вызывает Logger.LogWarning("{PlatformType} does not implement Deploy...", PlatformType)
```

<a id="sym-4160"></a>

## RunClient

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 422 · method

```
RunClient(ERunOptions ClientRunFlags, string ClientApp, string ClientCmdLine, ProjectParams Params, DeploymentContext SC)
```

AST · строки 422–425

```
424 Возвращает RunClient(ClientRunFlags, ClientApp, ClientCmdLine, Params )
```

<a id="sym-4161"></a>

## RunClient

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 434 · method

```
RunClient(ERunOptions ClientRunFlags, string ClientApp, string ClientCmdLine, ProjectParams Params)
```

AST · строки 434–442

```
436 Вызывает PushDir(Path.GetDirectoryName(ClientApp))
438 Объявляет — IProcessResult ClientProcess = Run(ClientApp, ClientCmdLine, null, ClientRunFlags | ERunOptions.NoWaitForExit);
439 Вызывает PopDir()
441 Возвращает ClientProcess
```

<a id="sym-4162"></a>

## GetTargetFile

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 450 · method

```
GetTargetFile(string RemoteFilePath, string LocalFile, ProjectParams Params)
```

AST · строки 450–453

```
452 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-4163"></a>

## PostRunClient

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 460 · method

```
PostRunClient(IProcessResult Result, ProjectParams Params)
```

AST · строки 460–463

```
461 Пустое тело функции.
```

<a id="sym-4164"></a>

## GetPlatformExecutableName

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 470 · method

```
GetPlatformExecutableName(string InExecutableName)
```

AST · строки 470–473

```
472 Возвращает InExecutableName
```

<a id="sym-4165"></a>

## GetExecutableNames

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 475 · method

```
GetExecutableNames(DeploymentContext SC)
```

AST · строки 475–497

```
477 Объявляет — List<FileReference> ExecutableNames = new List<FileReference>();
478 Перебор — foreach (StageTarget Target in SC.StageTargets)
480   Перебор — foreach (BuildProduct Product in Target.Receipt.BuildProducts)
482     Если Product.Type == BuildProductType.Executable
484       Объявляет — FileReference BuildProductFile = Product.Path;
485       Если BuildProductFile.IsUnderDirectory(SC.ProjectRoot)
487         Вызывает ExecutableNames.Add(FileReference.Combine(SC.RuntimeProjectRootDir, BuildProductFile.MakeRelativeTo(SC.ProjectRoot)))
490       Иначе
491         Вызывает ExecutableNames.Add(FileReference.Combine(SC.RuntimeRootDir, BuildProductFile.MakeRelativeTo(Unreal.RootDirectory)))
496 Возвращает ExecutableNames
```

<a id="sym-4166"></a>

## GetFilesToDeployOrStage

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 504 · method

```
GetFilesToDeployOrStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 504–507

```
506 Выбрасывает исключение — throw new AutomationException("{0} does not yet implement GetFilesToDeployOrStage.", PlatformType);
```

<a id="sym-4167"></a>

## GetFilesToStageForDLC

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 514 · method

```
GetFilesToStageForDLC(ProjectParams Params, DeploymentContext SC)
```

AST · строки 514–516

```
515 Пустое тело функции.
```

<a id="sym-4168"></a>

## PostStagingFileCopy

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 523 · method

```
PostStagingFileCopy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 523–525

```
524 Пустое тело функции.
```

<a id="sym-4169"></a>

## GetFilesToArchive

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 532 · method

```
GetFilesToArchive(ProjectParams Params, DeploymentContext SC)
```

AST · строки 532–535

```
534 Вызывает SC.ArchiveFiles(SC.StageDirectory.FullName)
```

<a id="sym-4170"></a>

## GetCookPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 543 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 543–550

```
547 Объявляет — string Suffix = bIsClientOnly ? "Client" : bDedicatedServer ? "Server" : "";
548 Объявляет — string PlatformName = GetGenericPlatformName(TargetPlatformType);
549 Возвращает $"{PlatformName}{Suffix}"
```

<a id="sym-4171"></a>

## GetCookExtraCommandLine

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 557 · method

```
GetCookExtraCommandLine(ProjectParams Params)
```

AST · строки 557–560

```
559 Возвращает ""
```

<a id="sym-4172"></a>

## GetCookExtraMaps

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 566 · method

```
GetCookExtraMaps()
```

AST · строки 566–569

```
568 Возвращает new List<string>()
```

<a id="sym-4173"></a>

## GetReleasePakFilePath

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 578 · method

```
GetReleasePakFilePath(DeploymentContext SC, ProjectParams Params, string PakName)
```

AST · строки 578–588

```
580 Если Params.IsGeneratingPatch
582   Возвращает CombinePaths(Params.GetBasedOnReleaseVersionPath(SC, Params.Client), PakName)
585 Иначе
586   Возвращает CombinePaths(Params.GetCreateReleaseVersionPath(SC, Params.Client), PakName)
```

<a id="sym-4174"></a>

## GetEditorCookPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 594 · method

```
GetEditorCookPlatform()
```

AST · строки 594–597

```
596 Возвращает GetCookPlatform(false, false)
```

<a id="sym-4175"></a>

## DeployLowerCaseFilenames

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 604 · method

```
DeployLowerCaseFilenames(StagedFileType FileType)
```

AST · строки 604–607

```
606 Возвращает false
```

<a id="sym-4176"></a>

## DeployLowerCaseFile

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 615 · method

```
DeployLowerCaseFile(FileReference File, StagedFileType FileType)
```

AST · строки 615–618

```
617 Возвращает DeployLowerCaseFilenames(FileType)
```

<a id="sym-4177"></a>

## LocalPathToTargetPath

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 627 · method

```
LocalPathToTargetPath(string LocalPath, string LocalRoot)
```

AST · строки 627–630

```
629 Возвращает LocalPath
```

<a id="sym-4178"></a>

## MakeAgenda

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 637 · method

```
MakeAgenda(UnrealBuild.BuildAgenda Agenda, List<string> ExtraBuildProducts)
```

AST · строки 637–639

```
638 Пустое тело функции.
```

<a id="sym-4179"></a>

## GetDebugFileExtensions

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 645 · method

```
GetDebugFileExtensions()
```

AST · строки 645–648

```
647 Возвращает new List<string>()
```

<a id="sym-4180"></a>

## GetLaunchExtraCommandLine

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 695 · method

```
GetLaunchExtraCommandLine(ProjectParams Params)
```

AST · строки 695–698

```
697 Возвращает ""
```

<a id="sym-4181"></a>

## ModifyFileHostAddresses

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 703 · method

```
ModifyFileHostAddresses(List<string> HostAddresses)
```

AST · строки 703–705

```
704 Пустое тело функции.
```

<a id="sym-4182"></a>

## RemapFileType

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 720 · method

```
RemapFileType(StagedFileType FileType)
```

AST · строки 720–723

```
722 Возвращает (FileType == StagedFileType.UFS || FileType == StagedFileType.NonUFS)
```

<a id="sym-4183"></a>

## Remap

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 728 · method

```
Remap(StagedFileReference Dest)
```

AST · строки 728–731

```
730 Возвращает Dest
```

<a id="sym-4184"></a>

## RequiresPak

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 738 · method

```
RequiresPak(ProjectParams Params)
```

AST · строки 738–741

```
740 Возвращает PakType.DontCare
```

<a id="sym-4185"></a>

## GetPlatformPakCommandLine

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 746 · method

```
GetPlatformPakCommandLine(ProjectParams Params, DeploymentContext SC)
```

AST · строки 746–749

```
748 Возвращает ""
```

<a id="sym-4186"></a>

## GetPlatformIoStoreCommandLine

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 754 · method

```
GetPlatformIoStoreCommandLine(ProjectParams Params, DeploymentContext SC)
```

AST · строки 754–757

```
756 Возвращает ""
```

<a id="sym-4187"></a>

## GetCustomDeploymentHandler

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 764 · method

```
GetCustomDeploymentHandler(ProjectParams Params, DeploymentContext SC)
```

AST · строки 764–767

```
766 Возвращает null
```

<a id="sym-4188"></a>

## GetPlatformPatchesWithDiffPak

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 782 · method

```
GetPlatformPatchesWithDiffPak(ProjectParams Params, DeploymentContext SC)
```

AST · строки 782–785

```
784 Возвращает true
```

<a id="sym-4189"></a>

## RequiresPackageToDeploy

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 790 · method

```
RequiresPackageToDeploy(ProjectParams Params)
```

AST · строки 790–793

```
792 Возвращает false
```

<a id="sym-4190"></a>

## GetFilesForCRCCheck

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 803 · method

```
GetFilesForCRCCheck()
```

AST · строки 803–812

```
805 Объявляет — string CmdLine = "UECommandLine.txt";
807 Если DeployLowerCaseFilenames(StagedFileType.SystemNonUFS)
809   Записывает в CmdLine значение CmdLine.ToLowerInvariant()
811 Возвращает new HashSet<StagedFileReference>() { new StagedFileReference(CmdLine) }
```

<a id="sym-4191"></a>

## StripSymbols

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 814 · method

```
StripSymbols(FileReference SourceFile, FileReference TargetFile)
```

AST · строки 814–825

```
816 Если SourceFile == TargetFile
818   Вызывает Logger.LogWarning("StripSymbols() has not been implemented for {Arg0}", PlatformType.ToString())
821 Иначе
822   Вызывает Logger.LogWarning("StripSymbols() has not been implemented for {Arg0}; copying files", PlatformType.ToString())
823   Вызывает File.Copy(SourceFile.FullName, TargetFile.FullName, true)
```

<a id="sym-4192"></a>

## StripAllSymbols

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 827 · method

```
StripAllSymbols(FileReference SourceFile, FileReference TargetFile)
```

AST · строки 827–830

```
829 Вызывает StripSymbols(SourceFile, TargetFile)
```

<a id="sym-4193"></a>

## PublishSymbols

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 832 · method

```
PublishSymbols(DirectoryReference SymbolStoreDirectory, List<FileReference> Files, bool bIndexSources, List<FileReference> SourceFiles, string Product, string Branch, int Change, string BuildVersion = null, string VFSMapping = null)
```

AST · строки 832–838

```
836 Вызывает Logger.LogWarning("PublishSymbols() has not been implemented for {Arg0}", PlatformType.ToString())
837 Возвращает false
```

<a id="sym-4194"></a>

## GetExecutableSize

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 840 · method

```
GetExecutableSize(DirectoryReference BinariesDirectory, string ClientName, HashSet<FileReference> BuildProducts)
```

AST · строки 840–844

```
842 Вызывает Logger.LogWarning("GetExecutableSize() has not been implemented for {Arg0}", PlatformType.ToString())
843 Возвращает -1
```

<a id="sym-4195"></a>

## UpdatePatchPackagingParameters

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 846 · method

```
UpdatePatchPackagingParameters( string ProjectRoot, string BuildToUse, string AdditionalOptions )
```

AST · строки 846–850

```
848 Вызывает Logger.LogWarning("UpdatePackagingParameters() not needed on platform {Arg0}", PlatformType.ToString())
849 Возвращает false
```

<a id="sym-4196"></a>

## PreBuildAgenda

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 891 · method

```
PreBuildAgenda(UnrealBuild Build, UnrealBuild.BuildAgenda Agenda, ProjectParams Params)
```

AST · строки 891–894

```
892 Пустое тело функции.
```

<a id="sym-4197"></a>

## RunCommand

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 908 · method

```
RunCommand(string Command)
```

AST · строки 908–911

```
910 Возвращает 0
```

<a id="sym-4198"></a>

## ShouldStageCommandLine

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 916 · method

```
ShouldStageCommandLine(ProjectParams Params, DeploymentContext SC)
```

AST · строки 916–919

```
918 Возвращает true
```

<a id="sym-4199"></a>

## CanHostPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 924 · method

```
CanHostPlatform(UnrealTargetPlatform Platform)
```

AST · строки 924–927

```
926 Возвращает false
```

<a id="sym-4200"></a>

## CanBeCompiled

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 933 · method

```
CanBeCompiled()
```

AST · строки 933–936

```
935 Возвращает true
```

<a id="sym-4201"></a>

## RetrieveDeployedManifests

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 938 · method

```
RetrieveDeployedManifests(ProjectParams Params, DeploymentContext SC, string DeviceName, out List<string> UFSManifests, out List<string> NonUFSManifests)
```

AST · строки 938–943

```
940 Записывает в UFSManifests значение null
941 Записывает в NonUFSManifests значение null
942 Возвращает false
```

<a id="sym-4202"></a>

## SignExecutables

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 945 · method

```
SignExecutables(DeploymentContext SC, ProjectParams Params)
```

AST · строки 945–948

```
947 Возвращает true
```

<a id="sym-4203"></a>

## GetStagePlatforms

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 950 · method

```
GetStagePlatforms()
```

AST · строки 950–953

```
952 Возвращает new UnrealTargetPlatform[] { PlatformType }
```

<a id="sym-4204"></a>

## GetProjectRootForStage

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 955 · method

```
GetProjectRootForStage(DirectoryReference RuntimeRoot, StagedDirectoryReference RelativeProjectRootForStage)
```

AST · строки 955–958

```
957 Возвращает DirectoryReference.Combine(RuntimeRoot, RelativeProjectRootForStage.Name)
```

<a id="sym-4205"></a>

## PrepareForDebugging

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 960 · method

```
PrepareForDebugging(string SourcePackage, string ProjectFilePath, string ClientPlatform)
```

AST · строки 960–963

```
962 Вызывает Logger.LogError("Not implemented for the {Platform} platform.", ClientPlatform)
```

<a id="sym-4206"></a>

## SetSecondaryRemoteMac

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 965 · method

```
SetSecondaryRemoteMac(string ProjectFilePath, string ClientPlatform)
```

AST · строки 965–968

```
967 Вызывает Logger.LogError("Not implemented for this platform.")
```

<a id="sym-4207"></a>

## GetPlatformExeExtension

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 972 · method

```
GetPlatformExeExtension()
```

AST · строки 972–975

```
974 Возвращает null
```

<a id="sym-4208"></a>

## GetExeExtension

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 977 · method

```
GetExeExtension(UnrealTargetPlatform Target)
```

AST · строки 977–1004

```
979 Объявляет — Platform Plat = GetPlatform(Target);
980 Объявляет — string PlatformExeExtension = Plat.GetPlatformExeExtension();
981 Если !string.IsNullOrEmpty(PlatformExeExtension)
983   Возвращает PlatformExeExtension
986 Если Target == UnrealTargetPlatform.Win64
988   Возвращает ".exe"
990 Если Target == UnrealTargetPlatform.IOS
992   Возвращает ".stub"
994 Если Target == UnrealTargetPlatform.Linux || Target == UnrealTargetPlatform.LinuxArm64
996   Возвращает ""
998 Если Target == UnrealTargetPlatform.Mac
1000   Возвращает ".app"
1003 Возвращает String.Empty
```

<a id="sym-4209"></a>

## GetPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 1011 · method

```
GetPlatform(UnrealTargetPlatform PlatformType)
```

AST · строки 1011–1015

```
1013 Объявляет — TargetPlatformDescriptor Desc = new TargetPlatformDescriptor(PlatformType);
1014 Возвращает AllPlatforms[Desc]
```

<a id="sym-4210"></a>

## GetPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 1017 · method

```
GetPlatform(UnrealTargetPlatform PlatformType, string CookFlavor)
```

AST · строки 1017–1021

```
1019 Объявляет — TargetPlatformDescriptor Desc = new TargetPlatformDescriptor(PlatformType, CookFlavor);
1020 Возвращает AllPlatforms[Desc]
```

<a id="sym-4211"></a>

## IsValidTargetPlatform

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 1023 · method

```
IsValidTargetPlatform(TargetPlatformDescriptor PlatformDesc)
```

AST · строки 1023–1026

```
1025 Возвращает AllPlatforms.ContainsKey(PlatformDesc)
```

<a id="sym-4212"></a>

## GetValidTargetPlatforms

Source/Programs/AutomationTool/AutomationUtils/Platform.cs, строка 1028 · method

```
GetValidTargetPlatforms(UnrealTargetPlatform PlatformType, List<string> CookFlavors)
```

AST · строки 1028–1054

```
1030 Объявляет — List<TargetPlatformDescriptor> ValidPlatforms = new List<TargetPlatformDescriptor>();
1031 Если !CommandUtils.IsNullOrEmpty(CookFlavors)
1033   Перебор — foreach (string CookFlavor in CookFlavors)
1035     Объявляет — TargetPlatformDescriptor TargetDesc = new TargetPlatformDescriptor(PlatformType, CookFlavor);
1036     Если IsValidTargetPlatform(TargetDesc)
1038       Вызывает ValidPlatforms.Add(TargetDesc)
1044 Если ValidPlatforms.Count == 0
1046   Объявляет — TargetPlatformDescriptor TargetDesc = new TargetPlatformDescriptor(PlatformType);
1047   Если IsValidTargetPlatform(TargetDesc)
1049     Вызывает ValidPlatforms.Add(TargetDesc)
1053 Возвращает ValidPlatforms
```

<a id="sym-4213"></a>

## StringBuilderReader

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 37 · method

```
StringBuilderReader(StringBuilder builder)
```

Границы Ctags · строки 37–51

```
39 Если builder == null
41   Выбрасывает исключение — throw new ArgumentNullException(nameof(builder));
43 Записывает в ChunkEnumerator значение builder.GetChunks()
44 Записывает в HasMoreChunks значение ChunkEnumerator.MoveNext()
45 Если HasMoreChunks
47   Записывает в CurrentChunk значение ChunkEnumerator.Current
49 Записывает в ChunkPosition значение 0
50 Записывает в Buffer значение ArrayPool<char>.Shared.Rent(4096)
```

<a id="sym-4214"></a>

## ReadLine

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 57 · method

```
ReadLine(out ReadOnlySpan<char> Line)
```

AST · строки 57–125

```
59 Если !HasMoreChunks || (ChunkPosition >= CurrentChunk.Length && !MoveToNextChunk())
61   Записывает в Line значение default
62   Возвращает false
65 Объявляет — int BufferPos = 0;
68 Цикл с условием — while (HasMoreChunks)
70   Объявляет — ReadOnlySpan<char> ChunkSpan = CurrentChunk.Span;
72   Цикл с условием — while (ChunkPosition < ChunkSpan.Length)
74     Объявляет — char C = ChunkSpan[ChunkPosition];
76     Если C == '\r' || C == '\n'
79       Операция — ChunkPosition++
81       Если C == '\r'
84         Если ChunkPosition < ChunkSpan.Length
86           Если ChunkSpan[ChunkPosition] == '\n'
88             Операция — ChunkPosition++
91         Иначе
91           Если MoveToNextChunk()
93             Если CurrentChunk.Span[0] == '\n'
95               Записывает в ChunkPosition значение 1
99       Переходит к метке — goto Done;
103     Если BufferPos >= Buffer.Length
105       Объявляет — char[] NewBuffer = ArrayPool<char>.Shared.Rent(Buffer.Length * 2);
106       Вызывает Buffer.AsSpan(0, BufferPos).CopyTo(NewBuffer)
107       Вызывает ArrayPool<char>.Shared.Return(Buffer, clearArray: true)
108       Записывает в Buffer значение NewBuffer
111     Записывает в Buffer[BufferPos++] значение C
112     Операция — ChunkPosition++
116   Если !MoveToNextChunk()
118     Выходит из ближайшего цикла или switch — break;
122 Операция — Done: Line = Buffer.AsSpan(0, BufferPos);
124 Возвращает true
```

<a id="sym-4215"></a>

## MoveToNextChunk

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 127 · method

```
MoveToNextChunk()
```

AST · строки 127–137

```
129 Если ChunkEnumerator.MoveNext()
131   Записывает в CurrentChunk значение ChunkEnumerator.Current
132   Записывает в ChunkPosition значение 0
133   Возвращает true
135 Записывает в HasMoreChunks значение false
136 Возвращает false
```

<a id="sym-4216"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 139 · method

```
Dispose()
```

AST · строки 139–146

```
141 Если Buffer != null
143   Вызывает ArrayPool<char>.Shared.Return(Buffer, clearArray: true)
144   Записывает в Buffer значение null
```

<a id="sym-4217"></a>

## StopProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 160 · method

```
StopProcess(bool KillDescendants = true)
```

Явное объявление · строки 160–160

```
160 Объявляет член интерфейса IProcess. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4218"></a>

## GetProcessName

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 162 · method

```
GetProcessName()
```

Явное объявление · строки 162–162

```
162 Объявляет член интерфейса IProcess. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4219"></a>

## CtrlHandlerDelegate

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 170 · method

```
CtrlHandlerDelegate(CtrlTypes EventType)
```

Явное объявление · строки 170–170

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-4220"></a>

## SetConsoleCtrlHandler

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 173 · method

```
SetConsoleCtrlHandler(CtrlHandlerDelegate Handler, bool Add)
```

Явное объявление · строки 173–173

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-4221"></a>

## CreateProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 189 · method

```
CreateProcess(string AppName, bool bAllowSpew, bool bCaptureSpew, Dictionary<string, string> Env = null, LogEventType SpewVerbosity = LogEventType.Console, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null, string WorkingDir = null)
```

AST · строки 189–214

```
191 Объявляет — Process NewProcess = HostPlatform.Current.CreateProcess(AppName);
192 Если Env != null
194   Перебор — foreach (KeyValuePair<string, string> EnvPair in Env)
196     Если NewProcess.StartInfo.Environment.ContainsKey(EnvPair.Key)
198       Вызывает NewProcess.StartInfo.Environment.Remove(EnvPair.Key)
200     Если !String.IsNullOrEmpty(EnvPair.Value)
202       Вызывает NewProcess.StartInfo.Environment.Add(EnvPair.Key, EnvPair.Value)
206 Если WorkingDir != null
208   Записывает в NewProcess.StartInfo.WorkingDirectory значение WorkingDir
211 Объявляет — ProcessResult Result = new ProcessResult(AppName, NewProcess, bAllowSpew, bCaptureSpew, SpewVerbosity: SpewVerbosity, InSpewFilterCallback: SpewFilterCallback);
212 Вызывает AddProcess(Result)
213 Возвращает Result
```

<a id="sym-4222"></a>

## AddProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 216 · method

```
AddProcess(IProcess Proc)
```

AST · строки 216–222

```
218 Под блокировкой — lock (SyncObject)
220   Вызывает ActiveProcesses.Add(Proc)
```

<a id="sym-4223"></a>

## RemoveProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 224 · method

```
RemoveProcess(IProcess Proc)
```

AST · строки 224–230

```
226 Под блокировкой — lock (SyncObject)
228   Вызывает ActiveProcesses.Remove(Proc)
```

<a id="sym-4224"></a>

## CanBeKilled

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 232 · method

```
CanBeKilled(string ProcessName)
```

AST · строки 232–235

```
234 Возвращает !HostPlatform.Current.DontKillProcessList.Contains(ProcessName, StringComparer.InvariantCultureIgnoreCase)
```

<a id="sym-4225"></a>

## KillAll

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 240 · method

```
KillAll()
```

AST · строки 240–363

```
242 Объявляет — List<IProcess> ProcessesToKill = null;
243 Под блокировкой — lock (SyncObject)
245   Записывает в ProcessesToKill значение new List<IProcess>(ActiveProcesses)
246   Вызывает ActiveProcesses.Clear()
250 Цикл — for (int ProcessIndex = ProcessesToKill.Count - 1; ProcessIndex >= 0; --ProcessIndex )
252   Объявляет — IProcess Process = ProcessesToKill[ProcessIndex];
253   Объявляет — var ProcessName = string.Empty;
254   Объявляет — bool bProcessHasExited = true;
255   Защищённый блок — try
257     Записывает в ProcessName значение Process.GetProcessName()
258     Записывает в bProcessHasExited значение Process.HasExited
260     Обработчик исключения — catch (InvalidOperationException Ex)
262       Вызывает Logger.LogDebug("Exception accessing the Process properties:\n{Exception}", Ex.ToString())
265   Если bProcessHasExited
267     Вызывает ProcessesToKill.RemoveAt(ProcessIndex)
269   Если !String.IsNullOrEmpty(ProcessName) && !CanBeKilled(ProcessName)
271     Вызывает Logger.LogDebug("Ignoring process \"{ProcessName}\" because it can't be killed.", ProcessName)
272     Вызывает ProcessesToKill.RemoveAt(ProcessIndex)
275 Если ProcessesToKill.Count > 0
277   Вызывает Logger.LogDebug("Trying to kill {Arg0} spawned processes.", ProcessesToKill.Count)
278   Перебор — foreach (IProcess Proc in ProcessesToKill)
280     Защищённый блок — try
282       Объявляет — var ProcessName = Proc.GetProcessName();
283       Вызывает Logger.LogDebug("  {Arg0}", ProcessName)
285       Обработчик исключения — catch (InvalidOperationException Ex)
287         Вызывает Logger.LogDebug("Exception accessing the Process name:\n{Exception}", Ex.ToString())
290   Если CommandUtils.IsBuildMachine
292     Цикл — for (int Cnt = 0; Cnt < 9; Cnt++)
294       Объявляет — bool AllDone = true;
295       Перебор — foreach (IProcess Proc in ProcessesToKill)
297         Защищённый блок — try
299           Если !Proc.HasExited
301             Записывает в AllDone значение false
302             Вызывает Logger.LogDebug("Waiting for process: {Arg0}", Proc.GetProcessName())
305           Обработчик исключения — catch (Exception)
307             Вызывает Logger.LogWarning("Exception Waiting for process")
308             Записывает в AllDone значение false
311       Защищённый блок — try
313         Если ProcessResult.HasAnyDescendants(Process.GetCurrentProcess())
315           Записывает в AllDone значение false
316           Вызывает Logger.LogInformation("Waiting for descendants of main process...")
319         Обработчик исключения — catch (Exception Ex)
321           Вызывает Logger.LogWarning("{Text}", "Exception Waiting for descendants of main process. " + Ex)
322           Записывает в AllDone значение false
325       Если AllDone
327         Выходит из ближайшего цикла или switch — break;
329       Вызывает Thread.Sleep(10000)
332   Перебор — foreach (IProcess Proc in ProcessesToKill)
334     Объявляет — var ProcName = string.Empty;
335     Защищённый блок — try
337       Записывает в ProcName значение Proc.GetProcessName()
338       Если !Proc.HasExited
340         Вызывает Logger.LogDebug("Killing process: {ProcName}", ProcName)
341         Вызывает Proc.StopProcess()
344       Обработчик исключения — catch (Exception Ex)
346         Вызывает Logger.LogWarning("Exception while trying to kill process {ProcName}:", ProcName)
347         Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(Ex))
350   Защищённый блок — try
352     Если CommandUtils.IsBuildMachine && ProcessResult.HasAnyDescendants(Process.GetCurrentProcess())
354       Вызывает Logger.LogDebug("current process still has descendants, trying to kill them...")
355       Вызывает ProcessResult.KillAllDescendants(Process.GetCurrentProcess())
358     Обработчик исключения — catch (Exception)
360       Вызывает Logger.LogWarning("Exception killing descendants of main process")
```

<a id="sym-4226"></a>

## OnProcessExited

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 368 · method

```
OnProcessExited()
```

Явное объявление · строки 368–368

```
368 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4227"></a>

## DisposeProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 369 · method

```
DisposeProcess()
```

Явное объявление · строки 369–369

```
369 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4228"></a>

## StdOut

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 370 · method

```
StdOut(object sender, DataReceivedEventArgs e)
```

Явное объявление · строки 370–370

```
370 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4229"></a>

## StdErr

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 371 · method

```
StdErr(object sender, DataReceivedEventArgs e)
```

Явное объявление · строки 371–371

```
371 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4230"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 376 · method

```
ToString()
```

Явное объявление · строки 376–376

```
376 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4231"></a>

## WaitForExit

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 377 · method

```
WaitForExit()
```

Явное объявление · строки 377–377

```
377 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4232"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 378 · method

```
WriteOutputToFile(string FileName)
```

Явное объявление · строки 378–378

```
378 Объявляет член интерфейса IProcessResult. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-4233"></a>

## GetOutputReader

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 379 · method

```
GetOutputReader()
```

AST · строки 379–379

```
379 Результат выражения — throw new NotImplementedException("GetOutputReader is not supported on this platform")
```

<a id="sym-4234"></a>

## SpewFilterCallbackType

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 387 · method

```
SpewFilterCallbackType(string Message)
```

Явное объявление · строки 387–387

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-4235"></a>

## ProcessResult

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 402 · method

```
ProcessResult(string InAppName, Process InProc, bool bAllowSpew, bool bCaptureSpew = true, LogEventType SpewVerbosity = LogEventType.Console, SpewFilterCallbackType InSpewFilterCallback = null)
```

Границы Ctags · строки 402–420

```
404 Записывает в AppName значение InAppName
405 Записывает в ProcSyncObject значение new object()
406 Записывает в Proc значение InProc
407 Записывает в AllowSpew значение bAllowSpew
408 Записывает в ProcessOutput значение bCaptureSpew ? new StringBuilder() : null
409 Если !AllowSpew && !bCaptureSpew
411   Вызывает OutputWaitHandle.Set()
412   Вызывает ErrorWaitHandle.Set()
414 Записывает в this.SpewVerbosity значение SpewVerbosity
415 Записывает в SpewFilterCallback значение InSpewFilterCallback
416 Если Proc != null
418   Записывает в Proc.EnableRaisingEvents значение false
```

<a id="sym-4236"></a>

## ~ProcessResult

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 422 · method

```
~ProcessResult()
```

Границы Ctags · строки 422–428

```
424 Если Proc != null
426   Вызывает Proc.Dispose()
```

<a id="sym-4237"></a>

## OnProcessExited

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 433 · method

```
OnProcessExited()
```

AST · строки 433–436

```
435 Вызывает ProcessManager.RemoveProcess(this)
```

<a id="sym-4238"></a>

## LogOutput

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 444 · method

```
LogOutput(LogEventType Verbosity, string Message)
```

AST · строки 444–447

```
446 Вызывает Log.WriteLine(Verbosity, Message)
```

<a id="sym-4239"></a>

## DisposeProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 452 · method

```
DisposeProcess()
```

AST · строки 452–459

```
454 Если Proc != null
456   Вызывает Proc.Dispose()
457   Записывает в Proc значение null
```

<a id="sym-4240"></a>

## StdOut

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 466 · method

```
StdOut(object sender, DataReceivedEventArgs e)
```

AST · строки 466–499

```
468 Если e.Data != null
470   Если AllowSpew
472     Если SpewFilterCallback != null
474       Объявляет — string FilteredSpew = SpewFilterCallback(e.Data);
475       Если FilteredSpew != null
477         Вызывает LogOutput(SpewVerbosity, FilteredSpew)
481     Иначе
482       Вызывает LogOutput(SpewVerbosity, e.Data)
486   Если ProcessOutput != null
488     Под блокировкой — lock (ProcSyncObject)
490       Вызывает ProcessOutput.Append(e.Data)
491       Вызывает ProcessOutput.Append(Environment.NewLine)
496 Иначе
497   Вызывает OutputWaitHandle.Set()
```

<a id="sym-4241"></a>

## StdErr

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 506 · method

```
StdErr(object sender, DataReceivedEventArgs e)
```

AST · строки 506–539

```
508 Если e.Data != null
510   Если AllowSpew
512     Если SpewFilterCallback != null
514       Объявляет — string FilteredSpew = SpewFilterCallback(e.Data);
515       Если FilteredSpew != null
517         Вызывает LogOutput(SpewVerbosity, FilteredSpew)
521     Иначе
522       Вызывает LogOutput(SpewVerbosity, e.Data)
526   Если ProcessOutput != null
528     Под блокировкой — lock (ProcSyncObject)
530       Вызывает ProcessOutput.Append(e.Data)
531       Вызывает ProcessOutput.Append(Environment.NewLine)
536 Иначе
537   Вызывает ErrorWaitHandle.Set()
```

<a id="sym-4242"></a>

## GetProcessName

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 599 · method

```
GetProcessName()
```

AST · строки 599–621

```
601 Объявляет — string Name = null;
602 Под блокировкой — lock (ProcSyncObject)
604   Защищённый блок — try
606     Если Proc != null && !Proc.HasExited
608       Записывает в Name значение Proc.ProcessName
611     Обработчик исключения — catch
616 Если String.IsNullOrEmpty(Name)
618   Записывает в Name значение "[EXITED] " + AppName
620 Возвращает Name
```

<a id="sym-4243"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 627 · method

```
ToString()
```

AST · строки 627–630

```
629 Возвращает ExitCode.ToString()
```

<a id="sym-4244"></a>

## WaitForExit

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 632 · method

```
WaitForExit()
```

AST · строки 632–735

```
634 Объявляет — bool bProcTerminated = false;
636 Под блокировкой — lock (ProcSyncObject)
638   Записывает в bProcTerminated значение (Proc == null) || Proc.HasExited
641 Если bProcTerminated
643   Вызывает Proc?.WaitForExit()
647 Объявляет — Stopwatch Watch = Stopwatch.StartNew();
648 Объявляет — int MaxWaitUntilMessagesReceived = 60 * 1000;
649 Объявляет — int WaitTimeout = 500;
650 Если GlobalCommandLine.WaitForStdStreams >= 0
652   Записывает в MaxWaitUntilMessagesReceived значение GlobalCommandLine.WaitForStdStreams
654 Если MaxWaitUntilMessagesReceived > WaitTimeout
656   Записывает в WaitTimeout значение 1 + (MaxWaitUntilMessagesReceived / 10)
658 Цикл с условием — while (!(bStdOutSignalReceived && bStdErrSignalReceived))
660   Если !bStdOutSignalReceived
662     Записывает в bStdOutSignalReceived значение OutputWaitHandle.WaitOne(WaitTimeout)
664   Если !bStdErrSignalReceived
666     Записывает в bStdErrSignalReceived значение ErrorWaitHandle.WaitOne(WaitTimeout)
669   Под блокировкой — lock (ProcSyncObject)
671     Записывает в bProcTerminated значение (Proc == null) || Proc.HasExited
674   Если bProcTerminated
676     Вызывает Proc?.WaitForExit(30000)
679   Если !bProcTerminated
682     Вызывает Watch.Restart()
685   Иначе
686     Если Watch.ElapsedMilliseconds > MaxWaitUntilMessagesReceived
689       Выходит из ближайшего цикла или switch — break;
694 Объявляет — int waitTimeBeforeExit = Timeout.Infinite;
696 Если !(bStdOutSignalReceived && bStdErrSignalReceived)
698   Вызывает Logger.LogInformation("Waited for {Seconds:n2}s for output of {AppName}, some output may be missing; we gave up. Now waiting 5 minutes for process to exit.", Watch.Elapsed.TotalSeconds, AppName)
699   Записывает в waitTimeBeforeExit значение 300000
702 Объявляет — bool exited = true;
704 Если Proc != null
707   Записывает в exited значение Proc.WaitForExit(waitTimeBeforeExit)
710 Под блокировкой — lock (ProcSyncObject)
713   Если exited
715     Если Proc != null
717       Записывает в ExitCode значение Proc.ExitCode
721   Иначе
723     Вызывает Logger.LogWarning(KnownLogEvents.Systemic, "Failed to exit process {AppName}.", AppName)
725     Защищённый блок — try
727       Вызывает Proc?.Kill()
729       Обработчик исключения — catch
```

<a id="sym-4245"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 737 · method

```
WriteOutputToFile(string FileName)
```

AST · строки 737–745

```
739 Область использования — using (StreamWriter writer = new StreamWriter(FileName))
741   Вызывает writer.Write(ProcessOutput)
744 Возвращает new FileReference(FileName)
```

<a id="sym-4246"></a>

## GetOutputReader

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 747 · method

```
GetOutputReader()
```

AST · строки 747–754

```
749 Если ProcessOutput == null
751   Возвращает null
753 Возвращает new StringBuilderReader(ProcessOutput)
```

<a id="sym-4247"></a>

## IsOurDescendant

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 763 · method

```
IsOurDescendant(Process ProcessToKill, int PossiblyRelatedId, HashSet<int> VisitedPids)
```

AST · строки 763–797

```
766 Защищённый блок — try
768   Вызывает VisitedPids.Add(PossiblyRelatedId)
769   Объявляет — Process Parent = null;
770   Если OperatingSystem.IsWindows()
772     Область использования — using (ManagementObject ManObj = new ManagementObject(string.Format("win32_process.handle='{0}'", PossiblyRelatedId)))
774       Вызывает ManObj.Get()
775       Объявляет — int ParentId = Convert.ToInt32(ManObj["ParentProcessId"]);
776       Если ParentId == 0 || VisitedPids.Contains(ParentId)
778         Возвращает false
780       Записывает в Parent значение Process.GetProcessById(ParentId)
783   Если Parent != null
785     Возвращает Parent.Id == ProcessToKill.Id || IsOurDescendant(ProcessToKill, Parent.Id, VisitedPids)
788   Иначе
789     Возвращает false
792   Обработчик исключения — catch (Exception)
795     Возвращает false
```

<a id="sym-4248"></a>

## KillAllDescendants

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 803 · method

```
KillAllDescendants(Process ProcessToKill)
```

AST · строки 803–839

```
805 Объявляет — bool bKilledAChild;
806 Тело цикла — do
808   Записывает в bKilledAChild значение false
811   Объявляет — HashSet<int> KilledPids = new HashSet<int>();
812   Объявляет — Process[] AllProcs = Process.GetProcesses();
813   Перебор — foreach (Process KillCandidate in AllProcs)
815     Объявляет — HashSet<int> VisitedPids = new HashSet<int>();
816     Если ProcessManager.CanBeKilled(KillCandidate.ProcessName) && !KilledPids.Contains(KillCandidate.Id) && IsOurDescendant(ProcessToKill, KillCandidate.Id, VisitedPids)
820       Вызывает KilledPids.Add(KillCandidate.Id)
821       Вызывает Logger.LogDebug("Trying to kill descendant pid={Arg0}, name={Arg1}", KillCandidate.Id, KillCandidate.ProcessName)
822       Защищённый блок — try
824         Вызывает KillCandidate.Kill()
825         Записывает в bKilledAChild значение true
827         Обработчик исключения — catch (Exception Ex)
829           Если !KillCandidate.HasExited
831             Вызывает Logger.LogWarning("Failed to kill descendant:")
832             Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(Ex))
835       Выходит из ближайшего цикла или switch — break;
806 Условие продолжения — bKilledAChild
```

<a id="sym-4249"></a>

## HasAnyDescendants

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 845 · method

```
HasAnyDescendants(Process ProcessToCheck)
```

AST · строки 845–870

```
847 Объявляет — Process[] AllProcs = Process.GetProcesses();
848 Перебор — foreach (Process KillCandidate in AllProcs)
851   Объявляет — string ProcessName;
852   Защищённый блок — try
854     Записывает в ProcessName значение KillCandidate.ProcessName
856     Обработчик исключения — catch(InvalidOperationException)
858       Переходит к следующей итерации — continue;
862   Объявляет — HashSet<int> VisitedPids = new HashSet<int>();
863   Если ProcessManager.CanBeKilled(ProcessName) && IsOurDescendant(ProcessToCheck, KillCandidate.Id, VisitedPids)
865     Вызывает Logger.LogDebug("Descendant pid={Arg0}, name={ProcessName}", KillCandidate.Id, ProcessName)
866     Возвращает true
869 Возвращает false
```

<a id="sym-4250"></a>

## StopProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 872 · method

```
StopProcess(bool KillDescendants = true)
```

AST · строки 872–909

```
874 Если Proc != null
876   Объявляет — Process ProcToKill = null;
879   Объявляет — var ProcToKillName = GetProcessName();
880   Под блокировкой — lock (ProcSyncObject)
882     Записывает в ProcToKill значение Proc
883     Записывает в Proc значение null
886   Защищённый блок — try
888     Вызывает ProcToKill.Kill(KillDescendants)
889     Вызывает ProcToKill.WaitForExit(60000)
890     Если !ProcToKill.HasExited
892       Вызывает Logger.LogDebug("Process {ProcToKillName} failed to exit.", ProcToKillName)
895     Иначе
896       Вызывает ProcToKill.WaitForExit()
897       Записывает в ExitCode значение ProcToKill.ExitCode
898       Вызывает Logger.LogDebug("Process {ProcToKillName} successfully exited.", ProcToKillName)
899       Вызывает OnProcessExited()
901     Вызывает ProcToKill.Close()
903     Обработчик исключения — catch (Exception Ex)
905       Вызывает Logger.LogWarning("Exception while trying to kill process {ProcToKillName}:", ProcToKillName)
906       Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(Ex))
```

<a id="sym-4251"></a>

## AddRunTime

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 916 · method

```
AddRunTime(string Exe, int TimeInMs)
```

AST · строки 916–930

```
918 Под блокировкой — lock(ExeToTimeInMs)
920   Объявляет — string Base = Path.GetFileName(Exe);
921   Если !ExeToTimeInMs.ContainsKey(Base)
923     Вызывает ExeToTimeInMs.Add(Base, TimeInMs)
926   Иначе
927     Обновляет ExeToTimeInMs[Base] операцией += с TimeInMs
```

<a id="sym-4252"></a>

## PrintRunTime

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 932 · method

```
PrintRunTime()
```

AST · строки 932–942

```
934 Под блокировкой — lock(ExeToTimeInMs)
936   Перебор — foreach (KeyValuePair<string, int> Item in ExeToTimeInMs)
938     Вызывает Logger.LogDebug("Total {Time}s to run {Exe}", Item.Value / 1000, Item.Key)
940   Вызывает ExeToTimeInMs.Clear()
```

<a id="sym-4253"></a>

## WhichApp

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1004 · method

```
WhichApp(string App, bool Quiet=true)
```

AST · строки 1004–1049

```
1006 Если FileExists(Quiet, App)
1008   Возвращает App
1011 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64 && !Path.HasExtension(App)
1013   Обновляет App операцией += с ".exe"
1016 Объявляет — string ResolvedPath = null;
1018 Если !App.Contains(Path.DirectorySeparatorChar) && !App.Contains(Path.AltDirectorySeparatorChar)
1020   Объявляет — string[] PathDirectories = Environment.GetEnvironmentVariable("PATH").Split(Path.PathSeparator);
1021   Перебор — foreach (string PathDirectory in PathDirectories)
1023     Защищённый блок — try
1025       Объявляет — string TryApp = Path.Combine(PathDirectory, App);
1026       Если FileExists(Quiet, TryApp)
1028         Записывает в ResolvedPath значение TryApp
1029         Выходит из ближайшего цикла или switch — break;
1032       Обработчик исключения — catch(ArgumentException) // Path.Combine can throw an exception
1034         Вызывает Log.TraceWarningOnce("PATH variable contains invalid characters.")
1039 Если ResolvedPath != null
1041   Вызывает Logger.LogTrace("Resolved {App} to {ResolvedPath}", App, ResolvedPath)
1044 Иначе
1045   Вызывает Logger.LogDebug("Could not resolve app {App}", App)
1048 Возвращает ResolvedPath
```

<a id="sym-4254"></a>

## IsEngineExecutable

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1057 · method

```
IsEngineExecutable(string App)
```

AST · строки 1057–1073

```
1059 Если !Path.IsPathFullyQualified(App)
1061   Записывает в App значение WhichApp(App)
1063   Если App == null
1065     Возвращает false
1069 Объявляет — string NormalizedRoot = ConvertSeparators(PathSeparator.Default, Path.GetFullPath(CmdEnv.LocalRoot));
1070 Объявляет — string NormalizedApp = ConvertSeparators(PathSeparator.Default, Path.GetFullPath(App));
1072 Возвращает NormalizedApp.StartsWith(NormalizedRoot)
```

<a id="sym-4255"></a>

## Run

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1087 · method

```
Run(string App, string CommandLine = null, string Input = null, ERunOptions Options = ERunOptions.Default, Dictionary<string, string> Env = null, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null, string Identifier = null, string WorkingDir = null)
```

AST · строки 1087–1262

```
1089 Записывает в App значение ConvertSeparators(PathSeparator.Default, App)
1091 Вызывает HostPlatform.Current.SetupOptionsForRun(ref App, ref Options, ref CommandLine)
1092 Если App == "ectool" || App == "zip" || App == "xcodebuild"
1094   Обновляет Options операцией &= с ~ERunOptions.AppMustExist
1098 Если Options.HasFlag(ERunOptions.AppMustExist) && !FileExists(Options.HasFlag(ERunOptions.NoLoggingOfRunCommand) ? true : false, App)
1102   Если App.StartsWith("dotnet ")
1104     Объявляет — string[] Tokens = App.Split(" ", StringSplitOptions.RemoveEmptyEntries);
1105     Записывает в App значение Tokens[0]
1106     Записывает в CommandLine значение $"{Tokens[1]} {CommandLine}"
1108   Объявляет — string ResolvedPath = WhichApp(App);
1110   Если string.IsNullOrEmpty(ResolvedPath)
1112     Выбрасывает исключение — throw new AutomationException("BUILD FAILED: Couldn't find the executable to run: {0}", App);
1115   Записывает в App значение ResolvedPath
1117 Объявляет — DateTime StartTime = DateTime.UtcNow;
1119 Объявляет — LogEventType SpewVerbosity = Options.HasFlag(ERunOptions.SpewIsVerbose) ? LogEventType.Verbose : LogEventType.Console;
1120 Если !Options.HasFlag(ERunOptions.NoLoggingOfRunCommand)
1122   Вызывает LogWithVerbosity(SpewVerbosity,"Running: " + App + " " + (String.IsNullOrEmpty(CommandLine) ? "" : CommandLine))
1125 Если !IsEngineExecutable(App)
1127   Объявляет — Dictionary<string, string> FinalEnv = (Env != null) ? new Dictionary<string, string>(Env) : new Dictionary<string, string>();
1130   Объявляет — string[] dotnetVars = [ "DOTNET_ROOT", "DOTNET_MULTILEVEL_LOOKUP", "DOTNET_ROLL_FORWARD", "DOTNET_HOST_PATH", "DOTNET_MSBUILD_SDK_RESOLVER_CLI_DIR", "DOTNET_MSBUILD_SDK_RESOLVER_SDKS_DIR", "DOTNET_MSBUILD_SDK_RESOLVER_SDKS_VER", ];
1140   Перебор — foreach (string varName in dotnetVars)
1142     Если Env == null || !Env.ContainsKey(varName)
1144       Записывает в FinalEnv[varName] значение String.Empty
1149   Если Env?.ContainsKey("DOTNET_ROLL_FORWARD") != true
1151     Записывает в FinalEnv["DOTNET_ROLL_FORWARD"] значение "Major"
1155   Записывает в FinalEnv["UE_DOTNET_VERSION"] значение String.Empty
1157   Записывает в Env значение FinalEnv
1160 Объявляет — bool bUseShellExecute = Options.HasFlag(ERunOptions.UseShellExecute);
1161 Объявляет — bool bRedirectStdOut = !bUseShellExecute && !Options.HasFlag(ERunOptions.NoStdOutRedirect);
1162 Объявляет — bool bAllowSpew = bRedirectStdOut && Options.HasFlag(ERunOptions.AllowSpew);
1163 Объявляет — bool bCaptureSpew = bRedirectStdOut && !Options.HasFlag(ERunOptions.NoStdOutCapture);
1164 Объявляет — IProcessResult Result = ProcessManager.CreateProcess(App, bAllowSpew, bCaptureSpew, Env, SpewVerbosity: SpewVerbosity, SpewFilterCallback: SpewFilterCallback, WorkingDir: WorkingDir);
1165 Область использования — using (LogIndentScope Scope = Options.HasFlag(ERunOptions.AllowSpew) ? new LogIndentScope("  ") : null)
1167   Объявляет — Process Proc = Result.ProcessObject;
1169   Записывает в Proc.StartInfo.FileName значение App
1175   Записывает в Proc.StartInfo.Arguments значение String.IsNullOrEmpty(CommandLine) ? "" : CommandLine.Replace('\'', '\"')
1177   Записывает в Proc.StartInfo.UseShellExecute значение bUseShellExecute
1178   Если bRedirectStdOut
1180     Записывает в Proc.StartInfo.RedirectStandardOutput значение true
1181     Записывает в Proc.StartInfo.RedirectStandardError значение true
1182     Обновляет Proc.OutputDataReceived операцией += с Result.StdOut
1183     Обновляет Proc.ErrorDataReceived операцией += с Result.StdErr
1188   Если Input != null
1190     Записывает в Proc.StartInfo.RedirectStandardInput значение true
1193     Если (Options & ERunOptions.UTF16Output) == ERunOptions.UTF16Output
1195       Записывает в Proc.StartInfo.StandardInputEncoding значение new UnicodeEncoding(false, false, false)
1198     Иначе
1199       Записывает в Proc.StartInfo.StandardInputEncoding значение new UTF8Encoding(false)
1203   Записывает в Proc.StartInfo.CreateNoWindow значение (Options & ERunOptions.NoHideWindow) == 0
1206   Если bRedirectStdOut
1208     Если (Options & ERunOptions.UTF8Output) == ERunOptions.UTF8Output
1210       Записывает в Proc.StartInfo.StandardOutputEncoding значение new System.Text.UTF8Encoding(false, false)
1211       Записывает в Proc.StartInfo.StandardErrorEncoding значение Proc.StartInfo.StandardOutputEncoding
1213     Иначе
1213       Если (Options & ERunOptions.UTF16Output) == ERunOptions.UTF16Output
1215         Записывает в Proc.StartInfo.StandardOutputEncoding значение new System.Text.UnicodeEncoding(false, false, false)
1216         Записывает в Proc.StartInfo.StandardErrorEncoding значение Proc.StartInfo.StandardOutputEncoding
1220   Вызывает Proc.Start()
1222   Если bRedirectStdOut
1224     Вызывает Proc.BeginOutputReadLine()
1225     Вызывает Proc.BeginErrorReadLine()
1228   Если String.IsNullOrEmpty(Input) == false
1230     Вызывает Proc.StandardInput.WriteLine(Input)
1231     Вызывает Proc.StandardInput.Close()
1234   Если !Options.HasFlag(ERunOptions.NoWaitForExit)
1236     Вызывает Result.WaitForExit()
1239   Иначе
1240     Записывает в Result.ExitCode значение -1
1244 Если !Options.HasFlag(ERunOptions.NoWaitForExit)
1246   Объявляет — var BuildDuration = (DateTime.UtcNow - StartTime).TotalMilliseconds;
1248   Объявляет — Process Proc = Result.ProcessObject;
1249   Если Proc != null
1251     Записывает в Result.ExitCode значение Proc.ExitCode
1253   Если !Options.HasFlag(ERunOptions.NoLoggingOfRunCommand) || Options.HasFlag(ERunOptions.LoggingOfRunDuration)
1255     Вызывает LogWithVerbosity(SpewVerbosity, "Took {0:n2}s to run {1}, ExitCode={2}", BuildDuration / 1000, Path.GetFileName(App), Result.ExitCode)
1257   Вызывает Result.OnProcessExited()
1258   Вызывает Result.DisposeProcess()
1261 Возвращает Result
```

<a id="sym-4256"></a>

## GetRunAndLogOnlyName

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1271 · method

```
GetRunAndLogOnlyName(CommandEnvironment Env, string App, string LogName = null)
```

AST · строки 1271–1278

```
1273 Если LogName == null
1275   Записывает в LogName значение Path.GetFileNameWithoutExtension(App)
1277 Возвращает LogUtils.GetUniqueLogName(CombinePaths(Env.LogFolder, LogName))
```

<a id="sym-4257"></a>

## RunAndLog

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1292 · method

```
RunAndLog(CommandEnvironment Env, string App, string CommandLine, string LogName = null, int MaxSuccessCode = 0, string Input = null, ERunOptions Options = ERunOptions.Default, Dictionary<string, string> EnvVars = null, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null)
```

AST · строки 1292–1295

```
1294 Вызывает RunAndLog(App, CommandLine, GetRunAndLogOnlyName(Env, App, LogName), MaxSuccessCode, Input, Options, EnvVars, SpewFilterCallback)
```

<a id="sym-4258"></a>

## CommandFailedException

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1302 · method

```
CommandFailedException(string Message)
```

Границы Ctags · строки 1302–1304

```
1303 Пустое тело функции.
```

<a id="sym-4259"></a>

## CommandFailedException

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1306 · method

```
CommandFailedException(ExitCode ExitCode, string Message)
```

Границы Ctags · строки 1306–1308

```
1307 Пустое тело функции.
```

<a id="sym-4260"></a>

## RunAndLog

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1322 · method

```
RunAndLog(string App, string CommandLine, string Logfile = null, int MaxSuccessCode = 0, string Input = null, ERunOptions Options = ERunOptions.Default, Dictionary<string, string> EnvVars = null, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null)
```

AST · строки 1322–1348

```
1324 Объявляет — IProcessResult Result = Run(App, CommandLine, Input, Options, EnvVars, SpewFilterCallback);
1325 Если !String.IsNullOrEmpty(Result.Output) && Logfile != null
1327   Вызывает WriteToFile(Logfile, Result.Output)
1329 Иначе
1329   Если Logfile == null
1331     Записывает в Logfile значение "[No logfile specified]"
1334   Иначе
1335     Записывает в Logfile значение "[None!, no output produced]"
1338 Если Result.ExitCode > MaxSuccessCode || Result.ExitCode < 0
1340   Выбрасывает исключение — throw new CommandFailedException((ExitCode)Result.ExitCode, String.Format("Command failed (Result:{3}): {0} {1}. See logfile for details: '{2}' ", App, CommandLine, Path.GetFileName(Logfile), Result.ExitCode)){ OutputFormat = AutomationExceptionOutputFormat.Minimal };
1343 Если !String.IsNullOrEmpty(Result.Output)
1345   Возвращает Result.Output
1347 Возвращает ""
```

<a id="sym-4261"></a>

## RunAndLog

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1360 · method

```
RunAndLog(string App, string CommandLine, out int SuccessCode, string Logfile = null, Dictionary<string, string> EnvVars = null, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null)
```

AST · строки 1360–1373

```
1362 Объявляет — IProcessResult Result = Run(App, CommandLine, Env: EnvVars, SpewFilterCallback: SpewFilterCallback);
1363 Записывает в SuccessCode значение Result.ExitCode
1364 Если Result.Output.Length > 0 && Logfile != null
1366   Вызывает WriteToFile(Logfile, Result.Output)
1368 Если !String.IsNullOrEmpty(Result.Output)
1370   Возвращает Result.Output
1372 Возвращает ""
```

<a id="sym-4262"></a>

## RunAndLog

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1386 · method

```
RunAndLog(CommandEnvironment Env, string App, string CommandLine, out int SuccessCode, string LogName = null, Dictionary<string, string> EnvVars = null, ProcessResult.SpewFilterCallbackType SpewFilterCallback = null)
```

AST · строки 1386–1389

```
1388 Возвращает RunAndLog(App, CommandLine, out SuccessCode, GetRunAndLogOnlyName(Env, App, LogName), EnvVars, SpewFilterCallback)
```

<a id="sym-4263"></a>

## RunUAT

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1397 · method

```
RunUAT(CommandEnvironment Env, string CommandLine, string Identifier)
```

AST · строки 1397–1436

```
1400 Объявляет — string DirOnlyName = Identifier;
1401 Объявляет — string LogSubdir = CombinePaths(CmdEnv.LogFolder, DirOnlyName, "");
1402 Цикл — for(int Attempt = 1;;Attempt++)
1404   Объявляет — string[] ExistingFiles = FindFiles(DirOnlyName + "*", false, CmdEnv.LogFolder);
1405   Если ExistingFiles.Length == 0
1407     Выходит из ближайшего цикла или switch — break;
1409   Если Attempt == 1000
1411     Выбрасывает исключение — throw new AutomationException("Couldn't seem to create a log subdir {0}", LogSubdir);
1413   Записывает в DirOnlyName значение String.Format("{0}_{1}", Identifier, Attempt + 1)
1414   Записывает в LogSubdir значение CombinePaths(CmdEnv.LogFolder, DirOnlyName, "")
1418 Вызывает CreateDirectory(LogSubdir)
1421 Объявляет — Dictionary<string, string> EnvironmentVars = new Dictionary<string, string>();
1422 Вызывает EnvironmentVars.Add(EnvVarNames.LogFolder, LogSubdir)
1423 Вызывает EnvironmentVars.Add(EnvVarNames.FinalLogFolder, CombinePaths(CmdEnv.FinalLogFolder, DirOnlyName))
1424 Вызывает EnvironmentVars.Add(EnvVarNames.DisableStartupMutex, "1")
1425 Вызывает EnvironmentVars.Add(EnvVarNames.IsChildInstance, "1")
1426 Если !IsBuildMachine
1428   Вызывает EnvironmentVars.Add(AutomationTool.EnvVarNames.LocalRoot, "")
1431 Объявляет — IProcessResult Result = Run(Unreal.DotnetPath.FullName, $"\"{Env.AutomationToolDll}\" {CommandLine}", null, ERunOptions.Default, EnvironmentVars, Identifier: Identifier);
1432 Если Result.ExitCode != 0
1434   Выбрасывает исключение — throw new CommandFailedException(String.Format("Recursive UAT command failed (exit code {0})", Result.ExitCode)){ OutputFormat = AutomationExceptionOutputFormat.Silent };
```

<a id="sym-4264"></a>

## ProcessLog

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1438 · method

```
ProcessLog(string LogText)
```

Явное объявление · строки 1438–1438

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-4265"></a>

## LogFileReaderProcess

Source/Programs/AutomationTool/AutomationUtils/ProcessUtils.cs, строка 1445 · method

```
LogFileReaderProcess(string LogFilename, IProcessResult LogProcess, ProcessLog OnLogRead = null)
```

AST · строки 1445–1482

```
1447 Цикл с условием — while (!FileExists(LogFilename) && !LogProcess.HasExited)
1449   Вызывает Logger.LogInformation("Waiting for logging process to start...")
1450   Вызывает Thread.Sleep(2000)
1452 Вызывает Thread.Sleep(1000)
1454 Область использования — using (FileStream ProcessLog = File.Open(LogFilename, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
1456   Объявляет — StreamReader LogReader = new StreamReader(ProcessLog);
1457   Объявляет — bool bKeepReading = true;
1460   Цикл с условием — while (!LogProcess.HasExited && bKeepReading)
1462     Цикл с условием — while (!LogReader.EndOfStream && bKeepReading)
1464       Объявляет — string Output = LogReader.ReadToEnd();
1465       Если Output != null && OnLogRead != null
1467         Записывает в bKeepReading значение OnLogRead(Output)
1471     Цикл с условием — while (LogReader.EndOfStream && !LogProcess.HasExited && bKeepReading)
1473       Вызывает Thread.Sleep(250)
1475       Если OnLogRead != null
1477         Записывает в bKeepReading значение OnLogRead(null)
```

<a id="sym-4266"></a>

## GetParamValueIfNotSpecified

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 54 · method

```
GetParamValueIfNotSpecified(BuildCommand Command, bool? SpecifiedValue, bool Default, params string[] ParamNames)
```

AST · строки 54–71

```
56 Если SpecifiedValue.HasValue
58   Возвращает SpecifiedValue.Value
60 Иначе
60   Если Command != null
62     Перебор — foreach (var Param in ParamNames)
64       Если Command.ParseParam(Param)
66         Возвращает true
70 Возвращает Default
```

<a id="sym-4267"></a>

## GetOptionalParamValueIfNotSpecified

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 83 · method

```
GetOptionalParamValueIfNotSpecified(BuildCommand Command, bool? SpecifiedValue, bool Default, string TrueParam, string FalseParam)
```

AST · строки 83–86

```
85 Возвращает GetOptionalParamValueIfNotSpecified(Command, SpecifiedValue, (bool?)Default, TrueParam, FalseParam).Value
```

<a id="sym-4268"></a>

## GetOptionalParamValueIfNotSpecified

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 98 · method

```
GetOptionalParamValueIfNotSpecified(BuildCommand Command, bool? SpecifiedValue, bool? Default, string TrueParam, string FalseParam)
```

AST · строки 98–121

```
100 Если SpecifiedValue.HasValue
102   Возвращает SpecifiedValue.Value
104 Иначе
104   Если Command != null
106     Объявляет — bool? Value = null;
107     Если !String.IsNullOrEmpty(TrueParam) && Command.ParseParam(TrueParam)
109       Записывает в Value значение true
111     Иначе
111       Если !String.IsNullOrEmpty(FalseParam) && Command.ParseParam(FalseParam)
113         Записывает в Value значение false
115     Если Value.HasValue
117       Возвращает Value
120 Возвращает Default
```

<a id="sym-4269"></a>

## ParseParamValueIfNotSpecified

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 135 · method

```
ParseParamValueIfNotSpecified(BuildCommand Command, string SpecifiedValue, string ParamName, string Default = "", bool bTrimQuotes = false, string ObsoleteParamName = null, string ObsoleteSpecifiedValue = null)
```

AST · строки 135–182

```
137 Объявляет — string Result = Default;
139 Если ObsoleteSpecifiedValue != null
141   Если SpecifiedValue == null
143     Вызывает Logger.LogWarning("Value was provided for \"{ParamName}\" using obsolete name \"{ObsoleteParamName}\"", ParamName, ObsoleteParamName)
144     Записывает в Result значение SpecifiedValue
147   Иначе
148     Вызывает Logger.LogWarning("Value provided for obsolete name \"{ObsoleteParamName}\" will be ignored as \"{ParamName}\" was provided", ObsoleteParamName, ParamName)
151 Иначе
151   Если SpecifiedValue != null
153     Записывает в Result значение SpecifiedValue
155   Иначе
155     Если Command != null
157       Объявляет — string Parsed = Command.ParseParamValue(ParamName, null);
159       Если ObsoleteParamName != null
161         Объявляет — string ParsedObsolete = Command.ParseParamValue(ObsoleteParamName, null);
162         Если Parsed == null
165           Если ParsedObsolete != null
167             Вызывает Logger.LogWarning("Obsolete argument \"{ObsoleteParamName}\" on command line - use \"{ParamName}\" instead", ObsoleteParamName, ParamName)
168             Записывает в Parsed значение ParsedObsolete
171         Иначе
171           Если ParsedObsolete != null
174             Вызывает Logger.LogWarning("Obsolete argument \"{ObsoleteParamName}\" will be ignored as \"{ParamName}\" was provided", ObsoleteParamName, ParamName)
178       Записывает в Result значение Parsed ?? Default
181 Возвращает bTrimQuotes ? Result.Trim( new char[]{'\"'} ) : Result
```

<a id="sym-4270"></a>

## SetupTargetPlatforms

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 194 · method

```
SetupTargetPlatforms(ref Dictionary<TargetPlatformDescriptor, TargetPlatformDescriptor> DependentPlatformMap, BuildCommand Command, List<TargetPlatformDescriptor> OverrideTargetPlatforms, List<TargetPlatformDescriptor> DefaultTargetPlatforms, bool AllowPlatformParams, params string[] PlatformParamNames)
```

AST · строки 194–291

```
196 Объявляет — List<TargetPlatformDescriptor> TargetPlatforms = null;
197 Если CommandUtils.IsNullOrEmpty(OverrideTargetPlatforms)
199   Если Command != null
205     Объявляет — string CmdLinePlatform = null;
206     Перебор — foreach (string ParamName in PlatformParamNames)
208       Объявляет — string ParamValue = Command.ParseParamValue(ParamName);
209       Если !string.IsNullOrEmpty(ParamValue)
211         Если !string.IsNullOrEmpty(CmdLinePlatform)
213           Обновляет CmdLinePlatform операцией += с "+"
216         Обновляет CmdLinePlatform операцией += с ParamValue
220     Объявляет — List<string> CookFlavors = null;
222     Объявляет — string CmdLineCookFlavor = Command.ParseParamValue("cookflavor");
223     Если !String.IsNullOrEmpty(CmdLineCookFlavor)
225       Записывает в CookFlavors значение new List<string>(CmdLineCookFlavor.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries))
229     Если !String.IsNullOrEmpty(CmdLinePlatform)
232       Записывает в TargetPlatforms значение new List<TargetPlatformDescriptor>()
233       Объявляет — List<string> PlatformNames = (new HashSet<string>(CmdLinePlatform.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries))).ToList();
234       Перебор — foreach (string PlatformName in PlatformNames)
237         Объявляет — List<string> SubPlatformNames = new List<string>(PlatformName.Split(new char[] { '.' }, StringSplitOptions.RemoveEmptyEntries));
239         Перебор — foreach (string SubPlatformName in SubPlatformNames)
242           Объявляет — UnrealTargetPlatform NewPlatformType = UnrealTargetPlatform.Parse(SubPlatformName);
245           Объявляет — List<TargetPlatformDescriptor> PlatformDescriptors = Platform.GetValidTargetPlatforms(NewPlatformType, CookFlavors);
246           Вызывает TargetPlatforms.AddRange(PlatformDescriptors)
248           Если SubPlatformName != SubPlatformNames[0]
251             Если !CommandUtils.IsNullOrEmpty(CookFlavors)
253               Выбрасывает исключение — throw new AutomationException("Cook flavors are not supported for dependent platforms!");
257             Объявляет — UnrealTargetPlatform SubPlatformType;
258             Если UnrealTargetPlatform.TryParse(SubPlatformNames[0], out SubPlatformType)
260               Вызывает DependentPlatformMap.Add(new TargetPlatformDescriptor(NewPlatformType), new TargetPlatformDescriptor(SubPlatformType))
266     Иначе
266       Если AllowPlatformParams
269         Записывает в TargetPlatforms значение new List<TargetPlatformDescriptor>()
270         Перебор — foreach (UnrealTargetPlatform PlatType in UnrealTargetPlatform.GetValidPlatforms())
272           Если Command.ParseParam(PlatType.ToString())
274             Объявляет — List<TargetPlatformDescriptor> PlatformDescriptors = Platform.GetValidTargetPlatforms(PlatType, CookFlavors);
275             Вызывает TargetPlatforms.AddRange(PlatformDescriptors)
282 Иначе
283   Записывает в TargetPlatforms значение OverrideTargetPlatforms
285 Если CommandUtils.IsNullOrEmpty(TargetPlatforms)
288   Записывает в TargetPlatforms значение DefaultTargetPlatforms
290 Возвращает TargetPlatforms
```

<a id="sym-4271"></a>

## ProjectParams

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 293 · method

```
ProjectParams(ProjectParams InParams)
```

Границы Ctags · строки 293–472

```
299 Записывает в this.RawProjectPath значение InParams.RawProjectPath
300 Записывает в this.RawProgramProjectOverride значение InParams.RawProgramProjectOverride
301 Записывает в this.MapsToCook значение InParams.MapsToCook
302 Записывает в this.MapIniSectionsToCook значение InParams.MapIniSectionsToCook
303 Записывает в this.DirectoriesToCook значение InParams.DirectoriesToCook
304 Записывает в this.DDCGraph значение InParams.DDCGraph
305 Записывает в this.InternationalizationPreset значение InParams.InternationalizationPreset
306 Записывает в this.CulturesToCook значение InParams.CulturesToCook
307 Записывает в this.OriginalReleaseVersion значение InParams.OriginalReleaseVersion
308 Записывает в this.BasedOnReleaseVersion значение InParams.BasedOnReleaseVersion
309 Записывает в this.CreateReleaseVersion значение InParams.CreateReleaseVersion
310 Записывает в this.ReferenceContainerGlobalFileName значение InParams.ReferenceContainerGlobalFileName
311 Записывает в this.ReferenceContainerAdditionalPath значение InParams.ReferenceContainerAdditionalPath
312 Записывает в this.ReferenceContainerChangesCSVFileName значение InParams.ReferenceContainerChangesCSVFileName
313 Записывает в this.ReferenceContainerCryptoKeys значение InParams.ReferenceContainerCryptoKeys
314 Записывает в this.GeneratePatch значение InParams.GeneratePatch
315 Записывает в this.AddPatchLevel значение InParams.AddPatchLevel
316 Записывает в this.DLCFile значение InParams.DLCFile
317 Записывает в this.DiscVersion значение InParams.DiscVersion
318 Записывает в this.DLCIncludeEngineContent значение InParams.DLCIncludeEngineContent
319 Записывает в this.DLCActLikePatch значение InParams.DLCActLikePatch
320 Записывает в this.DLCSkipNamedPak значение InParams.DLCSkipNamedPak
321 Записывает в this.DLCPakPluginFile значение InParams.DLCPakPluginFile
322 Записывает в this.DLCOverrideCookedSubDir значение InParams.DLCOverrideCookedSubDir
323 Записывает в this.DLCOverrideStagedSubDir значение InParams.DLCOverrideStagedSubDir
324 Записывает в this.DLCOverrideCryptoSettings значение InParams.DLCOverrideCryptoSettings
325 Записывает в this.DLCOverrideEncryptionKeyGuid значение InParams.DLCOverrideEncryptionKeyGuid
326 Записывает в this.StageOnlyCookedLocalizationForGameFeatures значение InParams.StageOnlyCookedLocalizationForGameFeatures
327 Записывает в this.DiffCookedContentPath значение InParams.DiffCookedContentPath
328 Записывает в this.AdditionalBuildOptions значение InParams.AdditionalBuildOptions
329 Записывает в this.AdditionalCookerOptions значение InParams.AdditionalCookerOptions
330 Записывает в this.ClientCookedTargets значение InParams.ClientCookedTargets
331 Записывает в this.ServerCookedTargets значение InParams.ServerCookedTargets
332 Записывает в this.EditorTargets значение InParams.EditorTargets
333 Записывает в this.ProgramTargets значение InParams.ProgramTargets
334 Записывает в this.TargetNames значение new List<string>(InParams.TargetNames)
335 Записывает в this.ClientTargetPlatforms значение InParams.ClientTargetPlatforms
336 Записывает в this.ClientDependentPlatformMap значение InParams.ClientDependentPlatformMap
337 Записывает в this.ServerTargetPlatforms значение InParams.ServerTargetPlatforms
338 Записывает в this.ServerDependentPlatformMap значение InParams.ServerDependentPlatformMap
339 Записывает в this.ConfigOverrideParams значение InParams.ConfigOverrideParams
340 Записывает в this.Build значение InParams.Build
341 Записывает в this.SkipBuildClient значение InParams.SkipBuildClient
342 Записывает в this.SkipBuildEditor значение InParams.SkipBuildEditor
343 Записывает в this.Run значение InParams.Run
344 Записывает в this.Cook значение InParams.Cook
345 Записывает в this.IncrementalCook значение InParams.IncrementalCook
346 Записывает в this.IterateSharedCookedBuild значение InParams.IterateSharedCookedBuild
347 Записывает в this.IterateSharedBuildUsePrecompiledExe значение InParams.IterateSharedBuildUsePrecompiledExe
348 Записывает в this.CookAll значение InParams.CookAll
349 Записывает в this.CookPartialGC значение InParams.CookPartialGC
350 Записывает в this.CookInEditor значение InParams.CookInEditor
351 Записывает в this.CookOutputDir значение InParams.CookOutputDir
352 Записывает в this.CookMapsOnly значение InParams.CookMapsOnly
353 Записывает в this.SkipCook значение InParams.SkipCook
354 Записывает в this.SkipCookOnTheFly значение InParams.SkipCookOnTheFly
355 Записывает в this.Prebuilt значение InParams.Prebuilt
356 Записывает в this.RunTimeoutSeconds значение InParams.RunTimeoutSeconds
357 Записывает в this.Clean значение InParams.Clean
358 Записывает в this.Pak значение InParams.Pak
359 Записывает в this.IgnorePaksFromDifferentCookSource значение InParams.IgnorePaksFromDifferentCookSource
360 Записывает в this.IoStore значение InParams.IoStore
361 Записывает в this.ZenStore значение InParams.ZenStore
362 Записывает в this.NoZenAutoLaunch значение InParams.NoZenAutoLaunch
363 Записывает в this.GenerateOptimizationData значение InParams.GenerateOptimizationData
364 Записывает в this.SignPak значение InParams.SignPak
365 Записывает в this.SignedPak значение InParams.SignedPak
366 Записывает в this.PakAlignForMemoryMapping значение InParams.PakAlignForMemoryMapping
367 Записывает в this.RehydrateAssets значение InParams.RehydrateAssets
368 Записывает в this.SkipPak значение InParams.SkipPak
369 Записывает в this.PrePak значение InParams.PrePak
370 Записывает в this.NoXGE значение InParams.NoXGE
371 Записывает в this.CookOnTheFly значение InParams.CookOnTheFly
372 Записывает в this.CookOnTheFlyStreaming значение InParams.CookOnTheFlyStreaming
373 Записывает в this.UnversionedCookedContent значение InParams.UnversionedCookedContent
374 Записывает в this.OptionalContent значение InParams.OptionalContent
375 Записывает в this.SkipCookingEditorContent значение InParams.SkipCookingEditorContent
376 Записывает в this.SkipCookingErrorSummary значение InParams.SkipCookingErrorSummary
377 Записывает в this.FileServer значение InParams.FileServer
378 Записывает в this.DedicatedServer значение InParams.DedicatedServer
379 Записывает в this.Client значение InParams.Client
380 Записывает в this.NoClient значение InParams.NoClient
381 Записывает в this.LogWindow значение InParams.LogWindow
382 Записывает в this.Stage значение InParams.Stage
383 Записывает в this.SkipStage значение InParams.SkipStage
384 Записывает в this.RunChunkAssigner значение InParams.RunChunkAssigner
385 Записывает в this.PreStaged значение InParams.PreStaged
386 Записывает в this.StageDirectoryParam значение InParams.StageDirectoryParam
387 Записывает в this.Manifests значение InParams.Manifests
388 Записывает в this.CreateChunkInstall значение InParams.CreateChunkInstall
389 Записывает в this.SkipEncryption значение InParams.SkipEncryption
390 Записывает в this.SpecifiedUnrealExe значение InParams.SpecifiedUnrealExe
391 Записывает в this.NoDebugInfo значение InParams.NoDebugInfo
392 Записывает в this.SeparateDebugInfo значение InParams.SeparateDebugInfo
393 Записывает в this.MapFile значение InParams.MapFile
394 Записывает в this.NoCleanStage значение InParams.NoCleanStage
395 Записывает в this.MapToRun значение InParams.MapToRun
396 Записывает в this.AdditionalServerMapParams значение InParams.AdditionalServerMapParams
397 Записывает в this.Foreign значение InParams.Foreign
398 Записывает в this.ForeignCode значение InParams.ForeignCode
399 Записывает в this.StageCommandline значение InParams.StageCommandline
400 Записывает в this.BundleName значение InParams.BundleName
401 Записывает в this.RunCommandline значение InParams.RunCommandline
402 Записывает в this.ServerCommandline значение InParams.ServerCommandline
403 Записывает в this.ClientCommandline значение InParams.ClientCommandline
404 Записывает в this.Package значение InParams.Package
405 Записывает в this.SkipPackage значение InParams.SkipPackage
406 Записывает в this.NeverPackage значение InParams.NeverPackage
407 Записывает в this.ForcePackageData значение InParams.ForcePackageData
408 Записывает в this.Deploy значение InParams.Deploy
409 Записывает в this.DeployFolder значение InParams.DeployFolder
410 Записывает в this.GetFile значение InParams.GetFile
411 Записывает в this.IterativeDeploy значение InParams.IterativeDeploy
412 Записывает в this.IgnoreCookErrors значение InParams.IgnoreCookErrors
413 Записывает в this.KeepFileOpenLog значение InParams.KeepFileOpenLog
414 Записывает в this.FastCook значение InParams.FastCook
415 Записывает в this.Snapshot значение InParams.Snapshot
416 Записывает в this.Devices значение InParams.Devices
417 Записывает в this.DeviceNames значение InParams.DeviceNames
418 Записывает в this.ServerDevice значение InParams.ServerDevice
419 Записывает в this.NullRHI значение InParams.NullRHI
420 Записывает в this.WriteBackMetadataToAssetRegistry значение InParams.WriteBackMetadataToAssetRegistry
421 Записывает в this.FakeClient значение InParams.FakeClient
422 Записывает в this.EditorTest значение InParams.EditorTest
423 Записывает в this.RunAutomationTests значение InParams.RunAutomationTests
424 Записывает в this.RunAutomationTest значение InParams.RunAutomationTest
425 Записывает в this.CrashIndex значение InParams.CrashIndex
426 Записывает в this.Port значение InParams.Port
427 Записывает в this.SkipServer значение InParams.SkipServer
428 Записывает в this.Unattended значение InParams.Unattended
429 Записывает в this.ServerDeviceAddress значение InParams.ServerDeviceAddress
430 Записывает в this.DeviceUsername значение InParams.DeviceUsername
431 Записывает в this.DevicePassword значение InParams.DevicePassword
432 Записывает в this.CrashReporter значение InParams.CrashReporter
433 Записывает в this.ClientConfigsToBuild значение InParams.ClientConfigsToBuild
434 Записывает в this.ServerConfigsToBuild значение InParams.ServerConfigsToBuild
435 Записывает в this.NumClients значение InParams.NumClients
436 Записывает в this.Compressed значение InParams.Compressed
437 Записывает в this.ForceUncompressed значение InParams.ForceUncompressed
438 Записывает в this.UseMergedModules значение InParams.UseMergedModules
439 Записывает в this.AdditionalPakOptions значение InParams.AdditionalPakOptions
440 Записывает в this.AdditionalIoStoreOptions значение InParams.AdditionalIoStoreOptions
441 Записывает в this.ForceOodleDllVersion значение InParams.ForceOodleDllVersion
442 Записывает в this.Archive значение InParams.Archive
443 Записывает в this.ArchiveDirectoryParam значение InParams.ArchiveDirectoryParam
444 Записывает в this.ArchiveMetaData значение InParams.ArchiveMetaData
445 Записывает в this.CreateAppBundle значение InParams.CreateAppBundle
446 Записывает в this.Distribution значение InParams.Distribution
447 Записывает в this.PackageEncryptionKeyFile значение InParams.PackageEncryptionKeyFile
448 Записывает в this.Prereqs значение InParams.Prereqs
449 Записывает в this.AppLocalDirectory значение InParams.AppLocalDirectory
450 Записывает в this.CustomDeploymentHandler значение InParams.CustomDeploymentHandler
451 Записывает в this.NoBootstrapExe значение InParams.NoBootstrapExe
452 Записывает в this.Prebuilt значение InParams.Prebuilt
453 Записывает в this.RunTimeoutSeconds значение InParams.RunTimeoutSeconds
454 Записывает в this.bIsCodeBasedProject значение InParams.bIsCodeBasedProject
455 Записывает в this.bCodeSign значение InParams.bCodeSign
456 Записывает в this.TitleID значение InParams.TitleID
457 Записывает в this.bTreatNonShippingBinariesAsDebugFiles значение InParams.bTreatNonShippingBinariesAsDebugFiles
458 Записывает в this.bUseExtraFlavor значение InParams.bUseExtraFlavor
459 Записывает в this.AdditionalPackageOptions значение InParams.AdditionalPackageOptions
460 Записывает в this.Trace значение InParams.Trace
461 Записывает в this.TraceHost значение InParams.TraceHost
462 Записывает в this.TraceFile значение InParams.TraceFile
463 Записывает в this.SessionLabel значение InParams.SessionLabel
464 Записывает в this.ProjectDescriptor значение InParams.ProjectDescriptor
465 Записывает в this.Upload значение InParams.Upload
466 Записывает в this.ApplyIoStoreOnDemand значение InParams.ApplyIoStoreOnDemand
467 Записывает в this.OnDemandSettings значение InParams.OnDemandSettings
468 Записывает в this.GenerateOptionalPakForNonChunkedBuild значение InParams.GenerateOptionalPakForNonChunkedBuild
469 Записывает в this.XcodeBuildOptions значение InParams.XcodeBuildOptions
470 Записывает в this.bMakeMacNative значение InParams.bMakeMacNative
471 Записывает в this.DeviceLockedTimeout значение InParams.DeviceLockedTimeout
```

<a id="sym-4272"></a>

## ProjectParams

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 479 · method

```
ProjectParams( FileReference RawProjectPath, FileReference RawProgramProjectOverride = null, BuildCommand Command = null, string Device = null, string MapToRun = null, string AdditionalServerMapParams = null, ParamList<string> Port = null, string RunCommandline = null, string StageCommandline = null, string BundleName = null, string StageDirectoryParam = null, string UnrealExe = null, string UE4Exe = null, string SignPak = null, List<UnrealTargetConfiguration> ClientConfigsToBuild = null, List<UnrealTargetConfiguration> ServerConfigsToBuild = null, ParamList<string> MapsToCook = null, ParamList<string> MapIniSectionsToCook = null, ParamList<string> DirectoriesToCook = null, string DDCGraph = null, string InternationalizationPreset = null, ParamList<string> CulturesToCook = null, ParamList<string> ClientCookedTargets = null, ParamList<string> EditorTargets = null, ParamList<string> ServerCookedTargets = null, List<TargetPlatformDescriptor> ClientTargetPlatforms = null, Dictionary<TargetPlatformDescriptor, TargetPlatformDescriptor> ClientDependentPlatformMap = null, List<TargetPlatformDescriptor> ServerTargetPlatforms = null, Dictionary<TargetPlatformDescriptor, TargetPlatformDescriptor> ServerDependentPlatformMap = null, List<string> ConfigOverrideParams = null, bool? Build = null, bool? SkipBuildClient = null, bool? SkipBuildEditor = null, bool? Cook = null, bool? Run = null, bool? SkipServer = null, bool? Clean = null, bool? Compressed = null, bool? ForceUncompressed = null, bool? UseMergedModules = null, string AdditionalPakOptions = null, string AdditionalIoStoreOptions = null, string ForceOodleDllVersion = null, bool? IncrementalCook = null, string IterateSharedCookedBuild = null, bool? IterateSharedBuildUsePrecompiledExe = null, bool? CookAll = null, bool? CookPartialGC = null, bool? CookInEditor = null, string CookOutputDir = null, bool? CookMapsOnly = null, bool? CookOnTheFly = null, bool? CookOnTheFlyStreaming = null, bool? UnversionedCookedContent = null, bool? OptionalContent = null, bool? EncryptIniFiles = null, bool? EncryptPakIndex = null, bool? EncryptEverything = null, bool? SkipCookingEditorContent = null, bool? SkipCookingErrorSummary = null, string AdditionalCookerOptions = null, string OriginalReleaseVersion = null, string BasedOnReleaseVersion = null, string CreateReleaseVersion = null, string CreateReleaseVersionBasePath = null, string BasedOnReleaseVersionBasePath = null, string ReferenceContainerGlobalFileName = null, string ReferenceContainerAdditionalPath = null, string ReferenceContainerChangesCSVFileName = null, string ReferenceContainerCryptoKeys = null, bool? GeneratePatch = null, bool? AddPatchLevel = null, string DiscVersion = null, string DLCName = null, string DLCOverrideCookedSubDir = null, string DLCOverrideStagedSubDir = null, FileReference DLCOverrideCryptoSettings = null, string DLCOverrideEncryptionKeyGuid = null, string DiffCookedContentPath = null, bool? DLCIncludeEngineContent = null, bool? DLCPakPluginFile = null, bool? DLCActLikePatch = null, bool? DLCSkipNamedPak = null, bool? StageOnlyCookedLocalizationForGameFeatures = null, bool? CrashReporter = null, bool? DedicatedServer = null, bool? Client = null, bool? Deploy = null, string DeployFolder = null, string GetFile = null, bool? FileServer = null, bool? Foreign = null, bool? ForeignCode = null, bool? LogWindow = null, bool? NoCleanStage = null, bool? NoClient = null, bool? NoDebugInfo = null, bool? SeparateDebugInfo = null, bool? MapFile = null, bool? NoXGE = null, bool? SkipPackage = null, bool? NeverPackage = null, bool? Package = null, bool? Pak = null, bool? IgnorePaksFromDifferentCookSource = null, bool? IoStore = null, bool? ZenStore = null, string NoZenAutoLaunch = null, string ZenWorkspaceSharePath = null, bool? ZenOmitPakFiles = null, bool? SkipIoStore = null, bool? GenerateOptimizationData = null, bool? Prereqs = null, string AppLocalDirectory = null, string CustomDeploymentHandler = null, bool? NoBootstrapExe = null, bool? SignedPak = null, bool? PakAlignForMemoryMapping = null, bool? RehydrateAssets = null, bool? NullRHI = null, bool? FakeClient = null, bool? EditorTest = null, bool? RunAutomationTests = null, string RunAutomationTest = null, int? CrashIndex = null, bool? SkipCook = null, bool? SkipCookOnTheFly = null, bool? SkipPak = null, bool? PrePak = null, bool? SkipStage = null, bool? RunChunkAssigner = null, bool? Stage = null, bool? PreStaged = null, bool? Manifests = null, bool? CreateChunkInstall = null, bool? SkipEncryption = null, bool? Unattended = null, int? NumClients = null, bool? Archive = null, string ArchiveDirectoryParam = null, bool? ArchiveMetaData = null, bool? CreateAppBundle = null, string SpecifiedClientTarget = null, string SpecifiedServerTarget = null, ParamList<string> ProgramTargets = null, bool? Distribution = null, string PackageEncryptionKeyFile = null, bool? Prebuilt = null, int? RunTimeoutSeconds = null, string SpecifiedArchitecture = null, string ServerArchitecture = null, string EditorArchitecture = null, string ClientArchitecture = null, string ProgramArchitecture = null, string UbtArgs = null, string AdditionalPackageOptions = null, bool? IterativeDeploy = null, bool? FastCook = null, bool? Snapshot = null, bool? IgnoreCookErrors = null, bool? KeepFileOpenLog = null, bool? CodeSign = null, bool? TreatNonShippingBinariesAsDebugFiles = null, bool? UseExtraFlavor = null, string Provision = null, string Certificate = null, string Team = null, bool AutomaticSigning = false, string Trace = null, string TraceHost = null, string TraceFile = null, string SessionLabel = null, ParamList<string> InMapsToRebuildLightMaps = null, ParamList<string> InMapsToRebuildHLOD = null, ParamList<string> TitleID = null, string Upload = null, IoStoreOnDemandSettings OnDemandSettings = null, bool? GenerateOptionalPakForNonChunkedBuild = null, string XcodeBuildOptions = null, bool bMakeMacNative = false )
```

Границы Ctags · строки 479–1414

```
666 Записывает в this.RawProjectPath значение RawProjectPath
667 Защищённый блок — try
669   Записывает в this.ProjectDescriptor значение ProjectDescriptor.FromFile(RawProjectPath)
671   Обработчик исключения — catch
671     Записывает в this.ProjectDescriptor значение new ProjectDescriptor()
673 Если RawProgramProjectOverride != null
675   Записывает в this.RawProgramProjectOverride значение RawProgramProjectOverride
678 Если DirectoriesToCook != null
680   Записывает в this.DirectoriesToCook значение DirectoriesToCook
682 Записывает в this.DDCGraph значение ParseParamValueIfNotSpecified(Command, DDCGraph, "ddc")
683 Записывает в this.InternationalizationPreset значение ParseParamValueIfNotSpecified(Command, InternationalizationPreset, "i18npreset")
686 Если CulturesToCook == null
688   Если Command != null
690     Объявляет — var CookCulturesString = Command.ParseParamValue("CookCultures");
691     Если CookCulturesString != null
693       Записывает в this.CulturesToCook значение new ParamList<string>(CookCulturesString.Split(new char[] { ',' }, StringSplitOptions.RemoveEmptyEntries))
698 Иначе
699   Записывает в this.CulturesToCook значение CulturesToCook
702 Если ClientCookedTargets != null
704   Записывает в this.ClientCookedTargets значение ClientCookedTargets
706 Если ServerCookedTargets != null
708   Записывает в this.ServerCookedTargets значение ServerCookedTargets
710 Если EditorTargets != null
712   Записывает в this.EditorTargets значение EditorTargets
714 Если ProgramTargets != null
716   Записывает в this.ProgramTargets значение ProgramTargets
720 Если ClientDependentPlatformMap != null
722   Записывает в this.ClientDependentPlatformMap значение ClientDependentPlatformMap
725 Объявляет — List<TargetPlatformDescriptor> DefaultTargetPlatforms = new ParamList<TargetPlatformDescriptor>(new TargetPlatformDescriptor(HostPlatform.Current.HostEditorPlatform));
726 Записывает в this.ClientTargetPlatforms значение SetupTargetPlatforms(ref this.ClientDependentPlatformMap, Command, ClientTargetPlatforms, DefaultTargetPlatforms, true, "TargetPlatform", "Platform")
729 Если ServerDependentPlatformMap != null
731   Записывает в this.ServerDependentPlatformMap значение ServerDependentPlatformMap
733 Записывает в this.ServerTargetPlatforms значение SetupTargetPlatforms(ref this.ServerDependentPlatformMap, Command, ServerTargetPlatforms, this.ClientTargetPlatforms, false, "ServerTargetPlatform", "ServerPlatform")
735 Записывает в this.Build значение GetParamValueIfNotSpecified(Command, Build, this.Build, "build")
736 Объявляет — bool bSkipBuild = GetParamValueIfNotSpecified(Command, null, false, "skipbuild");
737 Если bSkipBuild
739   Записывает в this.Build значение false
742 Записывает в this.SkipBuildClient значение GetParamValueIfNotSpecified(Command, SkipBuildClient, this.SkipBuildClient, "skipbuildclient")
743 Записывает в this.SkipBuildEditor значение GetParamValueIfNotSpecified(Command, SkipBuildEditor, this.SkipBuildEditor, "skipbuildeditor", "nocompileeditor")
744 Записывает в this.Run значение GetParamValueIfNotSpecified(Command, Run, this.Run, "run")
745 Записывает в this.Cook значение GetParamValueIfNotSpecified(Command, Cook, this.Cook, "cook")
746 Записывает в this.CreateReleaseVersionBasePath значение ParseParamValueIfNotSpecified(Command, CreateReleaseVersionBasePath, "createreleaseversionroot", String.Empty)
747 Записывает в this.BasedOnReleaseVersionBasePath значение ParseParamValueIfNotSpecified(Command, BasedOnReleaseVersionBasePath, "basedonreleaseversionroot", String.Empty)
748 Записывает в this.ReferenceContainerGlobalFileName значение ParseParamValueIfNotSpecified(Command, ReferenceContainerGlobalFileName, "ReferenceContainerGlobalFileName", String.Empty)
749 Записывает в this.ReferenceContainerAdditionalPath значение ParseParamValueIfNotSpecified(Command, ReferenceContainerAdditionalPath, "ReferenceContainerAdditionalPath", String.Empty)
750 Записывает в this.ReferenceContainerChangesCSVFileName значение ParseParamValueIfNotSpecified(Command, ReferenceContainerChangesCSVFileName, "ReferenceContainerChangesCSVFileName", String.Empty)
751 Записывает в this.ReferenceContainerCryptoKeys значение ParseParamValueIfNotSpecified(Command, ReferenceContainerCryptoKeys, "ReferenceContainerCryptoKeys", String.Empty)
752 Записывает в this.OriginalReleaseVersion значение ParseParamValueIfNotSpecified(Command, OriginalReleaseVersion, "originalreleaseversion", String.Empty)
753 Записывает в this.CreateReleaseVersion значение ParseParamValueIfNotSpecified(Command, CreateReleaseVersion, "createreleaseversion", String.Empty)
754 Записывает в this.BasedOnReleaseVersion значение ParseParamValueIfNotSpecified(Command, BasedOnReleaseVersion, "basedonreleaseversion", String.Empty)
755 Записывает в this.GeneratePatch значение GetParamValueIfNotSpecified(Command, GeneratePatch, this.GeneratePatch, "GeneratePatch")
756 Записывает в this.AddPatchLevel значение GetParamValueIfNotSpecified(Command, AddPatchLevel, this.AddPatchLevel, "AddPatchLevel")
757 Записывает в this.DiscVersion значение ParseParamValueIfNotSpecified(Command, DiscVersion, "DiscVersion", String.Empty)
758 Записывает в this.AdditionalCookerOptions значение ParseParamValueIfNotSpecified(Command, AdditionalCookerOptions, "AdditionalCookerOptions", String.Empty)
760 Записывает в DLCName значение ParseParamValueIfNotSpecified(Command, DLCName, "DLCName", String.Empty)
761 Если !String.IsNullOrEmpty(DLCName)
764   Если string.Equals(Path.GetExtension(DLCName), ".uplugin", StringComparison.InvariantCultureIgnoreCase)
766     Записывает в this.DLCFile значение new FileReference(DLCName)
769   Иначе
770     Объявляет — List<PluginInfo> CandidatePlugins = Plugins.ReadAvailablePlugins(Unreal.EngineDirectory, DirectoryReference.FromFile(RawProjectPath), AdditionalPluginDirectories);
772     Объявляет — PluginInfo DLCPlugin = CandidatePlugins.FirstOrDefault(x => String.Equals(x.Name, DLCName, StringComparison.InvariantCultureIgnoreCase));
773     Если DLCPlugin == null
775       Записывает в this.DLCFile значение FileReference.Combine(RawProjectPath.Directory, "Plugins", DLCName, DLCName + ".uplugin")
778     Иначе
779       Записывает в this.DLCFile значение DLCPlugin.File
784 Записывает в this.DiffCookedContentPath значение ParseParamValueIfNotSpecified(Command, DiffCookedContentPath, "DiffCookedContentPath", String.Empty)
785 Записывает в this.DLCIncludeEngineContent значение GetParamValueIfNotSpecified(Command, DLCIncludeEngineContent, this.DLCIncludeEngineContent, "DLCIncludeEngineContent")
786 Записывает в this.DLCPakPluginFile значение GetParamValueIfNotSpecified(Command, DLCPakPluginFile, this.DLCPakPluginFile, "DLCPakPluginFile")
787 Записывает в this.DLCActLikePatch значение GetParamValueIfNotSpecified(Command, DLCActLikePatch, this.DLCActLikePatch, "DLCActLikePatch")
788 Записывает в this.DLCSkipNamedPak значение GetParamValueIfNotSpecified(Command, DLCSkipNamedPak, this.DLCSkipNamedPak, "DLCSkipNamedPak")
789 Записывает в this.DLCOverrideCookedSubDir значение ParseParamValueIfNotSpecified(Command, DLCOverrideCookedSubDir, "DLCOverrideCookedSubDir", null)
790 Записывает в this.DLCOverrideStagedSubDir значение ParseParamValueIfNotSpecified(Command, DLCOverrideStagedSubDir, "DLCOverrideStagedSubDir", null)
792 Записывает в this.StageOnlyCookedLocalizationForGameFeatures значение GetParamValueIfNotSpecified(Command, StageOnlyCookedLocalizationForGameFeatures, this.StageOnlyCookedLocalizationForGameFeatures, "StageOnlyCookedLocalizationForGameFeatures")
794 Записывает в this.SkipCook значение GetParamValueIfNotSpecified(Command, SkipCook, this.SkipCook, "skipcook")
795 Если this.SkipCook
797   Записывает в this.Cook значение true
799 Записывает в this.Clean значение GetOptionalParamValueIfNotSpecified(Command, Clean, this.Clean, "clean", null)
800 Записывает в this.SignPak значение ParseParamValueIfNotSpecified(Command, SignPak, "signpak", String.Empty)
801 Записывает в this.SignedPak значение !String.IsNullOrEmpty(this.SignPak) || GetParamValueIfNotSpecified(Command, SignedPak, this.SignedPak, "signedpak")
802 Если string.IsNullOrEmpty(this.SignPak) && RawProjectPath != null
804   Записывает в this.SignPak значение Path.Combine(RawProjectPath.Directory.FullName, @"Restricted\NoRedist\Build\Keys.txt")
805   Если !File.Exists(this.SignPak)
807     Записывает в this.SignPak значение null
810 Записывает в this.PakAlignForMemoryMapping значение GetParamValueIfNotSpecified(Command, PakAlignForMemoryMapping, this.PakAlignForMemoryMapping, "PakAlignForMemoryMapping")
811 Записывает в this.RehydrateAssets значение GetParamValueIfNotSpecified(Command, RehydrateAssets, this.RehydrateAssets, "RehydrateAssets")
812 Записывает в this.Pak значение GetParamValueIfNotSpecified(Command, Pak, this.Pak, "pak")
813 Записывает в this.IgnorePaksFromDifferentCookSource значение GetParamValueIfNotSpecified(Command, IgnorePaksFromDifferentCookSource, this.IgnorePaksFromDifferentCookSource, "IgnorePaksFromDifferentCookSource")
814 Записывает в this.IoStore значение GetParamValueIfNotSpecified(Command, IoStore, this.IoStore, "iostore")
815 Записывает в this.SkipIoStore значение GetParamValueIfNotSpecified(Command, SkipIoStore, this.SkipIoStore, "skipiostore")
816 Записывает в this.ZenStore значение GetParamValueIfNotSpecified(Command, ZenStore, this.ZenStore, "zenstore")
817 Если this.ZenStore && this.Cook && !this.SkipCook
819   Обновляет this.AdditionalCookerOptions операцией += с " -ZenStore"
821 Записывает в this.NoZenAutoLaunch значение ParseParamValueIfNotSpecified(Command, NoZenAutoLaunch, "NoZenAutoLaunch", String.Empty)
822 Если string.IsNullOrEmpty(this.NoZenAutoLaunch) && GetParamValueIfNotSpecified(Command, null, false, "NoZenAutoLaunch")
824   Записывает в this.NoZenAutoLaunch значение "127.0.0.1"
826 Если !string.IsNullOrEmpty(this.NoZenAutoLaunch) && this.Cook && !this.SkipCook
828   Обновляет this.AdditionalCookerOptions операцией += с string.Format(" -NoZenAutoLaunch={0}", this.NoZenAutoLaunch)
830 Записывает в this.ZenWorkspaceSharePath значение ParseParamValueIfNotSpecified(Command, ZenWorkspaceSharePath, "ZenWorkspaceSharePath", String.Empty)
831 Записывает в this.ZenOmitPakFiles значение GetParamValueIfNotSpecified(Command, ZenOmitPakFiles, false, "ZenOmitPakFiles")
832 Записывает в this.GenerateOptimizationData значение GetParamValueIfNotSpecified(Command, GenerateOptimizationData, this.GenerateOptimizationData, "makebinaryconfig")
834 Записывает в this.SkipPak значение GetParamValueIfNotSpecified(Command, SkipPak, this.SkipPak, "skippak")
835 Если this.SkipPak
837   Записывает в this.Pak значение true
839 Записывает в this.PrePak значение GetParamValueIfNotSpecified(Command, PrePak, this.PrePak, "prepak")
840 Если this.PrePak
842   Записывает в this.Pak значение true
843   Записывает в this.SkipCook значение true
845 Записывает в this.NoXGE значение GetParamValueIfNotSpecified(Command, NoXGE, this.NoXGE, "noxge")
846 Записывает в this.CookOnTheFly значение GetParamValueIfNotSpecified(Command, CookOnTheFly, this.CookOnTheFly, "cookonthefly")
847 Если this.CookOnTheFly && this.SkipCook
849   Записывает в this.Cook значение false
851 Записывает в this.CookOnTheFlyStreaming значение GetParamValueIfNotSpecified(Command, CookOnTheFlyStreaming, this.CookOnTheFlyStreaming, "cookontheflystreaming")
852 Записывает в this.UnversionedCookedContent значение GetOptionalParamValueIfNotSpecified(Command, UnversionedCookedContent, this.UnversionedCookedContent, "UnversionedCookedContent", "VersionCookedContent")
853 Записывает в this.OptionalContent значение GetOptionalParamValueIfNotSpecified(Command, OptionalContent, this.OptionalContent, "editoroptional", "noeditoroptional")
854 Записывает в this.SkipCookingEditorContent значение GetParamValueIfNotSpecified(Command, SkipCookingEditorContent, this.SkipCookingEditorContent, "SkipCookingEditorContent")
855 Записывает в this.SkipCookingErrorSummary значение GetParamValueIfNotSpecified(Command, SkipCookingErrorSummary, this.SkipCookingErrorSummary, "SkipCookingErrorSummary")
856 Записывает в this.Compressed значение GetParamValueIfNotSpecified(Command, Compressed, this.Compressed, "compressed")
857 Записывает в this.ForceUncompressed значение GetParamValueIfNotSpecified(Command, ForceUncompressed, this.ForceUncompressed, "ForceUncompressed")
858 Записывает в this.UseMergedModules значение GetParamValueIfNotSpecified(Command, UseMergedModules, this.UseMergedModules, "UseMergedModules")
859 Записывает в this.AdditionalPakOptions значение ParseParamValueIfNotSpecified(Command, AdditionalPakOptions, "AdditionalPakOptions")
860 Если !string.IsNullOrEmpty(this.NoZenAutoLaunch)
862   Обновляет this.AdditionalPakOptions операцией += с string.Format(" -NoZenAutoLaunch={0}", this.NoZenAutoLaunch)
864 Записывает в this.AdditionalIoStoreOptions значение ParseParamValueIfNotSpecified(Command, AdditionalIoStoreOptions, "AdditionalIoStoreOptions")
865 Записывает в this.ForceOodleDllVersion значение ParseParamValueIfNotSpecified(Command, ForceOodleDllVersion, "ForceOodleDllVersion")
866 Записывает в this.IncrementalCook значение GetParamValueIfNotSpecified(Command, IncrementalCook, this.IncrementalCook, new string[] { "iterativecooking", "iterate", "cookincremental" })
867 Записывает в this.IterateSharedCookedBuild значение GetParamValueIfNotSpecified(Command, false, false, "iteratesharedcookedbuild") ? "usesyncedbuild" : null
868 Записывает в this.IterateSharedCookedBuild значение ParseParamValueIfNotSpecified(Command, IterateSharedCookedBuild, "IterateSharedCookedBuild", String.Empty)
869 Записывает в this.IterateSharedBuildUsePrecompiledExe значение GetParamValueIfNotSpecified(Command, IterateSharedBuildUsePrecompiledExe, this.IterateSharedBuildUsePrecompiledExe, new string[] { "IterateSharedBuildUsePrecompiledExe" })
871 Записывает в this.SkipCookOnTheFly значение GetParamValueIfNotSpecified(Command, SkipCookOnTheFly, this.SkipCookOnTheFly, "skipcookonthefly")
872 Записывает в this.CookAll значение GetParamValueIfNotSpecified(Command, CookAll, this.CookAll, "CookAll")
873 Записывает в this.CookPartialGC значение GetParamValueIfNotSpecified(Command, CookPartialGC, this.CookPartialGC, "CookPartialGC")
874 Записывает в this.CookInEditor значение GetParamValueIfNotSpecified(Command, CookInEditor, this.CookInEditor, "CookInEditor")
875 Записывает в this.CookOutputDir значение ParseParamValueIfNotSpecified(Command, CookOutputDir, "CookOutputDir", String.Empty, true)
876 Записывает в this.CookMapsOnly значение GetParamValueIfNotSpecified(Command, CookMapsOnly, this.CookMapsOnly, "CookMapsOnly")
877 Записывает в this.FileServer значение GetParamValueIfNotSpecified(Command, FileServer, this.FileServer, "fileserver")
878 Записывает в this.DedicatedServer значение GetParamValueIfNotSpecified(Command, DedicatedServer, this.DedicatedServer, "dedicatedserver", "server")
879 Записывает в this.Client значение GetParamValueIfNotSpecified(Command, Client, this.Client, "client")
884 Записывает в this.NoClient значение GetParamValueIfNotSpecified(Command, NoClient, this.NoClient, "noclient")
886 Если Command != null
888   Если TargetNames == null
890     Записывает в TargetNames значение new List<string>()
892   Перебор — foreach(string TargetParam in Command.ParseParamValues("target"))
894     Вызывает TargetNames.AddRange(TargetParam.Split('+'))
898 Записывает в this.LogWindow значение GetParamValueIfNotSpecified(Command, LogWindow, this.LogWindow, "logwindow")
899 Объявляет — string ExtraTargetsToStageWithClientString = null;
900 Записывает в ExtraTargetsToStageWithClientString значение ParseParamValueIfNotSpecified(Command, ExtraTargetsToStageWithClientString, "ExtraTargetsToStageWithClient", null)
901 Если !string.IsNullOrEmpty(ExtraTargetsToStageWithClientString)
903   Записывает в this.ExtraTargetsToStageWithClient значение new ParamList<string>(ExtraTargetsToStageWithClientString.Split('+'))
905 Записывает в this.Stage значение GetParamValueIfNotSpecified(Command, Stage, this.Stage, "stage")
906 Записывает в this.SkipStage значение GetParamValueIfNotSpecified(Command, SkipStage, this.SkipStage, "skipstage")
907 Если this.SkipStage
909   Записывает в this.Stage значение true
911 Записывает в this.RunChunkAssigner значение GetParamValueIfNotSpecified(Command, RunChunkAssigner, this.RunChunkAssigner, "RunChunkAssigner")
912 Записывает в this.PreStaged значение GetParamValueIfNotSpecified(Command, PreStaged, this.PreStaged, "prestaged")
913 Если this.PreStaged
915   Записывает в this.Build значение false
916   Записывает в this.Cook значение true
917   Записывает в this.SkipCook значение true
918   Записывает в this.Stage значение true
919   Записывает в this.SkipStage значение true
922 Записывает в this.StageDirectoryParam значение ParseParamValueIfNotSpecified(Command, StageDirectoryParam, "stagingdirectory", String.Empty, true)
923 Записывает в this.OptionalFileStagingDirectory значение ParseParamValueIfNotSpecified(Command, OptionalFileStagingDirectory, "optionalfilestagingdirectory", String.Empty, true)
924 Записывает в this.OptionalFileInputDirectory значение ParseParamValueIfNotSpecified(Command, OptionalFileInputDirectory, "optionalfileinputdirectory", String.Empty, true)
925 Записывает в this.CookerSupportFilesSubdirectory значение ParseParamValueIfNotSpecified(Command, CookerSupportFilesSubdirectory, "CookerSupportFilesSubdirectory", String.Empty, true)
926 Записывает в this.bCodeSign значение GetOptionalParamValueIfNotSpecified(Command, CodeSign, IsEpicBuildMachine(), "CodeSign", "NoCodeSign")
927 Записывает в this.bTreatNonShippingBinariesAsDebugFiles значение GetParamValueIfNotSpecified(Command, TreatNonShippingBinariesAsDebugFiles, false, "TreatNonShippingBinariesAsDebugFiles")
928 Записывает в this.bUseExtraFlavor значение GetParamValueIfNotSpecified(Command, UseExtraFlavor, false, "UseExtraFlavor")
929 Записывает в this.Manifests значение GetParamValueIfNotSpecified(Command, Manifests, this.Manifests, "manifests")
930 Записывает в this.CreateChunkInstall значение GetParamValueIfNotSpecified(Command, CreateChunkInstall, this.CreateChunkInstall, "createchunkinstall")
931 Записывает в this.SkipEncryption значение GetParamValueIfNotSpecified(Command, SkipEncryption, this.SkipEncryption, "skipencryption")
932 Записывает в this.ChunkInstallDirectory значение ParseParamValueIfNotSpecified(Command, ChunkInstallDirectory, "chunkinstalldirectory", String.Empty, true)
933 Записывает в this.ChunkInstallVersionString значение ParseParamValueIfNotSpecified(Command, ChunkInstallVersionString, "chunkinstallversion", String.Empty, true)
934 Записывает в this.ChunkInstallReleaseString значение ParseParamValueIfNotSpecified(Command, ChunkInstallReleaseString, "chunkinstallrelease", String.Empty, true)
935 Если string.IsNullOrEmpty(this.ChunkInstallReleaseString)
937   Записывает в this.ChunkInstallReleaseString значение this.ChunkInstallVersionString
939 Записывает в this.Archive значение GetParamValueIfNotSpecified(Command, Archive, this.Archive, "archive")
940 Записывает в this.ArchiveDirectoryParam значение ParseParamValueIfNotSpecified(Command, ArchiveDirectoryParam, "archivedirectory", String.Empty, true)
941 Записывает в this.ArchiveMetaData значение GetParamValueIfNotSpecified(Command, ArchiveMetaData, this.ArchiveMetaData, "archivemetadata")
942 Записывает в this.CreateAppBundle значение GetParamValueIfNotSpecified(Command, CreateAppBundle, true, "createappbundle")
943 Записывает в this.Distribution значение GetParamValueIfNotSpecified(Command, Distribution, this.Distribution, "distribution")
944 Записывает в this.PackageEncryptionKeyFile значение ParseParamValueIfNotSpecified(Command, PackageEncryptionKeyFile, "packageencryptionkeyfile", null)
945 Записывает в this.Prereqs значение GetParamValueIfNotSpecified(Command, Prereqs, this.Prereqs, "prereqs")
946 Записывает в this.AppLocalDirectory значение ParseParamValueIfNotSpecified(Command, AppLocalDirectory, "applocaldirectory", String.Empty, true)
947 Записывает в this.CustomDeploymentHandler значение ParseParamValueIfNotSpecified(Command, CustomDeploymentHandler, "customdeployment", String.Empty, true )
948 Записывает в this.NoBootstrapExe значение GetParamValueIfNotSpecified(Command, NoBootstrapExe, this.NoBootstrapExe, "nobootstrapexe")
949 Записывает в this.Prebuilt значение GetParamValueIfNotSpecified(Command, Prebuilt, this.Prebuilt, "prebuilt")
950 Если this.Prebuilt
952   Записывает в this.SkipCook значение true
957   Записывает в this.Cook значение true
958   Записывает в this.Archive значение true
960   Записывает в this.Deploy значение true
961   Записывает в this.Run значение true
964 Записывает в this.NoDebugInfo значение GetParamValueIfNotSpecified(Command, NoDebugInfo, this.NoDebugInfo, "nodebuginfo")
965 Записывает в this.SeparateDebugInfo значение GetParamValueIfNotSpecified(Command, SeparateDebugInfo, this.SeparateDebugInfo, "separatedebuginfo")
966 Записывает в this.MapFile значение GetParamValueIfNotSpecified(Command, MapFile, this.MapFile, "mapfile")
967 Записывает в this.NoCleanStage значение GetParamValueIfNotSpecified(Command, NoCleanStage, this.NoCleanStage, "nocleanstage")
968 Записывает в this.MapToRun значение ParseParamValueIfNotSpecified(Command, MapToRun, "map", String.Empty)
969 Записывает в this.AdditionalServerMapParams значение ParseParamValueIfNotSpecified(Command, AdditionalServerMapParams, "AdditionalServerMapParams", String.Empty)
970 Записывает в this.Foreign значение GetParamValueIfNotSpecified(Command, Foreign, this.Foreign, "foreign")
971 Записывает в this.ForeignCode значение GetParamValueIfNotSpecified(Command, ForeignCode, this.ForeignCode, "foreigncode")
972 Записывает в this.StageCommandline значение ParseParamValueIfNotSpecified(Command, StageCommandline, "cmdline")
973 Записывает в this.BundleName значение ParseParamValueIfNotSpecified(Command, BundleName, "bundlename")
974 Записывает в this.RunCommandline значение ParseParamValueIfNotSpecified(Command, RunCommandline, "addcmdline")
975 Записывает в this.RunCommandline значение this.RunCommandline.Replace('\'', '\"')
976 Записывает в this.ServerCommandline значение ParseParamValueIfNotSpecified(Command, ServerCommandline, "servercmdline")
977 Записывает в this.ServerCommandline значение this.ServerCommandline.Replace('\'', '\"')
978 Записывает в this.ClientCommandline значение ParseParamValueIfNotSpecified(Command, ClientCommandline, "clientcmdline")
979 Записывает в this.ClientCommandline значение this.ClientCommandline.Replace('\'', '\"')
980 Записывает в this.Package значение GetParamValueIfNotSpecified(Command, Package, this.Package, "package")
981 Записывает в this.SkipPackage значение GetParamValueIfNotSpecified(Command, SkipPackage, this.SkipPackage, "skippackage")
982 Записывает в this.NeverPackage значение GetParamValueIfNotSpecified(Command, NeverPackage, this.NeverPackage, "neverpackage")
983 Записывает в this.ForcePackageData значение GetParamValueIfNotSpecified(Command, Package, this.ForcePackageData, "forcepackagedata")
985 Записывает в this.Deploy значение GetParamValueIfNotSpecified(Command, Deploy, this.Deploy, "deploy")
986 Записывает в this.DeployFolder значение ParseParamValueIfNotSpecified(Command, DeployFolder, "deploy", null)
989 Если string.IsNullOrEmpty(this.DeployFolder)
991   Записывает в this.DeployFolder значение UnrealBuildTool.DeployExports.GetDefaultDeployFolder(this.ShortProjectName)
994 Иначе
995   Записывает в this.Deploy значение true
1000 Если this.Archive && string.IsNullOrEmpty(this.ArchiveDirectoryParam)
1002   Записывает в this.ArchiveDirectoryParam значение BaseArchiveDirectory
1005 Записывает в this.GetFile значение ParseParamValueIfNotSpecified(Command, GetFile, "getfile", null)
1007 Записывает в this.IterativeDeploy значение GetParamValueIfNotSpecified(Command, IterativeDeploy, this.IterativeDeploy, new string[] {"iterativedeploy", "iterate" } )
1008 Записывает в this.FastCook значение GetParamValueIfNotSpecified(Command, FastCook, this.FastCook, "FastCook")
1009 Записывает в this.Snapshot значение GetParamValueIfNotSpecified(Command, Snapshot, this.Snapshot, "Snapshot")
1012 Записывает в this.IncrementalCook значение this.Snapshot || this.IncrementalCook
1013 Записывает в this.IgnoreCookErrors значение GetParamValueIfNotSpecified(Command, IgnoreCookErrors, this.IgnoreCookErrors, "IgnoreCookErrors")
1014 Записывает в this.KeepFileOpenLog значение GetParamValueIfNotSpecified(Command, KeepFileOpenLog, this.KeepFileOpenLog, "KeepFileOpenLog")
1016 Объявляет — string DeviceString = ParseParamValueIfNotSpecified(Command, Device, "device", String.Empty).Trim(new char[] { '\"' });
1017 Если DeviceString == ""
1019   Записывает в this.Devices значение new ParamList<string>("")
1020   Записывает в this.DeviceNames значение new ParamList<string>("")
1023 Иначе
1024   Записывает в this.Devices значение new ParamList<string>(DeviceString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries))
1025   Записывает в this.DeviceNames значение new ParamList<string>()
1026   Перебор — foreach (var d in this.Devices)
1029     Если d.Contains("@")
1031       Вызывает this.DeviceNames.Add(d.Substring(d.IndexOf("@") + 1))
1034     Иначе
1035       Вызывает this.DeviceNames.Add(d)
1040 Записывает в this.Provision значение ParseParamValueIfNotSpecified(Command, Provision, "provision", String.Empty, true)
1041 Записывает в this.Certificate значение ParseParamValueIfNotSpecified(Command, Certificate, "certificate", String.Empty, true)
1042 Записывает в this.Team значение ParseParamValueIfNotSpecified(Command, Team, "team", String.Empty, true)
1043 Записывает в this.AutomaticSigning значение GetParamValueIfNotSpecified(Command, AutomaticSigning, this.AutomaticSigning, "AutomaticSigning")
1045 Записывает в this.ServerDevice значение ParseParamValueIfNotSpecified(Command, ServerDevice, "serverdevice", this.Devices.Count > 0 ? this.Devices[0] : "")
1046 Записывает в this.NullRHI значение GetParamValueIfNotSpecified(Command, NullRHI, this.NullRHI, "nullrhi")
1047 Записывает в this.FakeClient значение GetParamValueIfNotSpecified(Command, FakeClient, this.FakeClient, "fakeclient")
1048 Записывает в this.EditorTest значение GetParamValueIfNotSpecified(Command, EditorTest, this.EditorTest, "editortest")
1049 Записывает в this.RunAutomationTest значение ParseParamValueIfNotSpecified(Command, RunAutomationTest, "RunAutomationTest")
1050 Записывает в this.RunAutomationTests значение this.RunAutomationTest != "" || GetParamValueIfNotSpecified(Command, RunAutomationTests, this.RunAutomationTests, "RunAutomationTests")
1051 Записывает в this.SkipServer значение GetParamValueIfNotSpecified(Command, SkipServer, this.SkipServer, "skipserver")
1052 Записывает в this.SpecifiedUnrealExe значение ParseParamValueIfNotSpecified(Command, UnrealExe, "unrealexe", null, ObsoleteSpecifiedValue: UE4Exe, ObsoleteParamName: "ue4exe")
1053 Записывает в this.Unattended значение GetParamValueIfNotSpecified(Command, Unattended, this.Unattended, "unattended")
1054 Записывает в this.DeviceUsername значение ParseParamValueIfNotSpecified(Command, DeviceUsername, "deviceuser", String.Empty)
1055 Записывает в this.DevicePassword значение ParseParamValueIfNotSpecified(Command, DevicePassword, "devicepass", String.Empty)
1056 Записывает в this.CrashReporter значение GetParamValueIfNotSpecified(Command, CrashReporter, this.CrashReporter, "crashreporter")
1057 Записывает в this.UbtArgs значение ParseParamValueIfNotSpecified(Command, UbtArgs, "ubtargs", String.Empty)
1058 Записывает в this.AdditionalPackageOptions значение ParseParamValueIfNotSpecified(Command, AdditionalPackageOptions, "AdditionalPackageOptions", String.Empty)
1059 Записывает в this.WriteBackMetadataToAssetRegistry значение ParseParamValueIfNotSpecified(Command, WriteBackMetadataToAssetRegistry, "WriteBackMetadataToAssetRegistry", String.Empty)
1061 Объявляет — string SpecifiedArchString, ServerArchString, EditorArchString, ClientArchString, ProgramArchString;
1062 Записывает в SpecifiedArchString значение ParseParamValueIfNotSpecified(Command, SpecifiedArchitecture, "specifiedarchitecture", null)
1064 Записывает в ServerArchString значение EditorArchString = ClientArchString = ProgramArchString = SpecifiedArchString
1065 Записывает в ServerArchString значение ParseParamValueIfNotSpecified(Command, ServerArchitecture, "serverarchitecture", ServerArchString)
1066 Записывает в EditorArchString значение ParseParamValueIfNotSpecified(Command, EditorArchitecture, "editorarchitecture", EditorArchString)
1067 Записывает в ClientArchString значение ParseParamValueIfNotSpecified(Command, ClientArchitecture, "clientarchitecture", ClientArchString)
1068 Записывает в ProgramArchString значение ParseParamValueIfNotSpecified(Command, ProgramArchitecture, "programarchitecture", ProgramArchString)
1069 Записывает в this.SpecifiedArchitecture значение UnrealArchitectures.FromString(SpecifiedArchString, null)
1070 Записывает в this.ServerArchitecture значение UnrealArchitectures.FromString(ServerArchString, null)
1071 Записывает в this.EditorArchitecture значение UnrealArchitectures.FromString(EditorArchString, null)
1072 Записывает в this.ClientArchitecture значение UnrealArchitectures.FromString(ClientArchString, null)
1073 Записывает в this.ProgramArchitecture значение UnrealArchitectures.FromString(ProgramArchString, null)
1076 Если Trace != null || GetParamValueIfNotSpecified(Command, null, false, "trace")
1078   Обновляет this.Trace операцией += с "-trace"
1079   Объявляет — string Value = ParseParamValueIfNotSpecified(Command, Trace, "trace", null);
1080   Если !String.IsNullOrWhiteSpace(Value)
1082     Обновляет this.Trace операцией += с "=" + Value
1087 Если TraceHost != null || GetParamValueIfNotSpecified(Command, null, false, "tracehost")
1089   Обновляет this.TraceHost операцией += с "-tracehost"
1090   Объявляет — string Value = ParseParamValueIfNotSpecified(Command, TraceHost, "tracehost", null);
1091   Если !String.IsNullOrWhiteSpace(Value)
1093     Обновляет this.TraceHost операцией += с "=" + Value
1098 Если TraceFile != null || GetParamValueIfNotSpecified(Command, null, false, "tracefile")
1100   Обновляет this.TraceFile операцией += с "-tracefile"
1101   Объявляет — string Value = ParseParamValueIfNotSpecified(Command, TraceFile, "tracefile", null);
1102   Если !String.IsNullOrWhiteSpace(Value)
1104     Обновляет this.TraceFile операцией += с "=" + Value
1108 Записывает в SessionLabel значение Command.ParseParamValue("sessionlabel")
1110 Если SessionLabel!=null
1112   Обновляет this.SessionLabel операцией += с "-sessionlabel"
1113   Обновляет this.SessionLabel операцией += с "=" + SessionLabel
1116 Записывает в this.Upload значение Command.ParseParamValue("upload")
1118 Записывает в this.ApplyIoStoreOnDemand значение Command.ParseParam("ApplyIoStoreOnDemand")
1119 Если this.ApplyIoStoreOnDemand
1122   Обновляет this.AdditionalBuildOptions операцией += с " -CompileIoStoreOnDemand"
1125   Записывает в this.Manifests значение true
1128 Записывает в this.OnDemandSettings значение OnDemandSettings ?? new IoStoreOnDemandSettings()
1129 Вызывает this.OnDemandSettings.ReadFromCommandLine(Command)
1131 Записывает в this.GenerateOptionalPakForNonChunkedBuild значение GetParamValueIfNotSpecified(Command, GenerateOptionalPakForNonChunkedBuild, false, "GenerateOptionalPakForNonChunkedBuild")
1133 Записывает в this.XcodeBuildOptions значение ParseParamValueIfNotSpecified(Command, XcodeBuildOptions, "xcodebuildoptions", null)
1134 Записывает в this.bMakeMacNative значение GetParamValueIfNotSpecified(Command, null, this.bMakeMacNative, "macnative")
1136 Если ClientConfigsToBuild == null
1138   Если Command != null
1140     Объявляет — string ClientConfig = Command.ParseParamValue("clientconfig");
1142     Если ClientConfig == null
1143       Записывает в ClientConfig значение Command.ParseParamValue("config")
1145     Если ClientConfig == null
1146       Записывает в ClientConfig значение Command.ParseParamValue("configuration")
1148     Если ClientConfig != null
1150       Записывает в this.ClientConfigsToBuild значение new List<UnrealTargetConfiguration>()
1151       Объявляет — ParamList<string> Configs = new ParamList<string>(ClientConfig.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1152       Перебор — foreach (string ConfigName in Configs)
1154         Вызывает this.ClientConfigsToBuild.Add(ParseConfig(ConfigName))
1160 Иначе
1161   Записывает в this.ClientConfigsToBuild значение ClientConfigsToBuild
1164 Если Port == null
1166   Если Command != null
1168     Записывает в this.Port значение new ParamList<string>()
1170     Объявляет — var PortString = Command.ParseParamValue("port");
1171     Если String.IsNullOrEmpty(PortString) == false
1173       Объявляет — ParamList<string> Ports = new ParamList<string>(PortString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1174       Перебор — foreach (var P in Ports)
1176         Вызывает this.Port.Add(P)
1183 Иначе
1184   Записывает в this.Port значение Port
1187 Если MapsToCook == null
1189   Если Command != null
1191     Записывает в this.MapsToCook значение new ParamList<string>()
1193     Объявляет — var MapsString = Command.ParseParamValue("MapsToCook");
1194     Если String.IsNullOrEmpty(MapsString) == false
1196       Объявляет — ParamList<string> MapNames = new ParamList<string>(MapsString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1197       Перебор — foreach ( var M in MapNames )
1199         Вызывает this.MapsToCook.Add( M )
1205 Иначе
1206   Записывает в this.MapsToCook значение MapsToCook
1209 Если MapIniSectionsToCook == null
1211   Если Command != null
1213     Записывает в this.MapIniSectionsToCook значение new ParamList<string>()
1215     Объявляет — var MapsString = Command.ParseParamValue("MapIniSectionsToCook");
1216     Если String.IsNullOrEmpty(MapsString) == false
1218       Объявляет — ParamList<string> MapNames = new ParamList<string>(MapsString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1219       Перебор — foreach (var M in MapNames)
1221         Вызывает this.MapIniSectionsToCook.Add(M)
1227 Иначе
1228   Записывает в this.MapIniSectionsToCook значение MapIniSectionsToCook
1231 Если String.IsNullOrEmpty(this.MapToRun) == false
1233   Вызывает this.MapsToCook.Add(this.MapToRun)
1237 Если !String.IsNullOrEmpty(this.MapToRun)
1239   Объявляет — int DelimiterIndex = this.MapToRun.IndexOf('+');
1240   Если DelimiterIndex != -1
1242     Записывает в this.MapToRun значение this.MapToRun.Remove(DelimiterIndex)
1246 Если InMapsToRebuildLightMaps == null
1248   Если Command != null
1250     Записывает в this.MapsToRebuildLightMaps значение new ParamList<string>()
1252     Объявляет — var MapsString = Command.ParseParamValue("MapsToRebuildLightMaps");
1253     Если String.IsNullOrEmpty(MapsString) == false
1255       Объявляет — ParamList<string> MapNames = new ParamList<string>(MapsString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1256       Перебор — foreach (var M in MapNames)
1258         Вызывает this.MapsToRebuildLightMaps.Add(M)
1264 Иначе
1265   Записывает в this.MapsToRebuildLightMaps значение InMapsToRebuildLightMaps
1268 Если InMapsToRebuildHLOD == null
1270   Если Command != null
1272     Записывает в this.MapsToRebuildHLODMaps значение new ParamList<string>()
1274     Объявляет — var MapsString = Command.ParseParamValue("MapsToRebuildHLODMaps");
1275     Если String.IsNullOrEmpty(MapsString) == false
1277       Объявляет — ParamList<string> MapNames = new ParamList<string>(MapsString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1278       Перебор — foreach (var M in MapNames)
1280         Вызывает this.MapsToRebuildHLODMaps.Add(M)
1286 Иначе
1287   Записывает в this.MapsToRebuildHLODMaps значение InMapsToRebuildHLOD
1290 Если TitleID == null
1292   Если Command != null
1294     Записывает в this.TitleID значение new ParamList<string>()
1296     Объявляет — var TitleString = Command.ParseParamValue("TitleID");
1297     Если String.IsNullOrEmpty(TitleString) == false
1299       Объявляет — ParamList<string> TitleIDs = new ParamList<string>(TitleString.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1300       Перебор — foreach (var T in TitleIDs)
1302         Вызывает this.TitleID.Add(T)
1308 Иначе
1309   Записывает в this.TitleID значение TitleID
1312 Если ServerConfigsToBuild == null
1314   Если Command != null
1316     Объявляет — string ServerConfig = Command.ParseParamValue("serverconfig");
1318     Если ServerConfig == null
1319       Записывает в ServerConfig значение Command.ParseParamValue("config")
1321     Если ServerConfig == null
1322       Записывает в ServerConfig значение Command.ParseParamValue("configuration")
1324     Если ServerConfig != null
1326       Записывает в this.ServerConfigsToBuild значение new List<UnrealTargetConfiguration>()
1327       Объявляет — ParamList<string> Configs = new ParamList<string>(ServerConfig.Split(new char[] { '+' }, StringSplitOptions.RemoveEmptyEntries));
1328       Перебор — foreach (string ConfigName in Configs)
1330         Вызывает this.ServerConfigsToBuild.Add(ParseConfig(ConfigName))
1336 Иначе
1337   Записывает в this.ServerConfigsToBuild значение ServerConfigsToBuild
1339 Если NumClients.HasValue
1341   Записывает в this.NumClients значение NumClients.Value
1343 Иначе
1343   Если Command != null
1345     Записывает в this.NumClients значение Command.ParseParamInt("numclients")
1347 Если Command != null
1349   Записывает в this.DeviceLockedTimeout значение Command.ParseParamInt("DeviceLockedTimeout", 120)
1351 Если CrashIndex.HasValue
1353   Записывает в this.CrashIndex значение CrashIndex.Value
1355 Иначе
1355   Если Command != null
1357     Записывает в this.CrashIndex значение Command.ParseParamInt("CrashIndex")
1359 Если RunTimeoutSeconds.HasValue
1361   Записывает в this.RunTimeoutSeconds значение RunTimeoutSeconds.Value
1363 Иначе
1363   Если Command != null
1365     Записывает в this.RunTimeoutSeconds значение Command.ParseParamInt("runtimeoutseconds")
1368 Если ConfigOverrideParams != null
1370   Записывает в this.ConfigOverrideParams значение ConfigOverrideParams
1373 Если Command != null
1375   Перебор — foreach (string Param in Command.Params)
1377     Если Param.StartsWith("ini:", StringComparison.InvariantCultureIgnoreCase)
1379       Вызывает this.ConfigOverrideParams.Add(Param)
1384 Вызывает AutodetectSettings(false)
1385 Вызывает ValidateAndLog()
1386 Если this.PrePak
1388   Если !CommandUtils.P4Enabled
1390     Выбрасывает исключение — throw new AutomationException("-PrePak requires -P4");
1392   Если CommandUtils.P4Env.Changelist < 1000
1394     Выбрасывает исключение — throw new AutomationException("-PrePak requires a CL from P4 and we have {0}", CommandUtils.P4Env.Changelist);
1397   Объявляет — string SrcBuildPath = CommandUtils.CombinePaths(CommandUtils.RootBuildStorageDirectory(), ShortProjectName);
1398   Объявляет — string SrcBuildPath2 = CommandUtils.CombinePaths(CommandUtils.RootBuildStorageDirectory(), ShortProjectName.Replace("Game", "").Replace("game", ""));
1400   Если !InternalUtils.SafeDirectoryExists(SrcBuildPath)
1402     Если !InternalUtils.SafeDirectoryExists(SrcBuildPath2)
1404       Выбрасывает исключение — throw new AutomationException("PrePak: Neither {0} nor {1} exists.", SrcBuildPath, SrcBuildPath2);
1406     Записывает в SrcBuildPath значение SrcBuildPath2
1408   Объявляет — string SrcCLPath = CommandUtils.CombinePaths(SrcBuildPath, CommandUtils.EscapePath(CommandUtils.P4Env.Branch) + "-CL-" + CommandUtils.P4Env.Changelist.ToString());
1409   Если !InternalUtils.SafeDirectoryExists(SrcCLPath)
1411     Выбрасывает исключение — throw new AutomationException("PrePak: {0} does not exist.", SrcCLPath);
```

<a id="sym-4273"></a>

## ParseConfig

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 1416 · method

```
ParseConfig(string ConfigName)
```

AST · строки 1416–1424

```
1418 Объявляет — UnrealTargetConfiguration ConfigValue;
1419 Если !Enum.TryParse(ConfigName, true, out ConfigValue)
1421   Выбрасывает исключение — throw new AutomationException("Invalid configuration '{0}'. Valid configurations are '{1}'.", ConfigName, String.Join("', '", Enum.GetNames(typeof(UnrealTargetConfiguration)).Where(x => x != nameof(UnrealTargetConfiguration.Unknown))));
1423 Возвращает ConfigValue
```

<a id="sym-4274"></a>

## IsEpicBuildMachine

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 1426 · method

```
IsEpicBuildMachine()
```

AST · строки 1426–1430

```
1428 Возвращает CommandUtils.IsBuildMachine && FileReference.Exists(FileReference.Combine(Unreal.EngineDirectory, "Restricted", "NotForLicensees", "Build", "EpicInternal.txt"))
```

<a id="sym-4275"></a>

## UsePak

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 1554 · method

```
UsePak(Platform PlatformToCheck)
```

AST · строки 1554–1557

```
1556 Возвращает Pak || PlatformToCheck.RequiresPak(this) == Platform.PakType.Always
```

<a id="sym-4276"></a>

## TargetNamesOfType

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 2558 · method

```
TargetNamesOfType(TargetType DesiredType)
```

AST · строки 2558–2561

```
2560 Возвращает DetectedTargets.FindAll(Target => Target.Rules.Type == DesiredType).ConvertAll(Target => Target.TargetName)
```

<a id="sym-4277"></a>

## ChooseTarget

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 2563 · method

```
ChooseTarget(List<String> Targets, TargetType Type)
```

AST · строки 2563–2574

```
2565 Выбор ветви — switch (Targets.Count)
2566   Операция — { case 1: return Targets.First(); case 0: throw new AutomationException("{0} target not found!", Type); default: throw new AutomationException("More than one {0} target found. Specify which one to use with the -Target= option.", Type); }
```

<a id="sym-4278"></a>

## SelectDefaultTarget

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 2576 · method

```
SelectDefaultTarget(List<string> AvailableTargets, TargetType Type, ref string Target)
```

AST · строки 2576–2603

```
2578 Объявляет — string DefaultTarget;
2580 Объявляет — string ConfigKey = String.Format($"Default{Type}Target");
2582 Если EngineConfigs[BuildHostPlatform.Current.Platform].GetString("/Script/BuildSettings.BuildSettings", ConfigKey, out DefaultTarget)
2584   Если !AvailableTargets.Contains(DefaultTarget)
2586     Выбрасывает исключение — throw new AutomationException(string.Format($"A default {Type} target '{DefaultTarget}' was specified in engine.ini but does not exist. Available targets: {string.Join(", ", AvailableTargets)}"));
2589   Записывает в Target значение DefaultTarget
2592 Иначе
2593   Если AvailableTargets.Count > 1
2595     Выбрасывает исключение — throw new AutomationException($"Project contains multiple {Type} targets ({string.Join(", ", AvailableTargets)}) but no {ConfigKey} is set in the [/Script/BuildSettings.BuildSettings] section of DefaultEngine.ini");
2598   Если AvailableTargets.Count > 0
2600     Записывает в Target значение AvailableTargets.First()
```

<a id="sym-4279"></a>

## AutodetectSettings

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 2605 · method

```
AutodetectSettings(bool bReset)
```

AST · строки 2605–2858

```
2607 Если bReset
2609   Записывает в EditorTargetsList значение null
2610   Записывает в ClientCookedTargetsList значение null
2611   Записывает в ServerCookedTargetsList значение null
2612   Записывает в ProgramTargetsList значение null
2613   Записывает в ProjectPlatformBinariesPaths значение null
2614   Записывает в ProjectExePaths значение null
2617 Объявляет — List<UnrealTargetPlatform> ClientTargetPlatformTypes = ClientTargetPlatforms.ConvertAll(x => x.Type).Distinct().ToList();
2619 Объявляет — bool bRunAssetNativization = false;
2620 Объявляет — ProjectProperties Properties = ProjectUtils.GetProjectProperties(RawProjectPath, ClientTargetPlatformTypes, ClientConfigsToBuild, bRunAssetNativization);
2622 Записывает в bIsCodeBasedProject значение Properties.bIsCodeBasedProject
2623 Записывает в DetectedTargets значение Properties.Targets
2624 Записывает в LoadedEngineConfigs значение Properties.EngineConfigs
2625 Записывает в LoadedGameConfigs значение Properties.GameConfigs
2627 Объявляет — var GameTarget = String.Empty;
2628 Объявляет — var EditorTarget = String.Empty;
2629 Объявляет — var ServerTarget = String.Empty;
2630 Объявляет — var ProgramTarget = String.Empty;
2632 Объявляет — TargetType ProjectType = TargetType.Game;
2634 Если !bIsCodeBasedProject
2636   Записывает в GameTarget значение Client ? "UnrealClient" : "UnrealGame"
2637   Записывает в EditorTarget значение "UnrealEditor"
2638   Записывает в ServerTarget значение "UnrealServer"
2640 Иначе
2640   Если TargetNames.Count > 0
2643     Объявляет — List<SingleTargetProperties> Targets = new List<SingleTargetProperties>();
2644     Перебор — foreach (string TargetName in TargetNames)
2646       Объявляет — SingleTargetProperties Target = DetectedTargets.FirstOrDefault(x => String.Equals(x.TargetName, TargetName, StringComparison.OrdinalIgnoreCase));
2647       Если Target == null
2649         Выбрасывает исключение — throw new AutomationException("Unable to find target '{0}'", TargetName);
2651       Вызывает Targets.Add(Target)
2655     Если Targets.Any(x => x.Rules.Type == TargetType.Client) && Targets.Any(x => x.Rules.Type == TargetType.Game)
2657       Выбрасывает исключение — throw new AutomationException("Cannot specify client and game targets to be built together");
2661     Если ClientCookedTargetsList == null
2663       Записывает в ClientCookedTargetsList значение new ParamList<string>()
2665     Если ServerCookedTargetsList == null
2667       Записывает в ServerCookedTargetsList значение new ParamList<string>()
2669     Если ProgramTargetsList == null
2671       Записывает в ProgramTargetsList значение new ParamList<string>()
2675     Объявляет — bool bHasGameTarget = false;
2676     Перебор — foreach (SingleTargetProperties Target in Targets)
2678       Если Target.Rules.Type == TargetType.Game && !ClientCookedTargetsList.Contains(Target.TargetName)
2680         Вызывает ClientCookedTargetsList.Add(Target.TargetName)
2681         Записывает в bHasGameTarget значение true
2683       Иначе
2683         Если Target.Rules.Type == TargetType.Client && !ClientCookedTargetsList.Contains(Target.TargetName)
2685           Вызывает ClientCookedTargetsList.Add(Target.TargetName)
2686           Записывает в Client значение true
2688         Иначе
2688           Если Target.Rules.Type == TargetType.Server && !ServerCookedTargetsList.Contains(Target.TargetName)
2690             Вызывает ServerCookedTargetsList.Add(Target.TargetName)
2691             Записывает в DedicatedServer значение true
2693           Иначе
2693             Если !ProgramTargetsList.Contains(Target.TargetName)
2695               Вызывает ProgramTargetsList.Add(Target.TargetName)
2696               Записывает в ProjectType значение TargetType.Program
2701     Если ClientCookedTargetsList.Count == 0
2703       Записывает в NoClient значение true
2706     Иначе
2707       Записывает в GameTarget значение ClientCookedTargetsList[0]
2711     Если Client && bHasGameTarget
2713       Выбрасывает исключение — throw new AutomationException("Cannot mix game and client targets");
2717     Вызывает SelectDefaultTarget(TargetNamesOfType(TargetType.Editor), TargetType.Editor, ref EditorTarget)
2719   Иначе
2719     Если !CommandUtils.IsNullOrEmpty(Properties.Targets)
2721       Объявляет — List<String> AvailableGameTargets = TargetNamesOfType(TargetType.Game);
2722       Объявляет — List<String> AvailableClientTargets = TargetNamesOfType(TargetType.Client);
2723       Объявляет — List<String> AvailableServerTargets = TargetNamesOfType(TargetType.Server);
2724       Объявляет — List<String> AvailableEditorTargets = TargetNamesOfType(TargetType.Editor);
2727       Вызывает System.Diagnostics.Debug.Assert(DetectedTargets.Count == (AvailableGameTargets.Count + AvailableClientTargets.Count + AvailableServerTargets.Count + AvailableEditorTargets.Count))
2729       Если Client
2731         Вызывает SelectDefaultTarget(AvailableClientTargets, TargetType.Client, ref GameTarget)
2732         Записывает в ProjectType значение TargetType.Client
2734       Иначе
2734         Если AvailableGameTargets.Count > 0 && !NoClient
2736           Вызывает SelectDefaultTarget(AvailableGameTargets, TargetType.Game, ref GameTarget)
2739       Вызывает SelectDefaultTarget(AvailableEditorTargets, TargetType.Editor, ref EditorTarget)
2741       Если AvailableServerTargets.Count > 0 && DedicatedServer
2743         Вызывает SelectDefaultTarget(AvailableServerTargets, TargetType.Server, ref ServerTarget)
2746     Иначе
2746       Если !CommandUtils.IsNullOrEmpty(Properties.Programs)
2748         Объявляет — SingleTargetProperties TargetData = Properties.Programs[0];
2750         Записывает в ProjectType значение TargetType.Program
2751         Записывает в ProgramTarget значение TargetData.TargetName
2752         Записывает в GameTarget значение TargetData.TargetName
2754       Иначе
2754         Если !this.Build
2756           Объявляет — var ShortName = ProjectUtils.GetShortProjectName(RawProjectPath);
2757           Записывает в GameTarget значение Client ? (ShortName + "Client") : ShortName
2758           Записывает в EditorTarget значение ShortName + "Editor"
2759           Записывает в ServerTarget значение ShortName + "Server"
2762         Иначе
2763           Выбрасывает исключение — throw new AutomationException("{0} does not look like uproject file but no targets have been found!", RawProjectPath);
2766 Записывает в IsProgramTarget значение ProjectType == TargetType.Program
2768 Если String.IsNullOrEmpty(EditorTarget) && !IsProgramTarget && CommandUtils.IsNullOrEmpty(EditorTargetsList)
2770   Если Properties.bWasGenerated
2772     Записывает в EditorTarget значение "UnrealEditor"
2775   Иначе
2776     Выбрасывает исключение — throw new AutomationException("Editor target not found!");
2780 Если EditorTargetsList == null
2782   Если !IsProgramTarget && !String.IsNullOrEmpty(EditorTarget)
2784     Записывает в EditorTargetsList значение new ParamList<string>(EditorTarget)
2788 Если ProgramTargetsList == null
2790   Если IsProgramTarget
2792     Записывает в ProgramTargetsList значение new ParamList<string>(ProgramTarget)
2795   Иначе
2796     Записывает в ProgramTargetsList значение new ParamList<string>()
2801 Если ClientCookedTargetsList == null
2803   Если !NoClient && (Cook || CookOnTheFly || Prebuilt || Client)
2805     Если String.IsNullOrEmpty(GameTarget)
2807       Выбрасывает исключение — throw new AutomationException("Game target not found. Game target is required with -cook or -cookonthefly");
2810     Записывает в ClientCookedTargetsList значение new ParamList<string>(GameTarget)
2812     Если ExtraTargetsToStageWithClient != null
2814       Вызывает ClientCookedTargetsList.AddRange(ExtraTargetsToStageWithClient)
2818   Иначе
2819     Записывает в ClientCookedTargetsList значение new ParamList<string>()
2824 Если ServerCookedTargetsList == null
2829   Если DedicatedServer
2831     Если String.IsNullOrEmpty(ServerTarget)
2833       Выбрасывает исключение — throw new AutomationException("Server target not found. Server target is required with -server and -cook or -cookonthefly");
2836     Записывает в ServerCookedTargetsList значение new ParamList<string>(ServerTarget)
2839   Иначе
2840     Записывает в ServerCookedTargetsList значение new ParamList<string>()
2844 Если ProjectPlatformBinariesPaths == null || ProjectExePaths == null
2846   Записывает в ProjectPlatformBinariesPaths значение new Dictionary<UnrealTargetPlatform, DirectoryReference>()
2847   Записывает в ProjectExePaths значение new Dictionary<UnrealTargetPlatform, FileReference>()
2849   Объявляет — DirectoryReference ProjectClientBinariesPath = ProjectUtils.GetClientProjectBinariesRootPath(RawProjectPath, ProjectType, Properties.bIsCodeBasedProject);
2851   Перебор — foreach (TargetPlatformDescriptor TargetPlatform in ClientTargetPlatforms)
2853     Объявляет — DirectoryReference BinariesPath = ProjectUtils.GetProjectClientBinariesFolder(ProjectClientBinariesPath, TargetPlatform.Type);
2854     Записывает в ProjectPlatformBinariesPaths[TargetPlatform.Type] значение BinariesPath
2855     Записывает в ProjectExePaths[TargetPlatform.Type] значение FileReference.Combine(BinariesPath, GameTarget + Platform.GetExeExtension(TargetPlatform.Type))
```

<a id="sym-4280"></a>

## FindPluginRelativePathFromPlatformCookDir

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 2986 · method

```
FindPluginRelativePathFromPlatformCookDir(FileReference PluginFile, DirectoryReference ProjectRoot, DirectoryReference EngineRoot, DirectoryReference LocalRoot, string ShortProjectName)
```

AST · строки 2986–3017

```
2989 Если DLCOverrideCookedSubDir != null
2991   Возвращает DLCOverrideCookedSubDir
2994 Перебор — foreach (DirectoryReference AdditionalPluginDir in AdditionalPluginDirectories)
2996   Если PluginFile.IsUnderDirectory(AdditionalPluginDir)
3000     Возвращает String.Format("RemappedPlugins/{0}", PluginFile.GetFileNameWithoutExtension())
3004 Объявляет — DirectoryReference DLCRoot = PluginFile.Directory;
3005 Если DLCRoot.IsUnderDirectory(EngineRoot)
3007   Возвращает Path.Combine("Engine", DLCRoot.MakeRelativeTo(EngineRoot))
3009 Иначе
3009   Если DLCRoot.IsUnderDirectory(ProjectRoot)
3011     Возвращает Path.Combine(ShortProjectName, DLCRoot.MakeRelativeTo(ProjectRoot))
3014   Иначе
3015     Возвращает DLCRoot.MakeRelativeTo(LocalRoot)
```

<a id="sym-4281"></a>

## GetProjectBinariesPathForPlatform

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3052 · method

```
GetProjectBinariesPathForPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 3052–3057

```
3054 Объявляет — DirectoryReference Result = null;
3055 Вызывает ProjectPlatformBinariesPaths.TryGetValue(InPlatform, out Result)
3056 Возвращает Result
```

<a id="sym-4282"></a>

## GetProjectExeForPlatform

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3064 · method

```
GetProjectExeForPlatform(UnrealTargetPlatform InPlatform)
```

AST · строки 3064–3069

```
3066 Объявляет — FileReference Result = null;
3067 Вызывает ProjectExePaths.TryGetValue(InPlatform, out Result)
3068 Возвращает Result
```

<a id="sym-4283"></a>

## GetBasedOnReleaseVersionPath

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3081 · method

```
GetBasedOnReleaseVersionPath(DeploymentContext SC, bool bIsClientOnly)
```

AST · строки 3081–3100

```
3083 Если !string.IsNullOrEmpty(BasedOnReleaseVersionPathOverride)
3085   Возвращает BasedOnReleaseVersionPathOverride
3088 Объявляет — String BasePath = BasedOnReleaseVersionBasePath;
3089 Объявляет — String Platform = SC.StageTargetPlatform.GetCookPlatform(SC.DedicatedServer, bIsClientOnly);
3090 Если String.IsNullOrEmpty(BasePath)
3092   Записывает в BasePath значение CommandUtils.CombinePaths(SC.ProjectRoot.FullName, "Releases", BasedOnReleaseVersion, Platform)
3095 Иначе
3096   Записывает в BasePath значение CommandUtils.CombinePaths(BasePath, BasedOnReleaseVersion, Platform)
3099 Возвращает BasePath
```

<a id="sym-4284"></a>

## GetCreateReleaseVersionPath

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3105 · method

```
GetCreateReleaseVersionPath(DeploymentContext SC, bool bIsClientOnly)
```

AST · строки 3105–3119

```
3107 Объявляет — String BasePath = CreateReleaseVersionBasePath;
3108 Объявляет — String Platform = SC.StageTargetPlatform.GetCookPlatform(SC.DedicatedServer, bIsClientOnly);
3109 Если String.IsNullOrEmpty(BasePath)
3111   Записывает в BasePath значение CommandUtils.CombinePaths(SC.ProjectRoot.FullName, "Releases", CreateReleaseVersion, Platform)
3114 Иначе
3115   Записывает в BasePath значение CommandUtils.CombinePaths(BasePath, CreateReleaseVersion, Platform)
3118 Возвращает BasePath
```

<a id="sym-4285"></a>

## GetOriginalReleaseVersionPath

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3125 · method

```
GetOriginalReleaseVersionPath(DeploymentContext SC, bool bIsClientOnly)
```

AST · строки 3125–3139

```
3127 Объявляет — String BasePath = BasedOnReleaseVersionBasePath;
3128 Объявляет — String Platform = SC.StageTargetPlatform.GetCookPlatform(SC.DedicatedServer, bIsClientOnly);
3129 Если String.IsNullOrEmpty(BasePath)
3131   Записывает в BasePath значение CommandUtils.CombinePaths(SC.ProjectRoot.FullName, "Releases", OriginalReleaseVersion, Platform)
3134 Иначе
3135   Записывает в BasePath значение CommandUtils.CombinePaths(BasePath, OriginalReleaseVersion, Platform)
3138 Возвращает BasePath
```

<a id="sym-4286"></a>

## GetCookedDataPlatformForClientTarget

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3170 · method

```
GetCookedDataPlatformForClientTarget(TargetPlatformDescriptor TargetPlatformDesc)
```

AST · строки 3170–3177

```
3172 Если ClientDependentPlatformMap.ContainsKey(TargetPlatformDesc)
3174   Возвращает ClientDependentPlatformMap[TargetPlatformDesc]
3176 Возвращает TargetPlatformDesc
```

<a id="sym-4287"></a>

## GetCookedDataPlatformForServerTarget

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3192 · method

```
GetCookedDataPlatformForServerTarget(TargetPlatformDescriptor TargetPlatformType)
```

AST · строки 3192–3199

```
3194 Если ServerDependentPlatformMap.ContainsKey(TargetPlatformType)
3196   Возвращает ServerDependentPlatformMap[TargetPlatformType]
3198 Возвращает TargetPlatformType
```

<a id="sym-4288"></a>

## Validate

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3246 · method

```
Validate()
```

AST · строки 3246–3373

```
3248 Если RawProjectPath == null
3250   Выбрасывает исключение — throw new AutomationException("RawProjectPath can't be empty.");
3252 Если !RawProjectPath.HasExtension(".uproject")
3254   Выбрасывает исключение — throw new AutomationException("RawProjectPath {0} must end with .uproject", RawProjectPath);
3256 Если !CommandUtils.FileExists(RawProjectPath.FullName)
3258   Выбрасывает исключение — throw new AutomationException("RawProjectPath {0} file must exist", RawProjectPath);
3261 Если RawProgramProjectOverride != null && !RawProgramProjectOverride.HasExtension(".uproject")
3263   Выбрасывает исключение — throw new AutomationException("RawProgramProjectPath {0} must end with .uproject", RawProgramProjectOverride);
3265 Если RawProgramProjectOverride != null && !CommandUtils.FileExists(RawProgramProjectOverride.FullName)
3267   Выбрасывает исключение — throw new AutomationException("RawProgramProjectOverride {0} file must exist", RawProgramProjectOverride);
3270 Если FileServer && !Cook && !CookInEditor
3272   Выбрасывает исключение — throw new AutomationException("Only cooked builds can use a fileserver, use -cook or -CookInEditor");
3275 Если Stage && !SkipStage && !Cook && !CookOnTheFly && !IsProgramTarget
3277   Выбрасывает исключение — throw new AutomationException("Only cooked builds or programs can be staged, use -cook, -cookonthefly or -skipcook.");
3280 Если Manifests && !Cook && !Stage && !Pak
3282   Выбрасывает исключение — throw new AutomationException("Only staged pakd and cooked builds can generate streaming install manifests");
3285 Если Pak && !Stage
3287   Выбрасывает исключение — throw new AutomationException("Only staged builds can be paked, use -stage or -skipstage.");
3290 Если Deploy && !Stage
3292   Выбрасывает исключение — throw new AutomationException("Only staged builds can be deployed, use -stage or -skipstage.");
3295 Если (Pak || Stage || Cook || CookOnTheFly || FileServer || DedicatedServer) && EditorTest
3297   Выбрасывает исключение — throw new AutomationException("None of pak, stage, cook, CookOnTheFly or DedicatedServer can be used with EditorTest");
3300 Если DedicatedServer && RunAutomationTests
3302   Выбрасывает исключение — throw new AutomationException("DedicatedServer cannot be used with RunAutomationTests");
3305 Если NoClient && !DedicatedServer && !CookOnTheFly
3307   Выбрасывает исключение — throw new AutomationException("-noclient can only be used with -server or -cookonthefly.");
3310 Если Build && !HasCookedTargets && !HasEditorTargets && !HasProgramTargets
3312   Выбрасывает исключение — throw new AutomationException("-build is specified but there are no targets to build.");
3315 Если Pak && FileServer
3317   Выбрасывает исключение — throw new AutomationException("Can't use -pak and -fileserver at the same time.");
3320 Если Cook && CookOnTheFly
3322   Выбрасывает исключение — throw new AutomationException("Can't use both -cook and -cookonthefly.");
3325 Если !HasDLCName && DLCIncludeEngineContent
3327   Выбрасывает исключение — throw new AutomationException("DLCIncludeEngineContent flag is only valid when building DLC.");
3329 Если !HasDLCName && DLCPakPluginFile
3331   Выбрасывает исключение — throw new AutomationException("DLCPakPluginFile flag is only valid when building DLC.");
3334 Если (IsGeneratingPatch || HasDLCName || ShouldAddPatchLevel) && !HasBasedOnReleaseVersion
3336   Выбрасывает исключение — throw new AutomationException("Require based on release version to build patches or dlc");
3339 Если ShouldAddPatchLevel && !IsGeneratingPatch
3341   Выбрасывает исключение — throw new AutomationException("Creating a new patch tier requires patch generation");
3344 Если HasCreateReleaseVersion && HasDLCName
3346   Выбрасывает исключение — throw new AutomationException("Can't create a release version at the same time as creating dlc.");
3349 Если HasBasedOnReleaseVersion && (IncrementalCook || IterativeDeploy || HasIterateSharedCookedBuild)
3351   Выбрасывает исключение — throw new AutomationException("Can't use iterative cooking / deploy on dlc or patching or creating a release");
3359 Если CreateChunkInstall && (!(Manifests || HasDLCName) || !Stage)
3361   Выбрасывает исключение — throw new AutomationException("-createchunkinstall can only be used with -manifests & -stage");
3364 Если CreateChunkInstall && String.IsNullOrEmpty(ChunkInstallDirectory)
3366   Выбрасывает исключение — throw new AutomationException("-createchunkinstall must specify the chunk install data directory with -chunkinstalldirectory=");
3369 Если CreateChunkInstall && String.IsNullOrEmpty(ChunkInstallVersionString)
3371   Выбрасывает исключение — throw new AutomationException("-createchunkinstall must specify the chunk install data version string with -chunkinstallversion=");
```

<a id="sym-4289"></a>

## FindZenProjectStoreMarker

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3375 · method

```
FindZenProjectStoreMarker(DeploymentContext SC)
```

AST · строки 3375–3402

```
3377 Объявляет — DirectoryReference ProjectStoreDir = null;
3378 Если Stage
3380   Если SC.PlatformCookDir == null
3382     Выбрасывает исключение — throw new AutomationException("FindZenProjectStoreMarker called before PlatformCookDir was populated");
3384   Записывает в ProjectStoreDir значение SC.PlatformCookDir
3386 Иначе
3386   Если Deploy
3388     Записывает в ProjectStoreDir значение SC.StageDirectory
3390 Если ProjectStoreDir == null
3392   Возвращает null
3395 Объявляет — FileReference PackageStoreManifestFile = FileReference.Combine(ProjectStoreDir, "ue.projectstore");
3396 Объявляет — System.IO.FileInfo PackageStoreManifestFileInfo = PackageStoreManifestFile.ToFileInfo();
3397 Если PackageStoreManifestFileInfo.Exists
3399   Возвращает PackageStoreManifestFile
3401 Возвращает null
```

<a id="sym-4290"></a>

## ShouldTreatAsFileServer

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3404 · method

```
ShouldTreatAsFileServer(DeploymentContext SC)
```

AST · строки 3404–3417

```
3406 Если FileServer
3408   Возвращает true
3410 Если ZenStore
3412   Возвращает true
3414 Объявляет — FileReference ZenStoreMarkerFile = FindZenProjectStoreMarker(SC);
3415 Объявляет — bool UseZenServerHost = (ZenStoreMarkerFile != null) && !UsePak(SC.StageTargetPlatform);
3416 Возвращает UseZenServerHost
```

<a id="sym-4291"></a>

## ValidateAndLog

Source/Programs/AutomationTool/AutomationUtils/ProjectParams.cs, строка 3420 · method

```
ValidateAndLog()
```

AST · строки 3420–3555

```
3423 Если !bLogged
3426   Вызывает Logger.LogDebug("Project Params **************")
3428   Вызывает Logger.LogDebug("AdditionalServerMapParams={AdditionalServerMapParams}", AdditionalServerMapParams)
3429   Вызывает Logger.LogDebug("Archive={Archive}", Archive)
3430   Вызывает Logger.LogDebug("ArchiveMetaData={ArchiveMetaData}", ArchiveMetaData)
3431   Вызывает Logger.LogDebug("CreateAppBundle={CreateAppBundle}", CreateAppBundle)
3432   Вызывает Logger.LogDebug("BaseArchiveDirectory={BaseArchiveDirectory}", BaseArchiveDirectory)
3433   Вызывает Logger.LogDebug("BaseStageDirectory={BaseStageDirectory}", BaseStageDirectory)
3434   Вызывает Logger.LogDebug("ConfigOverrideParams=-{Arg0}", string.Join(" -", ConfigOverrideParams))
3435   Вызывает Logger.LogDebug("Build={Build}", Build)
3436   Вызывает Logger.LogDebug("SkipBuildClient={SkipBuildClient}", SkipBuildClient)
3437   Вызывает Logger.LogDebug("SkipBuildEditor={SkipBuildEditor}", SkipBuildEditor)
3438   Вызывает Logger.LogDebug("Cook={Cook}", Cook)
3439   Вызывает Logger.LogDebug("Clean={Clean}", Clean)
3440   Вызывает Logger.LogDebug("Client={Client}", Client)
3441   Вызывает Logger.LogDebug("ClientConfigsToBuild={Arg0}", string.Join(",", ClientConfigsToBuild))
3442   Вызывает Logger.LogDebug("ClientCookedTargets={Arg0}", ClientCookedTargets.ToString())
3443   Вызывает Logger.LogDebug("ClientTargetPlatform={Arg0}", string.Join(",", ClientTargetPlatforms))
3444   Вызывает Logger.LogDebug("Compressed={Compressed}", Compressed)
3445   Вызывает Logger.LogDebug("ForceUncompressed={ForceUncompressed}", ForceUncompressed)
3446   Вызывает Logger.LogDebug("AdditionalPakOptions={AdditionalPakOptions}", AdditionalPakOptions)
3447   Вызывает Logger.LogDebug("AdditionalIoStoreOptions={AdditionalIoStoreOptions}", AdditionalIoStoreOptions)
3448   Вызывает Logger.LogDebug("ForceOodleDllVersion={ForceOodleDllVersion}", ForceOodleDllVersion)
3449   Вызывает Logger.LogDebug("CookOnTheFly={CookOnTheFly}", CookOnTheFly)
3450   Вызывает Logger.LogDebug("CookOnTheFlyStreaming={CookOnTheFlyStreaming}", CookOnTheFlyStreaming)
3451   Вызывает Logger.LogDebug("UnversionedCookedContent={UnversionedCookedContent}", UnversionedCookedContent)
3452   Вызывает Logger.LogDebug("OptionalContent={OptionalContent}", OptionalContent)
3453   Вызывает Logger.LogDebug("SkipCookingEditorContent={SkipCookingEditorContent}", SkipCookingEditorContent)
3454   Вызывает Logger.LogDebug("SkipCookingErrorSummary={SkipCookingErrorSummary}", SkipCookingErrorSummary)
3455   Вызывает Logger.LogDebug("GeneratePatch={GeneratePatch}", GeneratePatch)
3456   Вызывает Logger.LogDebug("AddPatchLevel={AddPatchLevel}", AddPatchLevel)
3457   Вызывает Logger.LogDebug("DiscVersion={DiscVersion}", DiscVersion)
3458   Вызывает Logger.LogDebug("CreateReleaseVersion={CreateReleaseVersion}", CreateReleaseVersion)
3459   Вызывает Logger.LogDebug("BasedOnReleaseVersion={BasedOnReleaseVersion}", BasedOnReleaseVersion)
3460   Вызывает Logger.LogDebug("OriginalReleaseVersion={OriginalReleaseVersion}", OriginalReleaseVersion)
3461   Вызывает Logger.LogDebug("DLCFile={DLCFile}", DLCFile)
3462   Вызывает Logger.LogDebug("DLCIncludeEngineContent={DLCIncludeEngineContent}", DLCIncludeEngineContent)
3463   Вызывает Logger.LogDebug("DLCPakPluginFile={DLCPakPluginFile}", DLCPakPluginFile)
3464   Вызывает Logger.LogDebug("DLCOverrideCookedSubDir={DLCOverrideCookedSubDir}", DLCOverrideCookedSubDir)
3465   Вызывает Logger.LogDebug("DLCOverrideStagedSubDir={DLCOverrideStagedSubDir}", DLCOverrideStagedSubDir)
3466   Вызывает Logger.LogDebug("DiffCookedContentPath={DiffCookedContentPath}", DiffCookedContentPath)
3467   Вызывает Logger.LogDebug("AdditionalCookerOptions={AdditionalCookerOptions}", AdditionalCookerOptions)
3468   Вызывает Logger.LogDebug("DedicatedServer={DedicatedServer}", DedicatedServer)
3469   Вызывает Logger.LogDebug("DirectoriesToCook={Arg0}", DirectoriesToCook.ToString())
3470   Вызывает Logger.LogDebug("DDCGraph={DDCGraph}", DDCGraph)
3471   Вызывает Logger.LogDebug("CulturesToCook={Arg0}", CommandUtils.IsNullOrEmpty(CulturesToCook) ? "<Not Specified> (Use Defaults)" : CulturesToCook.ToString())
3472   Вызывает Logger.LogDebug("EditorTargets={Arg0}", EditorTargets?.ToString())
3473   Вызывает Logger.LogDebug("Foreign={Foreign}", Foreign)
3474   Вызывает Logger.LogDebug("IsCodeBasedProject={Arg0}", IsCodeBasedProject.ToString())
3475   Вызывает Logger.LogDebug("IsProgramTarget={Arg0}", IsProgramTarget.ToString())
3476   Вызывает Logger.LogDebug("IncrementalCook={IncrementalCook}", IncrementalCook)
3477   Вызывает Logger.LogDebug("IterateSharedCookedBuild={IterateSharedCookedBuild}", IterateSharedCookedBuild)
3478   Вызывает Logger.LogDebug("IterateSharedBuildUsePrecompiledExe={IterateSharedBuildUsePrecompiledExe}", IterateSharedBuildUsePrecompiledExe)
3479   Вызывает Logger.LogDebug("CookAll={CookAll}", CookAll)
3480   Вызывает Logger.LogDebug("CookPartialGC={CookPartialGC}", CookPartialGC)
3481   Вызывает Logger.LogDebug("CookInEditor={CookInEditor}", CookInEditor)
3482   Вызывает Logger.LogDebug("CookMapsOnly={CookMapsOnly}", CookMapsOnly)
3483   Вызывает Logger.LogDebug("Deploy={Deploy}", Deploy)
3484   Вызывает Logger.LogDebug("IterativeDeploy={IterativeDeploy}", IterativeDeploy)
3485   Вызывает Logger.LogDebug("FastCook={FastCook}", FastCook)
3486   Вызывает Logger.LogDebug("LogWindow={LogWindow}", LogWindow)
3487   Вызывает Logger.LogDebug("Manifests={Manifests}", Manifests)
3488   Вызывает Logger.LogDebug("MapToRun={MapToRun}", MapToRun)
3489   Вызывает Logger.LogDebug("NoClient={NoClient}", NoClient)
3490   Вызывает Logger.LogDebug("NumClients={NumClients}", NumClients)
3491   Вызывает Logger.LogDebug("NoDebugInfo={NoDebugInfo}", NoDebugInfo)
3492   Вызывает Logger.LogDebug("SeparateDebugInfo={SeparateDebugInfo}", SeparateDebugInfo)
3493   Вызывает Logger.LogDebug("MapFile={MapFile}", MapFile)
3494   Вызывает Logger.LogDebug("NoCleanStage={NoCleanStage}", NoCleanStage)
3495   Вызывает Logger.LogDebug("NoXGE={NoXGE}", NoXGE)
3496   Вызывает Logger.LogDebug("MapsToCook={Arg0}", MapsToCook.ToString())
3497   Вызывает Logger.LogDebug("MapIniSectionsToCook={Arg0}", MapIniSectionsToCook.ToString())
3498   Вызывает Logger.LogDebug("Pak={Pak}", Pak)
3499   Вызывает Logger.LogDebug("IgnorePaksFromDifferentCookSource={IgnorePaksFromDifferentCookSource}", IgnorePaksFromDifferentCookSource)
3500   Вызывает Logger.LogDebug("IoStore={IoStore}", IoStore)
3501   Вызывает Logger.LogDebug("SkipIoStore={SkipIoStore}", SkipIoStore)
3502   Вызывает Logger.LogDebug("ZenStore={ZenStore}", ZenStore)
3503   Вызывает Logger.LogDebug("NoZenAutoLaunch={NoZenAutoLaunch}", NoZenAutoLaunch)
3504   Вызывает Logger.LogDebug("SkipEncryption={SkipEncryption}", SkipEncryption)
3505   Вызывает Logger.LogDebug("GenerateOptimizationData={GenerateOptimizationData}", GenerateOptimizationData)
3506   Вызывает Logger.LogDebug("SkipPackage={SkipPackage}", SkipPackage)
3507   Вызывает Logger.LogDebug("NeverPackage={NeverPackage}", NeverPackage)
3508   Вызывает Logger.LogDebug("Package={Package}", Package)
3509   Вызывает Logger.LogDebug("ForcePackageData={ForcePackageData}", ForcePackageData)
3510   Вызывает Logger.LogDebug("NullRHI={NullRHI}", NullRHI)
3511   Вызывает Logger.LogDebug("WriteBackMetadataToAssetRegistry={WriteBackMetadataToAssetRegistry}", WriteBackMetadataToAssetRegistry)
3512   Вызывает Logger.LogDebug("FakeClient={FakeClient}", FakeClient)
3513   Вызывает Logger.LogDebug("EditorTest={EditorTest}", EditorTest)
3514   Вызывает Logger.LogDebug("RunAutomationTests={RunAutomationTests}", RunAutomationTests)
3515   Вызывает Logger.LogDebug("RunAutomationTest={RunAutomationTest}", RunAutomationTest)
3516   Вызывает Logger.LogDebug("RunTimeoutSeconds={RunTimeoutSeconds}", RunTimeoutSeconds)
3517   Вызывает Logger.LogDebug("CrashIndex={CrashIndex}", CrashIndex)
3518   Вызывает Logger.LogDebug("ProgramTargets={Arg0}", ProgramTargets.ToString())
3519   Вызывает Logger.LogDebug("ProjectPlatformBinariesPaths={Arg0}", string.Join(",", ProjectPlatformBinariesPaths))
3520   Вызывает Logger.LogDebug("ProjectExePaths={Arg0}", string.Join(",", ProjectExePaths))
3521   Вызывает Logger.LogDebug("Distribution={Distribution}", Distribution)
3522   Вызывает Logger.LogDebug("PackageEncryptionKeyFile={PackageEncryptionKeyFile}", PackageEncryptionKeyFile)
3523   Вызывает Logger.LogDebug("Prebuilt={Prebuilt}", Prebuilt)
3524   Вызывает Logger.LogDebug("Prereqs={Prereqs}", Prereqs)
3525   Вызывает Logger.LogDebug("AppLocalDirectory={AppLocalDirectory}", AppLocalDirectory)
3526   Вызывает Logger.LogDebug("NoBootstrapExe={NoBootstrapExe}", NoBootstrapExe)
3527   Вызывает Logger.LogDebug("RawProjectPath={RawProjectPath}", RawProjectPath)
3528   Вызывает Logger.LogDebug("RawProgramProjectOverride={RawProgramProjectOverride}", RawProgramProjectOverride)
3529   Вызывает Logger.LogDebug("Run={Run}", Run)
3530   Вызывает Logger.LogDebug("ServerConfigsToBuild={Arg0}", string.Join(",", ServerConfigsToBuild))
3531   Вызывает Logger.LogDebug("ServerCookedTargets={Arg0}", ServerCookedTargets.ToString())
3532   Вызывает Logger.LogDebug("ServerTargetPlatform={Arg0}", string.Join(",", ServerTargetPlatforms))
3533   Вызывает Logger.LogDebug("ShortProjectName={Arg0}", ShortProjectName.ToString())
3534   Вызывает Logger.LogDebug("SignedPak={SignedPak}", SignedPak)
3535   Вызывает Logger.LogDebug("SignPak={SignPak}", SignPak)
3536   Вызывает Logger.LogDebug("SkipCook={SkipCook}", SkipCook)
3537   Вызывает Logger.LogDebug("SkipCookOnTheFly={SkipCookOnTheFly}", SkipCookOnTheFly)
3538   Вызывает Logger.LogDebug("SkipPak={SkipPak}", SkipPak)
3539   Вызывает Logger.LogDebug("PrePak={PrePak}", PrePak)
3540   Вызывает Logger.LogDebug("SkipStage={SkipStage}", SkipStage)
3541   Вызывает Logger.LogDebug("Stage={Stage}", Stage)
3542   Вызывает Logger.LogDebug("RehydrateAssets={RehydrateAssets}", RehydrateAssets)
3543   Вызывает Logger.LogDebug("bTreatNonShippingBinariesAsDebugFiles={bTreatNonShippingBinariesAsDebugFiles}", bTreatNonShippingBinariesAsDebugFiles)
3544   Вызывает Logger.LogDebug("bUseExtraFlavor={bUseExtraFlavor}", bUseExtraFlavor)
3545   Вызывает Logger.LogDebug("StageDirectoryParam={StageDirectoryParam}", StageDirectoryParam)
3546   Вызывает Logger.LogDebug("AdditionalPackageOptions={AdditionalPackageOptions}", AdditionalPackageOptions)
3547   Вызывает Logger.LogDebug("Trace={Trace}", Trace)
3548   Вызывает Logger.LogDebug("TraceHost={TraceHost}", TraceHost)
3549   Вызывает Logger.LogDebug("TraceFile={TraceFile}", TraceFile)
3550   Вызывает Logger.LogDebug("Project Params **************")
3552 Записывает в bLogged значение true
3554 Вызывает Validate()
```

<a id="sym-4292"></a>

## ProjectProperties

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 73 · method

```
ProjectProperties()
```

Границы Ctags · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-4293"></a>

## PropertyCacheKey

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 97 · method

```
PropertyCacheKey(string InProjectName, IEnumerable<UnrealTargetPlatform> InTargetPlatforms, IEnumerable<UnrealTargetConfiguration> InTargetConfigurations)
```

Границы Ctags · строки 97–102

```
99 Записывает в ProjectName значение InProjectName.ToLower()
100 Записывает в TargetPlatforms значение InTargetPlatforms != null ? InTargetPlatforms.ToArray() : new UnrealTargetPlatform[0]
101 Записывает в TargetConfigurations значение InTargetConfigurations != null ? InTargetConfigurations.ToArray() : new UnrealTargetConfiguration[0]
```

<a id="sym-4294"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 104 · method

```
Equals(PropertyCacheKey Other)
```

AST · строки 104–109

```
106 Возвращает ProjectName == Other.ProjectName && StructuralComparisons.StructuralEqualityComparer.Equals(TargetPlatforms, Other.TargetPlatforms) && StructuralComparisons.StructuralEqualityComparer.Equals(TargetConfigurations, Other.TargetConfigurations)
```

<a id="sym-4295"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 111 · method

```
Equals(object Other)
```

AST · строки 111–114

```
113 Возвращает Other is PropertyCacheKey OtherKey && Equals(OtherKey)
```

<a id="sym-4296"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 116 · method

```
GetHashCode()
```

AST · строки 116–122

```
118 Возвращает HashCode.Combine( ProjectName.GetHashCode(), StructuralComparisons.StructuralEqualityComparer.GetHashCode(TargetPlatforms), StructuralComparisons.StructuralEqualityComparer.GetHashCode(TargetConfigurations))
```

<a id="sym-4297"></a>

## operator ==

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 124 · method

```
operator ==(PropertyCacheKey A, PropertyCacheKey B)
```

Границы Ctags · строки 124–127

```
126 Возвращает A.Equals(B)
```

<a id="sym-4298"></a>

## operator !=

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 129 · method

```
operator !=(PropertyCacheKey A, PropertyCacheKey B)
```

Границы Ctags · строки 129–132

```
131 Возвращает !(A == B)
```

<a id="sym-4299"></a>

## GetShortProjectName

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 143 · method

```
GetShortProjectName(FileReference RawProjectPath)
```

AST · строки 143–146

```
145 Возвращает CommandUtils.GetFilenameWithoutAnyExtensions(RawProjectPath.FullName)
```

<a id="sym-4300"></a>

## GetProjectPathId

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 153 · method

```
GetProjectPathId(FileReference RawProjectPath)
```

AST · строки 153–158

```
155 Объявляет — string UniformProjectPath = FileReference.FindCorrectCase(RawProjectPath).ToNormalizedPath();
156 Объявляет — string ProjectPathHash = ContentHash.MD5(Encoding.UTF8.GetBytes(UniformProjectPath)).ToString();
157 Возвращает String.Format("{0}.{1}", GetShortProjectName(RawProjectPath), ProjectPathHash.Substring(0, 8))
```

<a id="sym-4301"></a>

## GetProjectProperties

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 168 · method

```
GetProjectProperties(FileReference RawProjectPath, List<UnrealTargetPlatform> ClientTargetPlatforms = null, List<UnrealTargetConfiguration> ClientTargetConfigurations = null, bool AssetNativizationRequested = false)
```

AST · строки 168–184

```
170 Объявляет — string ProjectKey = "UE4";
171 Если RawProjectPath != null
173   Записывает в ProjectKey значение CommandUtils.ConvertSeparators(PathSeparator.Slash, RawProjectPath.FullName)
175 Объявляет — ProjectProperties Properties;
176 Объявляет — PropertyCacheKey PropertyKey = new PropertyCacheKey(ProjectKey, ClientTargetPlatforms, ClientTargetConfigurations);
178 Если PropertiesCache.TryGetValue(PropertyKey, out Properties) == false
180   Записывает в Properties значение DetectProjectProperties(RawProjectPath, ClientTargetPlatforms, ClientTargetConfigurations, AssetNativizationRequested)
181   Вызывает PropertiesCache.Add(PropertyKey, Properties)
183 Возвращает Properties
```

<a id="sym-4302"></a>

## IsCodeBasedUProjectFile

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 193 · method

```
IsCodeBasedUProjectFile(FileReference RawProjectPath, List<UnrealTargetPlatform> ClientTargetPlatforms = null, List < UnrealTargetConfiguration> ClientTargetConfigurations = null)
```

AST · строки 193–196

```
195 Возвращает GetProjectProperties(RawProjectPath, ClientTargetPlatforms, ClientTargetConfigurations).bIsCodeBasedProject
```

<a id="sym-4303"></a>

## IsCodeBasedUProjectFile

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 205 · method

```
IsCodeBasedUProjectFile(FileReference RawProjectPath, UnrealTargetPlatform ClientTargetPlatform, List<UnrealTargetConfiguration> ClientTargetConfigurations = null)
```

AST · строки 205–208

```
207 Возвращает GetProjectProperties(RawProjectPath, new List<UnrealTargetPlatform>() { ClientTargetPlatform }, ClientTargetConfigurations).bIsCodeBasedProject
```

<a id="sym-4304"></a>

## GetProjectClientBinariesFolder

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 216 · method

```
GetProjectClientBinariesFolder(DirectoryReference ProjectClientBinariesPath, UnrealTargetPlatform Platform)
```

AST · строки 216–220

```
218 Записывает в ProjectClientBinariesPath значение DirectoryReference.Combine(ProjectClientBinariesPath, Platform.ToString())
219 Возвращает ProjectClientBinariesPath
```

<a id="sym-4305"></a>

## DetectProjectProperties

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 230 · method

```
DetectProjectProperties(FileReference RawProjectPath, List<UnrealTargetPlatform> ClientTargetPlatforms, List<UnrealTargetConfiguration> ClientTargetConfigurations, bool AssetNativizationRequested)
```

AST · строки 230–320

```
232 Объявляет — ProjectProperties Properties = new ProjectProperties();
233 Записывает в Properties.RawProjectPath значение RawProjectPath
236 Объявляет — List<string> ExtraSearchPaths = new();
237 Если RawProjectPath != null
240   Объявляет — List<UnrealTargetPlatform> TargetPlatforms = ClientTargetPlatforms;
241   Если ClientTargetPlatforms == null || ClientTargetPlatforms.Count < 1
244     Записывает в TargetPlatforms значение new List<UnrealTargetPlatform>()
245     Перебор — foreach (UnrealTargetPlatform TargetPlatformType in UnrealTargetPlatform.GetValidPlatforms())
247       Вызывает TargetPlatforms.Add(TargetPlatformType)
251   Объявляет — List<UnrealTargetConfiguration> TargetConfigurations = ClientTargetConfigurations;
252   Если TargetConfigurations == null || TargetConfigurations.Count < 1
255     Записывает в TargetConfigurations значение new List<UnrealTargetConfiguration>()
256     Перебор — foreach (UnrealTargetConfiguration TargetConfigurationType in Enum.GetValues(typeof(UnrealTargetConfiguration)))
258       Если TargetConfigurationType != UnrealTargetConfiguration.Unknown
260         Вызывает TargetConfigurations.Add(TargetConfigurationType)
265   Если NativeProjects.ConditionalMakeTempTargetForHybridProject(RawProjectPath, Logger)
267     Записывает в Properties.bWasGenerated значение true
268     Объявляет — string TempTargetDir = CommandUtils.CombinePaths(Path.GetDirectoryName(RawProjectPath.FullName), "Intermediate", "Source");
269     Вызывает ExtraSearchPaths.Add(TempTargetDir)
273 Если CommandUtils.CmdEnv.HasCapabilityToCompile
275   Вызывает DetectTargetsForProject(Properties, ExtraSearchPaths)
276   Записывает в Properties.bIsCodeBasedProject значение !CommandUtils.IsNullOrEmpty(Properties.Targets) || !CommandUtils.IsNullOrEmpty(Properties.Programs)
279 Иначе
281   Если RawProjectPath == null
283     Выбрасывает исключение — throw new AutomationException("Cannot determine engine targets if we can't compile.");
286   Записывает в Properties.bIsCodeBasedProject значение Properties.bWasGenerated
288   Объявляет — string SourceDir = CommandUtils.CombinePaths(Path.GetDirectoryName(RawProjectPath.FullName), "Source");
289   Если Directory.Exists(SourceDir)
291     Объявляет — string[] CppFiles = Directory.GetFiles(SourceDir, "*.cpp", SearchOption.AllDirectories);
292     Объявляет — string[] HFiles = Directory.GetFiles(SourceDir, "*.h", SearchOption.AllDirectories);
293     Обновляет Properties.bIsCodeBasedProject операцией |= с (CppFiles.Length > 0 || HFiles.Length > 0)
298 Если !Properties.bIsCodeBasedProject && RawProjectPath != null
300   Объявляет — string uprojectStr = File.ReadAllText(RawProjectPath.FullName);
301   Записывает в Properties.bIsCodeBasedProject значение uprojectStr.Contains("\"Modules\"")
305 Если RawProjectPath != null
307   Вызывает Logger.LogDebug("Loading ini files for {RawProjectPath}", RawProjectPath)
309   Перебор — foreach (UnrealTargetPlatform TargetPlatformType in UnrealTargetPlatform.GetValidPlatforms())
311     Объявляет — ConfigHierarchy EngineConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, RawProjectPath.Directory, TargetPlatformType);
312     Вызывает Properties.EngineConfigs.Add(TargetPlatformType, EngineConfig)
314     Объявляет — ConfigHierarchy GameConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, RawProjectPath.Directory, TargetPlatformType);
315     Вызывает Properties.GameConfigs.Add(TargetPlatformType, GameConfig)
319 Возвращает Properties
```

<a id="sym-4306"></a>

## GetClientProjectBinariesRootPath

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 330 · method

```
GetClientProjectBinariesRootPath(FileReference RawProjectPath, TargetType TargetType, bool bIsCodeBasedProject)
```

AST · строки 330–351

```
332 Объявляет — DirectoryReference BinPath = null;
333 Выбор ветви — switch (TargetType)
334   Операция — { case TargetType.Program: BinPath = DirectoryReference.Combine(Unreal.RootDirectory, "Engine", "Binaries"); break; case TargetType.Client: case TargetType.Game: if (!bIsCodeBasedProject) { BinPath = DirectoryReference.Combine(Unreal.RootDirectory, "Engine", "Binaries"); } else { BinPath = DirectoryReference.Combine(RawProjectPath.Directory, "Binaries"); } break; }
350 Возвращает BinPath
```

<a id="sym-4307"></a>

## GetRulesAssemblyFolder

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 356 · method

```
GetRulesAssemblyFolder()
```

AST · строки 356–368

```
358 Объявляет — string RulesFolder;
359 Если Unreal.IsEngineInstalled()
361   Записывает в RulesFolder значение CommandUtils.CombinePaths(Path.GetTempPath(), "UAT", CommandUtils.EscapePath(CommandUtils.CmdEnv.LocalRoot), "Rules")
364 Иначе
365   Записывает в RulesFolder значение CommandUtils.CombinePaths(CommandUtils.CmdEnv.EngineSavedFolder, "Rules")
367 Возвращает RulesFolder
```

<a id="sym-4308"></a>

## DetectTargetsForProject

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 375 · method

```
DetectTargetsForProject(ProjectProperties Properties, List<string> ExtraSearchPaths = null)
```

AST · строки 375–479

```
377 Записывает в Properties.Targets значение new List<SingleTargetProperties>()
378 Объявляет — FileReference TargetsDllFilename;
379 Объявляет — string FullProjectPath = null;
381 Объявляет — List<DirectoryReference> GameFolders = new List<DirectoryReference>();
382 Объявляет — DirectoryReference RulesFolder = new DirectoryReference(GetRulesAssemblyFolder());
383 Объявляет — List<DirectoryReference> ExtraSearchDirectories = (ExtraSearchPaths == null) ? null : ExtraSearchPaths.Select(x => new DirectoryReference(x)).ToList();
384 Если Properties.RawProjectPath != null
386   Вызывает Logger.LogDebug("Looking for targets for project {Arg0}", Properties.RawProjectPath)
388   Записывает в TargetsDllFilename значение FileReference.Combine(RulesFolder, String.Format("UATRules-{0}.dll", ContentHash.MD5(Properties.RawProjectPath.FullName.ToUpperInvariant()).ToString()))
390   Записывает в FullProjectPath значение CommandUtils.GetDirectoryName(Properties.RawProjectPath.FullName).Replace("\\", "/")
393   Если FullProjectPath.Contains("/Tests/")
395     Вызывает ExtraSearchDirectories.Add(new DirectoryReference(FullProjectPath))
400   Если FullProjectPath.Contains("/Programs/")
402     Записывает в FullProjectPath значение FullProjectPath.Replace("/Programs/", "/Source/Programs/")
405   Вызывает GameFolders.Add(new DirectoryReference(FullProjectPath))
406   Вызывает Logger.LogDebug("Searching for target rule files in {FullProjectPath}", FullProjectPath)
409 Иначе
410   Записывает в TargetsDllFilename значение FileReference.Combine(RulesFolder, String.Format("UATRules{0}.dll", "_BaseEngine_"))
414 Объявляет — string SourceDir = CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, "Engine", "Source");
415 Объявляет — bool DirPushed = false;
416 Если CommandUtils.DirectoryExists_NoExceptions(SourceDir)
418   Вызывает CommandUtils.PushDir(SourceDir)
419   Записывает в DirPushed значение true
422 Объявляет — List<FileReference> TargetScripts = Rules.FindAllRulesSourceFiles(Rules.RulesFileType.Target, GameFolders: GameFolders, ForeignPlugins: null, AdditionalSearchPaths: ExtraSearchDirectories);
423 Если DirPushed
425   Вызывает CommandUtils.PopDir()
428 Если !CommandUtils.IsNullOrEmpty(TargetScripts)
431   Объявляет — List<FileReference> ProjectTargetScripts = new List<FileReference>();
432   Перебор — foreach (FileReference TargetScript in TargetScripts)
434     Если FullProjectPath == null || TargetScript.IsUnderDirectory(new DirectoryReference(FullProjectPath))
437       Объявляет — string[] TargetPathSplit = TargetScript.GetFileNameWithoutAnyExtensions().Split(new char[]{'_'}, StringSplitOptions.RemoveEmptyEntries );
438       Если TargetPathSplit.Length > 1 && (UnrealTargetPlatform.IsValidName(TargetPathSplit.Last()) || UnrealPlatformGroup.IsValidName(TargetPathSplit.Last())) && // platform extension targets will always be under a directory of that platform/group name TargetScript.ContainsName(TargetPathSplit.Last(), 0)
443         Переходит к следующей итерации — continue;
446       Вызывает ProjectTargetScripts.Add(TargetScript)
449   Записывает в TargetScripts значение ProjectTargetScripts
452 Если !CommandUtils.IsNullOrEmpty(TargetScripts)
454   Вызывает Logger.LogDebug("Found {Arg0} target rule files:", TargetScripts.Count)
455   Перебор — foreach (FileReference Filename in TargetScripts)
457     Вызывает Logger.LogDebug("  {Filename}", Filename)
461   Объявляет — bool DoNotCompile = false;
463   Если !CommandUtils.IsBuildMachine && !CheckIfScriptAssemblyIsOutOfDate(TargetsDllFilename, TargetScripts)
465     Вызывает Logger.LogDebug("Targets DLL {Filename} is up to date.", TargetsDllFilename)
466     Записывает в DoNotCompile значение true
468   Если !DoNotCompile && CommandUtils.FileExists_NoExceptions(TargetsDllFilename.FullName)
470     Если !CommandUtils.DeleteFile_NoExceptions(TargetsDllFilename.FullName, true)
472       Записывает в DoNotCompile значение true
473       Вызывает Logger.LogDebug("Could not delete {TargetsDllFilename} assuming it is up to date and reusable for a recursive UAT call.", TargetsDllFilename)
477   Вызывает CompileAndLoadTargetsAssembly(Properties, TargetsDllFilename, DoNotCompile, TargetScripts)
```

<a id="sym-4309"></a>

## CompileAndLoadTargetsAssembly

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 488 · method

```
CompileAndLoadTargetsAssembly(ProjectProperties Properties, FileReference TargetsDllFilename, bool DoNotCompile, List<FileReference> TargetScripts)
```

AST · строки 488–529

```
490 Записывает в Properties.TargetScripts значение new List<FileReference>(TargetScripts)
492 Вызывает Logger.LogDebug("Compiling targets DLL: {TargetsDllFilename}", TargetsDllFilename)
494 Объявляет — List<string> ReferencedAssemblies = new List<string>() { typeof(UnrealBuildTool.PlatformExports).Assembly.Location };
498 Объявляет — List<string> PreprocessorDefinitions = RulesAssembly.GetPreprocessorDefinitions();
499 Объявляет — Assembly TargetsDLL = DynamicCompilation.CompileAndLoadAssembly(TargetsDllFilename, new HashSet<FileReference>(TargetScripts), Log.Logger, ReferencedAssemblies, PreprocessorDefinitions, DoNotCompile);
500 Объявляет — Type[] AllCompiledTypes = TargetsDLL.GetTypes();
501 Перебор — foreach (Type TargetType in AllCompiledTypes)
504   Если typeof(TargetRules).IsAssignableFrom(TargetType) && !TargetType.IsAbstract
506     Объявляет — string TargetName = GetTargetName(TargetType);
508     Объявляет — TargetInfo DummyTargetInfo = new TargetInfo(TargetName, BuildHostPlatform.Current.Platform, UnrealTargetConfiguration.Development, null, Properties.RawProjectPath, null);
511     Вызывает Logger.LogDebug("Creating target rules object: {Arg0}", TargetType.Name)
512     Объявляет — TargetRules Rules = TargetRules.Create(TargetType, DummyTargetInfo, null, null, null, null, Log.Logger);
513     Вызывает Logger.LogDebug("Adding target: {Arg0} ({Arg1})", TargetType.Name, Rules.Type)
515     Объявляет — SingleTargetProperties TargetData = new SingleTargetProperties();
516     Записывает в TargetData.TargetName значение GetTargetName(TargetType)
517     Записывает в TargetData.TargetClassName значение TargetType.FullName
518     Записывает в TargetData.Rules значение Rules
519     Если Rules.Type == global::UnrealBuildTool.TargetType.Program
521       Вызывает Properties.Programs.Add(TargetData)
524     Иначе
525       Вызывает Properties.Targets.Add(TargetData)
```

<a id="sym-4310"></a>

## CheckIfScriptAssemblyIsOutOfDate

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 537 · method

```
CheckIfScriptAssemblyIsOutOfDate(FileReference TargetsDllFilename, List<FileReference> TargetScripts)
```

AST · строки 537–558

```
539 Объявляет — bool bOutOfDate = false;
540 Объявляет — FileInfo AssemblyInfo = new FileInfo(TargetsDllFilename.FullName);
541 Если AssemblyInfo.Exists
543   Перебор — foreach (FileReference ScriptFilename in TargetScripts)
545     Объявляет — FileInfo ScriptInfo = new FileInfo(ScriptFilename.FullName);
546     Если ScriptInfo.Exists && ScriptInfo.LastWriteTimeUtc > AssemblyInfo.LastWriteTimeUtc
548       Записывает в bOutOfDate значение true
549       Выходит из ближайшего цикла или switch — break;
554 Иначе
555   Записывает в bOutOfDate значение true
557 Возвращает bOutOfDate
```

<a id="sym-4311"></a>

## GetTargetName

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 565 · method

```
GetTargetName(Type TargetRulesType)
```

AST · строки 565–574

```
567 Объявляет — const string TargetPostfix = "Target";
568 Объявляет — string Name = TargetRulesType.Name;
569 Если Name.EndsWith(TargetPostfix, StringComparison.InvariantCultureIgnoreCase)
571   Записывает в Name значение Name.Substring(0, Name.Length - TargetPostfix.Length)
573 Возвращает Name
```

<a id="sym-4312"></a>

## CleanupFolders

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 579 · method

```
CleanupFolders()
```

AST · строки 579–587

```
581 Вызывает Logger.LogDebug("Cleaning up project rules folder")
582 Объявляет — string RulesFolder = GetRulesAssemblyFolder();
583 Если CommandUtils.DirectoryExists(RulesFolder)
585   Вызывает CommandUtils.DeleteDirectoryContents(RulesFolder)
```

<a id="sym-4313"></a>

## FindProjectFileFromName

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 594 · method

```
FindProjectFileFromName(string GameName)
```

AST · строки 594–662

```
597 Если File.Exists(GameName)
599   Возвращает new FileReference(GameName)
603 Записывает в GameName значение Path.GetFileNameWithoutExtension(GameName)
606 Объявляет — string ProjectFile = GameName;
608 Если string.IsNullOrEmpty(Path.GetExtension(ProjectFile))
611   Записывает в ProjectFile значение Path.ChangeExtension(GameName, ".uproject")
615 Записывает в ProjectFile значение Path.Combine(GameName, ProjectFile)
617 Записывает в GameName значение Path.GetFileNameWithoutExtension(GameName)
620 Если File.Exists(ProjectFile)
622   Возвращает new FileReference(ProjectFile)
626 Объявляет — IEnumerable<FileReference> Projects = NativeProjects.EnumerateProjectFiles(Log.Logger);
628 Объявляет — FileReference ProjectPath = Projects.Where(R => string.Equals(R.GetFileName(), ProjectFile, StringComparison.OrdinalIgnoreCase)).FirstOrDefault();
630 Если ProjectPath == null
633   Объявляет — List<string> SearchPaths = new List<string>();
634   Вызывает SearchPaths.Add("")
635   Объявляет — string ProjectDirsFile = Directory.EnumerateFiles(Environment.CurrentDirectory, "*.uprojectdirs").FirstOrDefault();
636   Если ProjectDirsFile != null
638     Перебор — foreach (string FilePath in File.ReadAllLines(ProjectDirsFile))
640       Объявляет — string Trimmed = FilePath.Trim();
641       Если !Trimmed.StartsWith("./", StringComparison.OrdinalIgnoreCase) && !Trimmed.StartsWith(";", StringComparison.OrdinalIgnoreCase) && Trimmed.IndexOfAny(Path.GetInvalidPathChars()) < 0
645         Вызывает SearchPaths.Add(Trimmed)
649     Объявляет — string ResolvedFile = SearchPaths.Select(P => Path.Combine(P, ProjectFile)) .Where(P => File.Exists(P)) .FirstOrDefault();
653     Если ResolvedFile != null
655       Записывает в ProjectPath значение new FileReference(ResolvedFile)
661 Возвращает ProjectPath
```

<a id="sym-4314"></a>

## GetProjectTarget

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 673 · method

```
GetProjectTarget(FileReference ProjectFile, UnrealBuildTool.TargetType TargetType, UnrealBuildTool.UnrealTargetPlatform TargetPlatform, UnrealBuildTool.UnrealTargetConfiguration TargetConfiguration = UnrealBuildTool.UnrealTargetConfiguration.Development, bool Cmd = false)
```

AST · строки 673–705

```
675 Объявляет — ProjectProperties Properties = ProjectUtils.GetProjectProperties(ProjectFile);
676 Объявляет — List<SingleTargetProperties> Targets = Properties.Targets.Where(x => x.Rules.Type == TargetType).ToList();
677 Объявляет — string TargetName = null;
678 Выбор ветви — switch (Targets.Count)
679   Операция — { case 0: return null; case 1: TargetName = Targets.First().TargetName; break; default: Properties.EngineConfigs[TargetPlatform].GetString("/Script/BuildSettings.BuildSettings", "DefaultEditorTarget", out TargetName); break; }
690 Объявляет — FileReference TargetReceiptFileName = UnrealBuildTool.TargetReceipt.GetDefaultPath(ProjectFile.Directory, TargetName, TargetPlatform, TargetConfiguration, null);
691 Объявляет — UnrealBuildTool.TargetReceipt TargetReceipt = UnrealBuildTool.TargetReceipt.Read(TargetReceiptFileName);
693 Если Cmd
695   Возвращает TargetReceipt.LaunchCmd
698 Если TargetPlatform == UnrealTargetPlatform.Mac
701   Возвращает TargetReceipt.Launch.Directory.ParentDirectory.ParentDirectory
704 Возвращает TargetReceipt.Launch
```

<a id="sym-4315"></a>

## GetEditorForProject

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 708 · method

```
GetEditorForProject(FileReference ProjectFile)
```

AST · строки 708–723

```
710 Объявляет — FileSystemReference EditorExe = null;
711 Если ProjectFile != null
713   Записывает в EditorExe значение ProjectUtils.GetProjectTarget(ProjectFile, UnrealBuildTool.TargetType.Editor, BuildHostPlatform.Current.Platform, UnrealTargetConfiguration.Development, true)
717 Если EditorExe == null
719   Записывает в EditorExe значение new FileReference(HostPlatform.Current.GetUnrealExePath("UnrealEditor-Cmd.exe"))
722 Возвращает EditorExe
```

<a id="sym-4316"></a>

## BranchUProject

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 748 · method

```
BranchUProject(FileReference ProjectFile)
```

Границы Ctags · строки 748–759

```
750 Записывает в GameName значение ProjectFile.GetFileNameWithoutExtension()
753 Записывает в FilePath значение ProjectFile
755 Если !CommandUtils.FileExists_NoExceptions(FilePath.FullName)
757   Выбрасывает исключение — throw new AutomationException("Could not resolve relative path corrctly {0} -> {1} which doesn't exist.", ProjectFile, FilePath);
```

<a id="sym-4317"></a>

## BranchInfo

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 764 · method

```
BranchInfo()
```

Границы Ctags · строки 764–777

```
766 Объявляет — IEnumerable<FileReference> ProjectFiles = UnrealBuildTool.NativeProjects.EnumerateProjectFiles(Log.Logger);
767 Перебор — foreach (FileReference InfoEntry in ProjectFiles)
769   Вызывает AllProjects.Add(new BranchUProject(InfoEntry))
772 Вызывает Logger.LogDebug("  {Arg0} projects:", AllProjects.Count)
773 Перебор — foreach (BranchUProject Proj in AllProjects)
775   Вызывает Logger.LogDebug(" {Arg0}: {Arg1}", Proj.GameName, Proj.FilePath)
```

<a id="sym-4318"></a>

## FindGame

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 779 · method

```
FindGame(string GameName)
```

AST · строки 779–789

```
781 Перебор — foreach (BranchUProject Proj in AllProjects)
783   Если Proj.GameName.Equals(GameName, StringComparison.InvariantCultureIgnoreCase)
785     Возвращает Proj
788 Возвращает null
```

<a id="sym-4319"></a>

## FindGameChecked

Source/Programs/AutomationTool/AutomationUtils/ProjectUtils.cs, строка 791 · method

```
FindGameChecked(string GameName)
```

AST · строки 791–799

```
793 Объявляет — BranchUProject Project = FindGame(GameName);
794 Если Project == null
796   Выбрасывает исключение — throw new AutomationException("Cannot find project '{0}' in branch", GameName);
798 Возвращает Project
```

<a id="sym-4320"></a>

## EnumerateScriptCommands

Source/Programs/AutomationTool/AutomationUtils/ScriptManager.cs, строка 30 · method

```
EnumerateScriptCommands(ILogger Logger)
```

AST · строки 30–72

```
32 Записывает в ScriptCommands значение new Dictionary<string, Type>(StringComparer.InvariantCultureIgnoreCase)
33 Перебор — foreach (Assembly CompiledScripts in AllScriptAssemblies)
35   Защищённый блок — try
37     Перебор — foreach (Type ClassType in CompiledScripts.GetTypes())
39       Если ClassType.IsSubclassOf(typeof(BuildCommand)) && ClassType.IsAbstract == false
41         Если ScriptCommands.ContainsKey(ClassType.Name) == false
43           Вызывает ScriptCommands.Add(ClassType.Name, ClassType)
46         Иначе
47           Объявляет — bool IsSame = string.Equals(ClassType.AssemblyQualifiedName, ScriptCommands[ClassType.Name].AssemblyQualifiedName);
49           Если IsSame == false
51             Вызывает Logger.LogWarning("Unable to add command {ClassName} twice. Previous: {OldQualifiedName}, Current: {NewQualifiedName}", ClassType.Name, ClassType.AssemblyQualifiedName, ScriptCommands[ClassType.Name].AssemblyQualifiedName)
58     Обработчик исключения — catch (ReflectionTypeLoadException LoadEx)
60       Перебор — foreach (Exception SubEx in LoadEx.LoaderExceptions)
62         Вызывает Logger.LogWarning(SubEx, "Got type loader exception: {SubEx}", SubEx.ToString())
64       Выбрасывает исключение — throw new AutomationException("Failed to add commands from {0}. {1}", CompiledScripts, LoadEx);
66     Обработчик исключения — catch (Exception Ex)
68       Выбрасывает исключение — throw new AutomationException("Failed to add commands from {0}. {1}", CompiledScripts, Ex);
```

<a id="sym-4321"></a>

## EnumerateBuildProducts

Source/Programs/AutomationTool/AutomationUtils/ScriptManager.cs, строка 77 · method

```
EnumerateBuildProducts()
```

AST · строки 77–108

```
79 Записывает в BuildProducts значение new HashSet<FileReference>()
81 Объявляет — HashSet<DirectoryReference> OutputDirs = new HashSet<DirectoryReference>();
83 Перебор — foreach (Assembly CompiledAssembly in AllScriptAssemblies)
85   Если string.IsNullOrWhiteSpace(CompiledAssembly.Location)
87     Переходит к следующей итерации — continue;
90   Объявляет — DirectoryReference AssemblyDirectory = new FileReference(CompiledAssembly.Location).Directory;
91   Записывает в AssemblyDirectory значение DirectoryReference.FindCorrectCase(AssemblyDirectory)
93   Если OutputDirs.Add(AssemblyDirectory)
95     Вызывает BuildProducts.UnionWith(DirectoryReference.EnumerateFiles(AssemblyDirectory))
98     Перебор — foreach (DirectoryReference SubDir in DirectoryReference.EnumerateDirectories(AssemblyDirectory))
100       Если String.Equals(SubDir.GetDirectoryName(), "runtimes")
102         Вызывает BuildProducts.UnionWith(DirectoryReference.EnumerateFiles(SubDir, "*", SearchOption.AllDirectories))
```

<a id="sym-4322"></a>

## LoadScriptAssemblies

Source/Programs/AutomationTool/AutomationUtils/ScriptManager.cs, строка 116 · method

```
LoadScriptAssemblies(IEnumerable<FileReference> AssemblyPaths, ILogger Logger)
```

AST · строки 116–141

```
118 Перебор — foreach (FileReference AssemblyLocation in AssemblyPaths)
121   Вызывает Logger.LogDebug("Loading script DLL: {AssemblyLocation}", AssemblyLocation)
122   Защищённый блок — try
124     Вызывает AssemblyUtils.AddFileToAssemblyCache(AssemblyLocation.FullName)
126     Вызывает AssemblyUtils.InstallRecursiveAssemblyResolver(AssemblyLocation.Directory.FullName)
127     Объявляет — Assembly Assembly = AppDomain.CurrentDomain.Load(AssemblyName.GetAssemblyName(AssemblyLocation.FullName));
128     Вызывает AllScriptAssemblies.Add(Assembly)
130     Обработчик исключения — catch (Exception Ex)
132       Выбрасывает исключение — throw new AutomationException("Failed to load script DLL: {0}: {1}", AssemblyLocation, Ex.Message);
136 Вызывает Platform.InitializePlatforms(AllScriptAssemblies)
138 Вызывает EnumerateScriptCommands(Logger)
140 Вызывает EnumerateBuildProducts()
```

<a id="sym-4323"></a>

## ParseCommandLine

Source/Programs/AutomationTool/AutomationUtils/SharedUtils.cs, строка 22 · method

```
ParseCommandLine(string CmdLine)
```

AST · строки 22–82

```
24 Объявляет — List<string> Args = new List<string>();
25 Объявляет — StringBuilder Arg = new StringBuilder(CmdLine.Length);
26 Объявляет — bool bQuote = false;
27 Объявляет — int bEscape = 0;
28 Цикл — for (int Index = 0; Index < CmdLine.Length; ++Index)
30   Объявляет — bool bCanAppend = true;
31   Объявляет — char C = CmdLine[Index];
32   Если !bQuote && Char.IsWhiteSpace(C)
34     Если Arg.Length > 0
36       Вызывает Args.Add(Arg.ToString())
37       Вызывает Arg.Clear()
39     Записывает в bCanAppend значение false
41   Иначе
41     Если C == '\\' && Index < (CmdLine.Length - 1)
44       Операция — bEscape++
45       Записывает в bCanAppend значение false
47     Иначе
47       Если bEscape == 0 && C == '^' && Index + 1 < CmdLine.Length && CmdLine[Index + 1] == '&'
50         Операция — Index++
51         Записывает в C значение CmdLine[Index]
53       Иначе
53         Если C == '\"'
55           Записывает в bCanAppend значение bEscape > 0
56           Если bEscape == 0
58             Записывает в bQuote значение !bQuote
61           Иначе
63             Операция — bEscape--
66   Если bCanAppend
68     Если bEscape > 0
71       Вызывает Arg.Append('\\', bEscape)
72       Записывает в bEscape значение 0
74     Вызывает Arg.Append(C)
77 Если Arg.Length > 0
79   Вызывает Args.Add(Arg.ToString())
81 Возвращает Args.ToArray()
```

<a id="sym-4324"></a>

## ParseCommandLineAndRemoveExe

Source/Programs/AutomationTool/AutomationUtils/SharedUtils.cs, строка 89 · method

```
ParseCommandLineAndRemoveExe(string CmdLine)
```

AST · строки 89–92

```
91 Возвращает ParseCommandLine(CmdLine).Skip(1).ToArray()
```

<a id="sym-4325"></a>

## ParseVFSMapping

Source/Programs/AutomationTool/AutomationUtils/SourceIndexingUtils.cs, строка 26 · method

```
ParseVFSMapping(string VFSMapping)
```

AST · строки 26–60

```
28 Объявляет — VFSPathMappingList Result = new();
30 Если string.IsNullOrEmpty(VFSMapping)
32   Возвращает Result
35 Перебор — foreach (string EntryRaw in VFSMapping.Split(';', StringSplitOptions.RemoveEmptyEntries))
37   Объявляет — string Entry = EntryRaw.Trim();
39   Если Entry.Length == 0
41     Переходит к следующей итерации — continue;
44   Объявляет — int EqualPosition = Entry.IndexOf('=');
46   Если EqualPosition < 1 || EqualPosition == Entry.Length - 1
48     Переходит к следующей итерации — continue;
51   Объявляет — string Local = Entry.Substring(0, EqualPosition).Trim();
52   Объявляет — string Virtualized = Entry.Substring(EqualPosition + 1).Trim();
54   Записывает в Local значение Local.Replace("[Root]", Unreal.RootDirectory.FullName)
56   Вызывает Result.Add((new DirectoryReference(Local), new DirectoryReference(Virtualized)))
59 Возвращает Result
```

<a id="sym-4326"></a>

## OutputVFSMapping

Source/Programs/AutomationTool/AutomationUtils/SourceIndexingUtils.cs, строка 66 · method

```
OutputVFSMapping(VFSPathMappingList VFSMapping)
```

AST · строки 66–77

```
68 Если VFSMapping.Count > 0
70   Вызывает CommandUtils.Logger.LogInformation("Applying the following Virtual File System path transformations to source indexing information:")
72   Перебор — foreach ((DirectoryReference Local, DirectoryReference Virtualized) VFSMappingEntry in VFSMapping)
74     Вызывает CommandUtils.Logger.LogInformation("\t{Local} -> {Virtualized}", VFSMappingEntry.Local.FullName, VFSMappingEntry.Virtualized.FullName)
```

<a id="sym-4327"></a>

## ConvertLocalToVirtualized

Source/Programs/AutomationTool/AutomationUtils/SourceIndexingUtils.cs, строка 86 · method

```
ConvertLocalToVirtualized(string Local, VFSPathMappingList VFSMapping)
```

AST · строки 86–99

```
88 Объявляет — FileReference LocalFile = new FileReference(Local);
90 Перебор — foreach (VFSPathMapping VFSMappingEntry in VFSMapping)
92   Если LocalFile.IsUnderDirectory(VFSMappingEntry.Local)
94     Возвращает FileReference.Combine(VFSMappingEntry.Virtualized, LocalFile.MakeRelativeTo(VFSMappingEntry.Local)).FullName
98 Возвращает Local
```

<a id="sym-4328"></a>

## BuildSourceDatabase

Source/Programs/AutomationTool/AutomationUtils/SourceIndexingUtils.cs, строка 108 · method

```
BuildSourceDatabase(string Pattern, string VFSMappingString)
```

AST · строки 108–141

```
110 Объявляет — List<P4HaveRecord> Files = null;
112 Объявляет — P4Connection DefaultConnection = new P4Connection(User: null, Client: null, ServerAndPort: null);
114 Защищённый блок — try
116   Записывает в Files значение DefaultConnection.HaveFiles(Pattern)
118   Обработчик исключения — catch (P4Exception e)
120     Вызывает CommandUtils.Logger.LogError("Failed to fetch source code information from Perforce for '{Pattern}' ({Message}).", Pattern, e.Message)
122     Возвращает null
125 Если !string.IsNullOrEmpty(VFSMappingString)
127   Объявляет — VFSPathMappingList VFSMapping = ParseVFSMapping(VFSMappingString);
129   Если VFSMapping.Count > 0
131     Вызывает OutputVFSMapping(VFSMapping)
133     Перебор — foreach (P4HaveRecord File in Files)
135       Записывает в File.ClientFile значение ConvertLocalToVirtualized(File.ClientFile, VFSMapping)
140 Возвращает Files.ToDictionary(file => file.ClientFile, file => file, StringComparer.InvariantCultureIgnoreCase)
```

<a id="sym-4329"></a>

## StagedDirectoryReference

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 21 · method

```
StagedDirectoryReference(string Name)
```

Границы Ctags · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-4330"></a>

## Combine

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 31 · method

```
Combine(string BaseDir, params string[] Fragments)
```

AST · строки 31–34

```
33 Возвращает new StagedDirectoryReference(CombineStrings(BaseDir, Fragments))
```

<a id="sym-4331"></a>

## Combine

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 42 · method

```
Combine(StagedDirectoryReference BaseDir, params string[] Fragments)
```

AST · строки 42–45

```
44 Возвращает new StagedDirectoryReference(CombineStrings(BaseDir.Name, Fragments))
```

<a id="sym-4332"></a>

## operator ==

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 53 · method

```
operator ==(StagedDirectoryReference A, StagedDirectoryReference B)
```

Границы Ctags · строки 53–63

```
55 Если (object)A == null
57   Возвращает (object)B == null
60 Иначе
61   Возвращает (object)B != null && A.Name.Equals(B.Name, FileSystemReference.Comparison)
```

<a id="sym-4333"></a>

## operator !=

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 71 · method

```
operator !=(StagedDirectoryReference A, StagedDirectoryReference B)
```

Границы Ctags · строки 71–74

```
73 Возвращает !(A == B)
```

<a id="sym-4334"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 81 · method

```
Equals(object Obj)
```

AST · строки 81–85

```
83 Объявляет — StagedDirectoryReference Other = Obj as StagedDirectoryReference;
84 Возвращает Other != null && Other.Name.Equals(Name, FileSystemReference.Comparison)
```

<a id="sym-4335"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 92 · method

```
Equals(StagedDirectoryReference Other)
```

AST · строки 92–95

```
94 Возвращает Name.Equals(Other.Name, FileSystemReference.Comparison)
```

<a id="sym-4336"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/StagedDirectoryReference.cs, строка 101 · method

```
GetHashCode()
```

AST · строки 101–104

```
103 Возвращает FileSystemReference.Comparer.GetHashCode(Name)
```

<a id="sym-4337"></a>

## StagedFileReference

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 20 · method

```
StagedFileReference(string Name)
```

Границы Ctags · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-4338"></a>

## StagedFileReference

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 29 · method

```
StagedFileReference(string Name, Sanitize Sanitize)
```

Границы Ctags · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-4339"></a>

## ContainsName

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 57 · method

```
ContainsName(string OtherName)
```

AST · строки 57–77

```
59 Объявляет — int StartIdx = 0;
60 Цикл — for(;;)
62   Объявляет — int Idx = Name.IndexOf(OtherName, StartIdx, FileSystemReference.Comparison);
63   Если Idx == -1
65     Возвращает false
67   Если Idx == 0 || Name[Idx - 1] == '/'
69     Объявляет — int EndIdx = Idx + OtherName.Length;
70     Если EndIdx < Name.Length && Name[EndIdx] == '/'
72       Возвращает true
75   Записывает в StartIdx значение Idx + 1
```

<a id="sym-4340"></a>

## TryRemap

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 87 · method

```
TryRemap(StagedFileReference InputFile, StagedDirectoryReference SourceDir, StagedDirectoryReference TargetDir, out StagedFileReference RemappedFile)
```

AST · строки 87–99

```
89 Если InputFile.Name.StartsWith(SourceDir.Name, FileSystemReference.Comparison) && InputFile.Name.Length > SourceDir.Name.Length && InputFile.Name[SourceDir.Name.Length] == '/'
91   Записывает в RemappedFile значение new StagedFileReference(TargetDir.Name + InputFile.Name.Substring(SourceDir.Name.Length), Sanitize.None)
92   Возвращает true
95 Иначе
96   Записывает в RemappedFile значение null
97   Возвращает false
```

<a id="sym-4341"></a>

## Combine

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 107 · method

```
Combine(string BaseDir, params string[] Fragments)
```

AST · строки 107–110

```
109 Возвращает new StagedFileReference(CombineStrings(BaseDir, Fragments))
```

<a id="sym-4342"></a>

## Combine

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 118 · method

```
Combine(StagedDirectoryReference BaseDir, params string[] Fragments)
```

AST · строки 118–121

```
120 Возвращает new StagedFileReference(CombineStrings(BaseDir.Name, Fragments))
```

<a id="sym-4343"></a>

## ToLowerInvariant

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 127 · method

```
ToLowerInvariant()
```

AST · строки 127–130

```
129 Возвращает new StagedFileReference(Name.ToLowerInvariant(), Sanitize.None)
```

<a id="sym-4344"></a>

## operator ==

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 138 · method

```
operator ==(StagedFileReference A, StagedFileReference B)
```

Границы Ctags · строки 138–148

```
140 Если (object)A == null
142   Возвращает (object)B == null
145 Иначе
146   Возвращает (object)B != null && A.Name.Equals(B.Name, FileSystemReference.Comparison)
```

<a id="sym-4345"></a>

## operator !=

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 156 · method

```
operator !=(StagedFileReference A, StagedFileReference B)
```

Границы Ctags · строки 156–159

```
158 Возвращает !(A == B)
```

<a id="sym-4346"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 166 · method

```
Equals(object Obj)
```

AST · строки 166–170

```
168 Объявляет — StagedFileReference Other = Obj as StagedFileReference;
169 Возвращает Other != null && Other.Name.Equals(Name, FileSystemReference.Comparison)
```

<a id="sym-4347"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 177 · method

```
Equals(StagedFileReference Other)
```

AST · строки 177–180

```
179 Возвращает Name.Equals(Other.Name, FileSystemReference.Comparison)
```

<a id="sym-4348"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/StagedFileReference.cs, строка 186 · method

```
GetHashCode()
```

AST · строки 186–189

```
188 Возвращает FileSystemReference.Comparer.GetHashCode(Name)
```

<a id="sym-4349"></a>

## StagedFileSystemReference

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 33 · method

```
StagedFileSystemReference(string InName)
```

Границы Ctags · строки 33–116

```
35 Записывает в Name значение InName.Replace('\\', '/')
38 Если Name.Length >= 2 && (Name[1] == ':' || Name[0] == '/')
40   Выбрасывает исключение — throw new ArgumentException(String.Format("Attempt to construct staged filesystem reference from absolute path ({0}). Staged paths are always relative to the staging root.", InName));
44 Если Name.Length > 0 && Name[Name.Length - 1] == '/'
46   Выбрасывает исключение — throw new ArgumentException(String.Format("Staged filesystem references cannot end with path separators ({0}).", InName));
50 Цикл — for(int FragmentIdx = 0; FragmentIdx < Name.Length; )
53   Объявляет — int FragmentEndIdx = FragmentIdx;
54   Цикл с условием — while(FragmentEndIdx != Name.Length && Name[FragmentEndIdx] != '/')
56     Операция — FragmentEndIdx++
60   Если FragmentEndIdx == FragmentIdx
62     Выбрасывает исключение — throw new ArgumentException(String.Format("Staged filesystem reference may not start with a path separator or contain an empty path fragment ({0})", InName));
66   Если FragmentEndIdx == FragmentIdx + 1 && Name[FragmentIdx] == '.'
68     Если FragmentEndIdx < Name.Length
70       Записывает в Name значение Name.Remove(FragmentIdx, (FragmentEndIdx + 1) - FragmentIdx)
71       Переходит к следующей итерации — continue;
73     Иначе
73       Если FragmentIdx > 0
75         Записывает в Name значение Name.Remove(FragmentIdx - 1, FragmentEndIdx - (FragmentIdx - 1))
76         Выходит из ближайшего цикла или switch — break;
79       Иначе
80         Записывает в Name значение ""
81         Выходит из ближайшего цикла или switch — break;
86   Если FragmentEndIdx == FragmentIdx + 2 && Name[FragmentIdx] == '.' && Name[FragmentIdx + 1] == '.'
89     Если FragmentIdx == 0
91       Выбрасывает исключение — throw new ArgumentException(String.Format("Staged filesystem reference cannot reference outside the staging root ({0})", InName));
95     Записывает в FragmentIdx значение Name.LastIndexOf('/', FragmentIdx - 2) + 1
96     Если FragmentEndIdx < Name.Length
98       Записывает в Name значение Name.Remove(FragmentIdx, (FragmentEndIdx + 1) - FragmentIdx)
99       Переходит к следующей итерации — continue;
101     Иначе
101       Если FragmentIdx > 0
103         Записывает в Name значение Name.Remove(FragmentIdx - 1, FragmentEndIdx - (FragmentIdx - 1))
104         Выходит из ближайшего цикла или switch — break;
107       Иначе
108         Записывает в Name значение ""
109         Выходит из ближайшего цикла или switch — break;
114   Записывает в FragmentIdx значение FragmentEndIdx + 1
```

<a id="sym-4350"></a>

## StagedFileSystemReference

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 123 · method

```
StagedFileSystemReference(string Name, Sanitize Sanitize)
```

Границы Ctags · строки 123–126

```
125 Записывает в this.Name значение Name
```

<a id="sym-4351"></a>

## HasExtension

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 133 · method

```
HasExtension(string Extension)
```

AST · строки 133–143

```
135 Если Extension.Length > 0 && Extension[0] != '.'
137   Возвращает Name.Length >= Extension.Length + 1 && Name[Name.Length - Extension.Length - 1] == '.' && Name.EndsWith(Extension, FileSystemReference.Comparison)
140 Иначе
141   Возвращает Name.EndsWith(Extension, FileSystemReference.Comparison)
```

<a id="sym-4352"></a>

## IsUnderDirectory

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 150 · method

```
IsUnderDirectory(StagedDirectoryReference Directory)
```

AST · строки 150–153

```
152 Возвращает Name.StartsWith(Directory.Name, FileSystemReference.Comparison) && (Name.Length == Directory.Name.Length || Name[Directory.Name.Length] == '/')
```

<a id="sym-4353"></a>

## CombineStrings

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 159 · method

```
CombineStrings(string BaseDirectory, params string[] Fragments)
```

AST · строки 159–171

```
161 Объявляет — StringBuilder NewName = new StringBuilder(BaseDirectory);
162 Перебор — foreach (string Fragment in Fragments)
164   Если NewName.Length > 0 && (NewName[NewName.Length - 1] != '/' && NewName[NewName.Length - 1] != '\\')
166     Вызывает NewName.Append('/')
168   Вызывает NewName.Append(Fragment)
170 Возвращает NewName.ToString()
```

<a id="sym-4354"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/StagedFileSystemReference.cs, строка 177 · method

```
ToString()
```

AST · строки 177–180

```
179 Возвращает Name
```

<a id="sym-4355"></a>

## ReadFrom

Source/Programs/AutomationTool/AutomationUtils/StreamUtils.cs, строка 23 · method

```
ReadFrom(this Stream output, Stream input)
```

AST · строки 23–27

```
25 Объявляет — long bytesRead;
26 Возвращает output.ReadFrom(input, out bytesRead)
```

<a id="sym-4356"></a>

## ReadFrom

Source/Programs/AutomationTool/AutomationUtils/StreamUtils.cs, строка 36 · method

```
ReadFrom(this Stream output, Stream input, out long totalBytesRead)
```

AST · строки 36–49

```
38 Записывает в totalBytesRead значение 0
39 Объявляет — const int BytesToRead = 4096;
40 Объявляет — byte[] buf = new byte[BytesToRead];
41 Объявляет — int bytesReadThisTime = 0;
42 Тело цикла — do
44   Записывает в bytesReadThisTime значение input.Read(buf, 0, BytesToRead)
45   Обновляет totalBytesRead операцией += с bytesReadThisTime
46   Вызывает output.Write(buf, 0, bytesReadThisTime)
42 Условие продолжения — bytesReadThisTime != 0
48 Возвращает output
```

<a id="sym-4357"></a>

## ReadIntoMemoryStream

Source/Programs/AutomationTool/AutomationUtils/StreamUtils.cs, строка 56 · method

```
ReadIntoMemoryStream(this Stream input)
```

AST · строки 56–61

```
58 Объявляет — MemoryStream data = new MemoryStream(4096);
59 Вызывает data.ReadFrom(input)
60 Возвращает data
```

<a id="sym-4358"></a>

## Write

Source/Programs/AutomationTool/AutomationUtils/StreamUtils.cs, строка 69 · method

```
Write(this Stream stream, byte[] arr)
```

AST · строки 69–73

```
71 Вызывает stream.Write(arr, 0, arr.Length)
72 Возвращает stream
```

<a id="sym-4359"></a>

## RunUBT

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 21 · method

```
RunUBT(CommandEnvironment Env, string UBTExecutable, string CommandLine)
```

AST · строки 21–36

```
23 Если !FileExists(UBTExecutable)
25   Выбрасывает исключение — throw new AutomationException("Unable to find UBT executable: " + UBTExecutable);
28 Объявляет — FileReference LogLocation = GetUBTLogLocationFromArgs(Env, CommandLine);
29 Обновляет CommandLine операцией += с String.Format(" -log=\"{0}\"", LogLocation)
31 Объявляет — IProcessResult Result = Run(UBTExecutable, CommandLine, Options: ERunOptions.AllowSpew | ERunOptions.NoStdOutCapture);
32 Если Result.ExitCode != 0
34   Выбрасывает исключение — throw new AutomationException((ExitCode)Result.ExitCode, "UnrealBuildTool failed. See log for more details. ({0})", CommandUtils.CombinePaths(Env.FinalLogFolder, LogLocation.GetFileName())) { OutputFormat = AutomationExceptionOutputFormat.Minimal };
```

<a id="sym-4360"></a>

## RunUBT

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 45 · method

```
RunUBT(CommandEnvironment Env, FileReference UnrealBuildToolDll, string CommandLine)
```

AST · строки 45–61

```
47 Если !FileReference.Exists(UnrealBuildToolDll)
49   Выбрасывает исключение — throw new AutomationException($"Unable to find UnrealBuildTool.dll: {UnrealBuildToolDll}");
52 Объявляет — FileReference LogLocation = GetUBTLogLocationFromArgs(Env, CommandLine);
53 Обновляет CommandLine операцией += с String.Format(" -log=\"{0}\"", LogLocation)
55 Записывает в CommandLine значение $"\"{UnrealBuildToolDll}\" {CommandLine}"
56 Объявляет — IProcessResult Result = Run(Unreal.DotnetPath.FullName, CommandLine, Options: ERunOptions.AllowSpew | ERunOptions.NoStdOutCapture);
57 Если Result.ExitCode != 0
59   Выбрасывает исключение — throw new AutomationException((ExitCode)Result.ExitCode, "UnrealBuildTool failed. See log for more details. ({0})", CommandUtils.CombinePaths(Env.FinalLogFolder, LogLocation.GetFileName())) { OutputFormat = AutomationExceptionOutputFormat.Minimal };
```

<a id="sym-4361"></a>

## GetUBTLogLocationFromArgs

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 70 · method

```
GetUBTLogLocationFromArgs(CommandEnvironment Env, string CommandLine)
```

AST · строки 70–107

```
72 Объявляет — string[] Arguments = SharedUtils.ParseCommandLine(CommandLine);
73 Объявляет — string BaseLogName = String.Join("-", Arguments.Where(x => !x.Contains('/') && !x.Contains('\\') && !x.StartsWith("-")));
76 Если String.IsNullOrWhiteSpace(BaseLogName)
78   Объявляет — string TargetArgument = Arguments.FirstOrDefault(x => x.StartsWith("-Target=", StringComparison.OrdinalIgnoreCase));
79   Если !String.IsNullOrEmpty(TargetArgument)
81     Объявляет — string[] TargetArguments = SharedUtils.ParseCommandLine(TargetArgument["-Target=".Length..].Trim());
82     Записывает в BaseLogName значение String.Join("-", TargetArguments.Where(x => !x.Contains('/') && !x.Contains('\\') && !x.StartsWith("-")))
86 Если String.IsNullOrWhiteSpace(BaseLogName)
88   Записывает в BaseLogName значение "Log"
91 Объявляет — string LogName;
92 Цикл — for (int Attempt = 1; ; Attempt++)
94   Записывает в LogName значение String.Format("UBA-{0}.txt", (Attempt == 1) ? BaseLogName : String.Format("{0}_{1}", BaseLogName, Attempt))
96   Объявляет — FileReference LogLocation = FileReference.Combine(new DirectoryReference(Env.LogFolder), LogName);
97   Если !FileReference.Exists(LogLocation)
99     Возвращает LogLocation
102   Если Attempt >= 100
104     Выбрасывает исключение — throw new AutomationException("Unable to find name for UBT log file after {0} attempts", Attempt);
```

<a id="sym-4362"></a>

## UBTCommandline

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 117 · method

```
UBTCommandline(FileReference Project, string Target, UnrealTargetPlatform Platform, UnrealTargetConfiguration Config, string AdditionalArgs = "")
```

AST · строки 117–129

```
119 Объявляет — string CmdLine;
120 Если Project == null
122   Записывает в CmdLine значение String.Format("{0} {1} {2} {3}", Target, Platform, Config, AdditionalArgs)
125 Иначе
126   Записывает в CmdLine значение String.Format("{0} {1} {2} -Project={3} {4}", Target, Platform, Config, CommandUtils.MakePathSafeToUseWithCommandLine(Project.FullName), AdditionalArgs)
128 Возвращает CmdLine
```

<a id="sym-4363"></a>

## RunUBT

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 143 · method

```
RunUBT(CommandEnvironment Env, string UBTExecutable, FileReference Project, string Target, UnrealTargetPlatform Platform, UnrealTargetConfiguration Config, string AdditionalArgs = "")
```

AST · строки 143–146

```
145 Вызывает RunUBT(Env, UBTExecutable, UBTCommandline(Project, Target, Platform, Config, AdditionalArgs))
```

<a id="sym-4364"></a>

## RunUBT

Source/Programs/AutomationTool/AutomationUtils/UBTUtils.cs, строка 159 · method

```
RunUBT(CommandEnvironment Env, FileReference UnrealBuildToolDll, FileReference Project, string Target, UnrealTargetPlatform Platform, UnrealTargetConfiguration Config, string AdditionalArgs = "")
```

AST · строки 159–162

```
161 Вызывает RunUBT(Env, UnrealBuildToolDll, UBTCommandline(Project, Target, Platform, Config, AdditionalArgs))
```

<a id="sym-4365"></a>

## UnrealBuildException

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 25 · method

```
UnrealBuildException(string Message)
```

Границы Ctags · строки 25–29

```
28 Записывает в OutputFormat значение AutomationExceptionOutputFormat.MinimalError
```

<a id="sym-4366"></a>

## UnrealBuildException

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 31 · method

```
UnrealBuildException(string Format, params object[] Args)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-4367"></a>

## AddBuildProduct

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 53 · method

```
AddBuildProduct(string InFile)
```

AST · строки 53–61

```
55 Объявляет — string File = CommandUtils.CombinePaths(InFile);
56 Если !CommandUtils.FileExists(File) && !CommandUtils.DirectoryExists(File)
58   Выбрасывает исключение — throw new UnrealBuildException("Specified file to AddBuildProduct {0} does not exist.", File);
60 Вызывает BuildProductFiles.Add(File)
```

<a id="sym-4368"></a>

## IsBuildReceipt

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 63 · method

```
IsBuildReceipt(string FileName)
```

AST · строки 63–69

```
65 Возвращает FileName.EndsWith(".version", StringComparison.InvariantCultureIgnoreCase) || FileName.EndsWith(".target", StringComparison.InvariantCultureIgnoreCase) || FileName.EndsWith(".modules", StringComparison.InvariantCultureIgnoreCase) || FileName.EndsWith("buildid.txt", StringComparison.InvariantCultureIgnoreCase)
```

<a id="sym-4369"></a>

## AddBuildProductsFromManifest

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 71 · method

```
AddBuildProductsFromManifest(FileReference ManifestFile)
```

AST · строки 71–88

```
73 Если !FileReference.Exists(ManifestFile)
75   Выбрасывает исключение — throw new UnrealBuildException("UBT Manifest {0} does not exist.", ManifestFile);
78 Объявляет — BuildManifest Manifest = CommandUtils.ReadManifest(ManifestFile);
79 Перебор — foreach (string Item in Manifest.BuildProducts)
81   Если !CommandUtils.FileExists_NoExceptions(Item) && !CommandUtils.DirectoryExists_NoExceptions(Item)
83     Выбрасывает исключение — throw new UnrealBuildException($"AddBuildProductsFromManifest: {Item} was in manifest \"{ManifestFile}\" but could not be found.");
85   Вызывает AddBuildProduct(Item)
87 Возвращает Manifest
```

<a id="sym-4370"></a>

## PrepareUBT

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 90 · method

```
PrepareUBT()
```

AST · строки 90–101

```
92 Если !FileReference.Exists(UnrealBuildToolDll)
94   Выбрасывает исключение — throw new UnrealBuildException($"UnrealBuildTool.dll does not exist at {UnrealBuildToolDll}");
97 Если !FileReference.Exists(Unreal.DotnetPath)
99   Выбрасывает исключение — throw new UnrealBuildException($"dotnet executable does not exist at {Unreal.DotnetPath}");
```

<a id="sym-4371"></a>

## CleanWithUBT

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 103 · method

```
CleanWithUBT(string TargetName, UnrealTargetPlatform Platform, UnrealTargetConfiguration Config, FileReference UprojectPath, string InAddArgs = "")
```

AST · строки 103–121

```
105 Объявляет — string AddArgs = "";
106 Если UprojectPath != null
108   Обновляет AddArgs операцией += с " " + CommandUtils.MakePathSafeToUseWithCommandLine(UprojectPath.FullName)
110 Обновляет AddArgs операцией += с " -NoUBTMakefiles"
111 Обновляет AddArgs операцией += с " " + InAddArgs
113 Вызывает PrepareUBT()
114 Область использования — using (IScope Scope = GlobalTracer.Instance.BuildSpan("Compile").StartActive())
116   Вызывает Scope.Span.SetTag("target", TargetName)
117   Вызывает Scope.Span.SetTag("platform", Platform.ToString())
118   Вызывает Scope.Span.SetTag("config", Config.ToString())
119   Вызывает CommandUtils.RunUBT(CommandUtils.CmdEnv, UnrealBuildToolDll: UnrealBuildToolDll, Project: UprojectPath, Target: TargetName, Platform: Platform, Config: Config, AdditionalArgs: "-Clean -NoHotReload" + AddArgs)
```

<a id="sym-4372"></a>

## GetManifestFiles

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 123 · method

```
GetManifestFiles(List<BuildTarget> Targets)
```

AST · строки 123–134

```
125 Объявляет — List<FileReference> ManifestFiles = new List<FileReference>();
126 Цикл — for (int Idx = 0; Idx < Targets.Count; Idx++)
128   Объявляет — BuildTarget Target = Targets[Idx];
129   Объявляет — DirectoryReference ManifestDir = GetManifestDir(Target.UprojectPath);
130   Вызывает ManifestFiles.Add(FileReference.Combine(ManifestDir, $"Manifest-{Idx + 1}-{Target.TargetName}-{Target.Platform}-{Target.Config}.xml"))
133 Возвращает ManifestFiles
```

<a id="sym-4373"></a>

## GetManifestFile

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 136 · method

```
GetManifestFile(BuildTarget Target, int Index)
```

AST · строки 136–147

```
138 Объявляет — DirectoryReference ManifestDir = GetManifestDir(Target.UprojectPath);
139 Если Index == -1
141   Возвращает FileReference.Combine(ManifestDir, "Manifest.xml")
144 Иначе
145   Возвращает FileReference.Combine(ManifestDir, $"Manifest-{Index + 1}-{Target.TargetName}-{Target.Platform}-{Target.Config}.xml")
```

<a id="sym-4374"></a>

## BuildWithUBT

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 149 · method

```
BuildWithUBT(List<BuildTarget> Targets, Dictionary<BuildTarget, BuildManifest> TargetToManifest, bool DisableXGE, bool AllCores, bool SkipBuild)
```

AST · строки 149–215

```
151 Объявляет — List<FileReference> ManifestFiles = TargetToManifest != null ? new List<FileReference>(Targets.Count) : null;
153 Объявляет — StringBuilder FullCommandLine = new StringBuilder();
154 Если Targets.Count == 1
156   Объявляет — FileReference ManifestFile = null;
157   Если TargetToManifest != null
159     Вызывает ManifestFiles.Add(GetManifestFile(Targets[0], -1))
160     Записывает в ManifestFile значение ManifestFiles[0]
162   Вызывает FullCommandLine.Append(GetTargetArguments(Targets[0], ManifestFile))
165 Иначе
166   Объявляет — List<string> Arguments = new List<string>();
167   Цикл — for (int Idx = 0; Idx < Targets.Count; Idx++)
169     Объявляет — FileReference ManifestFile = null;
170     Если TargetToManifest != null
172       Вызывает ManifestFiles.Add(GetManifestFile(Targets[Idx], Idx))
173       Записывает в ManifestFile значение ManifestFiles[Idx]
175     Вызывает Arguments.Add("-Target=" + GetTargetArguments(Targets[Idx], ManifestFile))
177   Вызывает FullCommandLine.Append(CommandLine.FormatCommandLine(Arguments))
180 Если DisableXGE
182   Вызывает FullCommandLine.Append(" -NoXGE")
184 Если AllCores
186   Вызывает FullCommandLine.Append(" -AllCores")
188 Если SkipBuild
190   Вызывает FullCommandLine.Append(" -SkipBuild")
193 Вызывает PrepareUBT()
195 Если TargetToManifest != null
197   Цикл — for (int Idx = 0; Idx < ManifestFiles.Count; Idx++)
199     Вызывает CommandUtils.DeleteFile(ManifestFiles[Idx])
203 Вызывает CommandUtils.RunUBT(CommandUtils.CmdEnv, UnrealBuildToolDll, FullCommandLine.ToString())
205 Если TargetToManifest != null
207   Цикл — for (int Idx = 0; Idx < Targets.Count; Idx++)
209     Объявляет — FileReference ManifestFile = ManifestFiles[Idx];
210     Объявляет — BuildManifest Manifest = AddBuildProductsFromManifest(ManifestFile);
211     Вызывает CommandUtils.DeleteFile(ManifestFile)
212     Вызывает TargetToManifest?.Add(Targets[Idx], Manifest)
```

<a id="sym-4375"></a>

## GetTargetArguments

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 217 · method

```
GetTargetArguments(BuildTarget Target, FileReference ManifestFile)
```

AST · строки 217–236

```
219 Объявляет — List<string> Arguments = new List<string> { Target.TargetName, Target.Platform.ToString(), Target.Config.ToString() };
220 Если Target.UprojectPath != null
222   Вызывает Arguments.Add($"-Project={Target.UprojectPath}")
224 Если ManifestFile != null
226   Вызывает Arguments.Add($"-Manifest={ManifestFile}")
229 Объявляет — string CmdLine = CommandLine.FormatCommandLine(Arguments);
230 Если !String.IsNullOrEmpty(Target.UBTArgs)
232   Записывает в CmdLine значение $"{CmdLine} {Target.UBTArgs}"
235 Возвращает CmdLine
```

<a id="sym-4376"></a>

## DotNetProductExtenstions

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 238 · method

```
DotNetProductExtenstions()
```

AST · строки 238–248

```
240 Возвращает new string[] { ".dll", ".pdb", ".exe.config", ".exe", "exe.mdb" }
```

<a id="sym-4377"></a>

## SwarmBuildProducts

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 250 · method

```
SwarmBuildProducts()
```

AST · строки 250–261

```
252 Возвращает new string[] { "AgentInterface", "SwarmAgent", "SwarmCoordinator", "SwarmCoordinatorInterface", "SwarmInterface", "SwarmCommonUtils" }
```

<a id="sym-4378"></a>

## AddBuildProductsForCSharpProj

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 263 · method

```
AddBuildProductsForCSharpProj(string CsProj)
```

AST · строки 263–273

```
265 Объявляет — string BaseOutput = CommandUtils.CmdEnv.LocalRoot + @"/Engine/Binaries/DotNET/" + Path.GetFileNameWithoutExtension(CsProj);
266 Перебор — foreach (var Ext in DotNetProductExtenstions())
268   Если CommandUtils.FileExists(BaseOutput + Ext)
270     Вызывает AddBuildProduct(BaseOutput + Ext)
```

<a id="sym-4379"></a>

## AddIOSBuildProductsForCSharpProj

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 275 · method

```
AddIOSBuildProductsForCSharpProj(string CsProj)
```

AST · строки 275–285

```
277 Объявляет — string BaseOutput = CommandUtils.CmdEnv.LocalRoot + @"/Engine/Binaries/DotNET/IOS/" + Path.GetFileNameWithoutExtension(CsProj);
278 Перебор — foreach (var Ext in DotNetProductExtenstions())
280   Если CommandUtils.FileExists(BaseOutput + Ext)
282     Вызывает AddBuildProduct(BaseOutput + Ext)
```

<a id="sym-4380"></a>

## AddSwarmBuildProducts

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 287 · method

```
AddSwarmBuildProducts()
```

AST · строки 287–308

```
289 Перебор — foreach (var SwarmProduct in SwarmBuildProducts())
291   Объявляет — string DotNETOutput = CommandUtils.CmdEnv.LocalRoot + @"/Engine/Binaries/DotNET/" + SwarmProduct;
292   Объявляет — string Win64Output = CommandUtils.CmdEnv.LocalRoot + @"/Engine/Binaries/Win64/" + SwarmProduct;
293   Перебор — foreach (var Ext in DotNetProductExtenstions())
295     Если CommandUtils.FileExists(DotNETOutput + Ext)
297       Вызывает AddBuildProduct(DotNETOutput + Ext)
300   Перебор — foreach (var Ext in DotNetProductExtenstions())
302     Если CommandUtils.FileExists(Win64Output + Ext)
304       Вызывает AddBuildProduct(Win64Output + Ext)
```

<a id="sym-4381"></a>

## UpdateVersionFiles

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 313 · method

```
UpdateVersionFiles(bool ActuallyUpdateVersionFiles = true, int? ChangelistNumberOverride = null, int? CompatibleChangelistNumberOverride = null, string Build = null, string BuildURL = null, bool? IsPromotedOverride = null)
```

AST · строки 313–336

```
315 Объявляет — bool bIsLicenseeVersion = ParseParam("Licensee") || !FileReference.Exists(FileReference.Combine(Unreal.EngineDirectory, "Restricted", "NotForLicensees", "Build", "EpicInternal.txt"));
316 Объявляет — bool bIsPromotedBuild = IsPromotedOverride.HasValue? IsPromotedOverride.Value : (ParseParamInt("Promoted", 1) != 0);
317 Объявляет — bool bDoUpdateVersionFiles = CommandUtils.P4Enabled && ActuallyUpdateVersionFiles;
318 Объявляет — int ChangelistNumber = 0;
319 Если bDoUpdateVersionFiles
321   Записывает в ChangelistNumber значение ChangelistNumberOverride.HasValue? ChangelistNumberOverride.Value : CommandUtils.P4Env.Changelist
323 Объявляет — int CompatibleChangelistNumber = 0;
324 Если bDoUpdateVersionFiles && CompatibleChangelistNumberOverride.HasValue
326   Записывает в CompatibleChangelistNumber значение CompatibleChangelistNumberOverride.Value
329 Объявляет — string Branch = OwnerCommand.ParseParamValue("Branch");
330 Если String.IsNullOrEmpty(Branch)
332   Записывает в Branch значение CommandUtils.P4Enabled ? CommandUtils.EscapePath(CommandUtils.P4Env.Branch) : ""
335 Возвращает StaticUpdateVersionFiles(ChangelistNumber, CompatibleChangelistNumber, Branch, Build, BuildURL, bIsLicenseeVersion, bIsPromotedBuild, bDoUpdateVersionFiles)
```

<a id="sym-4382"></a>

## StaticUpdateVersionFiles

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 338 · method

```
StaticUpdateVersionFiles(int ChangelistNumber, int CompatibleChangelistNumber, string Branch, string Build, string BuildURL, bool bIsLicenseeVersion, bool bIsPromotedBuild, bool bDoUpdateVersionFiles)
```

AST · строки 338–397

```
340 Объявляет — FileReference BuildVersionFile = BuildVersion.GetDefaultFileName();
343 Если CommandUtils.P4Enabled && ChangelistNumber > 0 && !CommandUtils.IsBuildMachine
345   Вызывает CommandUtils.P4.Sync(String.Format("-f \"{0}@{1}\"", BuildVersionFile, ChangelistNumber), false, false)
348 Объявляет — BuildVersion Version;
349 Если !BuildVersion.TryRead(BuildVersionFile, out Version)
351   Записывает в Version значение new BuildVersion()
354 Объявляет — List<FileReference> Result = new List<FileReference>(1);
356 Если bDoUpdateVersionFiles
358   Вызывает Logger.LogDebug("Updating {BuildVersionFile} with:", BuildVersionFile)
359   Вызывает Logger.LogDebug("  Changelist={ChangelistNumber}", ChangelistNumber)
360   Вызывает Logger.LogDebug("  CompatibleChangelist={CompatibleChangelistNumber}", CompatibleChangelistNumber)
361   Вызывает Logger.LogDebug("  IsLicenseeVersion={Arg0}", bIsLicenseeVersion? 1 : 0)
362   Вызывает Logger.LogDebug("  IsPromotedBuild={Arg0}", bIsPromotedBuild? 1 : 0)
363   Вызывает Logger.LogDebug("  BranchName={Branch}", Branch)
364   Вызывает Logger.LogDebug("  BuildVersion={Build}", Build)
365   Вызывает Logger.LogDebug("  BuildURL={BuildURL}", BuildURL)
367   Записывает в Version.Changelist значение ChangelistNumber
368   Если CompatibleChangelistNumber > 0
370     Записывает в Version.CompatibleChangelist значение CompatibleChangelistNumber
372   Иначе
372     Если bIsLicenseeVersion != Version.IsLicenseeVersion
374       Записывает в Version.CompatibleChangelist значение 0
376   Записывает в Version.IsLicenseeVersion значение bIsLicenseeVersion
377   Записывает в Version.IsPromotedBuild значение bIsPromotedBuild
378   Записывает в Version.BranchName значение Branch
379   Записывает в Version.BuildVersionString значение Build
380   Записывает в Version.BuildURL значение BuildURL
382   Если File.Exists(BuildVersionFile.FullName)
384     Вызывает VersionFileUpdater.MakeFileWriteable(BuildVersionFile.FullName, true)
387   Вызывает Version.Write(BuildVersionFile)
390 Иначе
391   Вызывает Logger.LogDebug("{BuildVersionFile} will not be updated because P4 is not enabled.", BuildVersionFile)
393 Вызывает Result.Add(BuildVersionFile)
396 Возвращает Result
```

<a id="sym-4383"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 436 · method

```
ToString()
```

AST · строки 436–439

```
438 Возвращает string.Format("{0} {1} {2}", TargetName, Platform, Config)
```

<a id="sym-4384"></a>

## AddTarget

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 467 · method

```
AddTarget(string TargetName, UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfiguration, FileReference InUprojectPath = null, string InAddArgs = "")
```

AST · строки 467–483

```
470 Если !Platform.GetPlatform(InPlatform).CanBeCompiled()
472   Завершает вызов без значения
475 Вызывает Targets.Add(new BuildTarget() { TargetName = TargetName, Platform = InPlatform, Config = InConfiguration, UprojectPath = InUprojectPath, UBTArgs = InAddArgs, })
```

<a id="sym-4385"></a>

## AddTargets

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 493 · method

```
AddTargets(string[] TargetNames, UnrealTargetPlatform InPlatform, UnrealTargetConfiguration InConfiguration, FileReference InUprojectPath = null, string InAddArgs = "")
```

AST · строки 493–512

```
496 Если !Platform.GetPlatform(InPlatform).CanBeCompiled()
498   Завершает вызов без значения
501 Перебор — foreach (var Target in TargetNames)
503   Вызывает Targets.Add(new BuildTarget() { TargetName = Target, Platform = InPlatform, Config = InConfiguration, UprojectPath = InUprojectPath, UBTArgs = InAddArgs, })
```

<a id="sym-4386"></a>

## UnrealBuild

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 516 · method

```
UnrealBuild(BuildCommand Command)
```

Границы Ctags · строки 516–520

```
518 Записывает в OwnerCommand значение Command
519 Вызывает BuildProductFiles.Clear()
```

<a id="sym-4387"></a>

## ParseParam

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 522 · method

```
ParseParam(string Name)
```

AST · строки 522–525

```
524 Возвращает OwnerCommand != null && OwnerCommand.ParseParam(Name)
```

<a id="sym-4388"></a>

## ParseParamValue

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 527 · method

```
ParseParamValue(string Name)
```

AST · строки 527–530

```
529 Возвращает (OwnerCommand != null)? OwnerCommand.ParseParamValue(Name) : null
```

<a id="sym-4389"></a>

## ParseParamInt

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 532 · method

```
ParseParamInt(string Name, int Default = 0)
```

AST · строки 532–535

```
534 Возвращает (OwnerCommand != null)? OwnerCommand.ParseParamInt(Name, Default) : Default
```

<a id="sym-4390"></a>

## Build

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 548 · method

```
Build(BuildAgenda InAgenda, bool? InDeleteBuildProducts = null, bool InUpdateVersionFiles = true, bool InForceNoXGE = false, bool InAllCores = false, int? InChangelistNumberOverride = null, Dictionary<BuildTarget, BuildManifest> InTargetToManifest = null, bool InSkipBuild = false)
```

AST · строки 548–617

```
550 Если !CommandUtils.CmdEnv.HasCapabilityToCompile
552   Выбрасывает исключение — throw new UnrealBuildException("You are attempting to compile on a machine that does not have a supported compiler!");
554 Объявляет — bool DeleteBuildProducts = InDeleteBuildProducts.HasValue ? InDeleteBuildProducts.Value : ParseParam("Clean");
555 Если InUpdateVersionFiles
557   Вызывает UpdateVersionFiles(ActuallyUpdateVersionFiles: true, ChangelistNumberOverride: InChangelistNumberOverride)
563 Объявляет — List<UnrealTargetPlatform> UniquePlatforms = new List<UnrealTargetPlatform>();
564 Перебор — foreach (BuildTarget Target in InAgenda.Targets)
566   Если !UniquePlatforms.Contains(Target.Platform)
568     Вызывает UniquePlatforms.Add(Target.Platform)
572 Если InAgenda.SwarmAgentProject != ""
574   Объявляет — string SwarmAgentSolution = Path.Combine(CommandUtils.CmdEnv.LocalRoot, InAgenda.SwarmAgentProject);
575   Вызывает CommandUtils.BuildSolution(CommandUtils.CmdEnv, SwarmAgentSolution, "Development", "Mixed Platforms")
576   Вызывает AddSwarmBuildProducts()
579 Если InAgenda.SwarmCoordinatorProject != ""
581   Объявляет — string SwarmCoordinatorSolution = Path.Combine(CommandUtils.CmdEnv.LocalRoot, InAgenda.SwarmCoordinatorProject);
582   Вызывает CommandUtils.BuildSolution(CommandUtils.CmdEnv, SwarmCoordinatorSolution, "Development", "Mixed Platforms")
583   Вызывает AddSwarmBuildProducts()
586 Перебор — foreach (var DotNetProject in InAgenda.DotNetProjects)
588   Объявляет — string CsProj = Path.Combine(CommandUtils.CmdEnv.LocalRoot, DotNetProject);
589   Вызывает CommandUtils.BuildCSharpProject(CommandUtils.CmdEnv, CsProj)
590   Вызывает AddBuildProductsForCSharpProj(CsProj)
593 Объявляет — string XGEConsole = null;
594 Объявляет — bool bDisableXGE = ParseParam("NoXGE") || InForceNoXGE;
595 Объявляет — bool bCanUseXGE = !bDisableXGE && PlatformExports.TryGetXgConsoleExecutable(out XGEConsole);
597 Вызывает Logger.LogDebug("************************* UnrealBuild:")
598 Вызывает Logger.LogDebug("************************* UseXGE: {bCanUseXGE}", bCanUseXGE)
601 Перебор — foreach (BuildTarget Target in InAgenda.Targets)
603   Объявляет — bool bClean = Target.Clean ?? DeleteBuildProducts;
604   Если bClean
606     Вызывает CleanWithUBT(Target.TargetName, Target.Platform, Target.Config, Target.UprojectPath, Target.UBTArgs)
610 Если InAgenda.Targets.Count == 0
612   Завершает вызов без значения
616 Вызывает BuildWithUBT(InAgenda.Targets, InTargetToManifest, bDisableXGE, InAllCores, InSkipBuild)
```

<a id="sym-4391"></a>

## CheckBuildProducts

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 623 · method

```
CheckBuildProducts(HashSet<string> BuildProductFiles)
```

AST · строки 623–645

```
627 Вызывает Logger.LogDebug("Build products *******")
628 Если BuildProductFiles.Count < 1
630   Вызывает Logger.LogInformation("No build products were made")
633 Иначе
634   Перебор — foreach (var Product in BuildProductFiles)
636     Если !CommandUtils.FileExists(Product) && !CommandUtils.DirectoryExists(Product)
638       Выбрасывает исключение — throw new UnrealBuildException("{0} was a build product but no longer exists", Product);
640     Вызывает Logger.LogDebug("{Text}", Product)
643 Вызывает Logger.LogDebug("End Build products *******")
```

<a id="sym-4392"></a>

## AddBuildProductsToChangelist

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 653 · method

```
AddBuildProductsToChangelist(int WorkingCL, IEnumerable<string> Files)
```

AST · строки 653–685

```
655 Вызывает Logger.LogInformation("Adding {Arg0} build products to changelist {WorkingCL}...", Files.Count(), WorkingCL)
656 Перебор — foreach (var File in Files)
658   Вызывает CommandUtils.P4.Sync("-f -k " + CommandUtils.MakePathSafeToUseWithCommandLine(File) + "#head")
659   Если !CommandUtils.FileExists(File)
661     Выбрасывает исключение — throw new UnrealBuildException("{0} was a build product but no longer exists", File);
664   Вызывает CommandUtils.P4.ReconcileNoDeletes(WorkingCL, CommandUtils.MakePathSafeToUseWithCommandLine(File))
667   Объявляет — P4FileStat FileStats = CommandUtils.P4.FStat(File);
669   Если CommandUtils.IsProbablyAMacOrIOSExe(File)
671     Если FileStats.Type == P4FileType.Binary && (FileStats.Attributes & (P4FileAttributes.Executable | P4FileAttributes.Writeable)) != (P4FileAttributes.Executable | P4FileAttributes.Writeable)
673       Вызывает CommandUtils.P4.ChangeFileType(File, (P4FileAttributes.Executable | P4FileAttributes.Writeable))
677   Иначе
678     Если IsBuildProduct(File, FileStats) && (FileStats.Attributes & P4FileAttributes.Writeable) != P4FileAttributes.Writeable
680       Вызывает CommandUtils.P4.ChangeFileType(File, P4FileAttributes.Writeable)
```

<a id="sym-4393"></a>

## IsBuildProduct

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 693 · method

```
IsBuildProduct(string File, P4FileStat FileStats)
```

AST · строки 693–701

```
695 Если FileStats.Type == P4FileType.Binary || IsBuildReceipt(File)
697   Возвращает true
700 Возвращает FileStats.Type == P4FileType.Text && File.EndsWith(".exe.config", StringComparison.InvariantCultureIgnoreCase)
```

<a id="sym-4394"></a>

## AddUBTFilesToBuildProducts

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 706 · method

```
AddUBTFilesToBuildProducts()
```

AST · строки 706–716

```
708 Объявляет — string UBTLocation = UnrealBuildToolDll.Directory.FullName;
710 Объявляет — string[] UBTFiles = CommandUtils.FindFiles_NoExceptions("*.*", true, UBTLocation);
712 Перебор — foreach (string UBTFile in UBTFiles)
714   Вызывает AddBuildProduct(UBTFile)
```

<a id="sym-4395"></a>

## AddUATFilesToBuildProducts

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 721 · method

```
AddUATFilesToBuildProducts()
```

AST · строки 721–733

```
724 Перебор — foreach (FileReference BuildProduct in ScriptManager.BuildProducts)
726   Объявляет — string UATScriptFilePath = BuildProduct.FullName;
727   Если !CommandUtils.FileExists_NoExceptions(UATScriptFilePath)
729     Выбрасывает исключение — throw new UnrealBuildException("Cannot add UAT to the build products because {0} does not exist.", UATScriptFilePath);
731   Вызывает AddBuildProduct(UATScriptFilePath)
```

<a id="sym-4396"></a>

## GetManifestDir

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 735 · method

```
GetManifestDir(FileReference ProjectFile)
```

AST · строки 735–746

```
738 Если Unreal.IsEngineInstalled() && ProjectFile != null
740   Возвращает DirectoryReference.Combine(ProjectFile.Directory, "Intermediate", "Build")
743 Иначе
744   Возвращает DirectoryReference.Combine(Unreal.EngineDirectory, "Intermediate", "Build")
```

<a id="sym-4397"></a>

## GetManifestFile

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 748 · method

```
GetManifestFile(FileReference ProjectFile)
```

AST · строки 748–751

```
750 Возвращает FileReference.Combine(GetManifestDir(ProjectFile), "Manifest.xml")
```

<a id="sym-4398"></a>

## GetUBTExecutable

Source/Programs/AutomationTool/AutomationUtils/UnrealBuild.cs, строка 754 · method

```
GetUBTExecutable()
```

AST · строки 754–757

```
756 Возвращает CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, @"Engine/Binaries/DotNET/UnrealBuildTool/UnrealBuildTool" + (OperatingSystem.IsWindows() ? ".exe" : ""))
```

<a id="sym-4399"></a>

## GetEnvironmentVariable

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 35 · method

```
GetEnvironmentVariable(string VarName, string Default, bool bQuiet = false)
```

AST · строки 35–47

```
37 Объявляет — var Value = Environment.GetEnvironmentVariable(VarName);
38 Если Value == null
40   Записывает в Value значение Default
42 Если !bQuiet
44   Вызывает Logger.LogDebug("GetEnvironmentVariable {VarName}={Value}", VarName, Value)
46 Возвращает Value
```

<a id="sym-4400"></a>

## SafeCreateDirectory

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 56 · method

```
SafeCreateDirectory(string Path, bool bQuiet = false)
```

AST · строки 56–101

```
58 Если !bQuiet
60   Вызывает Logger.LogDebug("SafeCreateDirectory {Path}", Path)
63 Объявляет — const int MaxAttempts = 10;
64 Объявляет — int Attempts = 0;
65 Объявляет — bool Result = true;
66 Объявляет — Exception LastException = null;
67 Тело цикла — do
69   Записывает в Result значение Directory.Exists(Path)
70   Если !Result
72     Защищённый блок — try
74       Записывает в Result значение Directory.CreateDirectory(Path).Exists
76       Обработчик исключения — catch (Exception Ex)
78         Если !Directory.Exists(Path)
80           Вызывает Thread.Sleep(3000)
82         Записывает в Result значение Directory.Exists(Path)
83         Записывает в LastException значение Ex
67 Условие продолжения — Result == false && ++Attempts < MaxAttempts
88 Если Result == false && LastException != null
90   Если bQuiet
92     Вызывает Logger.LogDebug("Failed to create directory {Path} in {MaxAttempts} attempts.", Path, MaxAttempts)
95   Иначе
96     Вызывает Logger.LogWarning("Failed to create directory {Path} in {MaxAttempts} attempts.", Path, MaxAttempts)
97     Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(LastException))
100 Возвращает Result
```

<a id="sym-4401"></a>

## SafeDeleteFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 109 · method

```
SafeDeleteFile(string Path, bool bQuiet = false)
```

AST · строки 109–164

```
111 Если !bQuiet
113   Вызывает Logger.LogDebug("SafeDeleteFile {Path}", Path)
115 Объявляет — int MaxAttempts = bQuiet ? 1 : 10;
116 Объявляет — int Attempts = 0;
117 Объявляет — bool Result = true;
118 Объявляет — Exception LastException = null;
120 Тело цикла — do
122   Записывает в Result значение true
123   Защищённый блок — try
125     Если File.Exists(Path)
127       Объявляет — FileAttributes Attributes = File.GetAttributes(Path);
128       Если (Attributes & FileAttributes.ReadOnly) != 0
130         Вызывает File.SetAttributes(Path, Attributes & ~FileAttributes.ReadOnly)
132       Вызывает File.Delete(Path)
133       Вызывает FileItem.ResetCachedInfo(Path)
136     Обработчик исключения — catch (Exception Ex)
138       Если File.Exists(Path)
140         Записывает в Result значение false
142       Записывает в LastException значение Ex
144   Если Result == false && Attempts + 1 < MaxAttempts
146     Вызывает Thread.Sleep(1000)
120 Условие продолжения — Result == false && ++Attempts < MaxAttempts
150 Если Result == false && LastException != null
152   Если bQuiet
154     Вызывает Logger.LogDebug("Failed to delete file {Path} in {MaxAttempts} attempts.", Path, MaxAttempts)
157   Иначе
158     Вызывает Logger.LogWarning("Failed to delete file {Path} in {MaxAttempts} attempts.", Path, MaxAttempts)
159     Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(LastException))
163 Возвращает Result
```

<a id="sym-4402"></a>

## RecursivelyDeleteDirectory

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 172 · method

```
RecursivelyDeleteDirectory(string Path, bool bQuiet = false)
```

AST · строки 172–201

```
174 Если !bQuiet
176   Вызывает Logger.LogDebug("RecursivelyDeleteDirectory {Path}", Path)
179 Объявляет — IEnumerable<string> FilesInDirectory = Directory.EnumerateFiles(Path);
180 Перебор — foreach (string Filename in FilesInDirectory)
182   Если SafeDeleteFile(Filename, bQuiet) == false
184     Возвращает false
189 Объявляет — IEnumerable<string> FoldersInDirectory = Directory.EnumerateDirectories(Path);
190 Перебор — foreach (string Folder in FoldersInDirectory)
192   Если RecursivelyDeleteDirectory(Folder, bQuiet) == false
194     Возвращает false
200 Возвращает SafeDeleteEmptyDirectory(Path, bQuiet)
```

<a id="sym-4403"></a>

## SafeDeleteEmptyDirectory

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 209 · method

```
SafeDeleteEmptyDirectory(string Path, bool bQuiet = false)
```

AST · строки 209–248

```
211 Если !bQuiet
213   Вызывает Logger.LogDebug("SafeDeleteEmptyDirectory {Path}", Path)
215 Объявляет — const int MaxAttempts = 10;
216 Объявляет — int Attempts = 0;
217 Объявляет — bool Result = true;
218 Объявляет — Exception LastException = null;
219 Тело цикла — do
221   Записывает в Result значение !Directory.Exists(Path)
222   Если !Result
224     Защищённый блок — try
226       Вызывает Directory.Delete(Path, true)
227       Вызывает DirectoryItem.ResetCachedInfo(Path)
229       Обработчик исключения — catch (Exception Ex)
231         Если Directory.Exists(Path)
233           Вызывает Thread.Sleep(3000)
235         Записывает в Result значение !Directory.Exists(Path)
236         Записывает в LastException значение Ex
219 Условие продолжения — Result == false && ++Attempts < MaxAttempts
241 Если Result == false && LastException != null
243   Вызывает Logger.LogWarning("Failed to delete directory {Path} in {MaxAttempts} attempts.", Path, MaxAttempts)
244   Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(LastException))
247 Возвращает Result
```

<a id="sym-4404"></a>

## SafeDeleteDirectory

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 256 · method

```
SafeDeleteDirectory(string Path, bool bQuiet = false)
```

AST · строки 256–270

```
258 Если !bQuiet
260   Вызывает Logger.LogDebug("SafeDeleteDirectory {Path}", Path)
262 Если Directory.Exists(Path)
264   Возвращает RecursivelyDeleteDirectory(Path, bQuiet)
267 Иначе
268   Возвращает true
```

<a id="sym-4405"></a>

## SafeRenameDirectory

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 282 · method

```
SafeRenameDirectory(string OldName, string NewName, bool bQuiet = false, bool bRetry = true, bool bThrow = false)
```

AST · строки 282–326

```
284 Если !bQuiet
286   Вызывает Logger.LogDebug("SafeRenameDirectory {OldName} {NewName}", OldName, NewName)
288 Объявляет — const int MaxAttempts = 10;
289 Объявляет — int Attempts = 0;
291 Объявляет — bool Result = true;
292 Тело цикла — do
294   Записывает в Result значение true
295   Защищённый блок — try
297     Вызывает Directory.Move(OldName, NewName)
299     Обработчик исключения — catch (Exception Ex)
301       Если Directory.Exists(OldName) == true || Directory.Exists(NewName) == false
303         Если !bQuiet
305           Вызывает Logger.LogWarning("Failed to rename {OldName} to {NewName}", OldName, NewName)
306           Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(Ex))
308         Записывает в Result значение false
311       Операция — ++Attempts
312       Если Attempts == MaxAttempts
314         Если bThrow
316           Выбрасывает исключение — throw;
319         Выходит из ближайшего цикла или switch — break;
292 Условие продолжения — Result == false && bRetry
325 Возвращает Result
```

<a id="sym-4406"></a>

## SafeRenameFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 335 · method

```
SafeRenameFile(string OldName, string NewName, bool bQuiet = false)
```

AST · строки 335–373

```
337 Если !bQuiet
339   Вызывает Logger.LogDebug("SafeRenameFile {OldName} {NewName}", OldName, NewName)
341 Объявляет — const int MaxAttempts = 10;
342 Объявляет — int Attempts = 0;
344 Объявляет — bool Result = true;
345 Тело цикла — do
347   Записывает в Result значение true
348   Защищённый блок — try
350     Если File.Exists(OldName)
352       Объявляет — FileAttributes Attributes = File.GetAttributes(OldName);
353       Если (Attributes & FileAttributes.ReadOnly) != 0
355         Вызывает File.SetAttributes(OldName, Attributes & ~FileAttributes.ReadOnly)
358     Вызывает File.Move(OldName, NewName)
360     Обработчик исключения — catch (Exception Ex)
362       Если File.Exists(OldName) == true || File.Exists(NewName) == false
364         Вызывает Logger.LogWarning("Failed to rename {OldName} to {NewName}", OldName, NewName)
365         Вызывает Logger.LogWarning("{Text}", LogUtils.FormatException(Ex))
366         Записывает в Result значение false
345 Условие продолжения — Result == false && ++Attempts < MaxAttempts
372 Возвращает Result
```

<a id="sym-4407"></a>

## FilterIniFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 378 · method

```
FilterIniFile(string SourceName, string TargetName, List<string> IniKeyDenyList, List<string> InSectionDenyList, List<string> InSectionAllowList)
```

AST · строки 378–441

```
380 Объявляет — Encoding encoding = FileUtils.GetEncoding(SourceName);
381 Объявляет — string[] Lines = File.ReadAllLines(SourceName, encoding);
382 Объявляет — StringBuilder NewLines = new StringBuilder("");
383 Объявляет — bool bFilteringSection = false;
385 Перебор — foreach (string OriginalLine in Lines)
387   Объявляет — string Line = OriginalLine.Trim();
389   Если Line.StartsWith(";")
391     Переходит к следующей итерации — continue;
394   Объявляет — bool bFiltered = bFilteringSection;
397   Если !bFiltered && IniKeyDenyList != null
399     Объявляет — string TrimmedLine = Line.TrimStart(IgnoredIniValuePrefixes);
400     Перебор — foreach (string Filter in IniKeyDenyList)
402       Если TrimmedLine.StartsWith(Filter + "=")
404         Записывает в bFiltered значение true
405         Выходит из ближайшего цикла или switch — break;
410   Если InSectionDenyList != null || InSectionAllowList != null
412     Если Line.StartsWith("[") && Line.EndsWith("]")
414       Объявляет — string SectionName = Line.Substring(1, Line.Length - 2);
415       Записывает в bFilteringSection значение bFiltered = ((InSectionDenyList != null && InSectionAllowList == null && InSectionDenyList.Contains(SectionName)) || (InSectionAllowList != null && !InSectionAllowList.Contains(SectionName)))
418       Если bFilteringSection
420         Вызывает Logger.LogDebug("Filtering config section '{SectionName}'", SectionName)
426   Если !bFiltered
428     Вызывает NewLines.AppendLine(Line)
433 Если File.Exists(TargetName)
435   Вызывает File.Delete(TargetName)
437 Вызывает File.WriteAllText(TargetName, NewLines.ToString(), encoding)
440 Вызывает File.SetLastWriteTimeUtc(TargetName, File.GetLastWriteTimeUtc(SourceName))
```

<a id="sym-4408"></a>

## SafeCopyFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 455 · method

```
SafeCopyFile(string SourceName, string TargetName, bool bQuiet = false, OverrideCopyDelegate OverrideCopyHandler = null, List<string> IniKeyDenyList = null, List<string> IniSectionDenyList = null, List<string> IniSectionAllowList = null, bool bSafeCreateDirectory = false)
```

AST · строки 455–571

```
457 Если !bQuiet
459   Вызывает Logger.LogDebug("SafeCopyFile {SourceName} {TargetName}", SourceName, TargetName)
462 Если bSafeCreateDirectory
464   Вызывает SafeCreateDirectory(Path.GetDirectoryName(TargetName), bQuiet)
467 Объявляет — const int MaxAttempts = 10;
468 Объявляет — int Attempts = 0;
470 Объявляет — bool Result = true;
471 Тело цикла — do
473   Записывает в Result значение true
474   Объявляет — bool Retry = true;
475   Защищённый блок — try
477     Объявляет — bool bSkipSizeCheck = false;
480     Объявляет — string FileName = Path.GetFileName(SourceName);
481     Объявляет — bool bIsNotBinaryConfigIni = string.Equals(Path.GetExtension(SourceName), ".ini", StringComparison.OrdinalIgnoreCase) && Path.GetFileName(SourceName).IndexOf("BinaryConfig", StringComparison.OrdinalIgnoreCase) == -1;
482     Если (IniKeyDenyList != null || IniSectionDenyList != null || IniSectionAllowList != null) && bIsNotBinaryConfigIni
484       Вызывает FilterIniFile(SourceName, TargetName, IniKeyDenyList, IniSectionDenyList, IniSectionAllowList)
486       Записывает в bSkipSizeCheck значение true
488     Иначе
488       Если OverrideCopyHandler != null && OverrideCopyHandler.Invoke(Logger, SourceName, TargetName)
491         Записывает в bSkipSizeCheck значение true
494       Иначе
495         Если File.Exists(SourceName)
497           Вызывает File.Copy(SourceName, TargetName, overwrite: true)
498           Если !OperatingSystem.IsWindows()
501             Вызывает File.SetUnixFileMode(TargetName, File.GetUnixFileMode(SourceName))
505         Иначе
506           Вызывает Logger.LogInformation("Skip copying file {SourceName} because it doesn't exist.", SourceName)
509     Записывает в Retry значение !File.Exists(TargetName)
510     Если !Retry
512       Объявляет — FileInfo SourceInfo = new FileInfo(SourceName);
513       Объявляет — FileInfo TargetInfo = new FileInfo(TargetName);
515       Если SourceInfo.Attributes.HasFlag(FileAttributes.ReparsePoint)
517         Если SourceInfo.ResolveLinkTarget(true) is FileInfo ResolvedInfo && ResolvedInfo != null
519           Записывает в SourceInfo значение ResolvedInfo
523       Если !bSkipSizeCheck && SourceInfo.Length != TargetInfo.Length
525         Вызывает Logger.LogInformation("Size mismatch {SourceName} = {SourceLength} to {TargetName} = {TargetLength}", SourceName, SourceInfo.Length, TargetName, TargetInfo.Length)
526         Записывает в Retry значение true
530       Если !((SourceInfo.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds < 2 && (SourceInfo.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds > -2)
533         Вызывает Thread.Sleep(2000)
534         Вызывает SourceInfo.Refresh()
535         Вызывает TargetInfo.Refresh()
536         Если !((SourceInfo.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds < 2 && (SourceInfo.LastWriteTimeUtc - TargetInfo.LastWriteTimeUtc).TotalSeconds > -2)
538           Вызывает Logger.LogInformation("Date mismatch {SourceName} = {SourceTime} to {TargetName} = {TargetTime}", SourceName, SourceInfo.LastWriteTimeUtc, TargetName, TargetInfo.LastWriteTimeUtc)
539           Записывает в Retry значение true
544     Обработчик исключения — catch (Exception Ex)
546       Вызывает Logger.LogInformation("SafeCopyFile Exception was {Ex}", LogUtils.FormatException(Ex))
547       Записывает в Retry значение true
550   Если Retry
552     Если Attempts + 1 < MaxAttempts
554       Вызывает Logger.LogInformation("Failed to copy {SourceName} to {TargetName}, deleting, waiting 10s and retrying.", SourceName, TargetName)
555       Если File.Exists(TargetName)
557         Вызывает SafeDeleteFile(TargetName)
559       Вызывает Thread.Sleep(10000)
562     Иначе
563       Вызывает Logger.LogError("Failed to copy {SourceName} to {TargetName}", SourceName, TargetName)
565     Записывает в Result значение false
471 Условие продолжения — Result == false && ++Attempts < MaxAttempts
570 Возвращает Result
```

<a id="sym-4409"></a>

## SafeReadAllLines

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 579 · method

```
SafeReadAllLines(string Filename)
```

AST · строки 579–593

```
581 Вызывает Logger.LogDebug("SafeReadAllLines {Filename}", Filename)
582 Объявляет — string[] Result = null;
583 Защищённый блок — try
585   Записывает в Result значение File.ReadAllLines(Filename)
587   Обработчик исключения — catch (Exception Ex)
589     Вызывает Logger.LogWarning("Failed to load {Filename}", Filename)
590     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
592 Возвращает Result
```

<a id="sym-4410"></a>

## SafeReadAllText

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 600 · method

```
SafeReadAllText(string Filename)
```

AST · строки 600–614

```
602 Вызывает Logger.LogDebug("SafeReadAllLines {Filename}", Filename)
603 Объявляет — string Result = null;
604 Защищённый блок — try
606   Записывает в Result значение File.ReadAllText(Filename)
608   Обработчик исключения — catch (Exception Ex)
610     Вызывает Logger.LogWarning("Failed to load {Filename}", Filename)
611     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
613 Возвращает Result
```

<a id="sym-4411"></a>

## FindFiles

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 624 · method

```
FindFiles(string Path, string SearchPattern, bool Recursive, bool bQuiet = false)
```

AST · строки 624–660

```
626 Если !bQuiet
628   Вызывает Logger.LogDebug("FindFiles {Path} {SearchPattern} {Recursive}", Path, SearchPattern, Recursive)
636 Если BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Linux
638   Возвращает Directory.GetFiles(Path, SearchPattern, Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly)
641 Иначе
642   Объявляет — List<string> FileNames = new List<string>();
643   Объявляет — DirectoryInfo DirInfo = new DirectoryInfo(Path);
644   Перебор — foreach( FileInfo File in DirInfo.EnumerateFiles(SearchPattern, Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly))
646     Если File.Attributes.HasFlag(FileAttributes.ReparsePoint)
648       Если !bQuiet
650         Вызывает Logger.LogWarning("Ignoring symlink {Path}", File.FullName)
652       Переходит к следующей итерации — continue;
655     Вызывает FileNames.Add(File.FullName)
658   Возвращает FileNames.ToArray()
```

<a id="sym-4412"></a>

## FindDirectories

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 670 · method

```
FindDirectories(string Path, string SearchPattern, bool Recursive, bool bQuiet = false)
```

AST · строки 670–677

```
672 Если !bQuiet
674   Вызывает Logger.LogDebug("FindDirectories {Path} {SearchPattern} {Recursive}", Path, SearchPattern, Recursive)
676 Возвращает Directory.GetDirectories(Path, SearchPattern, Recursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly)
```

<a id="sym-4413"></a>

## SafeFindFiles

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 687 · method

```
SafeFindFiles(string Path, string SearchPattern, bool Recursive, bool bQuiet = false)
```

AST · строки 687–704

```
689 Если !bQuiet
691   Вызывает Logger.LogDebug("SafeFindFiles {Path} {SearchPattern} {Recursive}", Path, SearchPattern, Recursive)
693 Объявляет — string[] Files = null;
694 Защищённый блок — try
696   Записывает в Files значение FindFiles(Path, SearchPattern, Recursive, bQuiet)
698   Обработчик исключения — catch (Exception Ex)
700     Вызывает Logger.LogWarning("Unable to Find Files in {Path}", Path)
701     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
703 Возвращает Files
```

<a id="sym-4414"></a>

## SafeFindDirectories

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 714 · method

```
SafeFindDirectories(string Path, string SearchPattern, bool Recursive, bool bQuiet = false)
```

AST · строки 714–731

```
716 Если !bQuiet
718   Вызывает Logger.LogDebug("SafeFindDirectories {Path} {SearchPattern} {Recursive}", Path, SearchPattern, Recursive)
720 Объявляет — string[] Directories = null;
721 Защищённый блок — try
723   Записывает в Directories значение FindDirectories(Path, SearchPattern, Recursive, bQuiet)
725   Обработчик исключения — catch (Exception Ex)
727     Вызывает Logger.LogWarning("Unable to Find Directories in {Path}", Path)
728     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
730 Возвращает Directories
```

<a id="sym-4415"></a>

## SafeFileExists

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 739 · method

```
SafeFileExists(string Path, bool bQuiet = false)
```

AST · строки 739–756

```
741 Объявляет — bool Result = false;
742 Защищённый блок — try
744   Записывает в Result значение File.Exists(Path)
745   Если !bQuiet
747     Вызывает Logger.LogDebug("SafeFileExists {Path}={Result}", Path, Result)
750   Обработчик исключения — catch (Exception Ex)
752     Вызывает Logger.LogWarning("Unable to check if file {Path} exists.", Path)
753     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
755 Возвращает Result
```

<a id="sym-4416"></a>

## SafeDirectoryExists

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 765 · method

```
SafeDirectoryExists(string Path, bool bQuiet = false)
```

AST · строки 765–782

```
767 Объявляет — bool Result = false;
768 Защищённый блок — try
770   Записывает в Result значение Directory.Exists(Path)
771   Если !bQuiet
773     Вызывает Logger.LogDebug("SafeDirectoryExists {Path}={Result}", Path, Result)
776   Обработчик исключения — catch (Exception Ex)
778     Вызывает Logger.LogWarning("Unable to check if directory {Path} exists.", Path)
779     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
781 Возвращает Result
```

<a id="sym-4417"></a>

## SafeWriteAllLines

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 790 · method

```
SafeWriteAllLines(string Path, string[] Text)
```

AST · строки 790–805

```
792 Вызывает Logger.LogDebug("SafeWriteAllLines {Path}", Path)
793 Объявляет — bool Result = false;
794 Защищённый блок — try
796   Вызывает File.WriteAllLines(Path, Text)
797   Записывает в Result значение true
799   Обработчик исключения — catch (Exception Ex)
801     Вызывает Logger.LogWarning("Unable to write text to {Path}", Path)
802     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
804 Возвращает Result
```

<a id="sym-4418"></a>

## SafeWriteAllText

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 813 · method

```
SafeWriteAllText(string Path, string Text)
```

AST · строки 813–828

```
815 Вызывает Logger.LogDebug("SafeWriteAllText {Path}", Path)
816 Объявляет — bool Result = false;
817 Защищённый блок — try
819   Вызывает File.WriteAllText(Path, Text)
820   Записывает в Result значение true
822   Обработчик исключения — catch (Exception Ex)
824     Вызывает Logger.LogWarning("Unable to write text to {Path}", Path)
825     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
827 Возвращает Result
```

<a id="sym-4419"></a>

## SafeWriteAllBytes

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 836 · method

```
SafeWriteAllBytes(string Path, byte[] Bytes)
```

AST · строки 836–851

```
838 Вызывает Logger.LogDebug("SafeWriteAllBytes {Path}", Path)
839 Объявляет — bool Result = false;
840 Защищённый блок — try
842   Вызывает File.WriteAllBytes(Path, Bytes)
843   Записывает в Result значение true
845   Обработчик исключения — catch (Exception Ex)
847     Вызывает Logger.LogWarning("Unable to write text to {Path}", Path)
848     Вызывает Logger.LogWarning(Ex, "{Text}", LogUtils.FormatException(Ex))
850 Возвращает Result
```

<a id="sym-4420"></a>

## Robust_CopyFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 853 · method

```
Robust_CopyFile(string InputFileName, string OutputFileName)
```

AST · строки 853–876

```
855 Если OutputFileName.StartsWith("/Volumes/")
857   Объявляет — int Retry = 0;
858   Объявляет — int NumRetries = 60;
859   Объявляет — bool bCopied = false;
860   Цикл с условием — while (!bCopied && Retry < NumRetries)
862     Если Retry > 0
865       Вызывает Logger.LogInformation("*** Mac temp storage retry {OutputFileName}", OutputFileName)
866       Вызывает System.Threading.Thread.Sleep(1000)
868     Записывает в bCopied значение CommandUtils.CopyFile_NoExceptions(InputFileName, OutputFileName, true)
869     Операция — Retry++
873 Иначе
874   Вызывает CommandUtils.CopyFile(InputFileName, OutputFileName)
```

<a id="sym-4421"></a>

## Robust_FileExists

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 878 · method

```
Robust_FileExists(string Filename, string Message)
```

AST · строки 878–881

```
880 Вызывает Robust_FileExists(false, Filename, Message)
```

<a id="sym-4422"></a>

## Robust_FileExists

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 883 · method

```
Robust_FileExists(bool bQuiet, string Filename, string Message)
```

AST · строки 883–906

```
885 Если !CommandUtils.FileExists_NoExceptions(bQuiet, Filename)
887   Объявляет — bool bFound = false;
889   Если Filename.StartsWith("/Volumes/")
891     Объявляет — int Retry = 0;
892     Цикл с условием — while (!bFound && Retry < 60)
895       Вызывает Logger.LogInformation("*** Mac temp storage retry {Filename}", Filename)
896       Вызывает System.Threading.Thread.Sleep(10000)
897       Записывает в bFound значение CommandUtils.FileExists_NoExceptions(bQuiet, Filename)
898       Операция — Retry++
901   Если !bFound
903     Выбрасывает исключение — throw new AutomationException(Message, Filename);
```

<a id="sym-4423"></a>

## Robust_DirectoryExists_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 908 · method

```
Robust_DirectoryExists_NoExceptions(string Directoryname, string Message)
```

AST · строки 908–932

```
910 Объявляет — bool bFound = false;
911 Если !CommandUtils.DirectoryExists_NoExceptions(Directoryname)
914   Если Directoryname.StartsWith("/Volumes/")
916     Объявляет — int Retry = 0;
917     Цикл с условием — while (!bFound && Retry < 60)
920       Вызывает Logger.LogInformation("*** Mac temp storage retry {Directoryname}", Directoryname)
921       Вызывает System.Threading.Thread.Sleep(10000)
922       Записывает в bFound значение CommandUtils.DirectoryExists_NoExceptions(Directoryname)
923       Операция — Retry++
928 Иначе
929   Записывает в bFound значение true
931 Возвращает bFound
```

<a id="sym-4424"></a>

## Robust_DirectoryExistsAndIsWritable_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 934 · method

```
Robust_DirectoryExistsAndIsWritable_NoExceptions(string Directoryname)
```

AST · строки 934–963

```
936 Объявляет — bool bFound = false;
937 Если !CommandUtils.DirectoryExistsAndIsWritable_NoExceptions(Directoryname)
940   Если Directoryname.StartsWith("/Volumes/")
942     Объявляет — int Retry = 0;
943     Объявляет — int NumRetries = 60;
944     Если !Directoryname.Contains("UE")
946       Записывает в NumRetries значение 2
948     Цикл с условием — while (!bFound && Retry < NumRetries)
951       Вызывает Logger.LogInformation("*** Mac temp storage retry {Directoryname}", Directoryname)
952       Вызывает System.Threading.Thread.Sleep(1000)
953       Записывает в bFound значение CommandUtils.DirectoryExistsAndIsWritable_NoExceptions(Directoryname)
954       Операция — Retry++
959 Иначе
960   Записывает в bFound значение true
962 Возвращает bFound
```

<a id="sym-4425"></a>

## TryResolveMappedNetworkPath

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 972 · method

```
TryResolveMappedNetworkPath( string InPath, out string UNCPath )
```

AST · строки 972–1020

```
974 Записывает в UNCPath значение ""
977 Если HostPlatform.Current.HostEditorPlatform != UnrealTargetPlatform.Win64
979   Возвращает false
983 Если InPath.StartsWith("\\\\")
985   Записывает в UNCPath значение InPath
986   Возвращает true
990 Если !Path.IsPathRooted(InPath)
992   Возвращает false
996 Защищённый блок — try
998   Объявляет — DriveInfo Drive = new(InPath);
999   Если Drive.DriveType == DriveType.Network
1001     Если OperatingSystem.IsWindows()
1003       Область использования — using (ManagementObject ManObj = new($"Win32_LogicalDisk='{Drive.Name.TrimEnd(Path.DirectorySeparatorChar)}'")) // Win32_LogicalDisk='X:'
1005         Объявляет — string UNCRoot = ManObj["ProviderName"].ToString();
1006         Объявляет — string SharedPathFragment = InPath.Replace(Drive.Name, "", StringComparison.InvariantCultureIgnoreCase);
1008         Записывает в UNCPath значение Path.Combine(UNCRoot, SharedPathFragment)
1009         Возвращает true
1014   Обработчик исключения — catch
1019 Возвращает false
```

<a id="sym-4426"></a>

## EnumerateLines

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1028 · method

```
EnumerateLines(this string Str)
```

AST · строки 1028–1044

```
1030 Если Str == null
1032   Передаёт управление итератору — yield break;
1035 Область использования — using (StringReader Reader = new StringReader(Str))
1037   Объявляет — string line = Reader.ReadLine();
1038   Цикл с условием — while (line != null)
1040     Передаёт управление итератору — yield return line;
1041     Записывает в line значение Reader.ReadLine()
```

<a id="sym-4427"></a>

## IsDnsEligible

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1056 · method

```
IsDnsEligible(System.Net.NetworkInformation.IPAddressInformation AddressInformation)
```

AST · строки 1056–1060

```
1058 Объявляет — byte[] AddressBytes = AddressInformation.Address.GetAddressBytes();
1059 Возвращает !(AddressBytes[0] == 169 && AddressBytes[1] == 254)
```

<a id="sym-4428"></a>

## ReadVersionFromFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1096 · method

```
ReadVersionFromFile(string Filename)
```

AST · строки 1096–1123

```
1098 Объявляет — Regex regex = new Regex(@"#define.+_(?<Type>MAJOR|MINOR|PATCH)_VERSION\s+(?<Value>.+)", RegexOptions.ExplicitCapture | RegexOptions.IgnoreCase);
1099 Объявляет — Dictionary<string, int> foundElements = new Dictionary<string, int>(3);
1100 Перебор — foreach (var line in File.ReadLines(Filename))
1102   Защищённый блок — try
1104     Объявляет — Match match = regex.Match(line);
1105     Если match.Success
1107       Вызывает foundElements.Add(match.Groups["Type"].Value, int.Parse(match.Groups["Value"].Value))
1110     Обработчик исключения — catch (Exception ex)
1112       Выбрасывает исключение — throw new AutomationException(ex, "Failed to parse line {0} in version file {1}", line, Filename);
1117 Если foundElements.Keys.Intersect(new[] { "MAJOR", "MINOR", "PATCH" }).Count() != 3
1119   Выбрасывает исключение — throw new AutomationException("Failed to find MAJOR, MINOR, and PATCH fields from version file {0}", Filename);
1121 Вызывает Logger.LogInformation("Read {Arg0}.{Arg1}.{Arg2} from {Filename}", foundElements["MAJOR"], foundElements["MINOR"], foundElements["PATCH"], Filename)
1122 Возвращает new Version(foundElements["MAJOR"], foundElements["MINOR"], foundElements["PATCH"])
```

<a id="sym-4429"></a>

## FEngineVersionSupport

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1131 · method

```
FEngineVersionSupport(Version InVersion, int InChangelist = -1, string InBranchName = null)
```

Границы Ctags · строки 1131–1150

```
1133 Записывает в Version значение InVersion
1134 Если InChangelist <= 0
1136   Записывает в Changelist значение CommandUtils.P4Enabled ? CommandUtils.P4Env.Changelist : 0
1139 Иначе
1140   Записывает в Changelist значение InChangelist
1142 Если String.IsNullOrEmpty(InBranchName)
1144   Записывает в BranchName значение CommandUtils.P4Enabled ? CommandUtils.EscapePath(CommandUtils.P4Env.Branch) : "UnknownBranch"
1147 Иначе
1148   Записывает в BranchName значение InBranchName
```

<a id="sym-4430"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1159 · method

```
ToString()
```

AST · строки 1159–1167

```
1161 Возвращает String.Format("{0}.{1}.{2}-{3}+{4}", Version.Major, Version.Minor, Version.Build, Changelist.ToString("0000000"), BranchName)
```

<a id="sym-4431"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1169 · method

```
Equals(object obj)
```

AST · строки 1169–1175

```
1171 Объявляет — FEngineVersionSupport that = obj as FEngineVersionSupport;
1172 Если that == null
1173   Возвращает false
1174 Возвращает this.ToString() == that.ToString()
```

<a id="sym-4432"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1177 · method

```
GetHashCode()
```

AST · строки 1177–1180

```
1179 Возвращает this.ToString().GetHashCode()
```

<a id="sym-4433"></a>

## FromVersionFile

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1188 · method

```
FromVersionFile(string Filename, int InChangelist = -1, string InBranchName = null)
```

AST · строки 1188–1191

```
1190 Возвращает new FEngineVersionSupport(ReadVersionFromFile(Filename), InChangelist, InBranchName)
```

<a id="sym-4434"></a>

## FromString

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1199 · method

```
FromString(string versionString, bool bAllowNoVersion = false)
```

AST · строки 1199–1231

```
1201 Защищённый блок — try
1203   Если bAllowNoVersion && versionString.StartsWith("++")
1207     Объявляет — var clSplit = versionString.Split(new string[] { "-CL-" }, 2, StringSplitOptions.None);
1208     Объявляет — var dashSplit = clSplit[1].Split(new[] { '-' }, 2);
1209     Объявляет — var changelist = int.Parse(dashSplit[0]);
1210     Объявляет — var branchName = clSplit[0];
1211     Возвращает new FEngineVersionSupport(new Version(0, 0, 0), changelist, branchName)
1214   Иначе
1216     Объявляет — var dotSplit = versionString.Split(new[] { '.' }, 3);
1217     Объявляет — var dashSplit = dotSplit[2].Split(new[] { '-' }, 2);
1218     Объявляет — var plusSplit = dashSplit[1].Split(new[] { '+' }, 2);
1219     Объявляет — var major = int.Parse(dotSplit[0]);
1220     Объявляет — var minor = int.Parse(dotSplit[1]);
1221     Объявляет — var patch = int.Parse(dashSplit[0]);
1222     Объявляет — var changelist = int.Parse(plusSplit[0]);
1223     Объявляет — var branchName = plusSplit[1];
1224     Возвращает new FEngineVersionSupport(new Version(major, minor, patch), changelist, branchName)
1227   Обработчик исключения — catch (Exception ex)
1229     Выбрасывает исключение — throw new AutomationException(ex, "Failed to parse {0} as an FEngineVersion compatible string", versionString);
```

<a id="sym-4435"></a>

## VersionFileUpdater

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1242 · method

```
VersionFileUpdater(FileReference Filename)
```

Границы Ctags · строки 1242–1252

```
1244 Записывает в MyFile значение new FileInfo(Filename.FullName)
1245 Записывает в OriginalLines значение new List<string>(InternalUtils.SafeReadAllLines(Filename.FullName))
1246 Записывает в Lines значение new List<string>(OriginalLines)
1248 Если CommandUtils.IsNullOrEmpty(Lines)
1250   Выбрасывает исключение — throw new AutomationException("Version file {0} was empty or not found!", Filename);
```

<a id="sym-4436"></a>

## ReplaceLine

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1260 · method

```
ReplaceLine(string Prefix, string Suffix, int OccurenceIdx = 0)
```

AST · строки 1260–1281

```
1262 Объявляет — int MatchIdx = 0;
1263 Цикл — for(int LineIdx = 0; LineIdx < Lines.Count; LineIdx++)
1265   Объявляет — int LineOffset = 0;
1266   Если MatchCppTokens(Lines[LineIdx], ref LineOffset, Prefix)
1268     Если OccurenceIdx == MatchIdx
1270       Цикл с условием — while(LineOffset < Lines[LineIdx].Length && Char.IsWhiteSpace(Lines[LineIdx][LineOffset]))
1272         Операция — LineOffset++
1274       Записывает в Lines[LineIdx] значение Lines[LineIdx].Substring(0, LineOffset) + Suffix
1275       Завершает вызов без значения
1277     Операция — MatchIdx++
1280 Выбрасывает исключение — throw new AutomationException("Unable to find line {0} in {1}", Prefix, MyFile.FullName);
```

<a id="sym-4437"></a>

## MatchCppTokens

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1290 · method

```
MatchCppTokens(string Line, ref int LineOffset, string Other)
```

AST · строки 1290–1309

```
1292 Объявляет — int OtherOffset = 0;
1293 Цикл — for(;;)
1296   Объявляет — string OtherToken = ReadCppToken(Other, ref OtherOffset);
1297   Если OtherToken == null
1299     Возвращает true
1303   Объявляет — string LineToken = ReadCppToken(Line, ref LineOffset);
1304   Если LineToken != OtherToken
1306     Возвращает false
```

<a id="sym-4438"></a>

## ReadCppToken

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1317 · method

```
ReadCppToken(string Line, ref int Offset)
```

AST · строки 1317–1344

```
1320 Цикл с условием — while(Offset < Line.Length && Char.IsWhiteSpace(Line[Offset]))
1322   Операция — Offset++
1324 Если Offset == Line.Length
1326   Возвращает null
1330 Объявляет — int StartOffset = Offset++;
1331 Если Char.IsLetterOrDigit(Line[StartOffset])
1333   Цикл с условием — while(Offset < Line.Length)
1335     Объявляет — char Character = Line[Offset];
1336     Если !Char.IsLetterOrDigit(Character) && Character != '_'
1338       Выходит из ближайшего цикла или switch — break;
1340     Операция — Offset++
1343 Возвращает Line.Substring(StartOffset, Offset - StartOffset)
```

<a id="sym-4439"></a>

## Commit

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1349 · method

```
Commit()
```

AST · строки 1349–1374

```
1351 Объявляет — bool bDifferent = Lines.Count != OriginalLines.Count;
1353 Если !bDifferent
1355   Цикл — for (int i = 0; i < Lines.Count; ++i)
1357     Если Lines[i] != OriginalLines[i]
1359       Записывает в bDifferent значение true
1360       Выходит из ближайшего цикла или switch — break;
1365 Если bDifferent
1367   Вызывает MakeFileWriteable(MyFile.FullName)
1368   Если !InternalUtils.SafeWriteAllLines(MyFile.FullName, Lines.ToArray())
1370     Выбрасывает исключение — throw new AutomationException("Unable to update version info in {0}", MyFile.FullName);
1372   Записывает в OriginalLines значение Lines
```

<a id="sym-4440"></a>

## MakeFileWriteable

Source/Programs/AutomationTool/AutomationUtils/Utils.cs, строка 1382 · method

```
MakeFileWriteable(string FileName, bool bForce = false)
```

AST · строки 1382–1403

```
1384 Если CommandUtils.IsReadOnly(FileName)
1386   Если CommandUtils.P4Enabled && !CommandUtils.IsBuildMachine
1388     Вызывает CommandUtils.P4.Sync(String.Format("\"{0}#0\"", FileName), false, false)
1391   Если CommandUtils.FileExists_NoExceptions(FileName) && CommandUtils.IsReadOnly(FileName)
1393     Если bForce
1395       Вызывает CommandUtils.SetFileAttributes(FileName, ReadOnly: false)
1398     Иначе
1399       Выбрасывает исключение — throw new AutomationException("Cannot write to {0}; file is read-only", FileName);
```

<a id="sym-4441"></a>

## GetFrameworkMsbuildExe

Source/Programs/AutomationTool/AutomationUtils/WindowsHostPlatform.cs, строка 18 · method

```
GetFrameworkMsbuildExe()
```

AST · строки 18–50

```
20 Если string.IsNullOrEmpty(CachedFrameworkMsbuildTool)
22   Защищённый блок — try
25     Объявляет — FileReference msbuild = new(WindowsExports.GetMSBuildToolPath());
26     Если msbuild != null && FileReference.Exists(msbuild)
28       Записывает в CachedFrameworkMsbuildTool значение msbuild.FullName
29       Вызывает Logger.LogInformation("Using {MsBuild}", CachedFrameworkMsbuildTool)
30       Возвращает CachedFrameworkMsbuildTool
33     Обработчик исключения — catch (BuildException)
37   Объявляет — FileReference dotnet = FileReference.FromString(CommandUtils.WhichApp("dotnet"));
38   Если dotnet != null && FileReference.Exists(dotnet)
40     Вызывает Logger.LogInformation("Using {DotNet}", dotnet.FullName)
41     Записывает в CachedFrameworkMsbuildTool значение "dotnet msbuild"
44   Иначе
45     Выбрасывает исключение — throw new BuildException("Unable to find installation of MSBuild.");
49 Возвращает CachedFrameworkMsbuildTool
```

<a id="sym-4442"></a>

## GetUnrealExePath

Source/Programs/AutomationTool/AutomationUtils/WindowsHostPlatform.cs, строка 57 · method

```
GetUnrealExePath(string UnrealExe)
```

AST · строки 57–67

```
59 Если Path.IsPathRooted(UnrealExe)
61   Возвращает CommandUtils.CombinePaths(UnrealExe)
64 Иначе
65   Возвращает CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, RelativeBinariesFolder, UnrealExe)
```

<a id="sym-4443"></a>

## CreateProcess

Source/Programs/AutomationTool/AutomationUtils/WindowsHostPlatform.cs, строка 79 · method

```
CreateProcess(string AppName)
```

AST · строки 79–83

```
81 Объявляет — Process NewProcess = new Process();
82 Возвращает NewProcess
```

<a id="sym-4444"></a>

## SetupOptionsForRun

Source/Programs/AutomationTool/AutomationUtils/WindowsHostPlatform.cs, строка 85 · method

```
SetupOptionsForRun(ref string AppName, ref CommandUtils.ERunOptions Options, ref string CommandLine)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-4445"></a>

## SetConsoleCtrlHandler

Source/Programs/AutomationTool/AutomationUtils/WindowsHostPlatform.cs, строка 89 · method

```
SetConsoleCtrlHandler(ProcessManager.CtrlHandlerDelegate Handler)
```

AST · строки 89–92

```
91 Вызывает ProcessManager.SetConsoleCtrlHandler(Handler, true)
```

<a id="sym-4446"></a>

## GetHttpHostNameAndPortString

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 58 · method

```
GetHttpHostNameAndPortString()
```

AST · строки 58–61

```
60 Возвращает UsingUnixSocket ? "unixsocket" : $"{HostName}:{HostPort}"
```

<a id="sym-4447"></a>

## InitializeFromHostNameAndPort

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 68 · method

```
InitializeFromHostNameAndPort(string SocketHostNameAndPort)
```

AST · строки 68–72

```
70 Вызывает SplitHostNameAndPort(SocketHostNameAndPort, out string LocalSocketHostName, out int LocalHostPort)
71 Вызывает InitializeHostNameInternal(LocalSocketHostName, LocalHostPort)
```

<a id="sym-4448"></a>

## InitializeFromHostNameAndPort

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 74 · method

```
InitializeFromHostNameAndPort(string InSocketHostName, int InHostPort)
```

AST · строки 74–77

```
76 Вызывает InitializeHostNameInternal(InSocketHostName, InHostPort)
```

<a id="sym-4449"></a>

## InitializeFromHostName

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 79 · method

```
InitializeFromHostName(string InSocketHostName)
```

AST · строки 79–82

```
81 Вызывает InitializeHostNameInternal(InSocketHostName, DefaultPort)
```

<a id="sym-4450"></a>

## ReadFromContextFile

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 84 · method

```
ReadFromContextFile(FileReference ContextFile)
```

AST · строки 84–99

```
86 Если !FileReference.Exists(ContextFile)
88   Возвращает null
91 Объявляет — string ContextData = FileReference.ReadAllText(ContextFile);
92 Объявляет — JsonSerializerOptions JsonOptions = ZenUtils.GetDefaultJsonSerializerOptions();
93 Объявляет — ZenRunContext Ret = JsonSerializer.Deserialize<ZenRunContext>(ContextData, JsonOptions);
94 Если Ret != null
96   Вызывает Ret.InitializeInstanceData()
98 Возвращает Ret
```

<a id="sym-4451"></a>

## DiscoverServerContext

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 101 · method

```
DiscoverServerContext()
```

AST · строки 101–110

```
103 Объявляет — FileReference ContextFile = new (ZenUtils.GetZenRunContextFile());
104 Если !FileReference.Exists(ContextFile)
106   Возвращает null
109 Возвращает ReadFromContextFile(ContextFile)
```

<a id="sym-4452"></a>

## InitializeInstanceData

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 112 · method

```
InitializeInstanceData()
```

AST · строки 112–156

```
114 Объявляет — string LockFilePath = Path.Combine(DataPath, ".lock");
115 Объявляет — FileReference LockFile = new(LockFilePath);
116 Если !FileReference.Exists(LockFile)
118   Завершает вызов без значения
121 Объявляет — byte[] CbObjectData;
122 Защищённый блок — try
124   Область использования — using(FileStream Stream = File.Open(LockFilePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
126     Записывает в CbObjectData значение new byte[Stream.Length]
127     Вызывает Stream.ReadExactly(CbObjectData)
130   Обработчик исключения — catch(IOException)
132     Завершает вызов без значения
135 Если CbObjectData == null
137   Завершает вызов без значения
140 Объявляет — CbObject LockObject = new CbObject(CbObjectData);
141 Объявляет — int PID = LockObject["pid"].AsInt32();
142 Объявляет — int ServerPort = LockObject["port"].AsInt32();
144 Объявляет — bool ServerIsValid = PID > 0 && (ServerPort > 0 && ServerPort <= 0xffff);
145 Если ServerIsValid
147   Объявляет — string ServerHostName = "localhost";
148   Вызывает InitializeHostNameInternal(ServerHostName, ServerPort)
151 Иначе
152   Записывает в HostName значение string.Empty
153   Записывает в HostPort значение 0
154   Записывает в IsValid значение false
```

<a id="sym-4453"></a>

## InitializeHostNameInternal

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 158 · method

```
InitializeHostNameInternal(string InHostName, int InHostPort)
```

AST · строки 158–172

```
160 Записывает в HostName значение InHostName
161 Записывает в HostPort значение InHostPort
162 Записывает в IsValid значение true
163 Записывает в UsingUnixSocket значение IsUnixSocketPath(HostName)
164 Если UsingUnixSocket
166   Если HostPort > 0 && HostPort != DefaultPort
168     Вызывает Logger.LogWarning($"HostPort={HostPort} was unexpectedly provided when using a UnixSocket. UnixSockets communicate with a file and do not need a port. Ignoring the port.")
170   Записывает в HostPort значение 0
```

<a id="sym-4454"></a>

## CreateHttpClientInternal

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 179 · method

```
CreateHttpClientInternal()
```

AST · строки 179–186

```
181 Если !UsingUnixSocket
183   Возвращает new HttpClient()
185 Возвращает CreateUnixSocketHttpClient(HostName)
```

<a id="sym-4455"></a>

## CreateHttpClient

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 193 · method

```
CreateHttpClient(string InSocketHostName)
```

AST · строки 193–200

```
195 Если !IsUnixSocketPath(InSocketHostName)
197   Возвращает new HttpClient()
199 Возвращает CreateUnixSocketHttpClient(InSocketHostName)
```

<a id="sym-4456"></a>

## CreateUnixSocketHttpClient

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 207 · method

```
CreateUnixSocketHttpClient(string UnixSocketPath)
```

AST · строки 207–219

```
209 Объявляет — SocketsHttpHandler SocketsHandler = new SocketsHttpHandler { ConnectCallback = async (Context, Token) => { Socket Socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.IP); UnixDomainSocketEndPoint EndPoint = new UnixDomainSocketEndPoint(UnixSocketPath); await Socket.ConnectAsync(EndPoint); return new NetworkStream(Socket, ownsSocket: true); } };
218 Возвращает new HttpClient(SocketsHandler)
```

<a id="sym-4457"></a>

## SplitHostNameAndPort

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 229 · method

```
SplitHostNameAndPort(string HostNameAndPort, out string OutHostName, out int OutHostPort)
```

AST · строки 229–252

```
231 Записывает в HostNameAndPort значение HostNameAndPort.Trim()
232 Объявляет — string[] Parts = HostNameAndPort.Split(':');
234 Если Parts.Length >= 2
236   Объявляет — int PortIndex = Parts.Length - 1;
237   Если !int.TryParse(Parts[PortIndex], out OutHostPort)
239     Записывает в OutHostName значение HostNameAndPort
240     Записывает в OutHostPort значение DefaultPort
243   Иначе
244     Записывает в OutHostName значение string.Join(':', Parts.Take(PortIndex))
248 Иначе
249   Записывает в OutHostName значение HostNameAndPort
250   Записывает в OutHostPort значение DefaultPort
```

<a id="sym-4458"></a>

## GetRobustHostNameAndPortStrings

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 265 · method

```
GetRobustHostNameAndPortStrings(string InHostName, int InHostPort, out string SocketHostNameAndPort, out string HttpHostNameAndPort)
```

AST · строки 265–287

```
268 Если IsUnixSocketPath(InHostName)
270   Если InHostPort > 0 && InHostPort != DefaultPort
272     Вызывает Logger.LogWarning($"HostPort={InHostPort} was unexpectedly provided when using a UnixSocket HostName=\"{InHostName}\". " + "UnixSockets communicate with a file and do not need a port. Ignoring the port.")
275   Записывает в SocketHostNameAndPort значение InHostName
276   Записывает в HttpHostNameAndPort значение "unixsocket"
279 Иначе
280   Записывает в SocketHostNameAndPort значение InHostName
281   Если InHostPort > 0
283     Обновляет SocketHostNameAndPort операцией += с ":" + InHostPort
285   Записывает в HttpHostNameAndPort значение SocketHostNameAndPort
```

<a id="sym-4459"></a>

## IsUnixSocketPath

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 293 · method

```
IsUnixSocketPath(string InHostName)
```

AST · строки 293–296

```
295 Возвращает InHostName.EndsWith(".sock")
```

<a id="sym-4460"></a>

## IsServiceRunning

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 302 · method

```
IsServiceRunning()
```

AST · строки 302–330

```
304 Если !IsValid
306   Возвращает false
309 Объявляет — string Uri = string.Format("http://{0}/health/ready", GetHttpHostNameAndPortString());
310 Объявляет — using HttpRequestMessage Request = new HttpRequestMessage(HttpMethod.Get, Uri);
312 Объявляет — HttpResponseMessage HttpGetResult = null;
313 Объявляет — HttpClient Client = CreateHttpClientInternal();
315 Защищённый блок — try
317   Записывает в HttpGetResult значение Client.Send(Request)
319   Обработчик исключения — catch
321     Возвращает false
324 Если HttpGetResult.IsSuccessStatusCode
326   Возвращает true
329 Возвращает false
```

<a id="sym-4461"></a>

## DoesServerSupportWorkspaces

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 336 · method

```
DoesServerSupportWorkspaces()
```

AST · строки 336–344

```
338 Если CommandLineArguments.Contains("--workspaces-enabled")
340   Возвращает true
343 Возвращает false
```

<a id="sym-4462"></a>

## GetOrCreateWorkspace

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 353 · method

```
GetOrCreateWorkspace(DirectoryReference BaseDir, bool Dynamic = false)
```

AST · строки 353–384

```
355 Если !DoesServerSupportWorkspaces()
357   Возвращает null
360 Если !DirectoryReference.Exists(BaseDir)
362   Вызывает Logger.LogError("Can't create zen workspace in {0}. Directory doesn't exist", BaseDir.FullName)
365 Объявляет — ZenWorkspace Workspace = FindWorkspaceForDir(BaseDir);
366 Если Workspace != null
368   Возвращает Workspace
371 Объявляет — string Command = String.Format("workspace create {0}", BaseDir.FullName);
372 Если Dynamic
374   Обновляет Command операцией += с " --allow-share-create-from-http"
377 Если !ZenUtils.RunZenExe(Command)
379   Возвращает null
382 Записывает в Workspace значение FindWorkspaceForDir(BaseDir)
383 Возвращает Workspace
```

<a id="sym-4463"></a>

## GetOrCreateShare

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 391 · method

```
GetOrCreateShare(DirectoryReference ShareDir)
```

AST · строки 391–434

```
393 Если !DoesServerSupportWorkspaces()
395   Возвращает null
398 Если !DirectoryReference.Exists(ShareDir)
400   Вызывает Logger.LogError("Can't create zen share in {0}. Directory doesn't exist", ShareDir)
401   Возвращает null
404 Объявляет — ZenWorkspaceShare Result = FindShareForDir(ShareDir);
405 Если Result != null
407   Возвращает Result
410 Объявляет — ZenWorkspace Workspace = FindWorkspaceForDir(ShareDir);
411 Если Workspace == null
413   Вызывает Logger.LogError("Can't create zen share in {0}. No zen workspace exists for this directory", ShareDir.FullName)
414   Возвращает null
417 Объявляет — DirectoryReference WorkspaceRef = new(Workspace.root_path);
419 Если WorkspaceRef == ShareDir
421   Вызывает Logger.LogError("Can't create zen share in {0}. There already exists a workspace pointing to this directory.", ShareDir.FullName)
422   Возвращает null
425 Объявляет — string ShareRelPath = ShareDir.MakeRelativeTo(WorkspaceRef);
426 Объявляет — string Command = String.Format("workspace-share create {0} \"{1}\"", Workspace.id, ShareRelPath);
427 Если !ZenUtils.RunZenExe(Command)
429   Возвращает null
432 Записывает в Result значение FindShareForDir(ShareDir)
433 Возвращает Result
```

<a id="sym-4464"></a>

## GetWorkspaceList

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 440 · method

```
GetWorkspaceList()
```

AST · строки 440–479

```
442 Если !IsServiceRunning() || !DoesServerSupportWorkspaces()
444   Возвращает new List<ZenWorkspace>()
447 Объявляет — HttpResponseMessage HttpGetResult = null;
448 Объявляет — HttpClient Client = CreateHttpClientInternal();
449 Объявляет — string Uri = string.Format("http://{0}/ws", GetHttpHostNameAndPortString());
450 Объявляет — using HttpRequestMessage Request = new HttpRequestMessage(HttpMethod.Get, Uri);
451 Вызывает Request.Headers.Add("Accept", "application/json")
453 Защищённый блок — try
455   Записывает в HttpGetResult значение Client.Send(Request)
457   Обработчик исключения — catch
459     Возвращает new List<ZenWorkspace>()
462 Если !HttpGetResult.IsSuccessStatusCode
464   Возвращает new List<ZenWorkspace>()
467 Объявляет — Task<string> ResultContent = HttpGetResult.Content.ReadAsStringAsync();
468 Вызывает ResultContent.Wait()
470 Объявляет — JsonSerializerOptions JsonOptions = new();
471 Записывает в JsonOptions.AllowTrailingCommas значение true
472 Записывает в JsonOptions.PropertyNameCaseInsensitive значение true
473 Записывает в JsonOptions.ReadCommentHandling значение JsonCommentHandling.Skip
474 Объявляет — JsonNode WorkspaceJsonObject = JsonNode.Parse(ResultContent.Result);
475 Объявляет — JsonArray WorkspaceArray = WorkspaceJsonObject["workspaces"]!.AsArray();
476 Объявляет — List<ZenWorkspace> Result = JsonSerializer.Deserialize<List<ZenWorkspace>>(WorkspaceArray, JsonOptions);
478 Возвращает Result
```

<a id="sym-4465"></a>

## FindWorkspaceForDir

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 486 · method

```
FindWorkspaceForDir(DirectoryReference BaseDir)
```

AST · строки 486–503

```
488 Объявляет — List<ZenWorkspace> Workspaces = GetWorkspaceList();
489 Если Workspaces == null
491   Возвращает null
494 Перебор — foreach (ZenWorkspace Workspace in Workspaces)
496   Если BaseDir.IsUnderDirectory(new DirectoryReference(Workspace.root_path))
498     Возвращает Workspace
502 Возвращает null
```

<a id="sym-4466"></a>

## FindShareForDir

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 510 · method

```
FindShareForDir(DirectoryReference ShareDir)
```

AST · строки 510–528

```
512 Объявляет — ZenWorkspace Workspace = FindWorkspaceForDir(ShareDir);
513 Если Workspace == null || Workspace.shares == null
515   Возвращает null
518 Объявляет — string RelShare = ShareDir.MakeRelativeTo(new DirectoryReference(Workspace.root_path));
519 Перебор — foreach (ZenWorkspaceShare ZenShare in Workspace.shares)
521   Если ZenShare.share_path == RelShare
523     Возвращает ZenShare
527 Возвращает null
```

<a id="sym-4467"></a>

## CreateWorkspaceAndShare

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 539 · method

```
CreateWorkspaceAndShare(DirectoryReference ShareDir)
```

AST · строки 539–579

```
541 Если !DoesServerSupportWorkspaces()
543   Возвращает null
546 Если !DirectoryReference.Exists(ShareDir)
548   Вызывает Logger.LogError("Can't create workspace and share in {0}. Directory doesn't exist", ShareDir.FullName)
549   Возвращает null
552 Если ShareDir.IsRootDirectory()
554   Вызывает Logger.LogError("Can't create share in {0}. Share can't be a root directory", ShareDir)
555   Возвращает null
558 Объявляет — ZenWorkspaceShare Share = FindShareForDir(ShareDir);
559 Если Share != null
561   Возвращает Share
564 Объявляет — ZenWorkspace Workspace = GetOrCreateWorkspace(ShareDir.ParentDirectory);
565 Если Workspace == null
567   Вызывает Logger.LogError("Can't create workspace in share's parent directory {0}", ShareDir.ParentDirectory)
568   Возвращает null
571 Записывает в Share значение GetOrCreateShare(ShareDir)
572 Если Share == null
574   Вызывает Logger.LogError("Create zen share in {0} failed", ShareDir)
575   Возвращает null
578 Возвращает Share
```

<a id="sym-4468"></a>

## GetServerExecutableName

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 584 · method

```
GetServerExecutableName()
```

AST · строки 584–594

```
586 Объявляет — string ExecutableName = "zenserver";
588 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
590   Обновляет ExecutableName операцией += с ".exe"
593 Возвращает ExecutableName
```

<a id="sym-4469"></a>

## GetZenInstallPath

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 596 · method

```
GetZenInstallPath()
```

AST · строки 596–601

```
598 Объявляет — const string EpicProductIdentifier = "UnrealEngine";
599 Объявляет — string LocalAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
600 Возвращает Path.Combine(LocalAppData, EpicProductIdentifier, "Common", "Zen", "Install")
```

<a id="sym-4470"></a>

## GetZenRunContextFile

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 603 · method

```
GetZenRunContextFile()
```

AST · строки 603–606

```
605 Возвращает Path.Combine(GetZenInstallPath(), "zenserver.runcontext")
```

<a id="sym-4471"></a>

## GetZenExeLocation

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 608 · method

```
GetZenExeLocation(string ExecutableName)
```

AST · строки 608–621

```
610 Объявляет — string PathString = String.Format("{0}/Binaries/{1}/{2}{3}", Unreal.EngineDirectory, HostPlatform.Current.HostEditorPlatform.ToString(), ExecutableName, RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : "");
613 Если Path.IsPathRooted(PathString)
615   Возвращает new FileReference(PathString)
618 Иначе
619   Возвращает new FileReference(Path.Combine(CommandUtils.CmdEnv.LocalRoot, PathString))
```

<a id="sym-4472"></a>

## IsLocalZenServerRunning

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 623 · method

```
IsLocalZenServerRunning()
```

AST · строки 623–638

```
625 Объявляет — FileReference ContextFileRef = new(GetZenRunContextFile());
626 Если !FileReference.Exists(ContextFileRef)
628   Возвращает false
631 Объявляет — ZenRunContext Context = ZenRunContext.ReadFromContextFile(ContextFileRef);
632 Если Context == null
634   Возвращает false
637 Возвращает Context.IsServiceRunning()
```

<a id="sym-4473"></a>

## IsZenServerRunning

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 640 · method

```
IsZenServerRunning(string SocketHostNameAndPort)
```

AST · строки 640–645

```
642 Объявляет — ZenRunContext ZenServerContext = new ZenRunContext();
643 Вызывает ZenServerContext.InitializeFromHostNameAndPort(SocketHostNameAndPort)
644 Возвращает ZenServerContext.IsServiceRunning()
```

<a id="sym-4474"></a>

## IsZenServerRunning

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 647 · method

```
IsZenServerRunning(string SocketHostName, int HostPort)
```

AST · строки 647–652

```
649 Объявляет — ZenRunContext ZenServerContext = new ZenRunContext();
650 Вызывает ZenServerContext.InitializeFromHostNameAndPort(SocketHostName, HostPort)
651 Возвращает ZenServerContext.IsServiceRunning()
```

<a id="sym-4475"></a>

## CreateHttpClient

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 654 · method

```
CreateHttpClient(string SocketHostNameAndPort)
```

AST · строки 654–658

```
656 Вызывает ZenRunContext.SplitHostNameAndPort(SocketHostNameAndPort, out string HostName, out int HostPort)
657 Возвращает ZenRunContext.CreateHttpClient(HostName)
```

<a id="sym-4476"></a>

## GetDefaultJsonSerializerOptions

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 660 · method

```
GetDefaultJsonSerializerOptions()
```

AST · строки 660–667

```
662 Объявляет — JsonSerializerOptions Options = new();
663 Записывает в Options.AllowTrailingCommas значение true
664 Записывает в Options.PropertyNameCaseInsensitive значение true
665 Записывает в Options.ReadCommentHandling значение JsonCommentHandling.Skip
666 Возвращает Options
```

<a id="sym-4477"></a>

## ZenLaunch

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 669 · method

```
ZenLaunch(FileReference SponsorFile)
```

AST · строки 669–676

```
671 Объявляет — FileReference ZenLaunchExe = GetZenExeLocation("ZenLaunch");
673 Объявляет — string LaunchArguments = String.Format("{0} -SponsorProcessID={1}", CommandUtils.MakePathSafeToUseWithCommandLine(SponsorFile.FullName), Environment.ProcessId);
675 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, ZenLaunchExe.FullName, LaunchArguments, Options: CommandUtils.ERunOptions.Default)
```

<a id="sym-4478"></a>

## RunZenExe

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 678 · method

```
RunZenExe(string Command)
```

AST · строки 678–692

```
680 Объявляет — FileReference ZenExe = GetZenExeLocation("zen");
681 Защищённый блок — try
683   Вызывает CommandUtils.RunAndLog(ZenExe.FullName, Command)
685   Обработчик исключения — catch
687     Вызывает Log.Logger.LogError("{0} failed to run", ZenExe.FullName)
688     Возвращает false
691 Возвращает true
```

<a id="sym-4479"></a>

## ShouldSetupPakStreaming

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 694 · method

```
ShouldSetupPakStreaming(ProjectParams Params, DeploymentContext SC)
```

AST · строки 694–711

```
696 Если CommandUtils.IsBuildMachine
698   Возвращает false
701 Если !Params.UsePak(SC.StageTargetPlatform)
703   Возвращает false
706 Объявляет — ConfigHierarchy EngineConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, DirectoryReference.FromFile(Params.RawProjectPath), BuildHostPlatform.Current.Platform, SC.CustomConfig);
707 Вызывает EngineConfig.GetBool("/Script/UnrealEd.ProjectPackagingSettings", "bUseZenStore", out bool UseZenStore)
708 Вызывает EngineConfig.GetBool("/Script/UnrealEd.ProjectPackagingSettings", "bEnablePakStreaming", out bool EnablePakStreaming)
710 Возвращает UseZenStore && EnablePakStreaming
```

<a id="sym-4480"></a>

## GetUATProcessStub

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 717 · method

```
GetUATProcessStub(ManagedProcess process)
```

AST · строки 717–720

```
719 Возвращает ProcessStubs.GetOrAdd(process, p => new ZenUatProcessStub(p))
```

<a id="sym-4481"></a>

## ZenUatProcessStub

Source/Programs/AutomationTool/AutomationUtils/ZenUtils.cs, строка 723 · method

```
ZenUatProcessStub(ManagedProcess process)
```

Границы Ctags с фрагментами · строки 723–744

```
725 Вложенное определение — public void StopProcess(bool killDescendants = true)
730 Объявляет — public bool HasExited => process.HasExited;
732 Вложенное определение — public string GetProcessName()
```

<a id="sym-4482"></a>

## BgConditionException

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 24 · method

```
BgConditionException(string format, params object[] args)
```

Границы Ctags · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-4483"></a>

## BgConditionContext

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 33 · method

```
BgConditionContext(DirectoryReference RootDir)
```

Комментарий исходника

```
<summary>
Context for evaluating BuildGraph conditions
</summary>
<param name="RootDir">Root directory for resolving paths</param>
```

<a id="sym-4484"></a>

## BgCondition

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 86 · method

```
BgCondition(string text)
```

Границы Ctags · строки 86–89

```
88 Вызывает Tokenize(text, _tokens)
```

<a id="sym-4485"></a>

## EvaluateAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 97 · method

```
EvaluateAsync(string text, BgConditionContext context)
```

AST · строки 97–100

```
99 Возвращает new BgCondition(text).EvaluateAsync(context)
```

<a id="sym-4486"></a>

## EvaluateAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 107 · method

```
EvaluateAsync(BgConditionContext context)
```

AST · строки 107–123

```
109 Объявляет — bool result = true;
110 Если _tokens.Count > 1
112   Записывает в _idx значение 0
114   Объявляет — string value = await EvaluateOrAsync(context);
115   Если _tokens[_idx] != EndToken
117     Выбрасывает исключение — throw new BgConditionException("Garbage after expression: {0}", String.Join("", _tokens.Skip(_idx)));
120   Записывает в result значение CoerceToBool(value)
122 Возвращает result
```

<a id="sym-4487"></a>

## EvaluateOrAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 130 · method

```
EvaluateOrAsync(BgConditionContext context)
```

AST · строки 130–143

```
133 Объявляет — string result = await EvaluateAndAsync(context);
134 Цикл с условием — while (String.Equals(_tokens[_idx], "Or", StringComparison.OrdinalIgnoreCase))
137   Операция — _idx++
138   Объявляет — string lhs = result;
139   Объявляет — string rhs = await EvaluateAndAsync(context);
140   Записывает в result значение (CoerceToBool(lhs) | CoerceToBool(rhs)) ? "true" : "false"
142 Возвращает result
```

<a id="sym-4488"></a>

## EvaluateAndAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 150 · method

```
EvaluateAndAsync(BgConditionContext context)
```

AST · строки 150–163

```
153 Объявляет — string result = await EvaluateComparisonAsync(context);
154 Цикл с условием — while (String.Equals(_tokens[_idx], "And", StringComparison.OrdinalIgnoreCase))
157   Операция — _idx++
158   Объявляет — string lhs = result;
159   Объявляет — string rhs = await EvaluateComparisonAsync(context);
160   Записывает в result значение (CoerceToBool(lhs) & CoerceToBool(rhs)) ? "true" : "false"
162 Возвращает result
```

<a id="sym-4489"></a>

## EvaluateComparisonAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 170 · method

```
EvaluateComparisonAsync(BgConditionContext context)
```

AST · строки 170–230

```
180 Объявляет — string result = await EvaluateScalarAsync(context);
181 Если _tokens[_idx] == "=="
184   Операция — _idx++
185   Объявляет — string lhs = result;
186   Объявляет — string rhs = await EvaluateScalarAsync(context);
187   Записывает в result значение String.Equals(lhs, rhs, StringComparison.OrdinalIgnoreCase) ? "true" : "false"
189 Иначе
189   Если _tokens[_idx] == "!="
192     Операция — _idx++
193     Объявляет — string lhs = result;
194     Объявляет — string rhs = await EvaluateScalarAsync(context);
195     Записывает в result значение String.Equals(lhs, rhs, StringComparison.OrdinalIgnoreCase) ? "false" : "true"
197   Иначе
197     Если _tokens[_idx] == "<"
200       Операция — _idx++
201       Объявляет — int lhs = CoerceToInteger(result);
202       Объявляет — int rhs = CoerceToInteger(await EvaluateScalarAsync(context));
203       Записывает в result значение (lhs < rhs) ? "true" : "false"
205     Иначе
205       Если _tokens[_idx] == "<="
208         Операция — _idx++
209         Объявляет — int lhs = CoerceToInteger(result);
210         Объявляет — int rhs = CoerceToInteger(await EvaluateScalarAsync(context));
211         Записывает в result значение (lhs <= rhs) ? "true" : "false"
213       Иначе
213         Если _tokens[_idx] == ">"
216           Операция — _idx++
217           Объявляет — int lhs = CoerceToInteger(result);
218           Объявляет — int rhs = CoerceToInteger(await EvaluateScalarAsync(context));
219           Записывает в result значение (lhs > rhs) ? "true" : "false"
221         Иначе
221           Если _tokens[_idx] == ">="
224             Операция — _idx++
225             Объявляет — int lhs = CoerceToInteger(result);
226             Объявляет — int rhs = CoerceToInteger(await EvaluateScalarAsync(context));
227             Записывает в result значение (lhs >= rhs) ? "true" : "false"
229 Возвращает result
```

<a id="sym-4490"></a>

## EvaluateArguments

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 236 · method

```
EvaluateArguments()
```

AST · строки 236–278

```
238 Объявляет — List<string> arguments = new List<string>();
241 Если _tokens[_idx++] != "("
243   Выбрасывает исключение — throw new BgConditionException("Expected '('");
246 Объявляет — bool didCloseBracket = false;
248 Цикл с условием — while (_idx < _tokens.Count)
250   Объявляет — string nextToken = _tokens.ElementAt(_idx++);
252   Если nextToken == EndToken
255     Выходит из ближайшего цикла или switch — break;
257   Иначе
257     Если nextToken == ")"
259       Записывает в didCloseBracket значение true
260       Выходит из ближайшего цикла или switch — break;
262     Иначе
262       Если nextToken != ","
264         Если nextToken.First() == '\'' && nextToken.Last() == '\''
266           Записывает в nextToken значение nextToken.Substring(1, nextToken.Length - 2)
268         Вызывает arguments.Add(nextToken)
272 Если !didCloseBracket
274   Выбрасывает исключение — throw new BgConditionException("Expected ')'");
277 Возвращает arguments
```

<a id="sym-4491"></a>

## EvaluateScalarAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 285 · method

```
EvaluateScalarAsync(BgConditionContext context)
```

AST · строки 285–373

```
287 Объявляет — string result;
288 Если _tokens[_idx] == "("
291   Операция — _idx++
292   Записывает в result значение await EvaluateOrAsync(context)
293   Если _tokens[_idx] != ")"
295     Выбрасывает исключение — throw new BgConditionException("Expected ')'");
297   Операция — _idx++
299 Иначе
299   Если _tokens[_idx] == "!"
302     Операция — _idx++
303     Объявляет — string rhs = await EvaluateScalarAsync(context);
304     Записывает в result значение CoerceToBool(rhs) ? "false" : "true"
306   Иначе
306     Если String.Equals(_tokens[_idx], "Exists", StringComparison.OrdinalIgnoreCase) && _tokens[_idx + 1] == "("
309       Операция — _idx++
310       Объявляет — string argument = await EvaluateScalarAsync(context);
311       Записывает в result значение Exists(argument, context) ? "true" : "false"
313     Иначе
313       Если String.Equals(_tokens[_idx], "HasTrailingSlash", StringComparison.OrdinalIgnoreCase) && _tokens[_idx + 1] == "("
316         Операция — _idx++
317         Объявляет — string argument = await EvaluateScalarAsync(context);
318         Записывает в result значение (argument.Length > 0 && (argument[^1] == Path.DirectorySeparatorChar || argument[^1] == Path.AltDirectorySeparatorChar)) ? "true" : "false"
320       Иначе
320         Если String.Equals(_tokens[_idx], "Contains", StringComparison.OrdinalIgnoreCase) && _tokens[_idx + 1] == "("
323           Операция — _idx++
324           Объявляет — IEnumerable<string> arguments = EvaluateArguments();
326           Если arguments.Count() != 2
328             Выбрасывает исключение — throw new BgConditionException("Invalid argument count for 'Contains'. Expected (Haystack,Needle)");
331           Записывает в result значение Contains(arguments.ElementAt(0), arguments.ElementAt(1)) ? "true" : "false"
333         Иначе
333           Если String.Equals(_tokens[_idx], "ContainsItem", StringComparison.OrdinalIgnoreCase) && _tokens[_idx + 1] == "("
336             Операция — _idx++
337             Объявляет — IEnumerable<string> arguments = EvaluateArguments();
339             Если arguments.Count() != 3
341               Выбрасывает исключение — throw new BgConditionException("Invalid argument count for 'ContainsItem'. Expected (Haystack,Needle,HaystackSeparator)");
344             Записывает в result значение ContainsItem(arguments.ElementAt(0), arguments.ElementAt(1), arguments.ElementAt(2)) ? "true" : "false"
346           Иначе
346             Если String.Equals(_tokens[_idx], "Length", StringComparison.OrdinalIgnoreCase) && _tokens[_idx + 1] == "("
349               Операция — _idx++
350               Объявляет — string argument = await EvaluateScalarAsync(context);
351               Записывает в result значение argument.Length.ToString()
354             Иначе
356               Объявляет — string token = _tokens[_idx];
357               Если token.Length >= 2 && (token[0] == '\'' || token[0] == '\"') && token[^1] == token[0]
359                 Записывает в result значение token.Substring(1, token.Length - 2)
360                 Операция — _idx++
362               Иначе
362                 Если Char.IsLetterOrDigit(token[0]) || token[0] == '_'
364                   Записывает в result значение token
365                   Операция — _idx++
368                 Иначе
369                   Выбрасывает исключение — throw new BgConditionException("Token '{0}' is not a valid scalar", token);
372 Возвращает result
```

<a id="sym-4492"></a>

## Exists

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 378 · method

```
Exists(string path, BgConditionContext context)
```

AST · строки 378–388

```
380 Защищённый блок — try
382   Возвращает FileReference.Exists(FileReference.Combine(context.RootDir, path)) || DirectoryReference.Exists(DirectoryReference.Combine(context.RootDir, path))
384   Обработчик исключения — catch
386     Возвращает false
```

<a id="sym-4493"></a>

## Contains

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 396 · method

```
Contains(string haystack, string needle)
```

AST · строки 396–406

```
398 Защищённый блок — try
400   Возвращает haystack.Contains(needle, StringComparison.CurrentCultureIgnoreCase)
402   Обработчик исключения — catch
404     Возвращает false
```

<a id="sym-4494"></a>

## ContainsItem

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 415 · method

```
ContainsItem(string haystack, string needle, string haystackSeparator)
```

AST · строки 415–426

```
417 Защищённый блок — try
419   Объявляет — IEnumerable<string> haystackItems = haystack.Split(new string[] { haystackSeparator }, StringSplitOptions.RemoveEmptyEntries);
420   Возвращает haystackItems.Any(i => i.ToLower() == needle.ToLower())
422   Обработчик исключения — catch
424     Возвращает false
```

<a id="sym-4495"></a>

## CoerceToBool

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 433 · method

```
CoerceToBool(string scalar)
```

AST · строки 433–449

```
435 Объявляет — bool result;
436 Если String.Equals(scalar, "true", StringComparison.OrdinalIgnoreCase)
438   Записывает в result значение true
440 Иначе
440   Если String.Equals(scalar, "false", StringComparison.OrdinalIgnoreCase)
442     Записывает в result значение false
445   Иначе
446     Выбрасывает исключение — throw new BgConditionException("Token '{0}' cannot be coerced to a bool", scalar);
448 Возвращает result
```

<a id="sym-4496"></a>

## CoerceToInteger

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 456 · method

```
CoerceToInteger(string scalar)
```

AST · строки 456–464

```
458 Объявляет — int value;
459 Если !Int32.TryParse(scalar, out value)
461   Выбрасывает исключение — throw new BgConditionException("Token '{0}' cannot be coerced to an integer", scalar);
463 Возвращает value
```

<a id="sym-4497"></a>

## Tokenize

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 471 · method

```
Tokenize(string text, List<string> tokens)
```

AST · строки 471–521

```
473 Объявляет — int idx = 0;
474 Цикл с условием — while (idx < text.Length)
476   Объявляет — int endIdx = idx + 1;
477   Если !Char.IsWhiteSpace(text[idx])
480     Если Char.IsNumber(text[idx])
483       Цикл с условием — while (endIdx < text.Length && Char.IsNumber(text[endIdx]))
485         Операция — endIdx++
488     Иначе
488       Если Char.IsLetter(text[idx]) || text[idx] == '_'
491         Цикл с условием — while (endIdx < text.Length && (Char.IsLetterOrDigit(text[endIdx]) || text[endIdx] == '_'))
493           Операция — endIdx++
496       Иначе
496         Если text[idx] == '!' || text[idx] == '<' || text[idx] == '>' || text[idx] == '='
499           Если endIdx < text.Length && text[endIdx] == '='
501             Операция — endIdx++
504         Иначе
504           Если text[idx] == '\'' || text[idx] == '\"'
507             Если endIdx < text.Length
509               Операция — endIdx++
510               Цикл с условием — while (endIdx < text.Length && text[endIdx - 1] != text[idx])
512                 Операция — endIdx++
516     Вызывает tokens.Add(text.Substring(idx, endIdx - idx))
518   Записывает в idx значение endIdx
520 Вызывает tokens.Add(EndToken)
```

<a id="sym-4498"></a>

## TestConditionsAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 526 · method

```
TestConditionsAsync()
```

AST · строки 526–544

```
528 Операция — await TestConditionAsync("1 == 2", false)
529 Операция — await TestConditionAsync("1 == 1", true)
530 Операция — await TestConditionAsync("1 != 2", true)
531 Операция — await TestConditionAsync("1 != 1", false)
532 Операция — await TestConditionAsync("'hello' == 'hello'", true)
533 Операция — await TestConditionAsync("'hello' == ('hello')", true)
534 Операция — await TestConditionAsync("'hello' == 'world'", false)
535 Операция — await TestConditionAsync("'hello' != ('world')", true)
536 Операция — await TestConditionAsync("true == ('true')", true)
537 Операция — await TestConditionAsync("true == ('True')", true)
538 Операция — await TestConditionAsync("true == ('false')", false)
539 Операция — await TestConditionAsync("true == !('False')", true)
540 Операция — await TestConditionAsync("true == 'true' and 'false' == 'False'", true)
541 Операция — await TestConditionAsync("true == 'true' and 'false' == 'true'", false)
542 Операция — await TestConditionAsync("true == 'false' or 'false' == 'false'", true)
543 Операция — await TestConditionAsync("true == 'false' or 'false' == 'true'", true)
```

<a id="sym-4499"></a>

## TestConditionAsync

Source/Programs/AutomationTool/BuildGraph/BgCondition.cs, строка 551 · method

```
TestConditionAsync(string condition, bool expectedResult)
```

AST · строки 551–555

```
553 Объявляет — bool result = await new BgCondition(condition).EvaluateAsync(new BgConditionContext(DirectoryReference.GetCurrentDirectory()));
554 Вызывает Console.WriteLine("{0}: {1} = {2}", (result == expectedResult) ? "PASS" : "FAIL", condition, result)
```

<a id="sym-4500"></a>

## CreateGraph

Source/Programs/AutomationTool/BuildGraph/BgGraphBuilder.cs, строка 24 · method

```
CreateGraph()
```

Явное объявление · строки 24–24

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4501"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 28 · method

```
Execute(JobContext job, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

Явное объявление · строки 28–28

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4502"></a>

## BgContextImpl

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 35 · method

```
BgContextImpl(JobContext jobContext, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

Границы Ctags · строки 35–39

```
38 Записывает в _ значение jobContext
```

<a id="sym-4503"></a>

## BgBytecodeNodeExecutor

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 61 · method

```
BgBytecodeNodeExecutor(BgNodeDef node)
```

Границы Ctags · строки 61–64

```
63 Записывает в _node значение node
```

<a id="sym-4504"></a>

## Bind

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 66 · method

```
Bind(ILogger logger)
```

AST · строки 66–70

```
68 Записывает в _ значение logger
69 Возвращает true
```

<a id="sym-4505"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 78 · method

```
Execute(JobContext job, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 78–140

```
80 Объявляет — BgThunkDef thunk = _node.Thunk!;
81 Объявляет — MethodInfo method = thunk.Method;
83 Объявляет — HashSet<FileReference> buildProducts = tagNameToFileSet[_node.DefaultOutput.TagName];
85 Объявляет — BgContextImpl context = new BgContextImpl(job, tagNameToFileSet);
87 Объявляет — ParameterInfo[] parameters = method.GetParameters();
89 Объявляет — object?[] arguments = new object[parameters.Length];
90 Цикл — for (int idx = 0; idx < parameters.Length; idx++)
92   Объявляет — Type parameterType = parameters[idx].ParameterType;
93   Если parameterType == typeof(BgContext)
95     Записывает в arguments[idx] значение context
98   Иначе
99     Записывает в arguments[idx] значение thunk.Arguments[idx]
103 Объявляет — Task task = (Task)method.Invoke(null, arguments)!;
104 Операция — await task
106 Если _node.Outputs.Count > 0
108   Объявляет — object? result = null;
109   Если method.ReturnType.IsGenericType && method.ReturnType.GetGenericTypeDefinition() == typeof(Task<>)
111     Объявляет — Type taskType = task.GetType();
112     Операция — #pragma warning disable CA1849 // Task.Result synchronously blocks
113     Объявляет — PropertyInfo property = taskType.GetProperty(nameof(Task<int>.Result))!;
114     Операция — #pragma warning restore CA1849
115     Записывает в result значение property!.GetValue(task)
118   Объявляет — object?[] outputValues;
119   Если result is ITuple tuple
121     Записывает в outputValues значение Enumerable.Range(0, tuple.Length).Select(x => tuple[x]).ToArray()
124   Иначе
125     Записывает в outputValues значение new[] { result }
128   Цикл — for (int idx = 0; idx < outputValues.Length; idx++)
130     Если outputValues[idx] is BgFileSetOutputExpr fileSet
132       Объявляет — string tagName = _node.Outputs[idx + 1].TagName;
133       Записывает в tagNameToFileSet[tagName] значение new HashSet<FileReference>(fileSet.Value.Flatten().Values)
134       Вызывает buildProducts.UnionWith(tagNameToFileSet[tagName])
139 Возвращает true
```

<a id="sym-4506"></a>

## BgScriptNodeExecutor

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 161 · method

```
BgScriptNodeExecutor(BgScriptNode node)
```

Границы Ctags · строки 161–164

```
163 Записывает в Node значение node
```

<a id="sym-4507"></a>

## BindAsync

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 166 · method

```
BindAsync(Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<string, BgNodeOutput> tagNameToNodeOutput, ILogger logger)
```

AST · строки 166–182

```
168 Объявляет — bool result = true;
169 Перебор — foreach (BgTask taskInfo in Node.Tasks)
171   Объявляет — BgTaskImpl? boundTask = await BindTaskAsync(taskInfo, nameToTask, tagNameToNodeOutput, logger);
172   Если boundTask == null
174     Записывает в result значение false
177   Иначе
178     Вызывает _boundTasks.Add(boundTask)
181 Возвращает result
```

<a id="sym-4508"></a>

## BindTaskAsync

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 184 · method

```
BindTaskAsync(BgTask taskInfo, Dictionary<string, ScriptTaskBinding> nameToTask, IReadOnlyDictionary<string, BgNodeOutput> tagNameToNodeOutput, ILogger logger)
```

AST · строки 184–303

```
187 Объявляет — ScriptTaskBinding? task;
188 Если !nameToTask.TryGetValue(taskInfo.Name, out task)
190   Вызывает logger.LogScriptError(taskInfo.Location, "Unknown task '{TaskName}'", taskInfo.Name)
191   Возвращает null
195 Объявляет — bool hasRequiredAttributes = true;
196 Перебор — foreach (ScriptTaskParameterBinding parameter in task.NameToParameter.Values)
198   Если !parameter.Optional && !taskInfo.Arguments.ContainsKey(parameter.Name)
200     Вызывает logger.LogScriptError(taskInfo.Location, "Missing required attribute - {AttrName}", parameter.Name)
201     Записывает в hasRequiredAttributes значение false
206 Объявляет — BgConditionContext conditionContext = new BgConditionContext(Unreal.RootDirectory);
209 Объявляет — object parametersObject = Activator.CreateInstance(task.ParametersClass)!;
210 Перебор — foreach ((string name, string value) in taskInfo.Arguments)
213   Объявляет — ScriptTaskParameterBinding? parameter;
214   Если !task.NameToParameter.TryGetValue(name, out parameter)
216     Вызывает logger.LogScriptError(taskInfo.Location, "Unknown attribute '{AttrName}'", name)
217     Переходит к следующей итерации — continue;
221   Защищённый блок — try
223     Если parameter.CollectionType == null
226       Объявляет — object? fieldValue = await ParseValueAsync(value, parameter.ValueType, conditionContext);
227       Если fieldValue != null
229         Вызывает parameter.SetValue(parametersObject, fieldValue)
231       Иначе
231         Если !parameter.Optional
233           Вызывает logger.LogScriptError(taskInfo.Location, "Empty value for parameter '{AttrName}' is not allowed.", name)
237     Иначе
239       Объявляет — object? collectionValue = parameter.GetValue(parametersObject);
240       Если collectionValue == null
242         Записывает в collectionValue значение Activator.CreateInstance(parameter.ParameterType)!
243         Вызывает parameter.SetValue(parametersObject, collectionValue)
247       Объявляет — List<string> valueStrings = BgTaskImpl.SplitDelimitedList(value);
248       Перебор — foreach (string valueString in valueStrings)
250         Объявляет — object? elementValue = await ParseValueAsync(valueString, parameter.ValueType, conditionContext);
251         Если elementValue != null
253           Вызывает parameter.CollectionType.InvokeMember("Add", BindingFlags.InvokeMethod | BindingFlags.Instance | BindingFlags.Public, null, collectionValue, new object[] { elementValue })
258     Обработчик исключения — catch (Exception ex)
260       Вызывает logger.LogScriptError(taskInfo.Location, "Unable to parse argument {Name} from {Value}", name, value)
261       Вызывает logger.LogDebug(ex, "Exception while parsing argument {Name}", name)
266 Если !hasRequiredAttributes
268   Возвращает null
272 Объявляет — BgTaskImpl newTask = (BgTaskImpl)Activator.CreateInstance(task.TaskClass, parametersObject)!;
275 Записывает в newTask.SourceLocation значение taskInfo.Location
278 Перебор — foreach (string readTagName in newTask.FindConsumedTagNames())
280   Объявляет — BgNodeOutput? output;
281   Если tagNameToNodeOutput.TryGetValue(readTagName, out output)
283     Если output != null && output.ProducingNode != Node && !(Node.Inputs.Contains(output) || Node.OptionalInputs.Contains(output))
285       Вызывает logger.LogScriptError(taskInfo.Location, "The tag '{TagName}' is not a dependency of node '{Node}'", readTagName, Node.Name)
291 Перебор — foreach (string modifiedTagName in newTask.FindProducedTagNames())
293   Объявляет — BgNodeOutput? output;
294   Если tagNameToNodeOutput.TryGetValue(modifiedTagName, out output)
296     Если output != null && !Node.Outputs.Contains(output)
298       Вызывает logger.LogScriptError(taskInfo.Location, "The tag '{TagName}' is created by '{Node}', and cannot be modified downstream", output.TagName, output.ProducingNode.Name)
302 Возвращает newTask
```

<a id="sym-4509"></a>

## ParseValueAsync

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 312 · method

```
ParseValueAsync(string valueText, Type valueType, BgConditionContext context)
```

AST · строки 312–355

```
315 Если valueType.IsEnum
317   Возвращает Enum.Parse(valueType, valueText)
319 Иначе
319   Если valueType == typeof(bool)
321     Возвращает await BgCondition.EvaluateAsync(valueText, context)
323   Иначе
323     Если valueType == typeof(FileReference)
325       Если String.IsNullOrEmpty(valueText)
327         Возвращает null
330       Иначе
331         Возвращает BgTaskImpl.ResolveFile(valueText)
334     Иначе
334       Если valueType == typeof(DirectoryReference)
336         Если String.IsNullOrEmpty(valueText)
338           Возвращает null
341         Иначе
342           Возвращает BgTaskImpl.ResolveDirectory(valueText)
346 Объявляет — TypeConverter converter = TypeDescriptor.GetConverter(valueType);
347 Если converter.CanConvertFrom(typeof(string))
349   Возвращает converter.ConvertFromString(valueText)
352 Иначе
353   Возвращает Convert.ChangeType(valueText, valueType)
```

<a id="sym-4510"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/BgNodeExecutor.cs, строка 363 · method

```
Execute(JobContext job, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 363–430

```
366 Объявляет — HashSet<FileReference> buildProducts = tagNameToFileSet[Node.DefaultOutput.TagName];
367 Цикл — for (int idx = 0; idx < _boundTasks.Count; idx++)
369   Область использования — using (IScope scope = GlobalTracer.Instance.BuildSpan("Task").WithTag("resource", _boundTasks[idx].GetTraceName()).StartActive())
371     Объявляет — ITaskExecutor? executor = _boundTasks[idx].GetExecutor();
372     Если executor == null
375       Защищённый блок — try
377         Вызывает _boundTasks[idx].GetTraceMetadata(scope.Span, "")
378         Операция — await _boundTasks[idx].ExecuteAsync(job, buildProducts, tagNameToFileSet)
380         Обработчик исключения — catch (Exception ex)
382           Вызывает ExceptionUtils.AddContext(ex, "while executing task {0}", _boundTasks[idx].GetTraceString())
384           Объявляет — BgScriptLocation? sourceLocation = _boundTasks[idx].SourceLocation;
385           Если sourceLocation != null
387             Вызывает ExceptionUtils.AddContext(ex, "at {0}({1})", sourceLocation.File, sourceLocation.LineNumber)
390           Выбрасывает исключение — throw;
394     Иначе
395       Вызывает _boundTasks[idx].GetTraceMetadata(scope.Span, "1.")
398       Объявляет — int firstIdx = idx;
399       Цикл с условием — while (idx + 1 < Node.Tasks.Count && executor.Add(_boundTasks[idx + 1]))
401         Операция — idx++
402         Вызывает _boundTasks[idx].GetTraceMetadata(scope.Span, String.Format("{0}.", 1 + idx - firstIdx))
404       Защищённый блок — try
406         Операция — await executor.ExecuteAsync(job, buildProducts, tagNameToFileSet)
408         Обработчик исключения — catch (Exception ex)
410           Цикл — for (int taskIdx = firstIdx; taskIdx <= idx; taskIdx++)
412             Вызывает ExceptionUtils.AddContext(ex, "while executing {0}", _boundTasks[taskIdx].GetTraceString())
415           Объявляет — BgScriptLocation? sourceLocation = _boundTasks[firstIdx].SourceLocation;
416           Если sourceLocation != null
418             Вызывает ExceptionUtils.AddContext(ex, "at {0}({1})", sourceLocation.File, sourceLocation.LineNumber)
421           Выбрасывает исключение — throw;
428 Вызывает buildProducts.RemoveWhere(x => !FileReference.Exists(x))
429 Возвращает true
```

<a id="sym-4511"></a>

## BgScriptTaskParameter

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 71 · method

```
BgScriptTaskParameter(string name, Type valueType, TaskParameterValidationType validationType, bool optional)
```

Границы Ctags · строки 71–99

```
73 Записывает в Name значение name
74 Записывает в ValueType значение valueType
75 Записывает в ValidationType значение validationType
76 Записывает в Optional значение optional
78 Если ValueType.IsGenericType && ValueType.GetGenericTypeDefinition() == typeof(Nullable<>)
80   Записывает в ValueType значение ValueType.GetGenericArguments()[0]
81   Записывает в Optional значение true
84 Если ValueType.IsClass
86   Перебор — foreach (Type interfaceType in ValueType.GetInterfaces())
88     Если interfaceType.IsGenericType
90       Объявляет — Type genericInterfaceType = interfaceType.GetGenericTypeDefinition();
91       Если genericInterfaceType == typeof(ICollection<>)
93         Записывает в CollectionType значение interfaceType
94         Записывает в ValueType значение interfaceType.GetGenericArguments()[0]
```

<a id="sym-4512"></a>

## BgScriptTask

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 123 · method

```
BgScriptTask(string name, List<BgScriptTaskParameter> parameters)
```

Границы Ctags · строки 123–127

```
125 Записывает в Name значение name
126 Записывает в Parameters значение new List<BgScriptTaskParameter>(parameters)
```

<a id="sym-4513"></a>

## BgScriptSchema

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 255 · method

```
BgScriptSchema(XmlSchema schema)
```

Границы Ctags · строки 255–258

```
257 Записывает в CompiledSchema значение schema
```

<a id="sym-4514"></a>

## BgScriptSchema

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 265 · method

```
BgScriptSchema(IEnumerable<BgScriptTask> tasks, List<(Type, ScriptSchemaStandardType)> primitiveTypes)
```

Границы Ctags · строки 265–378

```
268 Объявляет — Dictionary<Type, XmlQualifiedName> typeToSchemaTypeName = new Dictionary<Type, XmlQualifiedName>();
269 Вызывает typeToSchemaTypeName.Add(typeof(string), GetQualifiedTypeName(ScriptSchemaStandardType.BalancedString))
270 Вызывает typeToSchemaTypeName.Add(typeof(bool), GetQualifiedTypeName(ScriptSchemaStandardType.Boolean))
271 Вызывает typeToSchemaTypeName.Add(typeof(int), GetQualifiedTypeName(ScriptSchemaStandardType.Integer))
272 Перебор — foreach ((Type type, ScriptSchemaStandardType schemaType) in primitiveTypes)
274   Вызывает typeToSchemaTypeName.Add(type, GetQualifiedTypeName(schemaType))
278 Объявляет — List<XmlSchemaType> userTypes = new List<XmlSchemaType>();
279 Перебор — foreach (Type type in tasks.SelectMany(x => x.Parameters).Select(x => x.ValueType))
281   Если !typeToSchemaTypeName.ContainsKey(type)
283     Если type.IsClass && type.GetInterfaces().Any(x => x.GetGenericTypeDefinition() == typeof(ICollection<>))
285       Вызывает typeToSchemaTypeName.Add(type, GetQualifiedTypeName(ScriptSchemaStandardType.BalancedString))
288     Иначе
289       Объявляет — string name = type.Name + "UserType";
290       Объявляет — XmlSchemaType schemaType = CreateUserType(name, type);
291       Вызывает userTypes.Add(schemaType)
292       Вызывает typeToSchemaTypeName.Add(type, new XmlQualifiedName(name, NamespaceUri))
298 Объявляет — Dictionary<string, XmlSchemaComplexType> taskNameToType = new Dictionary<string, XmlSchemaComplexType>();
299 Перебор — foreach (BgScriptTask task in tasks)
301   Объявляет — XmlSchemaComplexType taskType = new XmlSchemaComplexType();
302   Записывает в taskType.Name значение task.Name + "TaskType"
303   Перебор — foreach (BgScriptTaskParameter parameter in task.Parameters)
305     Объявляет — XmlQualifiedName? schemaTypeName = GetQualifiedTypeName(parameter.ValidationType);
306     Если schemaTypeName == null
308       Записывает в schemaTypeName значение typeToSchemaTypeName[parameter.ValueType]
310     Вызывает taskType.Attributes.Add(CreateSchemaAttribute(parameter.Name, schemaTypeName, parameter.Optional ? XmlSchemaUse.Optional : XmlSchemaUse.Required))
312   Вызывает taskType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
313   Вызывает taskNameToType.Add(task.Name, taskType)
317 Объявляет — XmlSchema newSchema = new XmlSchema();
318 Записывает в newSchema.TargetNamespace значение NamespaceUri
319 Записывает в newSchema.ElementFormDefault значение XmlSchemaForm.Qualified
320 Вызывает newSchema.Items.Add(CreateSchemaElement(RootElementName, ScriptSchemaStandardType.Graph))
321 Вызывает newSchema.Items.Add(CreateGraphType())
322 Вызывает newSchema.Items.Add(CreateAgentType())
323 Вызывает newSchema.Items.Add(CreateAgentBodyType())
324 Вызывает newSchema.Items.Add(CreateNodeType())
325 Вызывает newSchema.Items.Add(CreateNodeBodyType(taskNameToType))
326 Вызывает newSchema.Items.Add(CreateAggregateType())
327 Вызывает newSchema.Items.Add(CreateArtifactType())
328 Вызывает newSchema.Items.Add(CreateReportType())
329 Вызывает newSchema.Items.Add(CreateBadgeType())
330 Вызывает newSchema.Items.Add(CreateLabelType())
331 Вызывает newSchema.Items.Add(CreateEnumType(GetTypeName(ScriptSchemaStandardType.LabelChange), typeof(BgLabelChange)))
332 Вызывает newSchema.Items.Add(CreateNotifyType())
333 Вызывает newSchema.Items.Add(CreateIncludeType())
334 Вызывает newSchema.Items.Add(CreateOptionType())
335 Вызывает newSchema.Items.Add(CreateEnvVarType())
336 Вызывает newSchema.Items.Add(CreatePropertyType())
337 Вызывает newSchema.Items.Add(CreateRegexType())
338 Вызывает newSchema.Items.Add(CreateStringOpType())
339 Вызывает newSchema.Items.Add(CreateMacroType())
340 Вызывает newSchema.Items.Add(CreateMacroBodyType(taskNameToType))
341 Вызывает newSchema.Items.Add(CreateExtendType())
342 Вызывает newSchema.Items.Add(CreateExpandType())
343 Вызывает newSchema.Items.Add(CreateAnnotateType())
344 Вызывает newSchema.Items.Add(CreateDiagnosticType(ScriptSchemaStandardType.Trace))
345 Вызывает newSchema.Items.Add(CreateDiagnosticType(ScriptSchemaStandardType.Warning))
346 Вызывает newSchema.Items.Add(CreateDiagnosticType(ScriptSchemaStandardType.Error))
347 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.Name), "(" + NamePattern + "|" + StringWithPropertiesPattern + ")"))
348 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.NameList), "(" + NameListPattern + "|" + StringWithPropertiesPattern + ")"))
349 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.Tag), "(" + TagPattern + "|" + StringWithPropertiesPattern + ")"))
350 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.TagList), "(" + TagListPattern + "|" + StringWithPropertiesPattern + ")"))
351 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.NameOrTag), "(" + NameOrTagPattern + "|" + StringWithPropertiesPattern + ")"))
352 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.NameOrTagList), "(" + NameOrTagListPattern + "|" + StringWithPropertiesPattern + ")"))
353 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.QualifiedName), "(" + QualifiedNamePattern + "|" + StringWithPropertiesPattern + ")"))
354 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.BalancedString), BalancedStringPattern))
355 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.Boolean), "(true|True|false|False|" + StringWithPropertiesPattern + ")"))
356 Вызывает newSchema.Items.Add(CreateSimpleTypeFromRegex(GetTypeName(ScriptSchemaStandardType.Integer), "(" + "(-?[1-9][0-9]*|0)" + "|" + StringWithPropertiesPattern + ")"))
358 Перебор — foreach (XmlSchemaComplexType type in taskNameToType.Values)
360   Вызывает newSchema.Items.Add(type)
362 Перебор — foreach (XmlSchemaSimpleType type in userTypes)
364   Вызывает newSchema.Items.Add(type)
368 Объявляет — XmlSchemaSet newSchemaSet = new XmlSchemaSet();
369 Вызывает newSchemaSet.Add(newSchema)
370 Вызывает newSchemaSet.Compile()
372 Объявляет — XmlSchema? schema = null;
373 Перебор — foreach (XmlSchema? newCompiledSchema in newSchemaSet.Schemas())
375   Записывает в schema значение newCompiledSchema!
377 Записывает в CompiledSchema значение schema!
```

<a id="sym-4515"></a>

## Export

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 384 · method

```
Export(FileReference file)
```

AST · строки 384–398

```
386 Вызывает DirectoryReference.CreateDirectory(file.Directory)
388 Объявляет — XmlWriterSettings settings = new XmlWriterSettings();
389 Записывает в settings.Indent значение true
390 Записывает в settings.IndentChars значение "  "
391 Записывает в settings.NewLineChars значение "\n"
393 Вызывает DirectoryReference.CreateDirectory(file.Directory)
394 Область использования — using (XmlWriter writer = XmlWriter.Create(file.FullName, settings))
396   Вызывает CompiledSchema.Write(writer)
```

<a id="sym-4516"></a>

## Import

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 405 · method

```
Import(FileReference file)
```

AST · строки 405–417

```
407 Если !FileReference.Exists(file)
409   Возвращает null
412 Область использования — using (XmlReader schemaFile = XmlReader.Create(file.FullName))
414   Объявляет — BgScriptSchema importedSchema = new BgScriptSchema(XmlSchema.Read(schemaFile, ValidationCallback)!);
415   Возвращает importedSchema
```

<a id="sym-4517"></a>

## GetTypeName

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 436 · method

```
GetTypeName(ScriptSchemaStandardType type)
```

AST · строки 436–439

```
438 Возвращает type.ToString() + "Type"
```

<a id="sym-4518"></a>

## GetQualifiedTypeName

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 446 · method

```
GetQualifiedTypeName(ScriptSchemaStandardType type)
```

AST · строки 446–449

```
448 Возвращает new XmlQualifiedName(GetTypeName(type), NamespaceUri)
```

<a id="sym-4519"></a>

## GetQualifiedTypeName

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 455 · method

```
GetQualifiedTypeName(TaskParameterValidationType type)
```

AST · строки 455–463

```
457 Выбор ветви — switch (type)
458   Операция — { case TaskParameterValidationType.TagList: return GetQualifiedTypeName(ScriptSchemaStandardType.TagList); }
462 Возвращает null
```

<a id="sym-4520"></a>

## CreateGraphType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 469 · method

```
CreateGraphType()
```

AST · строки 469–502

```
471 Объявляет — XmlSchemaChoice graphChoice = new XmlSchemaChoice();
472 Записывает в graphChoice.MinOccurs значение 0
473 Записывает в graphChoice.MaxOccursString значение "unbounded"
474 Вызывает graphChoice.Items.Add(CreateSchemaElement("Include", ScriptSchemaStandardType.Include))
475 Вызывает graphChoice.Items.Add(CreateSchemaElement("Option", ScriptSchemaStandardType.Option))
476 Вызывает graphChoice.Items.Add(CreateSchemaElement("EnvVar", ScriptSchemaStandardType.EnvVar))
477 Вызывает graphChoice.Items.Add(CreateSchemaElement("Property", ScriptSchemaStandardType.Property))
478 Вызывает graphChoice.Items.Add(CreateSchemaElement("Regex", ScriptSchemaStandardType.Regex))
479 Вызывает graphChoice.Items.Add(CreateSchemaElement("StringOp", ScriptSchemaStandardType.StringOp))
480 Вызывает graphChoice.Items.Add(CreateSchemaElement("Macro", ScriptSchemaStandardType.Macro))
481 Вызывает graphChoice.Items.Add(CreateSchemaElement("Extend", ScriptSchemaStandardType.Extend))
482 Вызывает graphChoice.Items.Add(CreateSchemaElement("Agent", ScriptSchemaStandardType.Agent))
483 Вызывает graphChoice.Items.Add(CreateSchemaElement("Aggregate", ScriptSchemaStandardType.Aggregate))
484 Вызывает graphChoice.Items.Add(CreateSchemaElement("Artifact", ScriptSchemaStandardType.Artifact))
485 Вызывает graphChoice.Items.Add(CreateSchemaElement("Report", ScriptSchemaStandardType.Report))
486 Вызывает graphChoice.Items.Add(CreateSchemaElement("Badge", ScriptSchemaStandardType.Badge))
487 Вызывает graphChoice.Items.Add(CreateSchemaElement("Label", ScriptSchemaStandardType.Label))
488 Вызывает graphChoice.Items.Add(CreateSchemaElement("Notify", ScriptSchemaStandardType.Notify))
489 Вызывает graphChoice.Items.Add(CreateSchemaElement("Annotate", ScriptSchemaStandardType.Annotate))
490 Вызывает graphChoice.Items.Add(CreateSchemaElement("Trace", ScriptSchemaStandardType.Trace))
491 Вызывает graphChoice.Items.Add(CreateSchemaElement("Warning", ScriptSchemaStandardType.Warning))
492 Вызывает graphChoice.Items.Add(CreateSchemaElement("Error", ScriptSchemaStandardType.Error))
493 Вызывает graphChoice.Items.Add(CreateSchemaElement("Expand", ScriptSchemaStandardType.Expand))
494 Вызывает graphChoice.Items.Add(CreateDoElement(ScriptSchemaStandardType.Graph))
495 Вызывает graphChoice.Items.Add(CreateSwitchElement(ScriptSchemaStandardType.Graph))
496 Вызывает graphChoice.Items.Add(CreateForEachElement(ScriptSchemaStandardType.Graph))
498 Объявляет — XmlSchemaComplexType graphType = new XmlSchemaComplexType();
499 Записывает в graphType.Name значение GetTypeName(ScriptSchemaStandardType.Graph)
500 Записывает в graphType.Particle значение graphChoice
501 Возвращает graphType
```

<a id="sym-4521"></a>

## CreateAgentType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 508 · method

```
CreateAgentType()
```

AST · строки 508–523

```
510 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
511 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(ScriptSchemaStandardType.AgentBody)
512 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", s_stringTypeName, XmlSchemaUse.Required))
513 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Type", ScriptSchemaStandardType.NameList, XmlSchemaUse.Optional))
514 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
516 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
517 Записывает в contentModel.Content значение extension
519 Объявляет — XmlSchemaComplexType complexType = new XmlSchemaComplexType();
520 Записывает в complexType.Name значение GetTypeName(ScriptSchemaStandardType.Agent)
521 Записывает в complexType.ContentModel значение contentModel
522 Возвращает complexType
```

<a id="sym-4522"></a>

## CreateAgentBodyType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 529 · method

```
CreateAgentBodyType()
```

AST · строки 529–554

```
531 Объявляет — XmlSchemaChoice agentChoice = new XmlSchemaChoice();
532 Записывает в agentChoice.MinOccurs значение 0
533 Записывает в agentChoice.MaxOccursString значение "unbounded"
534 Вызывает agentChoice.Items.Add(CreateSchemaElement("Property", ScriptSchemaStandardType.Property))
535 Вызывает agentChoice.Items.Add(CreateSchemaElement("Regex", ScriptSchemaStandardType.Regex))
536 Вызывает agentChoice.Items.Add(CreateSchemaElement("StringOp", ScriptSchemaStandardType.StringOp))
537 Вызывает agentChoice.Items.Add(CreateSchemaElement("EnvVar", ScriptSchemaStandardType.EnvVar))
538 Вызывает agentChoice.Items.Add(CreateSchemaElement("Node", ScriptSchemaStandardType.Node))
539 Вызывает agentChoice.Items.Add(CreateSchemaElement("Trace", ScriptSchemaStandardType.Trace))
540 Вызывает agentChoice.Items.Add(CreateSchemaElement("Label", ScriptSchemaStandardType.Label))
541 Вызывает agentChoice.Items.Add(CreateSchemaElement("Annotate", ScriptSchemaStandardType.Annotate))
542 Вызывает agentChoice.Items.Add(CreateSchemaElement("Artifact", ScriptSchemaStandardType.Artifact))
543 Вызывает agentChoice.Items.Add(CreateSchemaElement("Warning", ScriptSchemaStandardType.Warning))
544 Вызывает agentChoice.Items.Add(CreateSchemaElement("Error", ScriptSchemaStandardType.Error))
545 Вызывает agentChoice.Items.Add(CreateSchemaElement("Expand", ScriptSchemaStandardType.Expand))
546 Вызывает agentChoice.Items.Add(CreateDoElement(ScriptSchemaStandardType.AgentBody))
547 Вызывает agentChoice.Items.Add(CreateSwitchElement(ScriptSchemaStandardType.AgentBody))
548 Вызывает agentChoice.Items.Add(CreateForEachElement(ScriptSchemaStandardType.AgentBody))
550 Объявляет — XmlSchemaComplexType agentType = new XmlSchemaComplexType();
551 Записывает в agentType.Name значение GetTypeName(ScriptSchemaStandardType.AgentBody)
552 Записывает в agentType.Particle значение agentChoice
553 Возвращает agentType
```

<a id="sym-4523"></a>

## CreateNodeType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 560 · method

```
CreateNodeType()
```

AST · строки 560–584

```
562 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
563 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(ScriptSchemaStandardType.NodeBody)
564 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
565 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Requires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
566 Вызывает extension.Attributes.Add(CreateSchemaAttribute("OptionalRequires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
567 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Produces", ScriptSchemaStandardType.TagList, XmlSchemaUse.Optional))
568 Вызывает extension.Attributes.Add(CreateSchemaAttribute("After", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
569 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Token", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
570 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
571 Вызывает extension.Attributes.Add(CreateSchemaAttribute("RunEarly", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
572 Вызывает extension.Attributes.Add(CreateSchemaAttribute("NotifyOnWarnings", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
573 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Annotations", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
574 Вызывает extension.Attributes.Add(CreateSchemaAttribute("IgnoreModified", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
575 Вызывает extension.Attributes.Add(CreateSchemaAttribute("AllowRetry", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
577 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
578 Записывает в contentModel.Content значение extension
580 Объявляет — XmlSchemaComplexType complexType = new XmlSchemaComplexType();
581 Записывает в complexType.Name значение GetTypeName(ScriptSchemaStandardType.Node)
582 Записывает в complexType.ContentModel значение contentModel
583 Возвращает complexType
```

<a id="sym-4524"></a>

## CreateNodeBodyType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 590 · method

```
CreateNodeBodyType(Dictionary<string, XmlSchemaComplexType> taskNameToType)
```

AST · строки 590–623

```
592 Объявляет — XmlSchemaChoice nodeChoice = new XmlSchemaChoice();
593 Записывает в nodeChoice.MinOccurs значение 0
594 Записывает в nodeChoice.MaxOccursString значение "unbounded"
595 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Property", ScriptSchemaStandardType.Property))
596 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Regex", ScriptSchemaStandardType.Regex))
597 Вызывает nodeChoice.Items.Add(CreateSchemaElement("StringOp", ScriptSchemaStandardType.StringOp))
598 Вызывает nodeChoice.Items.Add(CreateSchemaElement("EnvVar", ScriptSchemaStandardType.EnvVar))
599 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Trace", ScriptSchemaStandardType.Trace))
600 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Warning", ScriptSchemaStandardType.Warning))
601 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Error", ScriptSchemaStandardType.Error))
602 Вызывает nodeChoice.Items.Add(CreateSchemaElement("Expand", ScriptSchemaStandardType.Expand))
603 Вызывает nodeChoice.Items.Add(CreateDoElement(ScriptSchemaStandardType.NodeBody))
604 Вызывает nodeChoice.Items.Add(CreateSwitchElement(ScriptSchemaStandardType.NodeBody))
605 Вызывает nodeChoice.Items.Add(CreateForEachElement(ScriptSchemaStandardType.NodeBody))
607 Если taskNameToType == null
609   Вызывает nodeChoice.Items.Add(new XmlSchemaAny())
612 Иначе
613   Перебор — foreach (KeyValuePair<string, XmlSchemaComplexType> pair in taskNameToType.OrderBy(x => x.Key))
615     Вызывает nodeChoice.Items.Add(CreateSchemaElement(pair.Key, new XmlQualifiedName(pair.Value.Name, NamespaceUri)))
619 Объявляет — XmlSchemaComplexType nodeType = new XmlSchemaComplexType();
620 Записывает в nodeType.Name значение GetTypeName(ScriptSchemaStandardType.NodeBody)
621 Записывает в nodeType.Particle значение nodeChoice
622 Возвращает nodeType
```

<a id="sym-4525"></a>

## CreateAggregateType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 629 · method

```
CreateAggregateType()
```

AST · строки 629–640

```
631 Объявляет — XmlSchemaComplexType aggregateType = new XmlSchemaComplexType();
632 Записывает в aggregateType.Name значение GetTypeName(ScriptSchemaStandardType.Aggregate)
633 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
634 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Label", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
635 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Requires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Required))
636 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Include", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
637 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Exclude", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
638 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
639 Возвращает aggregateType
```

<a id="sym-4526"></a>

## CreateArtifactType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 646 · method

```
CreateArtifactType()
```

AST · строки 646–659

```
648 Объявляет — XmlSchemaComplexType artifactType = new XmlSchemaComplexType();
649 Записывает в artifactType.Name значение GetTypeName(ScriptSchemaStandardType.Artifact)
650 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
651 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Type", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
652 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Description", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
653 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("BasePath", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
654 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Tag", ScriptSchemaStandardType.Tag, XmlSchemaUse.Optional))
655 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Keys", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
656 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("Metadata", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
657 Вызывает artifactType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
658 Возвращает artifactType
```

<a id="sym-4527"></a>

## CreateReportType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 665 · method

```
CreateReportType()
```

AST · строки 665–673

```
667 Объявляет — XmlSchemaComplexType reportType = new XmlSchemaComplexType();
668 Записывает в reportType.Name значение GetTypeName(ScriptSchemaStandardType.Report)
669 Вызывает reportType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
670 Вызывает reportType.Attributes.Add(CreateSchemaAttribute("Requires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Required))
671 Вызывает reportType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
672 Возвращает reportType
```

<a id="sym-4528"></a>

## CreateBadgeType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 679 · method

```
CreateBadgeType()
```

AST · строки 679–690

```
681 Объявляет — XmlSchemaComplexType badgeType = new XmlSchemaComplexType();
682 Записывает в badgeType.Name значение GetTypeName(ScriptSchemaStandardType.Badge)
683 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
684 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("Requires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
685 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("Targets", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
686 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("Project", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
687 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("Change", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
688 Вызывает badgeType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
689 Возвращает badgeType
```

<a id="sym-4529"></a>

## CreateLabelType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 696 · method

```
CreateLabelType()
```

AST · строки 696–710

```
698 Объявляет — XmlSchemaComplexType labelType = new XmlSchemaComplexType();
699 Записывает в labelType.Name значение GetTypeName(ScriptSchemaStandardType.Label)
700 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Optional))
701 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Category", ScriptSchemaStandardType.Name, XmlSchemaUse.Optional))
702 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("UgsBadge", ScriptSchemaStandardType.Name, XmlSchemaUse.Optional))
703 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("UgsProject", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
704 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Change", ScriptSchemaStandardType.LabelChange, XmlSchemaUse.Optional))
705 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Requires", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Required))
706 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Include", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
707 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("Exclude", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
708 Вызывает labelType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
709 Возвращает labelType
```

<a id="sym-4530"></a>

## CreateNotifyType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 716 · method

```
CreateNotifyType()
```

AST · строки 716–730

```
718 Объявляет — XmlSchemaComplexType aggregateType = new XmlSchemaComplexType();
719 Записывает в aggregateType.Name значение GetTypeName(ScriptSchemaStandardType.Notify)
720 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Targets", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
721 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Except", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
722 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Nodes", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
723 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Reports", ScriptSchemaStandardType.NameList, XmlSchemaUse.Optional))
724 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Users", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
725 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Submitters", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
726 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Warnings", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
727 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
728 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Absolute", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
729 Возвращает aggregateType
```

<a id="sym-4531"></a>

## CreateAnnotateType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 736 · method

```
CreateAnnotateType()
```

AST · строки 736–746

```
738 Объявляет — XmlSchemaComplexType aggregateType = new XmlSchemaComplexType();
739 Записывает в aggregateType.Name значение GetTypeName(ScriptSchemaStandardType.Annotate)
740 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Targets", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
741 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Except", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
742 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Nodes", ScriptSchemaStandardType.NameOrTagList, XmlSchemaUse.Optional))
743 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("Values", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
744 Вызывает aggregateType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
745 Возвращает aggregateType
```

<a id="sym-4532"></a>

## CreateIncludeType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 752 · method

```
CreateIncludeType()
```

AST · строки 752–760

```
754 Объявляет — XmlSchemaComplexType propertyType = new XmlSchemaComplexType();
755 Записывает в propertyType.Name значение GetTypeName(ScriptSchemaStandardType.Include)
756 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("Script", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
757 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
758 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("IgnoreDuplicateIncludes", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
759 Возвращает propertyType
```

<a id="sym-4533"></a>

## CreateOptionType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 766 · method

```
CreateOptionType()
```

AST · строки 766–776

```
768 Объявляет — XmlSchemaComplexType optionType = new XmlSchemaComplexType();
769 Записывает в optionType.Name значение GetTypeName(ScriptSchemaStandardType.Option)
770 Вызывает optionType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
771 Вызывает optionType.Attributes.Add(CreateSchemaAttribute("Restrict", s_stringTypeName, XmlSchemaUse.Optional))
772 Вызывает optionType.Attributes.Add(CreateSchemaAttribute("DefaultValue", s_stringTypeName, XmlSchemaUse.Required))
773 Вызывает optionType.Attributes.Add(CreateSchemaAttribute("Description", s_stringTypeName, XmlSchemaUse.Required))
774 Вызывает optionType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
775 Возвращает optionType
```

<a id="sym-4534"></a>

## CreateEnvVarType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 782 · method

```
CreateEnvVarType()
```

AST · строки 782–789

```
784 Объявляет — XmlSchemaComplexType envVarType = new XmlSchemaComplexType();
785 Записывает в envVarType.Name значение GetTypeName(ScriptSchemaStandardType.EnvVar)
786 Вызывает envVarType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
787 Вызывает envVarType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
788 Возвращает envVarType
```

<a id="sym-4535"></a>

## CreatePropertyType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 795 · method

```
CreatePropertyType()
```

AST · строки 795–813

```
797 Объявляет — XmlSchemaSimpleContentExtension extension = new XmlSchemaSimpleContentExtension();
798 Записывает в extension.BaseTypeName значение s_stringTypeName
799 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
800 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Value", s_stringTypeName, XmlSchemaUse.Optional))
801 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Separator", s_stringTypeName, XmlSchemaUse.Optional))
802 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Multiline", s_stringTypeName, XmlSchemaUse.Optional))
803 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
804 Вызывает extension.Attributes.Add(CreateSchemaAttribute("CreateInParentScope", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
806 Объявляет — XmlSchemaSimpleContent contentModel = new XmlSchemaSimpleContent();
807 Записывает в contentModel.Content значение extension
809 Объявляет — XmlSchemaComplexType propertyType = new XmlSchemaComplexType();
810 Записывает в propertyType.Name значение GetTypeName(ScriptSchemaStandardType.Property)
811 Записывает в propertyType.ContentModel значение contentModel
812 Возвращает propertyType
```

<a id="sym-4536"></a>

## CreateRegexType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 819 · method

```
CreateRegexType()
```

AST · строки 819–837

```
821 Объявляет — XmlSchemaSimpleContentExtension extension = new XmlSchemaSimpleContentExtension();
822 Записывает в extension.BaseTypeName значение s_stringTypeName
824 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Input", s_stringTypeName, XmlSchemaUse.Required))
825 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Pattern", s_stringTypeName, XmlSchemaUse.Required))
826 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Capture", ScriptSchemaStandardType.NameList, XmlSchemaUse.Required))
827 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Optional", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
828 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
830 Объявляет — XmlSchemaSimpleContent contentModel = new XmlSchemaSimpleContent();
831 Записывает в contentModel.Content значение extension
833 Объявляет — XmlSchemaComplexType regexType = new XmlSchemaComplexType();
834 Записывает в regexType.Name значение GetTypeName(ScriptSchemaStandardType.Regex)
835 Записывает в regexType.ContentModel значение contentModel
836 Возвращает regexType
```

<a id="sym-4537"></a>

## CreateStringOpType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 843 · method

```
CreateStringOpType()
```

AST · строки 843–861

```
845 Объявляет — XmlSchemaSimpleContentExtension extension = new XmlSchemaSimpleContentExtension();
846 Записывает в extension.BaseTypeName значение s_stringTypeName
848 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Input", s_stringTypeName, XmlSchemaUse.Required))
849 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Output", s_stringTypeName, XmlSchemaUse.Required))
850 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Method", s_stringTypeName, XmlSchemaUse.Required))
851 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Arguments", s_stringTypeName, XmlSchemaUse.Optional))
852 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
854 Объявляет — XmlSchemaSimpleContent contentModel = new XmlSchemaSimpleContent();
855 Записывает в contentModel.Content значение extension
857 Объявляет — XmlSchemaComplexType stringOpType = new XmlSchemaComplexType();
858 Записывает в stringOpType.Name значение GetTypeName(ScriptSchemaStandardType.StringOp)
859 Записывает в stringOpType.ContentModel значение contentModel
860 Возвращает stringOpType
```

<a id="sym-4538"></a>

## CreateMacroType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 867 · method

```
CreateMacroType()
```

AST · строки 867–882

```
869 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
870 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(ScriptSchemaStandardType.MacroBody)
871 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
872 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Arguments", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
873 Вызывает extension.Attributes.Add(CreateSchemaAttribute("OptionalArguments", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
875 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
876 Записывает в contentModel.Content значение extension
878 Объявляет — XmlSchemaComplexType complexType = new XmlSchemaComplexType();
879 Записывает в complexType.Name значение GetTypeName(ScriptSchemaStandardType.Macro)
880 Записывает в complexType.ContentModel значение contentModel
881 Возвращает complexType
```

<a id="sym-4539"></a>

## CreateMacroBodyType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 888 · method

```
CreateMacroBodyType(Dictionary<string, XmlSchemaComplexType> taskNameToType)
```

AST · строки 888–930

```
890 Объявляет — XmlSchemaChoice macroChoice = new XmlSchemaChoice();
891 Записывает в macroChoice.MinOccurs значение 0
892 Записывает в macroChoice.MaxOccursString значение "unbounded"
895 Вызывает macroChoice.Items.Add(CreateSchemaElement("Include", ScriptSchemaStandardType.Include))
896 Вызывает macroChoice.Items.Add(CreateSchemaElement("Option", ScriptSchemaStandardType.Option))
897 Вызывает macroChoice.Items.Add(CreateSchemaElement("EnvVar", ScriptSchemaStandardType.EnvVar))
898 Вызывает macroChoice.Items.Add(CreateSchemaElement("Property", ScriptSchemaStandardType.Property))
899 Вызывает macroChoice.Items.Add(CreateSchemaElement("Regex", ScriptSchemaStandardType.Regex))
900 Вызывает macroChoice.Items.Add(CreateSchemaElement("StringOp", ScriptSchemaStandardType.StringOp))
901 Вызывает macroChoice.Items.Add(CreateSchemaElement("Macro", ScriptSchemaStandardType.Macro))
902 Вызывает macroChoice.Items.Add(CreateSchemaElement("Agent", ScriptSchemaStandardType.Agent))
903 Вызывает macroChoice.Items.Add(CreateSchemaElement("Aggregate", ScriptSchemaStandardType.Aggregate))
904 Вызывает macroChoice.Items.Add(CreateSchemaElement("Artifact", ScriptSchemaStandardType.Artifact))
905 Вызывает macroChoice.Items.Add(CreateSchemaElement("Report", ScriptSchemaStandardType.Report))
906 Вызывает macroChoice.Items.Add(CreateSchemaElement("Badge", ScriptSchemaStandardType.Badge))
907 Вызывает macroChoice.Items.Add(CreateSchemaElement("Notify", ScriptSchemaStandardType.Notify))
908 Вызывает macroChoice.Items.Add(CreateSchemaElement("Trace", ScriptSchemaStandardType.Trace))
909 Вызывает macroChoice.Items.Add(CreateSchemaElement("Warning", ScriptSchemaStandardType.Warning))
910 Вызывает macroChoice.Items.Add(CreateSchemaElement("Error", ScriptSchemaStandardType.Error))
911 Вызывает macroChoice.Items.Add(CreateSchemaElement("Expand", ScriptSchemaStandardType.Expand))
912 Вызывает macroChoice.Items.Add(CreateSchemaElement("Label", ScriptSchemaStandardType.Label))
915 Вызывает macroChoice.Items.Add(CreateSchemaElement("Node", ScriptSchemaStandardType.Node))
918 Вызывает macroChoice.Items.Add(CreateDoElement(ScriptSchemaStandardType.NodeBody))
919 Вызывает macroChoice.Items.Add(CreateSwitchElement(ScriptSchemaStandardType.NodeBody))
920 Вызывает macroChoice.Items.Add(CreateForEachElement(ScriptSchemaStandardType.NodeBody))
921 Перебор — foreach (KeyValuePair<string, XmlSchemaComplexType> pair in taskNameToType.OrderBy(x => x.Key))
923   Вызывает macroChoice.Items.Add(CreateSchemaElement(pair.Key, new XmlQualifiedName(pair.Value.Name, NamespaceUri)))
926 Объявляет — XmlSchemaComplexType nodeType = new XmlSchemaComplexType();
927 Записывает в nodeType.Name значение GetTypeName(ScriptSchemaStandardType.MacroBody)
928 Записывает в nodeType.Particle значение macroChoice
929 Возвращает nodeType
```

<a id="sym-4540"></a>

## CreateExtendType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 936 · method

```
CreateExtendType()
```

AST · строки 936–949

```
938 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
939 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(ScriptSchemaStandardType.MacroBody)
940 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.Name, XmlSchemaUse.Required))
942 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
943 Записывает в contentModel.Content значение extension
945 Объявляет — XmlSchemaComplexType complexType = new XmlSchemaComplexType();
946 Записывает в complexType.Name значение GetTypeName(ScriptSchemaStandardType.Extend)
947 Записывает в complexType.ContentModel значение contentModel
948 Возвращает complexType
```

<a id="sym-4541"></a>

## CreateExpandType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 955 · method

```
CreateExpandType()
```

AST · строки 955–966

```
957 Объявляет — XmlSchemaAnyAttribute anyAttribute = new XmlSchemaAnyAttribute();
958 Записывает в anyAttribute.ProcessContents значение XmlSchemaContentProcessing.Skip
960 Объявляет — XmlSchemaComplexType propertyType = new XmlSchemaComplexType();
961 Записывает в propertyType.Name значение GetTypeName(ScriptSchemaStandardType.Expand)
962 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
963 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
964 Записывает в propertyType.AnyAttribute значение anyAttribute
965 Возвращает propertyType
```

<a id="sym-4542"></a>

## CreateDiagnosticType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 972 · method

```
CreateDiagnosticType(ScriptSchemaStandardType standardType)
```

AST · строки 972–981

```
974 Объявляет — XmlSchemaComplexType propertyType = new XmlSchemaComplexType();
975 Записывает в propertyType.Name значение GetTypeName(standardType)
976 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("Message", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
977 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
978 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("ReportOnExecution", ScriptSchemaStandardType.Boolean, XmlSchemaUse.Optional))
979 Вызывает propertyType.Attributes.Add(CreateSchemaAttribute("ReportOnNodes", ScriptSchemaStandardType.NameList, XmlSchemaUse.Optional))
980 Возвращает propertyType
```

<a id="sym-4543"></a>

## CreateDoElement

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 988 · method

```
CreateDoElement(ScriptSchemaStandardType innerType)
```

AST · строки 988–1004

```
990 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
991 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(innerType)
992 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
994 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
995 Записывает в contentModel.Content значение extension
997 Объявляет — XmlSchemaComplexType schemaType = new XmlSchemaComplexType();
998 Записывает в schemaType.ContentModel значение contentModel
1000 Объявляет — XmlSchemaElement element = new XmlSchemaElement();
1001 Записывает в element.Name значение "Do"
1002 Записывает в element.SchemaType значение schemaType
1003 Возвращает element
```

<a id="sym-4544"></a>

## CreateSwitchElement

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1011 · method

```
CreateSwitchElement(ScriptSchemaStandardType innerType)
```

AST · строки 1011–1049

```
1014 Объявляет — XmlSchemaComplexContentExtension caseExtension = new XmlSchemaComplexContentExtension();
1015 Записывает в caseExtension.BaseTypeName значение GetQualifiedTypeName(innerType)
1016 Вызывает caseExtension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
1018 Объявляет — XmlSchemaComplexContent caseContentModel = new XmlSchemaComplexContent();
1019 Записывает в caseContentModel.Content значение caseExtension
1021 Объявляет — XmlSchemaComplexType caseSchemaType = new XmlSchemaComplexType();
1022 Записывает в caseSchemaType.ContentModel значение caseContentModel
1024 Объявляет — XmlSchemaElement caseElement = new XmlSchemaElement();
1025 Записывает в caseElement.Name значение "Case"
1026 Записывает в caseElement.SchemaType значение caseSchemaType
1027 Записывает в caseElement.MinOccurs значение 0
1028 Записывает в caseElement.MaxOccursString значение "unbounded"
1031 Объявляет — XmlSchemaElement otherwiseElement = new XmlSchemaElement();
1032 Записывает в otherwiseElement.Name значение "Default"
1033 Записывает в otherwiseElement.SchemaTypeName значение GetQualifiedTypeName(innerType)
1034 Записывает в otherwiseElement.MinOccurs значение 0
1035 Записывает в otherwiseElement.MaxOccurs значение 1
1038 Объявляет — XmlSchemaSequence switchSequence = new XmlSchemaSequence();
1039 Вызывает switchSequence.Items.Add(caseElement)
1040 Вызывает switchSequence.Items.Add(otherwiseElement)
1042 Объявляет — XmlSchemaComplexType switchSchemaType = new XmlSchemaComplexType();
1043 Записывает в switchSchemaType.Particle значение switchSequence
1045 Объявляет — XmlSchemaElement switchElement = new XmlSchemaElement();
1046 Записывает в switchElement.Name значение "Switch"
1047 Записывает в switchElement.SchemaType значение switchSchemaType
1048 Возвращает switchElement
```

<a id="sym-4545"></a>

## CreateForEachElement

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1056 · method

```
CreateForEachElement(ScriptSchemaStandardType innerType)
```

AST · строки 1056–1075

```
1058 Объявляет — XmlSchemaComplexContentExtension extension = new XmlSchemaComplexContentExtension();
1059 Записывает в extension.BaseTypeName значение GetQualifiedTypeName(innerType)
1060 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Name", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
1061 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Values", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Required))
1062 Вызывает extension.Attributes.Add(CreateSchemaAttribute("Separator", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
1063 Вызывает extension.Attributes.Add(CreateSchemaAttribute("If", ScriptSchemaStandardType.BalancedString, XmlSchemaUse.Optional))
1065 Объявляет — XmlSchemaComplexContent contentModel = new XmlSchemaComplexContent();
1066 Записывает в contentModel.Content значение extension
1068 Объявляет — XmlSchemaComplexType schemaType = new XmlSchemaComplexType();
1069 Записывает в schemaType.ContentModel значение contentModel
1071 Объявляет — XmlSchemaElement element = new XmlSchemaElement();
1072 Записывает в element.Name значение "ForEach"
1073 Записывает в element.SchemaType значение schemaType
1074 Возвращает element
```

<a id="sym-4546"></a>

## CreateSchemaElement

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1083 · method

```
CreateSchemaElement(string name, ScriptSchemaStandardType schemaType)
```

AST · строки 1083–1086

```
1085 Возвращает CreateSchemaElement(name, GetQualifiedTypeName(schemaType))
```

<a id="sym-4547"></a>

## CreateSchemaElement

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1094 · method

```
CreateSchemaElement(string name, XmlQualifiedName schemaTypeName)
```

AST · строки 1094–1100

```
1096 Объявляет — XmlSchemaElement element = new XmlSchemaElement();
1097 Записывает в element.Name значение name
1098 Записывает в element.SchemaTypeName значение schemaTypeName
1099 Возвращает element
```

<a id="sym-4548"></a>

## CreateSchemaAttribute

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1109 · method

```
CreateSchemaAttribute(string name, ScriptSchemaStandardType schemaType, XmlSchemaUse use)
```

AST · строки 1109–1112

```
1111 Возвращает CreateSchemaAttribute(name, GetQualifiedTypeName(schemaType), use)
```

<a id="sym-4549"></a>

## CreateSchemaAttribute

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1121 · method

```
CreateSchemaAttribute(string name, XmlQualifiedName schemaTypeName, XmlSchemaUse use)
```

AST · строки 1121–1128

```
1123 Объявляет — XmlSchemaAttribute attribute = new XmlSchemaAttribute();
1124 Записывает в attribute.Name значение name
1125 Записывает в attribute.SchemaTypeName значение schemaTypeName
1126 Записывает в attribute.Use значение use
1127 Возвращает attribute
```

<a id="sym-4550"></a>

## CreateSimpleTypeFromUnion

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1136 · method

```
CreateSimpleTypeFromUnion(string name, params XmlSchemaType[] validTypes)
```

AST · строки 1136–1148

```
1138 Объявляет — XmlSchemaSimpleTypeUnion union = new XmlSchemaSimpleTypeUnion();
1139 Перебор — foreach (XmlSchemaType validType in validTypes)
1141   Вызывает union.BaseTypes.Add(validType)
1144 Объявляет — XmlSchemaSimpleType unionType = new XmlSchemaSimpleType();
1145 Записывает в unionType.Name значение name
1146 Записывает в unionType.Content значение union
1147 Возвращает unionType
```

<a id="sym-4551"></a>

## CreateSimpleTypeFromRegex

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1156 · method

```
CreateSimpleTypeFromRegex(string? name, string pattern)
```

AST · строки 1156–1169

```
1158 Объявляет — XmlSchemaPatternFacet patternFacet = new XmlSchemaPatternFacet();
1159 Записывает в patternFacet.Value значение pattern
1161 Объявляет — XmlSchemaSimpleTypeRestriction restriction = new XmlSchemaSimpleTypeRestriction();
1162 Записывает в restriction.BaseTypeName значение s_stringTypeName
1163 Вызывает restriction.Facets.Add(patternFacet)
1165 Объявляет — XmlSchemaSimpleType simpleType = new XmlSchemaSimpleType();
1166 Записывает в simpleType.Name значение name
1167 Записывает в simpleType.Content значение restriction
1168 Возвращает simpleType
```

<a id="sym-4552"></a>

## CreateUserType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1176 · method

```
CreateUserType(string name, Type type)
```

AST · строки 1176–1186

```
1178 Если type.IsEnum
1180   Возвращает CreateSimpleTypeFromUnion(name, CreateEnumType(null, type), CreateSimpleTypeFromRegex(null, StringWithPropertiesPattern))
1183 Иначе
1184   Выбрасывает исключение — throw new Exception($"Cannot create custom type in schema for '{type.Name}'");
```

<a id="sym-4553"></a>

## CreateEnumType

Source/Programs/AutomationTool/BuildGraph/BgSchema.cs, строка 1193 · method

```
CreateEnumType(string? name, Type type)
```

AST · строки 1193–1209

```
1195 Объявляет — XmlSchemaSimpleTypeRestriction restriction = new XmlSchemaSimpleTypeRestriction();
1196 Записывает в restriction.BaseTypeName значение s_stringTypeName
1198 Перебор — foreach (string enumName in Enum.GetNames(type))
1200   Объявляет — XmlSchemaEnumerationFacet facet = new XmlSchemaEnumerationFacet();
1201   Записывает в facet.Value значение enumName
1202   Вызывает restriction.Facets.Add(facet)
1205 Объявляет — XmlSchemaSimpleType schemaType = new XmlSchemaSimpleType();
1206 Записывает в schemaType.Name значение name
1207 Записывает в schemaType.Content значение restriction
1208 Возвращает schemaType
```

<a id="sym-4554"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 13 · method

```
ExecuteAsync(JobContext Job, Dictionary<string, HashSet<FileReference>> TagNameToFileSet)
```

Явное объявление · строки 13–13

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4555"></a>

## BgExpressionNodeExecutor

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 21 · method

```
BgExpressionNodeExecutor(BgExpressionNode node)
```

Границы Ctags · строки 21–24

```
23 Записывает в Node значение node
```

<a id="sym-4556"></a>

## BgScriptNodeExecutor

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 44 · method

```
BgScriptNodeExecutor(string name, IReadOnlyList<BgNodeOutput> inputs, IReadOnlyList<string> outputNames, IReadOnlyList<BgNode> inputDependencies, IReadOnlyList<BgNode> orderDependencies, IReadOnlyList<FileReference> requiredTokens)
```

Границы Ctags · строки 44–47

```
46 Пустое тело функции.
```

<a id="sym-4557"></a>

## Bind

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 49 · method

```
Bind(Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<string, BgNodeOutput> tagNameToNodeOutput, IBgScriptReaderContext context, ILogger logger)
```

AST · строки 49–65

```
51 Объявляет — bool bResult = true;
52 Перебор — foreach (BgTask TaskInfo in Node.Tasks)
54   Объявляет — BgTaskImpl? boundTask = BindTask(TaskInfo, nameToTask, tagNameToNodeOutput, context, logger);
55   Если boundTask == null
57     Записывает в bResult значение false
60   Иначе
61     Вызывает _boundTasks.Add(boundTask)
64 Возвращает bResult
```

<a id="sym-4558"></a>

## BindTask

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 67 · method

```
BindTask(BgTask TaskInfo, Dictionary<string, ScriptTaskBinding> NameToTask, IReadOnlyDictionary<string, BgNodeOutput> TagNameToNodeOutput, IBgScriptReaderContext Context, ILogger Logger)
```

AST · строки 67–165

```
70 Объявляет — ScriptTaskBinding? Task;
71 Если !NameToTask.TryGetValue(TaskInfo.Name, out Task)
73   Вызывает Logger.LogScriptError(TaskInfo.Location, "Unknown task '{TaskName}'", TaskInfo.Name)
74   Возвращает null
78 Объявляет — bool bHasRequiredAttributes = true;
79 Перебор — foreach (ScriptTaskParameterBinding Parameter in Task.NameToParameter.Values)
81   Если !Parameter.Optional && !TaskInfo.Arguments.ContainsKey(Parameter.Name)
83     Вызывает Logger.LogScriptError(TaskInfo.Location, "Missing required attribute - {AttrName}", Parameter.Name)
84     Записывает в bHasRequiredAttributes значение false
89 Объявляет — object ParametersObject = Activator.CreateInstance(Task.ParametersClass)!;
90 Перебор — foreach ((string Name, string Value) in TaskInfo.Arguments)
93   Объявляет — ScriptTaskParameterBinding? Parameter;
94   Если !Task.NameToParameter.TryGetValue(Name, out Parameter)
96     Вызывает Logger.LogScriptError(TaskInfo.Location, "Unknown attribute '{AttrName}'", Name)
97     Переходит к следующей итерации — continue;
101   Если Parameter.CollectionType == null
104     Объявляет — object? FieldValue = ParseValue(Value, Parameter.ValueType, Context);
105     Вызывает Parameter.FieldInfo.SetValue(ParametersObject, FieldValue)
108   Иначе
110     Объявляет — object? CollectionValue = Parameter.FieldInfo.GetValue(ParametersObject);
111     Если CollectionValue == null
113       Записывает в CollectionValue значение Activator.CreateInstance(Parameter.FieldInfo.FieldType)!
114       Вызывает Parameter.FieldInfo.SetValue(ParametersObject, CollectionValue)
118     Объявляет — List<string> ValueStrings = BgTaskImpl.SplitDelimitedList(Value);
119     Перебор — foreach (string ValueString in ValueStrings)
121       Объявляет — object ElementValue = ParseValue(ValueString, Parameter.ValueType, Context)!;
122       Вызывает Parameter.CollectionType.InvokeMember("Add", BindingFlags.InvokeMethod | BindingFlags.Instance | BindingFlags.Public, null, CollectionValue, new object[] { ElementValue })
128 Если !bHasRequiredAttributes
130   Возвращает null
134 Объявляет — BgTaskImpl NewTask = (BgTaskImpl)Activator.CreateInstance(Task.TaskClass, ParametersObject)!;
137 Записывает в NewTask.SourceLocation значение TaskInfo.Location
140 Перебор — foreach (string ReadTagName in NewTask.FindConsumedTagNames())
142   Объявляет — BgNodeOutput? Output;
143   Если TagNameToNodeOutput.TryGetValue(ReadTagName, out Output)
145     Если Output != null && Output.ProducingNode != Node && !Node.Inputs.Contains(Output)
147       Вызывает Logger.LogScriptError(TaskInfo.Location, "The tag '{TagName}' is not a dependency of node '{Node}'", ReadTagName, Node.Name)
153 Перебор — foreach (string ModifiedTagName in NewTask.FindProducedTagNames())
155   Объявляет — BgNodeOutput? Output;
156   Если TagNameToNodeOutput.TryGetValue(ModifiedTagName, out Output)
158     Если Output != null && !Node.Outputs.Contains(Output)
160       Вызывает Logger.LogScriptError(TaskInfo.Location, "The tag '{TagName}' is created by '{Node}', and cannot be modified downstream", Output.TagName, Output.ProducingNode.Name)
164 Возвращает NewTask
```

<a id="sym-4559"></a>

## ParseValue

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 174 · method

```
ParseValue(string ValueText, Type ValueType, IBgScriptReaderContext Context)
```

AST · строки 174–203

```
177 Если ValueType.IsEnum
179   Возвращает Enum.Parse(ValueType, ValueText)
181 Иначе
181   Если ValueType == typeof(Boolean)
183     Возвращает BgCondition.EvaluateAsync(ValueText, Context).Result
185   Иначе
185     Если ValueType == typeof(FileReference)
187       Возвращает BgTaskImpl.ResolveFile(ValueText)
189     Иначе
189       Если ValueType == typeof(DirectoryReference)
191         Возвращает BgTaskImpl.ResolveDirectory(ValueText)
194 Объявляет — TypeConverter Converter = TypeDescriptor.GetConverter(ValueType);
195 Если Converter.CanConvertFrom(typeof(string))
197   Возвращает Converter.ConvertFromString(ValueText)
200 Иначе
201   Возвращает Convert.ChangeType(ValueText, ValueType)
```

<a id="sym-4560"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptNode.cs, строка 211 · method

```
ExecuteAsync(JobContext Job, Dictionary<string, HashSet<FileReference>> TagNameToFileSet)
```

AST · строки 211–272

```
214 Объявляет — HashSet<FileReference> BuildProducts = TagNameToFileSet[Node.DefaultOutput.TagName];
215 Цикл — for (int Idx = 0; Idx < _boundTasks.Count; Idx++)
217   Область использования — using (IScope Scope = GlobalTracer.Instance.BuildSpan("Task").WithTag("resource", _boundTasks[Idx].GetTraceName()).StartActive())
219     Объявляет — ITaskExecutor Executor = _boundTasks[Idx].GetExecutor();
220     Если Executor == null
223       Защищённый блок — try
225         Вызывает _boundTasks[Idx].GetTraceMetadata(Scope.Span, "")
226         Операция — await _boundTasks[Idx].ExecuteAsync(Job, BuildProducts, TagNameToFileSet)
228         Обработчик исключения — catch (Exception Ex)
230           Вызывает ExceptionUtils.AddContext(Ex, "while executing task {0}", _boundTasks[Idx].GetTraceString())
231           Если _boundTasks[Idx].SourceLocation != null
233             Вызывает ExceptionUtils.AddContext(Ex, "at {0}({1})", _boundTasks[Idx].SourceLocation.File, _boundTasks[Idx].SourceLocation.LineNumber)
235           Выбрасывает исключение — throw;
239     Иначе
240       Вызывает _boundTasks[Idx].GetTraceMetadata(Scope.Span, "1.")
243       Объявляет — int FirstIdx = Idx;
244       Цикл с условием — while (Idx + 1 < Node.Tasks.Count && Executor.Add(_boundTasks[Idx + 1]))
246         Операция — Idx++
247         Вызывает _boundTasks[Idx].GetTraceMetadata(Scope.Span, string.Format("{0}.", 1 + Idx - FirstIdx))
249       Защищённый блок — try
251         Операция — await Executor.ExecuteAsync(Job, BuildProducts, TagNameToFileSet)
253         Обработчик исключения — catch (Exception Ex)
255           Цикл — for (int TaskIdx = FirstIdx; TaskIdx <= Idx; TaskIdx++)
257             Вызывает ExceptionUtils.AddContext(Ex, "while executing {0}", _boundTasks[TaskIdx].GetTraceString())
259           Если _boundTasks[FirstIdx].SourceLocation != null
261             Вызывает ExceptionUtils.AddContext(Ex, "at {0}({1})", _boundTasks[FirstIdx].SourceLocation.File, _boundTasks[FirstIdx].SourceLocation.LineNumber)
263           Выбрасывает исключение — throw;
270 Вызывает BuildProducts.RemoveWhere(x => !FileReference.Exists(x))
271 Возвращает true
```

<a id="sym-4561"></a>

## BgScriptLocation

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 42 · method

```
BgScriptLocation(FileReference file, int lineNumber)
```

Границы Ctags · строки 42–46

```
44 Записывает в File значение file
45 Записывает в LineNumber значение lineNumber
```

<a id="sym-4562"></a>

## BgScriptDocument

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 77 · method

```
BgScriptDocument(FileReference file, ILogger logger)
```

Границы Ctags · строки 77–81

```
79 Записывает в File значение file
80 Записывает в Logger значение logger
```

<a id="sym-4563"></a>

## CreateElement

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 86 · method

```
CreateElement(string? prefix, string? localName, string? namespaceUri)
```

AST · строки 86–90

```
88 Объявляет — BgScriptLocation location = new BgScriptLocation(File, _lineInfo!.LineNumber);
89 Возвращает new BgScriptElement(location, prefix!, localName!, namespaceUri!, this)
```

<a id="sym-4564"></a>

## TryRead

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 101 · method

```
TryRead(FileReference file, byte[] data, BgScriptSchema? schema, ILogger logger, [NotNullWhen(true)] out BgScriptDocument? outDocument)
```

AST · строки 101–158

```
103 Объявляет — BgScriptDocument document = new BgScriptDocument(file, logger);
105 Объявляет — XmlReaderSettings settings = new XmlReaderSettings();
106 Если schema != null
108   Вызывает settings.Schemas.Add(schema.CompiledSchema)
109   Записывает в settings.ValidationType значение ValidationType.Schema
110   Обновляет settings.ValidationEventHandler операцией += с document.ValidationEvent
113 Область использования — using (MemoryStream stream = new MemoryStream(data))
114   Область использования — using (XmlReader reader = XmlReader.Create(stream, settings))
117     Записывает в document._lineInfo значение (IXmlLineInfo)reader
118     Защищённый блок — try
120       Вызывает document.Load(reader)
122       Обработчик исключения — catch (XmlException ex)
124         Если !document._hasErrors
126           Объявляет — BgScriptLocation location = new BgScriptLocation(file, ex.LineNumber);
127           Вызывает logger.LogScriptError(location, "{Message}", ex.Message)
128           Записывает в document._hasErrors значение true
133     Если document._hasErrors
135       Записывает в outDocument значение null
136       Возвращает false
140     Если document.DocumentElement!.Name != BgScriptSchema.RootElementName
142       Объявляет — BgScriptLocation location = new BgScriptLocation(file, 1);
143       Вызывает logger.LogScriptError(location, "Script does not have a root element called '{ElementName}'", BgScriptSchema.RootElementName)
144       Записывает в outDocument значение null
145       Возвращает false
147     Если document.DocumentElement.NamespaceURI != BgScriptSchema.NamespaceUri
149       Объявляет — BgScriptLocation location = new BgScriptLocation(file, 1);
150       Вызывает logger.LogScriptError(location, "Script root element is not in the '{Namespace}' namespace (add the xmlns=\"{NewNamespace}\" attribute)", BgScriptSchema.NamespaceUri, BgScriptSchema.NamespaceUri)
151       Записывает в outDocument значение null
152       Возвращает false
156 Записывает в outDocument значение document
157 Возвращает true
```

<a id="sym-4565"></a>

## BgScriptElement

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 193 · method

```
BgScriptElement(BgScriptLocation location, string prefix, string localName, string namespaceUri, BgScriptDocument document)
```

Границы Ctags · строки 193–197

```
196 Записывает в Location значение location
```

<a id="sym-4566"></a>

## BgScriptMacro

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 237 · method

```
BgScriptMacro(string name, BgScriptElement element, Dictionary<string, int> argumentNameToIndex, int numRequiredArguments)
```

Границы Ctags · строки 237–244

```
239 Записывает в Name значение name
240 Вызывает Elements.Add(element)
241 Записывает в NumArguments значение argumentNameToIndex.Count
242 Записывает в NumRequiredArguments значение numRequiredArguments
243 Записывает в ArgumentNameToIndex значение argumentNameToIndex
```

<a id="sym-4567"></a>

## LogScriptError

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 255 · method

```
LogScriptError(this ILogger logger, BgScriptLocation location, string format, params object[] args)
```

AST · строки 255–265

```
257 Объявляет — object[] allArgs = new object[args.Length + 2];
258 Записывает в allArgs[0] значение location.File
259 Записывает в allArgs[1] значение location.LineNumber
260 Вызывает args.CopyTo(allArgs, 2)
262 Операция — #pragma warning disable CA2254 // Message templates should be constant
263 Вызывает logger.LogError(KnownLogEvents.AutomationTool_BuildGraphScript, $"{{Script}}({{Line}}): error: {format}", allArgs)
264 Операция — #pragma warning restore CA2254
```

<a id="sym-4568"></a>

## LogScriptWarning

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 270 · method

```
LogScriptWarning(this ILogger logger, BgScriptLocation location, string format, params object[] args)
```

AST · строки 270–280

```
272 Объявляет — object[] allArgs = new object[args.Length + 2];
273 Записывает в allArgs[0] значение location.File
274 Записывает в allArgs[1] значение location.LineNumber
275 Вызывает args.CopyTo(allArgs, 2)
277 Операция — #pragma warning disable CA2254 // Message templates should be constant
278 Вызывает logger.LogWarning(KnownLogEvents.AutomationTool_BuildGraphScript, $"{{Script}}({{Line}}): warning: {format}", allArgs)
279 Операция — #pragma warning restore CA2254
```

<a id="sym-4569"></a>

## BgScriptNode

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 296 · method

```
BgScriptNode(string name, IReadOnlyList<BgNodeOutput> inputs, IReadOnlyList<BgNodeOutput> optionalInputs, IReadOnlyList<string> outputNames, IReadOnlyList<BgNodeDef> inputDependencies, IReadOnlyList<BgNodeDef> optionalInputDependencies, IReadOnlyList<BgNodeDef> orderDependencies, IReadOnlyList<FileReference> requiredTokens, IReadOnlyList<string> ignoreModified)
```

Границы Ctags · строки 296–299

```
298 Пустое тело функции.
```

<a id="sym-4570"></a>

## BgScriptReader

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 377 · method

```
BgScriptReader(DirectoryReference rootDir, IDictionary<string, string?> defaultProperties, IReadOnlyDictionary<string, string> arguments, string? singleNodeName, BgScriptSchema? schema, ILogger logger)
```

Границы Ctags · строки 377–393

```
379 Записывает в _rootDir значение rootDir
381 Записывает в Schema значение schema
382 Записывает в Logger значение logger
384 Вызывает EnterScope()
386 Записывает в _arguments значение new Dictionary<string, string>(arguments, StringComparer.OrdinalIgnoreCase)
387 Записывает в _singleNodeName значение singleNodeName
389 Перебор — foreach (KeyValuePair<string, string?> pair in defaultProperties)
391   Вызывает SetPropertyValue(null!, pair.Key, pair.Value)
```

<a id="sym-4571"></a>

## ReadAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 406 · method

```
ReadAsync(FileReference file, DirectoryReference rootDir, Dictionary<string, string> arguments, Dictionary<string, string?> defaultProperties, BgScriptSchema? schema, ILogger logger, string? singleNodeName = null)
```

AST · строки 406–442

```
409 Объявляет — BgScriptReader reader = new BgScriptReader(rootDir, defaultProperties, arguments, singleNodeName, schema, logger);
410 Если !await reader.TryReadAsync(file) || reader.NumErrors > 0
412   Возвращает null
416 Объявляет — HashSet<string> validArgumentNames = new HashSet<string>(reader._graph.Options.Select(x => x.Name), StringComparer.OrdinalIgnoreCase);
417 Вызывает validArgumentNames.Add("PreflightChange")
420 Перебор — foreach (string defaultPropertyKey in defaultProperties.Keys)
422   Вызывает validArgumentNames.Add(defaultPropertyKey)
425 Объявляет — bool hasInvalidArguments = false;
426 Перебор — foreach (string argumentName in arguments.Keys)
428   Если !validArgumentNames.Contains(argumentName)
430     Записывает в hasInvalidArguments значение true
431     Вызывает logger.LogWarning(KnownLogEvents.AutomationTool_BuildGraphScript, "Unknown argument '{ArgumentName}' for '{Script}'", argumentName, file)
435 Если hasInvalidArguments
437   Вызывает logger.LogInformation("Valid arguments for '{Script}': {Arguments}", file, String.Join(", ", validArgumentNames.OrderBy(x => x, StringComparer.OrdinalIgnoreCase)))
441 Возвращает reader._graph
```

<a id="sym-4572"></a>

## TryReadAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 448 · method

```
TryReadAsync(FileReference file)
```

AST · строки 448–472

```
451 Объявляет — byte[]? data = await FileReference.ReadAllBytesAsync(file);
452 Если data == null
454   Вызывает Logger.LogError("Unable to open file {File}", file)
455   Операция — NumErrors++
456   Возвращает false
460 Объявляет — BgScriptDocument? document;
461 Если !BgScriptDocument.TryRead(file, data, Schema, Logger, out document)
463   Операция — NumErrors++
464   Возвращает false
467 Вызывает _includedScripts.Add(file)
470 Операция — await ReadGraphBodyAsync(document.DocumentElement!)
471 Возвращает true
```

<a id="sym-4573"></a>

## ReadGraphBodyAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 478 · method

```
ReadGraphBodyAsync(XmlElement element)
```

AST · строки 478–558

```
480 Перебор — foreach (BgScriptElement childElement in element.ChildNodes.OfType<BgScriptElement>())
482   Выбор ветви — switch (childElement.Name)
483     Операция — { case "Include": await ReadIncludeAsync(childElement); break; case "Option": await ReadOptionAsync(childElement); break; case "Property": await ReadPropertyAsync(childElement); break; case "Regex": await ReadRegexAsync(childElement); break; case "StringOp": await ReadStringOpAsync(childElement); break; case "EnvVar": await ReadEnvVarAsync(childElement); break; case "Macro": ReadMacro(childElement); break; case "Extend": await ReadExtendAsync(childElement); break; case "Agent": await ReadAgentAsync(childElement); break; case "Aggregate": await ReadAggregateAsync(childElement); break; case "Artifact": await ReadArtifactAsync(childElement); break; case "Report": await ReadReportAsync(childElement); break; case "Badge": await ReadBadgeAsync(childElement); break; case "Label": await ReadLabelAsync(childElement); break; case "Notify": await ReadNotifierAsync(childElement); break; case "Trace": await ReadDiagnosticAsync(childElement, LogLevel.Information); break; case "Warning": await ReadDiagnosticAsync(childElement, LogLevel.Warning); break; case "Error": await ReadDiagnosticAsync(childElement, LogLevel.Error); break; case "Do": await ReadBlockAsync(childElement, ReadGraphBodyAsync); break; case "Switch": await ReadSwitchAsync(childElement, ReadGraphBodyAsync); break; case "ForEach": await ReadForEachAsync(childElement, ReadGraphBodyAsync); break; case "Expand": await ReadExpandAsync(childElement, ReadGraphBodyAsync); break; case "Annotate": await ReadAnnotationAsync(childElement); break; default: LogError(childElement, "Invalid element '{ElementName}'", childElement.Name); break; }
```

<a id="sym-4574"></a>

## EnterScope

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 563 · method

```
EnterScope()
```

AST · строки 563–567

```
565 Вызывает ScopedProperties.Add(new Dictionary<string, string?>(StringComparer.OrdinalIgnoreCase))
566 Вызывает _shadowProperties.Add(new HashSet<string>(StringComparer.OrdinalIgnoreCase))
```

<a id="sym-4575"></a>

## LeaveScope

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 572 · method

```
LeaveScope()
```

AST · строки 572–576

```
574 Вызывает ScopedProperties.RemoveAt(ScopedProperties.Count - 1)
575 Вызывает _shadowProperties.RemoveAt(_shadowProperties.Count - 1)
```

<a id="sym-4576"></a>

## SetPropertyValue

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 585 · method

```
SetPropertyValue(BgScriptElement element, string name, string? value, bool createInParentScope = false)
```

AST · строки 585–626

```
588 Объявляет — int scopeIdx = 0;
589 Цикл с условием — while (scopeIdx < ScopedProperties.Count - 1 && !ScopedProperties[scopeIdx].ContainsKey(name))
591   Операция — scopeIdx++
594 Если createInParentScope
596   Если scopeIdx != ScopedProperties.Count - 1
598     Вызывает LogError(element, "Property '{PropertyName}' was already used in a parent scope but has CreateInParentScope=\"true\". Rename the property to avoid the conflict or disable CreateInParentScope.", name)
599     Завершает вызов без значения
601   Иначе
601     Если (scopeIdx - 1) < 0
603       Вызывает LogError(element, "Property '{Propertyname}' has CreateInParentScope=\"true\" but has no parent scope.", name)
604       Завершает вызов без значения
607     Иначе
608       Операция — scopeIdx--
612 Если _shadowProperties[scopeIdx].Contains(name)
615   Вызывает LogError(element, "Property '{PropertyName}' was already used in a child scope. Move this definition before the previous usage if they are intended to share scope, or use a different name.", name)
618 Иначе
620   Цикл — for (int idx = 0; idx < scopeIdx; idx++)
622     Вызывает _shadowProperties[idx].Add(name)
624   Записывает в ScopedProperties[scopeIdx][name] значение value
```

<a id="sym-4577"></a>

## TryGetPropertyValue

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 634 · method

```
TryGetPropertyValue(string name, out string? value)
```

AST · строки 634–672

```
636 Объявляет — int valueLength = 0;
637 Если name.Contains(':', StringComparison.Ordinal)
639   Объявляет — string[] tokens = name.Split(':');
640   Записывает в name значение tokens[0]
641   Записывает в valueLength значение Int32.Parse(tokens[1])
645 Цикл — for (int scopeIdx = ScopedProperties.Count - 1; scopeIdx >= 0; scopeIdx--)
647   Объявляет — string? scopeValue;
648   Если ScopedProperties[scopeIdx].TryGetValue(name, out scopeValue)
650     Записывает в value значение scopeValue
654     Если value != null && value.Length > Math.Abs(valueLength)
656       Если valueLength > 0
658         Записывает в value значение value.Substring(0, valueLength)
660       Если valueLength < 0
662         Записывает в value значение value.Substring(value.Length + valueLength, -valueLength)
665     Возвращает true
670 Записывает в value значение null
671 Возвращает false
```

<a id="sym-4578"></a>

## ReadIncludeAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 678 · method

```
ReadIncludeAsync(BgScriptElement element)
```

AST · строки 678–731

```
680 Если await EvaluateConditionAsync(element)
682   Объявляет — string basePath = element.Location.File.MakeRelativeTo(_rootDir).Replace(Path.DirectorySeparatorChar, '/');
684   Объявляет — HashSet<FileReference> files = new HashSet<FileReference>();
685   Перебор — foreach (string script in ReadListAttribute(element, "Script"))
687     Объявляет — string? includePath = CombinePaths(basePath, script);
688     Если includePath == null
690       Вызывает LogError(element, $"Path '{script}' cannot be combined with '{basePath}'")
692     Иначе
692       Если Regex.IsMatch(includePath, @"\*|\?|\.\.\.")
694         Вызывает files.UnionWith(FindMatchingFiles(_rootDir, includePath))
697       Иначе
698         Вызывает files.Add(new FileReference(includePath))
702   Перебор — foreach (FileReference file in files.OrderBy(x => x.FullName, StringComparer.OrdinalIgnoreCase))
705     Объявляет — bool ignoreDuplicateIncludes = false;
706     Объявляет — const string AttributeName = "IgnoreDuplicateIncludes";
707     Если element.HasAttribute(AttributeName)
709       Защищённый блок — try
711         Объявляет — string text = ExpandProperties(element, element.GetAttribute(AttributeName));
712         Если await BgCondition.EvaluateAsync(text, new BgConditionContext(_rootDir))
714           Записывает в ignoreDuplicateIncludes значение true
717         Обработчик исключения — catch (BgConditionException ex)
719           Вызывает LogError(element, "Error in condition: {Message}", ex.Message)
720           Завершает вызов без значения
724     Если !ignoreDuplicateIncludes || !_includedScripts.Contains(file)
726       Вызывает Logger.LogDebug("Including file {File}", file)
727       Операция — await TryReadAsync(file)
```

<a id="sym-4579"></a>

## CombinePaths

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 736 · method

```
CombinePaths(string basePath, string nextPath)
```

AST · строки 736–769

```
738 Если Path.IsPathRooted(nextPath)
740   Возвращает nextPath
743 Объявляет — List<string> fragments = new List<string>(basePath.Split('/'));
744 Вызывает fragments.RemoveAt(fragments.Count - 1)
746 Перебор — foreach (string appendFragment in nextPath.Split('/'))
748   Если appendFragment.Equals(".", StringComparison.Ordinal)
750     Переходит к следующей итерации — continue;
752   Иначе
752     Если appendFragment.Equals("..", StringComparison.Ordinal)
754       Если fragments.Count > 0
756         Вызывает fragments.RemoveAt(fragments.Count - 1)
759       Иначе
760         Возвращает null
764     Иначе
765       Вызывает fragments.Add(appendFragment)
768 Возвращает String.Join('/', fragments)
```

<a id="sym-4580"></a>

## FindMatchingFiles

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 774 · method

```
FindMatchingFiles(DirectoryReference rootDir, string pattern)
```

AST · строки 774–780

```
776 Объявляет — FileFilter filter = new FileFilter();
777 Вызывает filter.AddRule(pattern, FileFilterType.Include)
779 Возвращает filter.ApplyToDirectory(rootDir, true)
```

<a id="sym-4581"></a>

## ReadOptionAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 786 · method

```
ReadOptionAsync(BgScriptElement element)
```

AST · строки 786–844

```
788 Если await EvaluateConditionAsync(element)
790   Объявляет — string name = ReadAttribute(element, "Name");
791   Если ValidateName(element, name)
794     Если ScopedProperties.Count > 1
796       Вызывает LogError(element, "Incorrect scope depth for reading option settings")
797       Завершает вызов без значения
801     Объявляет — string? existingValue;
802     Если TryGetPropertyValue(name, out existingValue) && existingValue != null
805       Объявляет — string restrict = ReadAttribute(element, "Restrict");
806       Если !String.IsNullOrEmpty(restrict) && !Regex.IsMatch(existingValue, "^" + restrict + "$", RegexOptions.IgnoreCase)
808         Вызывает LogError(element, "'{Name} is already set to '{ExistingValue}', which does not match the given restriction ('{Restrict}')", name, existingValue, restrict)
812     Иначе
814       Объявляет — BgStringOptionDef option = new BgStringOptionDef(name);
815       Записывает в option.Description значение ReadAttribute(element, "Description")
816       Записывает в option.DefaultValue значение ReadAttribute(element, "DefaultValue")
817       Вызывает _graph.Options.Add(option)
820       Объявляет — string? value;
821       Если !_arguments.TryGetValue(name, out value)
823         Записывает в value значение option.DefaultValue
825       Вызывает SetPropertyValue(element, name, value)
828       Объявляет — string restrict = ReadAttribute(element, "Restrict");
829       Если !String.IsNullOrEmpty(restrict)
831         Объявляет — string pattern = "^(" + restrict + ")$";
832         Если !Regex.IsMatch(value, pattern, RegexOptions.IgnoreCase)
834           Вызывает LogError(element, "'{Value}' is not a valid value for '{Name}' (required: '{Restrict}')", value, name, restrict)
836         Если option.DefaultValue != value && !Regex.IsMatch(option.DefaultValue, pattern, RegexOptions.IgnoreCase)
838           Вызывает LogError(element, "Default value '{DefaultValue}' is not valid for '{Name}' (required: '{Restrict}')", option.DefaultValue, name, restrict)
```

<a id="sym-4582"></a>

## ReadPropertyAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 850 · method

```
ReadPropertyAsync(BgScriptElement element)
```

AST · строки 850–921

```
852 Если await EvaluateConditionAsync(element)
854   Объявляет — string name = ReadAttribute(element, "Name");
855   Если ValidateName(element, name)
857     Объявляет — string value = ReadAttribute(element, "Value");
858     Если element.HasChildNodes
860       Объявляет — StringBuilder builder = new StringBuilder(value);
861       Если ReadBooleanAttribute(element, "Multiline", false)
864         Объявляет — int prefixLen = -1;
866         Объявляет — List<string> lines = new List<string>(element.InnerText.Split('\n'));
867         Цикл с условием — while (lines.Count > 0 && String.IsNullOrWhiteSpace(lines[0]))
869           Вызывает lines.RemoveAt(0)
871         Цикл с условием — while (lines.Count > 0 && String.IsNullOrWhiteSpace(lines[^1]))
873           Вызывает lines.RemoveAt(lines.Count - 1)
876         Перебор — foreach (string line in lines)
878           Объявляет — int whitespaceLen = 0;
879           Цикл с условием — while (whitespaceLen < line.Length && Char.IsWhiteSpace(line[whitespaceLen]))
881             Операция — whitespaceLen++
884           Если prefixLen == -1
886             Записывает в prefixLen значение whitespaceLen
889           Записывает в whitespaceLen значение Math.Min(whitespaceLen, prefixLen)
890           Вызывает builder.AppendLine(line.Substring(whitespaceLen))
894       Иначе
896         Объявляет — string separator = ";";
897         Если element.HasAttribute("Separator")
899           Записывает в separator значение ReadAttribute(element, "Separator")
903         Перебор — foreach (string line in element.InnerText.Split('\n'))
905           Объявляет — string trimLine = ExpandProperties(element, line.Trim());
906           Если trimLine.Length > 0
908             Если builder.Length > 0
910               Вызывает builder.Append(separator)
912             Вызывает builder.Append(trimLine)
916       Записывает в value значение builder.ToString()
918     Вызывает SetPropertyValue(element, name, value, ReadBooleanAttribute(element, "CreateInParentScope", false))
```

<a id="sym-4583"></a>

## ReadRegexAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 927 · method

```
ReadRegexAsync(BgScriptElement element)
```

AST · строки 927–975

```
929 Если await EvaluateConditionAsync(element)
932   Объявляет — string regexString = ReadAttribute(element, "Pattern");
935   Объявляет — Regex? regexValue = ParseRegex(element, regexString);
936   Если regexValue != null
939     Объявляет — string[] captureNames = ReadListAttribute(element, "Capture");
942     Объявляет — int[] groupNumbers = regexValue.GetGroupNumbers();
946     Если captureNames.Length != groupNumbers.Length - 1
948       Вызывает LogError(element, "MatchGroup count: {Count} does not match the number of names specified: {NameCount}", groupNumbers.Length - 1, captureNames.Length)
951     Иначе
953       Объявляет — string input = ReadAttribute(element, "Input");
954       Объявляет — Match match = regexValue.Match(input);
956       Объявляет — bool optional = await BgCondition.EvaluateAsync(ReadAttribute(element, "Optional"), new BgConditionContext(_rootDir));
957       Если !match.Success
959         Если !optional
961           Вызывает LogError(element, "Regex {Regex} did not find a match against input string {Input}", regexString, input)
965       Иначе
967         Цикл — for (int matchIdx = 1; matchIdx < groupNumbers.Length; matchIdx++)
969           Вызывает SetPropertyValue(element, captureNames[matchIdx - 1], match.Groups[matchIdx].Value)
```

<a id="sym-4584"></a>

## ReadStringOpAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 981 · method

```
ReadStringOpAsync(BgScriptElement element)
```

AST · строки 981–1041

```
983 Если await EvaluateConditionAsync(element)
985   Объявляет — string input = ReadAttribute(element, "Input");
986   Объявляет — string method = ReadAttribute(element, "Method");
987   Объявляет — string output = ReadAttribute(element, "Output");
989   Объявляет — string[] arguments = Array.Empty<string>();
991   Объявляет — const string ArgumentsName = "Arguments";
993   Если element.HasAttribute(ArgumentsName)
995     Записывает в arguments значение ReadAttribute(element, ArgumentsName).Split(';')
999   Объявляет — string operationResult;
1000   Выбор ветви — switch (method)
1001     Операция — { case "ToLower": operationResult = input.ToLower(); break; case "ToUpper": operationResult = input.ToUpper(); break; case "Replace": if (arguments.Length != 2) { LogError(element, $"String operation 'Replace' requires exactly 2 arguments."); return; } operationResult = input.Replace(arguments[0], arguments[1], StringComparison.Ordinal); break; case "SplitFirst": if (arguments.Length != 1) { LogError(element, $"String operation 'SplitFirst' requires exactly 1 argument."); return; } operationResult = input.Split(arguments[0]).First(); break; case "SplitLast": if (arguments.Length != 1) { LogError(element, $"String operation 'SplitLast' requires exactly 1 argument."); return; } operationResult = input.Split(arguments[0]).Last(); break; default: LogError(element, $"String operation '{method}' not available."); return; }
1039   Вызывает SetPropertyValue(element, output, operationResult)
```

<a id="sym-4585"></a>

## ReadEnvVarAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1047 · method

```
ReadEnvVarAsync(BgScriptElement element)
```

AST · строки 1047–1065

```
1049 Если await EvaluateConditionAsync(element)
1051   Объявляет — string name = ReadAttribute(element, "Name");
1052   Если ValidateName(element, name)
1054     Объявляет — string envVarName = name;
1055     Если !OperatingSystem.IsWindows()
1058       Записывает в envVarName значение envVarName.Replace("-", "_", StringComparison.Ordinal)
1061     Объявляет — string value = Environment.GetEnvironmentVariable(envVarName) ?? "";
1062     Вызывает SetPropertyValue(element, name, value)
```

<a id="sym-4586"></a>

## ReadMacro

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1071 · method

```
ReadMacro(BgScriptElement element)
```

AST · строки 1071–1093

```
1073 Объявляет — string name = element.GetAttribute("Name");
1074 Если ValidateName(element, name)
1076   Объявляет — BgScriptMacro? originalDefinition;
1077   Если _macroNameToDefinition.TryGetValue(name, out originalDefinition)
1079     Объявляет — BgScriptLocation location = originalDefinition.Elements[0].Location;
1080     Вызывает LogError(element, "Macro '{Name}' has already been declared (see {File} line {Line})", name, location.File, location.LineNumber)
1083   Иначе
1084     Объявляет — Dictionary<string, int> argumentNameToIndex = new Dictionary<string, int>();
1085     Вызывает ReadMacroArguments(element, "Arguments", argumentNameToIndex)
1087     Объявляет — int numRequiredArguments = argumentNameToIndex.Count;
1088     Вызывает ReadMacroArguments(element, "OptionalArguments", argumentNameToIndex)
1090     Вызывает _macroNameToDefinition.Add(name, new BgScriptMacro(name, element, argumentNameToIndex, numRequiredArguments))
```

<a id="sym-4587"></a>

## ReadMacroArguments

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1101 · method

```
ReadMacroArguments(BgScriptElement element, string attributeName, Dictionary<string, int> argumentNameToIndex)
```

AST · строки 1101–1118

```
1103 Объявляет — string attributeValue = ReadAttribute(element, attributeName);
1104 Если attributeValue != null
1106   Перебор — foreach (string argumentName in attributeValue.Split(new char[] { ';' }, StringSplitOptions.RemoveEmptyEntries))
1108     Если argumentNameToIndex.ContainsKey(argumentName)
1110       Вызывает LogWarning(element, "Argument '{Name}' is listed multiple times", argumentName)
1113     Иначе
1114       Вызывает argumentNameToIndex.Add(argumentName, argumentNameToIndex.Count)
```

<a id="sym-4588"></a>

## ReadExtendAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1124 · method

```
ReadExtendAsync(BgScriptElement element)
```

AST · строки 1124–1140

```
1126 Если await EvaluateConditionAsync(element)
1128   Объявляет — string name = ReadAttribute(element, "Name");
1130   Объявляет — BgScriptMacro? originalDefinition;
1131   Если _macroNameToDefinition.TryGetValue(name, out originalDefinition)
1133     Вызывает originalDefinition.Elements.Add(element)
1136   Иначе
1137     Вызывает LogError(element, "Macro '{Name}' has not been declared", name)
```

<a id="sym-4589"></a>

## ReadAgentAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1146 · method

```
ReadAgentAsync(BgScriptElement element)
```

AST · строки 1146–1183

```
1148 Объявляет — string? name;
1149 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name)
1152   Объявляет — string[] types = ReadListAttribute(element, "Type");
1155   Объявляет — BgAgentDef? agent;
1156   Если _graph.NameToAgent.TryGetValue(name, out agent)
1158     Если types.Length > 0 && agent.PossibleTypes.Count > 0
1160       Если types.Length != agent.PossibleTypes.Count || !types.SequenceEqual(agent.PossibleTypes, StringComparer.InvariantCultureIgnoreCase)
1162         Вызывает LogError(element, "Agent types ({Types}) were different than previous agent definition with types ({PossibleTypes}). Must either be empty or match exactly.", String.Join(",", types), String.Join(",", agent.PossibleTypes))
1167   Иначе
1168     Если types.Length == 0
1170       Вызывает LogError(element, "Missing type for agent '{Name}'", name)
1172     Записывает в agent значение new BgAgentDef(name)
1173     Вызывает agent.PossibleTypes.AddRange(types)
1174     Вызывает _graph.NameToAgent.Add(name, agent)
1175     Вызывает _graph.Agents.Add(agent)
1179   Записывает в _enclosingAgent значение agent
1180   Операция — await ReadAgentBodyAsync(element)
1181   Записывает в _enclosingAgent значение null
```

<a id="sym-4590"></a>

## ReadAgentBodyAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1189 · method

```
ReadAgentBodyAsync(BgScriptElement element)
```

AST · строки 1189–1247

```
1191 Вызывает EnterScope()
1192 Перебор — foreach (BgScriptElement childElement in element.ChildNodes.OfType<BgScriptElement>())
1194   Выбор ветви — switch (childElement.Name)
1195     Операция — { case "Property": await ReadPropertyAsync(childElement); break; case "Regex": await ReadRegexAsync(childElement); break; case "StringOp": await ReadStringOpAsync(childElement); break; case "Node": await ReadNodeAsync(childElement); break; case "Aggregate": await ReadAggregateAsync(childElement); break; case "Artifact": await ReadArtifactAsync(childElement); break; case "Trace": await ReadDiagnosticAsync(childElement, LogLevel.Information); break; case "Warning": await ReadDiagnosticAsync(childElement, LogLevel.Warning); break; case "Error": await ReadDiagnosticAsync(childElement, LogLevel.Error); break; case "Label": await ReadLabelAsync(childElement); break; case "Do": await ReadBlockAsync(childElement, ReadAgentBodyAsync); break; case "Switch": await ReadSwitchAsync(childElement, ReadAgentBodyAsync); break; case "ForEach": await ReadForEachAsync(childElement, ReadAgentBodyAsync); break; case "Expand": await ReadExpandAsync(childElement, ReadAgentBodyAsync); break; case "Annotate": await ReadAnnotationAsync(childElement); break; default: LogError(childElement, "Unexpected element type '{ElementName}'", childElement.Name); break; }
1246 Вызывает LeaveScope()
```

<a id="sym-4591"></a>

## ReadAggregateAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1253 · method

```
ReadAggregateAsync(BgScriptElement element)
```

AST · строки 1253–1308

```
1255 Объявляет — string? name;
1256 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name) && CheckNameIsUnique(element, name)
1258   Объявляет — string[] requiredNames = ReadListAttribute(element, "Requires");
1260   Объявляет — BgAggregateDef newAggregate = new BgAggregateDef(name);
1261   Перебор — foreach (BgNodeDef referencedNode in ResolveReferences(element, requiredNames))
1263     Вызывает newAggregate.RequiredNodes.Add(referencedNode)
1265   Записывает в _graph.NameToAggregate[name] значение newAggregate
1267   Объявляет — string labelCategoryName = ReadAttribute(element, "Label");
1268   Если !String.IsNullOrEmpty(labelCategoryName)
1270     Объявляет — BgLabelDef label;
1273     Объявляет — int slashIdx = labelCategoryName.IndexOf('/', StringComparison.Ordinal);
1274     Если slashIdx != -1
1276       Записывает в label значение new BgLabelDef(labelCategoryName.Substring(slashIdx + 1), labelCategoryName.Substring(0, slashIdx), null, null, BgLabelChange.Current)
1279     Иначе
1280       Записывает в label значение new BgLabelDef(labelCategoryName, "Other", null, null, BgLabelChange.Current)
1284     Перебор — foreach (BgNodeDef requiredNode in newAggregate.RequiredNodes)
1286       Вызывает label.RequiredNodes.Add(requiredNode)
1287       Вызывает label.IncludedNodes.Add(requiredNode)
1288       Вызывает label.IncludedNodes.UnionWith(requiredNode.OrderDependencies)
1291     Объявляет — string[] includedNames = ReadListAttribute(element, "Include");
1292     Перебор — foreach (BgNodeDef includedNode in ResolveReferences(element, includedNames))
1294       Вызывает label.IncludedNodes.Add(includedNode)
1295       Вызывает label.IncludedNodes.UnionWith(includedNode.OrderDependencies)
1298     Объявляет — string[] excludedNames = ReadListAttribute(element, "Exclude");
1299     Перебор — foreach (BgNodeDef excludedNode in ResolveReferences(element, excludedNames))
1301       Вызывает label.IncludedNodes.Remove(excludedNode)
1302       Вызывает label.IncludedNodes.ExceptWith(excludedNode.OrderDependencies)
1305     Вызывает _graph.Labels.Add(label)
```

<a id="sym-4592"></a>

## ReadArtifactAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1314 · method

```
ReadArtifactAsync(BgScriptElement element)
```

AST · строки 1314–1353

```
1316 Объявляет — string? name;
1317 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name)
1319   Объявляет — string? type = ReadAttribute(element, "Type");
1320   Если String.IsNullOrEmpty(type)
1322     Записывает в type значение null
1325   Объявляет — string? description = ReadAttribute(element, "Description");
1326   Если String.IsNullOrEmpty(description)
1328     Записывает в description значение null
1331   Объявляет — string? basePath = ReadAttribute(element, "BasePath");
1332   Если String.IsNullOrEmpty(basePath)
1334     Записывает в basePath значение null
1337   Объявляет — string tag = ReadAttribute(element, "Tag");
1338   Если String.IsNullOrEmpty(tag)
1340     Записывает в tag значение $"#{name}"
1342   Если !_graph.TagNameToNodeOutput.TryGetValue(tag, out _)
1344     Вызывает LogError(element, "Artifact '{Name}' references non-existent tag '{Tag}'", name, tag)
1347   Объявляет — string[] keys = ReadListAttribute(element, "Keys");
1348   Объявляет — string[] metadata = ReadListAttribute(element, "Metadata");
1350   Объявляет — BgArtifactDef newArtifact = new BgArtifactDef(name, type, description, basePath, null, tag, keys, metadata);
1351   Вызывает _graph.Artifacts.Add(newArtifact)
```

<a id="sym-4593"></a>

## ReadReportAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1359 · method

```
ReadReportAsync(BgScriptElement element)
```

AST · строки 1359–1374

```
1361 Объявляет — string? name;
1362 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name) && CheckNameIsUnique(element, name)
1364   Объявляет — string[] requiredNames = ReadListAttribute(element, "Requires");
1366   Объявляет — BgReport newReport = new BgReport(name);
1367   Перебор — foreach (BgNodeDef referencedNode in ResolveReferences(element, requiredNames))
1369     Вызывает newReport.Nodes.Add(referencedNode)
1370     Вызывает newReport.Nodes.UnionWith(referencedNode.OrderDependencies)
1372   Вызывает _graph.NameToReport.Add(name, newReport)
```

<a id="sym-4594"></a>

## ReadBadgeAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1380 · method

```
ReadBadgeAsync(BgScriptElement element)
```

AST · строки 1380–1402

```
1382 Объявляет — string? name;
1383 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name)
1385   Объявляет — string[] requiredNames = ReadListAttribute(element, "Requires");
1386   Объявляет — string[] targetNames = ReadListAttribute(element, "Targets");
1387   Объявляет — string project = ReadAttribute(element, "Project");
1388   Объявляет — int change = ReadIntegerAttribute(element, "Change", 0);
1390   Объявляет — BgBadgeDef newBadge = new BgBadgeDef(name, project, change);
1391   Перебор — foreach (BgNodeDef referencedNode in ResolveReferences(element, requiredNames))
1393     Вызывает newBadge.Nodes.Add(referencedNode)
1395   Перебор — foreach (BgNodeDef referencedNode in ResolveReferences(element, targetNames))
1397     Вызывает newBadge.Nodes.Add(referencedNode)
1398     Вызывает newBadge.Nodes.UnionWith(referencedNode.OrderDependencies)
1400   Вызывает _graph.Badges.Add(newBadge)
```

<a id="sym-4595"></a>

## ReadLabelAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1408 · method

```
ReadLabelAsync(BgScriptElement element)
```

AST · строки 1408–1448

```
1410 Если await EvaluateConditionAsync(element)
1412   Объявляет — string name = ReadAttribute(element, "Name");
1413   Если !String.IsNullOrEmpty(name)
1415     Вызывает ValidateName(element, name)
1418   Объявляет — string category = ReadAttribute(element, "Category");
1420   Объявляет — string[] requiredNames = ReadListAttribute(element, "Requires");
1421   Объявляет — string[] includedNames = ReadListAttribute(element, "Include");
1422   Объявляет — string[] excludedNames = ReadListAttribute(element, "Exclude");
1424   Объявляет — string ugsBadge = ReadAttribute(element, "UgsBadge");
1425   Объявляет — string ugsProject = ReadAttribute(element, "UgsProject");
1427   Объявляет — BgLabelChange change = ReadEnumAttribute<BgLabelChange>(element, "Change", BgLabelChange.Current);
1429   Объявляет — BgLabelDef newLabel = new BgLabelDef(name, category, ugsBadge, ugsProject, change);
1430   Перебор — foreach (BgNodeDef referencedNode in ResolveReferences(element, requiredNames))
1432     Вызывает newLabel.RequiredNodes.Add(referencedNode)
1433     Вызывает newLabel.IncludedNodes.Add(referencedNode)
1434     Вызывает newLabel.IncludedNodes.UnionWith(referencedNode.OrderDependencies)
1436   Перебор — foreach (BgNodeDef includedNode in ResolveReferences(element, includedNames))
1438     Вызывает newLabel.IncludedNodes.Add(includedNode)
1439     Вызывает newLabel.IncludedNodes.UnionWith(includedNode.OrderDependencies)
1441   Перебор — foreach (BgNodeDef excludedNode in ResolveReferences(element, excludedNames))
1443     Вызывает newLabel.IncludedNodes.Remove(excludedNode)
1444     Вызывает newLabel.IncludedNodes.ExceptWith(excludedNode.OrderDependencies)
1446   Вызывает _graph.Labels.Add(newLabel)
```

<a id="sym-4596"></a>

## ReadNodeAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1454 · method

```
ReadNodeAsync(BgScriptElement element)
```

AST · строки 1454–1610

```
1456 Объявляет — string? name;
1457 Если await EvaluateConditionAsync(element) && TryReadObjectName(element, out name)
1459   Объявляет — string[] requiresNames = ReadListAttribute(element, "Requires");
1460   Объявляет — string[] optionalRequiresNames = ReadListAttribute(element, "OptionalRequires");
1461   Объявляет — string[] producesNames = ReadListAttribute(element, "Produces");
1462   Объявляет — string[] afterNames = ReadListAttribute(element, "After");
1463   Объявляет — string[] tokenFileNames = ReadListAttribute(element, "Token");
1464   Объявляет — bool runEarly = ReadBooleanAttribute(element, "RunEarly", false);
1465   Объявляет — bool allowRetry = ReadBooleanAttribute(element, "AllowRetry", true);
1466   Объявляет — bool notifyOnWarnings = ReadBooleanAttribute(element, "NotifyOnWarnings", true);
1467   Объявляет — Dictionary<string, string> annotations = ReadAnnotationsAttribute(element, "Annotations");
1468   Объявляет — string[] ignoreModified = ReadListAttribute(element, "IgnoreModified");
1471   Объявляет — HashSet<BgNodeOutput> inputs = ResolveInputReferences(element, requiresNames);
1474   Объявляет — HashSet<BgNodeDef> inputDependencies = [];
1475   Перебор — foreach (BgNodeDef inputDependency in inputs.Select(x => x.ProducingNode).Distinct())
1477     Вызывает inputDependencies.Add(inputDependency)
1481   Объявляет — HashSet<BgNodeOutput> optionalInputs = ResolveInputReferences(element, optionalRequiresNames);
1484   Объявляет — HashSet<BgNodeOutput> duplicateInputs = new(inputs);
1485   Вызывает duplicateInputs.IntersectWith(optionalInputs)
1486   Перебор — foreach (BgNodeOutput duplicateInput in duplicateInputs)
1488     Вызывает LogWarning(element, "Optional input '{Tag}' is also a required input. The required input takes precedence", duplicateInput.TagName)
1490   Вызывает optionalInputs.ExceptWith(duplicateInputs)
1493   Объявляет — HashSet<BgNodeDef> optionalInputDependencies = [];
1494   Перебор — foreach (BgNodeDef optionalInputDependency in optionalInputs.Select(x => x.ProducingNode).Distinct())
1496     Вызывает optionalInputDependencies.Add(optionalInputDependency)
1500   Объявляет — HashSet<FileReference> requiredTokens = new HashSet<FileReference>(tokenFileNames.Select(x => new FileReference(x)));
1507   Перебор — foreach (BgNodeDef inputDependency in inputDependencies.ToArray())
1509     Вызывает requiredTokens.UnionWith(inputDependency.RequiredTokens)
1510     Вызывает inputDependencies.UnionWith(inputDependency.InputDependencies)
1514   Перебор — foreach (BgNodeDef optionalInputDependency in optionalInputDependencies.ToArray())
1517     Вызывает requiredTokens.UnionWith(optionalInputDependency.RequiredTokens)
1518     Вызывает optionalInputDependencies.UnionWith(optionalInputDependency.InputDependencies)
1519     Вызывает optionalInputDependencies.UnionWith(optionalInputDependency.OptionalInputDependencies)
1523   Объявляет — List<string> validOutputNames = new List<string>();
1524   Перебор — foreach (string producesName in producesNames)
1526     Объявляет — BgNodeOutput? existingOutput;
1527     Если _graph.TagNameToNodeOutput.TryGetValue(producesName, out existingOutput)
1529       Вызывает LogError(element, "Output tag '{Tag}' is already generated by node '{Name}'", producesName, existingOutput.ProducingNode.Name)
1531     Иначе
1531       Если !producesName.StartsWith("#", StringComparison.Ordinal)
1533         Вызывает LogError(element, "Output tag names must begin with a '#' character ('{Name}')", producesName)
1536       Иначе
1537         Вызывает validOutputNames.Add(producesName)
1542   Объявляет — HashSet<BgNodeDef> orderDependencies = new HashSet<BgNodeDef>(inputDependencies);
1543   Вызывает orderDependencies.UnionWith(optionalInputDependencies)
1544   Вызывает orderDependencies.UnionWith(ResolveReferences(element, afterNames))
1547   Перебор — foreach (BgNodeDef orderDependency in orderDependencies.ToArray())
1549     Вызывает orderDependencies.UnionWith(orderDependency.OrderDependencies)
1553   Объявляет — int agentIdx = _graph.Agents.IndexOf(_enclosingAgent!);
1554   Цикл — for (int idx = agentIdx + 1; idx < _graph.Agents.Count; idx++)
1556     Перебор — foreach (BgNodeDef node in _graph.Agents[idx].Nodes.Where(x => orderDependencies.Contains(x)))
1558       Вызывает LogError(element, "Node '{Name}' has a dependency on '{OtherName}', which was declared after the initial definition of '{AgentName}'.", name, node.Name, _enclosingAgent!.Name)
1563   Если CheckNameIsUnique(element, name)
1566     Объявляет — BgScriptNode newNode = new(name, inputs.ToArray(), optionalInputs.ToArray(), validOutputNames.ToArray(), inputDependencies.ToArray(), optionalInputDependencies.ToArray(), orderDependencies.ToArray(), requiredTokens.ToArray(), ignoreModified.ToArray()) { RunEarly = runEarly, AllowRetry = allowRetry, NotifyOnWarnings = notifyOnWarnings };
1572     Перебор — foreach ((string key, string value) in annotations)
1574       Объявляет — BgAnnotationDef? annotationDef = newNode.Annotations.FirstOrDefault(a => a.Name.Equals(key, StringComparison.OrdinalIgnoreCase));
1575       Если annotationDef == null
1577         Записывает в annotationDef значение new BgAnnotationDef(key, value)
1578         Вызывает newNode.Annotations.Add(annotationDef)
1581       Иначе
1582         Записывает в annotationDef.Value значение value
1585     Вызывает _graph.NameToNode.Add(name, newNode)
1588     Перебор — foreach (BgNodeOutput output in newNode.Outputs)
1590       Объявляет — BgNodeOutput? existingOutput;
1591       Если _graph.TagNameToNodeOutput.TryGetValue(output.TagName, out existingOutput)
1593         Вызывает LogError(element, "Node '{NodeName}' already has an output called '{TagName}'", existingOutput.ProducingNode.Name, output.TagName)
1596       Иначе
1597         Вызывает _graph.TagNameToNodeOutput.Add(output.TagName, output)
1602     Записывает в _enclosingNode значение newNode
1603     Операция — await ReadNodeBodyAsync(element)
1604     Записывает в _enclosingNode значение null
1607     Вызывает _enclosingAgent!.Nodes.Add(newNode)
```

<a id="sym-4597"></a>

## ReadNodeBodyAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1616 · method

```
ReadNodeBodyAsync(XmlElement element)
```

AST · строки 1616–1659

```
1618 Вызывает EnterScope()
1619 Перебор — foreach (BgScriptElement childElement in element.ChildNodes.OfType<BgScriptElement>())
1621   Выбор ветви — switch (childElement.Name)
1622     Операция — { case "Property": await ReadPropertyAsync(childElement); break; case "Regex": await ReadRegexAsync(childElement); break; case "StringOp": await ReadStringOpAsync(childElement); break; case "Trace": await ReadDiagnosticAsync(childElement, LogLevel.Information); break; case "Warning": await ReadDiagnosticAsync(childElement, LogLevel.Warning); break; case "Error": await ReadDiagnosticAsync(childElement, LogLevel.Error); break; case "Do": await ReadBlockAsync(childElement, ReadNodeBodyAsync); break; case "Switch": await ReadSwitchAsync(childElement, ReadNodeBodyAsync); break; case "ForEach": await ReadForEachAsync(childElement, ReadNodeBodyAsync); break; case "Expand": await ReadExpandAsync(childElement, ReadNodeBodyAsync); break; default: await ReadTaskAsync(childElement); break; }
1658 Вызывает LeaveScope()
```

<a id="sym-4598"></a>

## ReadBlockAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1666 · method

```
ReadBlockAsync(BgScriptElement element, Func<BgScriptElement, Task> readContentsAsync)
```

AST · строки 1666–1672

```
1668 Если await EvaluateConditionAsync(element)
1670   Операция — await readContentsAsync(element)
```

<a id="sym-4599"></a>

## ReadSwitchAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1679 · method

```
ReadSwitchAsync(BgScriptElement element, Func<BgScriptElement, Task> readContentsAsync)
```

AST · строки 1679–1689

```
1681 Перебор — foreach (BgScriptElement childElement in element.ChildNodes.OfType<BgScriptElement>())
1683   Если childElement.Name == "Default" || await EvaluateConditionAsync(childElement)
1685     Операция — await readContentsAsync(childElement)
1686     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-4600"></a>

## ReadForEachAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1696 · method

```
ReadForEachAsync(BgScriptElement element, Func<BgScriptElement, Task> readContentsAsync)
```

AST · строки 1696–1731

```
1698 Вызывает EnterScope()
1699 Если await EvaluateConditionAsync(element)
1701   Объявляет — string name = ReadAttribute(element, "Name");
1702   Объявляет — string separator = ReadAttribute(element, "Separator");
1703   Если separator.Length > 1
1705     Вызывает LogWarning(element, "Node {Name}'s Separator attribute is more than one character ({Separator}). Defaulting to ;", name, separator)
1706     Записывает в separator значение ";"
1708   Если String.IsNullOrEmpty(separator)
1710     Записывает в separator значение ";"
1712   Если ValidateName(element, name)
1714     Если ScopedProperties.Any(x => x.ContainsKey(name))
1716       Вызывает LogError(element, "Loop variable '{Name}' already exists as a local property in an outer scope", name)
1719     Иначе
1721       Объявляет — string[] values = ReadListAttribute(element, "Values", Convert.ToChar(separator));
1722       Перебор — foreach (string value in values)
1724         Записывает в ScopedProperties[^1][name] значение value
1725         Операция — await readContentsAsync(element)
1730 Вызывает LeaveScope()
```

<a id="sym-4601"></a>

## ReadExpandAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1738 · method

```
ReadExpandAsync(BgScriptElement element, Func<BgScriptElement, Task> readContentsAsync)
```

AST · строки 1738–1798

```
1740 Если await EvaluateConditionAsync(element)
1742   Объявляет — string name = ReadAttribute(element, "Name");
1743   Если ValidateName(element, name)
1745     Объявляет — BgScriptMacro? macro;
1746     Если !_macroNameToDefinition.TryGetValue(name, out macro)
1748       Вызывает LogError(element, "Macro '{Name}' does not exist", name)
1751     Иначе
1753       Объявляет — string[] arguments = new string[macro.ArgumentNameToIndex.Count];
1754       Перебор — foreach (XmlAttribute? attribute in element.Attributes)
1756         Если attribute != null && attribute.Name != "Name" && attribute.Name != "If"
1758           Объявляет — int index;
1759           Если macro.ArgumentNameToIndex.TryGetValue(attribute.Name, out index)
1761             Записывает в arguments[index] значение ExpandProperties(element, attribute.Value)
1764           Иначе
1765             Вызывает LogWarning(element, "Macro '{Name}' does not take an argument '{ArgName}'", name, attribute.Name)
1771       Объявляет — bool hasMissingArguments = false;
1772       Цикл — for (int idx = 0; idx < macro.NumRequiredArguments; idx++)
1774         Если arguments[idx] == null
1776           Вызывает LogWarning(element, "Macro '{Name}' is missing argument '{ArgName}'", macro.Name, macro.ArgumentNameToIndex.First(x => x.Value == idx).Key)
1777           Записывает в hasMissingArguments значение true
1782       Если !hasMissingArguments
1784         Вызывает EnterScope()
1785         Перебор — foreach (KeyValuePair<string, int> pair in macro.ArgumentNameToIndex)
1787           Записывает в ScopedProperties[^1][pair.Key] значение arguments[pair.Value] ?? ""
1789         Перебор — foreach (BgScriptElement macroElement in macro.Elements)
1791           Операция — await readContentsAsync(macroElement)
1793         Вызывает LeaveScope()
```

<a id="sym-4602"></a>

## ReadTaskAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1804 · method

```
ReadTaskAsync(BgScriptElement element)
```

AST · строки 1804–1834

```
1807 Если !String.IsNullOrWhiteSpace(_singleNodeName) && _enclosingNode!.Name != _singleNodeName
1809   Завершает вызов без значения
1812 Если await EvaluateConditionAsync(element)
1814   Объявляет — BgTask info = new BgTask(element.Location, element.Name);
1815   Перебор — foreach (XmlAttribute? attribute in element.Attributes)
1817     Если !String.Equals(attribute!.Name, "If", StringComparison.OrdinalIgnoreCase)
1819       Объявляет — string expandedValue = ExpandProperties(element, attribute.Value);
1820       Вызывает info.Arguments.Add(attribute.Name, expandedValue)
1823   Вызывает _enclosingNode!.Tasks.Add(info)
1825   Если info.Name.Equals("CreateArtifact", StringComparison.OrdinalIgnoreCase)
1827     Вызывает AddArtifactFromTask(element, info.Arguments)
1829   Если info.Name.Equals("CreateCloudArtifact", StringComparison.OrdinalIgnoreCase)
1831     Вызывает AddCloudArtifactFromTask(element, info.Arguments)
```

<a id="sym-4603"></a>

## AddArtifactFromTask

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1836 · method

```
AddArtifactFromTask(BgScriptElement element, Dictionary<string, string> arguments)
```

AST · строки 1836–1860

```
1838 Вызывает arguments.TryGetValue(nameof(CreateArtifactTaskParameters.Name), out string? name)
1839 Вызывает arguments.TryGetValue(nameof(CreateArtifactTaskParameters.Type), out string? type)
1840 Вызывает arguments.TryGetValue(nameof(CreateArtifactTaskParameters.Description), out string? description)
1841 Вызывает arguments.TryGetValue(nameof(CreateArtifactTaskParameters.Keys), out string? keys)
1842 Вызывает arguments.TryGetValue(nameof(CreateArtifactTaskParameters.Metadata), out string? metadata)
1844 Если String.IsNullOrEmpty(name)
1846   Вызывает LogError(element, "Missing artifact name")
1847   Завершает вызов без значения
1849 Если String.IsNullOrEmpty(type)
1851   Вызывает LogError(element, "Missing artifact type")
1852   Завершает вызов без значения
1855 Объявляет — string[] keysArray = (keys ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
1856 Объявляет — string[] metadataArray = (metadata ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
1858 Объявляет — BgArtifactDef artifact = new BgArtifactDef(name, type, description, null, _enclosingNode!.Name, null, keysArray, metadataArray);
1859 Вызывает _graph.Artifacts.Add(artifact)
```

<a id="sym-4604"></a>

## AddCloudArtifactFromTask

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1862 · method

```
AddCloudArtifactFromTask(BgScriptElement element, Dictionary<string, string> arguments)
```

AST · строки 1862–1891

```
1864 Вызывает arguments.TryGetValue(nameof(CreateCloudArtifactTaskParameters.Name), out string? name)
1865 Вызывает arguments.TryGetValue(nameof(CreateCloudArtifactTaskParameters.HordeArtifactID), out string? hordeArtifactID)
1866 Вызывает arguments.TryGetValue(nameof(CreateCloudArtifactTaskParameters.Type), out string? type)
1867 Вызывает arguments.TryGetValue(nameof(CreateCloudArtifactTaskParameters.Description), out string? description)
1868 Вызывает arguments.TryGetValue(nameof(CreateCloudArtifactTaskParameters.Metadata), out string? metadata)
1870 Объявляет — string? artifactName = String.IsNullOrEmpty(hordeArtifactID) ? name : hordeArtifactID;
1871 Если String.IsNullOrEmpty(artifactName)
1873   Вызывает LogError(element, "Missing artifact name")
1874   Завершает вызов без значения
1876 Если String.IsNullOrEmpty(type)
1878   Вызывает LogError(element, "Missing artifact type")
1879   Завершает вызов без значения
1882 Объявляет — string[] metadataArray = (metadata ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
1883 Объявляет — List<string> metadataList = [ ..metadataArray, "Backend=Zen" ];
1889 Объявляет — BgArtifactDef artifact = new BgArtifactDef(artifactName, type, description, null, _enclosingNode!.Name, null, Array.Empty<string>(), metadataList.ToArray());
1890 Вызывает _graph.Artifacts.Add(artifact)
```

<a id="sym-4605"></a>

## ReadNotifierAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1897 · method

```
ReadNotifierAsync(BgScriptElement element)
```

AST · строки 1897–1984

```
1899 Если await EvaluateConditionAsync(element)
1901   Объявляет — string[] targetNames = ReadListAttribute(element, "Targets");
1902   Объявляет — string[] exceptNames = ReadListAttribute(element, "Except");
1903   Объявляет — string[] individualNodeNames = ReadListAttribute(element, "Nodes");
1904   Объявляет — string[] reportNames = ReadListAttribute(element, "Reports");
1905   Объявляет — string[] users = ReadListAttribute(element, "Users");
1906   Объявляет — string[] submitters = ReadListAttribute(element, "Submitters");
1907   Объявляет — bool? warnings = element.HasAttribute("Warnings") ? (bool?)ReadBooleanAttribute(element, "Warnings", true) : null;
1908   Объявляет — bool absolute = element.HasAttribute("Absolute") && ReadBooleanAttribute(element, "Absolute", true);
1911   Объявляет — HashSet<BgNodeDef> nodes = new HashSet<BgNodeDef>();
1912   Если targetNames != null
1914     Объявляет — HashSet<BgNodeDef> targetNodes = ResolveReferences(element, targetNames);
1915     Перебор — foreach (BgNodeDef node in targetNodes)
1917       Вызывает nodes.Add(node)
1918       Вызывает nodes.UnionWith(node.InputDependencies)
1923   Если individualNodeNames != null
1925     Объявляет — HashSet<BgNodeDef> individualNodes = ResolveReferences(element, individualNodeNames);
1926     Вызывает nodes.UnionWith(individualNodes)
1930   Если exceptNames != null
1932     Объявляет — HashSet<BgNodeDef> exceptNodes = ResolveReferences(element, exceptNames);
1933     Вызывает nodes.ExceptWith(exceptNodes)
1937   Перебор — foreach (BgNodeDef node in nodes)
1939     Если users != null
1941       Если absolute
1943         Записывает в node.NotifyUsers значение new HashSet<string>(users)
1946       Иначе
1947         Вызывает node.NotifyUsers.UnionWith(users)
1950     Если submitters != null
1952       Если absolute
1954         Записывает в node.NotifySubmitters значение new HashSet<string>(submitters)
1957       Иначе
1958         Вызывает node.NotifySubmitters.UnionWith(submitters)
1961     Если warnings.HasValue
1963       Записывает в node.NotifyOnWarnings значение warnings.Value
1968   Если reportNames != null && users != null
1970     Перебор — foreach (string reportName in reportNames)
1972       Объявляет — BgReport? report;
1973       Если _graph.NameToReport.TryGetValue(reportName, out report)
1975         Вызывает report.NotifyUsers.UnionWith(users)
1978       Иначе
1979         Вызывает LogError(element, "Report '{ReportName}' has not been defined", reportName)
```

<a id="sym-4606"></a>

## ReadAnnotationAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 1990 · method

```
ReadAnnotationAsync(BgScriptElement element)
```

AST · строки 1990–2043

```
1992 Если await EvaluateConditionAsync(element)
1994   Объявляет — string[] targetNames = ReadListAttribute(element, "Targets");
1995   Объявляет — string[] exceptNames = ReadListAttribute(element, "Except");
1996   Объявляет — string[] individualNodeNames = ReadListAttribute(element, "Nodes");
1997   Объявляет — Dictionary<string, string> annotations = ReadAnnotationsAttribute(element, "Values");
2000   Объявляет — HashSet<BgNodeDef> nodes = new HashSet<BgNodeDef>();
2001   Если targetNames != null
2003     Объявляет — HashSet<BgNodeDef> targetNodes = ResolveReferences(element, targetNames);
2004     Перебор — foreach (BgNodeDef node in targetNodes)
2006       Вызывает nodes.Add(node)
2007       Вызывает nodes.UnionWith(node.InputDependencies)
2012   Если individualNodeNames != null
2014     Объявляет — HashSet<BgNodeDef> individualNodes = ResolveReferences(element, individualNodeNames);
2015     Вызывает nodes.UnionWith(individualNodes)
2019   Если exceptNames != null
2021     Объявляет — HashSet<BgNodeDef> exceptNodes = ResolveReferences(element, exceptNames);
2022     Вызывает nodes.ExceptWith(exceptNodes)
2026   Перебор — foreach (BgNodeDef node in nodes)
2028     Перебор — foreach ((string key, string value) in annotations)
2030       Объявляет — BgAnnotationDef? annotationDef = node.Annotations.FirstOrDefault(a => a.Name.Equals(key, StringComparison.OrdinalIgnoreCase));
2031       Если annotationDef == null
2033         Записывает в annotationDef значение new BgAnnotationDef(key, value)
2034         Вызывает node.Annotations.Add(annotationDef)
2037       Иначе
2038         Записывает в annotationDef.Value значение value
```

<a id="sym-4607"></a>

## ReadDiagnosticAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2050 · method

```
ReadDiagnosticAsync(BgScriptElement element, LogLevel level)
```

AST · строки 2050–2072

```
2052 Если await EvaluateConditionAsync(element)
2054   Объявляет — string message = ReadAttribute(element, "Message");
2055   Объявляет — bool reportOnExecution = ReadBooleanAttribute(element, "ReportOnExecution", false);
2056   Объявляет — string[] reportOnNodes = ReadListAttribute(element, "ReportOnNodes");
2058   Объявляет — BgDiagnosticDef diagnostic = new(element.Location.File.FullName, element.Location.LineNumber, level, message, reportOnExecution, reportOnNodes);
2059   Если _enclosingNode != null
2061     Вызывает _enclosingNode.Diagnostics.Add(diagnostic)
2063   Иначе
2063     Если _enclosingAgent != null
2065       Вызывает _enclosingAgent.Diagnostics.Add(diagnostic)
2068     Иначе
2069       Вызывает _graph.Diagnostics.Add(diagnostic)
```

<a id="sym-4608"></a>

## TryReadObjectName

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2080 · method

```
TryReadObjectName(BgScriptElement element, [NotNullWhen(true)] out string? name)
```

AST · строки 2080–2101

```
2083 Если !element.HasAttribute("Name")
2085   Вызывает LogError(element, "Missing 'Name' attribute")
2086   Записывает в name значение null
2087   Возвращает false
2091 Объявляет — string value = ReadAttribute(element, "Name");
2092 Если !ValidateName(element, value)
2094   Записывает в name значение null
2095   Возвращает false
2099 Записывает в name значение value
2100 Возвращает true
```

<a id="sym-4609"></a>

## CheckNameIsUnique

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2109 · method

```
CheckNameIsUnique(BgScriptElement element, string name)
```

AST · строки 2109–2118

```
2112 Если _graph.ContainsName(name)
2114   Вызывает LogError(element, "'{Name}' is already defined; cannot add a second time", name)
2115   Возвращает false
2117 Возвращает true
```

<a id="sym-4610"></a>

## ResolveReferences

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2126 · method

```
ResolveReferences(BgScriptElement element, IEnumerable<string> referenceNames)
```

AST · строки 2126–2146

```
2128 Объявляет — HashSet<BgNodeDef> nodes = new HashSet<BgNodeDef>();
2129 Перебор — foreach (string referenceName in referenceNames)
2131   Объявляет — BgNodeDef[]? otherNodes;
2132   Если _graph.TryResolveReference(referenceName, out otherNodes)
2134     Вызывает nodes.UnionWith(otherNodes)
2136   Иначе
2136     Если !referenceName.StartsWith("#", StringComparison.Ordinal) && _graph.TagNameToNodeOutput.ContainsKey("#" + referenceName)
2138       Вызывает LogError(element, "Reference to '{Name}' cannot be resolved; did you mean '{PossibleName}'?", referenceName, $"#{referenceName}")
2141     Иначе
2142       Вызывает LogError(element, "Reference to '{Name}' cannot be resolved; check it has been defined.", referenceName)
2145 Возвращает nodes
```

<a id="sym-4611"></a>

## ResolveInputReferences

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2154 · method

```
ResolveInputReferences(BgScriptElement element, IEnumerable<string> referenceNames)
```

AST · строки 2154–2174

```
2156 Объявляет — HashSet<BgNodeOutput> inputs = new HashSet<BgNodeOutput>();
2157 Перебор — foreach (string referenceName in referenceNames)
2159   Объявляет — BgNodeOutput[]? referenceInputs;
2160   Если _graph.TryResolveInputReference(referenceName, out referenceInputs)
2162     Вызывает inputs.UnionWith(referenceInputs)
2164   Иначе
2164     Если !referenceName.StartsWith("#", StringComparison.Ordinal) && _graph.TagNameToNodeOutput.ContainsKey("#" + referenceName)
2166       Вызывает LogError(element, "Reference to '{Name}' cannot be resolved; did you mean '{PossibleName}'?", referenceName, $"#{referenceName}")
2169     Иначе
2170       Вызывает LogError(element, "Reference to '{Name}' cannot be resolved; check it has been defined.", referenceName)
2173 Возвращает inputs
```

<a id="sym-4612"></a>

## ValidateName

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2182 · method

```
ValidateName(BgScriptElement element, string name)
```

AST · строки 2182–2206

```
2185 Если name.Length == 0
2187   Вызывает LogError(element, "Name is empty")
2188   Возвращает false
2192 Цикл — for (int idx = 0; idx < name.Length; idx++)
2194   Если idx > 0 && name[idx] == ' ' && name[idx - 1] == ' '
2196     Вызывает LogError(element, "Consecutive spaces in object name '{Name}'", name)
2197     Возвращает false
2199   Если Char.IsControl(name[idx]) || BgScriptSchema.IllegalNameCharacters.Contains(name[idx], StringComparison.Ordinal)
2201     Вызывает LogError(element, "Invalid character in object name '{Name}': '{Character}'", name, name[idx])
2202     Возвращает false
2205 Возвращает true
```

<a id="sym-4613"></a>

## ParseRegex

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2214 · method

```
ParseRegex(BgScriptElement element, string regex)
```

AST · строки 2214–2230

```
2216 Если regex.Length == 0
2218   Вызывает LogError(element, "Regex is empty")
2219   Возвращает null
2221 Защищённый блок — try
2223   Возвращает new Regex(regex)
2225   Обработчик исключения — catch (ArgumentException invalidRegex)
2227     Вызывает LogError(element, "Could not construct the Regex, reason: {Reason}", invalidRegex.Message)
2228     Возвращает null
```

<a id="sym-4614"></a>

## ReadAttribute

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2238 · method

```
ReadAttribute(BgScriptElement element, string name)
```

AST · строки 2238–2241

```
2240 Возвращает ExpandProperties(element, element.GetAttribute(name))
```

<a id="sym-4615"></a>

## ReadListAttribute

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2250 · method

```
ReadListAttribute(BgScriptElement element, string name, char separator = ';')
```

AST · строки 2250–2258

```
2252 Объявляет — string value = ReadAttribute(element, name);
2257 Возвращает SplitIgnoreSeparatorInQuotes(value, separator)
```

<a id="sym-4616"></a>

## ReadAnnotationsAttribute

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2266 · method

```
ReadAnnotationsAttribute(BgScriptElement element, string name)
```

AST · строки 2266–2270

```
2268 Объявляет — string[] pairs = ReadListAttribute(element, name);
2269 Возвращает ParseAnnotations(element, pairs)
```

<a id="sym-4617"></a>

## SplitIgnoreSeparatorInQuotes

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2293 · method

```
SplitIgnoreSeparatorInQuotes(string value, char separator = ';')
```

AST · строки 2293–2320

```
2295 Объявляет — const char EscapeValue = (char)127;
2296 Объявляет — StringBuilder stringBuilder = new StringBuilder(value);
2300 Цикл — for (int idx = value.IndexOf('\"', StringComparison.Ordinal); idx != -1; idx = value.IndexOf('\"', idx + 1))
2302   Объявляет — int endIdx = value.ToString().IndexOf('\"', idx + 1);
2303   Если endIdx == -1
2305     Выходит из ближайшего цикла или switch — break;
2308   Записывает в stringBuilder значение stringBuilder.Replace(separator, EscapeValue, idx + 1, endIdx - (idx + 1))
2309   Записывает в idx значение endIdx
2312 Записывает в value значение stringBuilder.ToString()
2316 Возвращает value.Split(new char[] { separator }) .Select(x => x.Replace(EscapeValue, separator).Trim()) .Where(x => x.Length > 0) .ToArray()
```

<a id="sym-4618"></a>

## ParseAnnotations

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2328 · method

```
ParseAnnotations(BgScriptElement element, string[] pairs)
```

AST · строки 2328–2359

```
2331 Объявляет — Dictionary<string, string> pairMap = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
2332 Перебор — foreach (string pair in pairs)
2334   Если !String.IsNullOrWhiteSpace(pair)
2336     Объявляет — int idx = pair.IndexOf('=', StringComparison.Ordinal);
2337     Если idx < 0
2339       Вызывает LogError(element, "Invalid annotation '{Pair}'", pair)
2340       Переходит к следующей итерации — continue;
2343     Объявляет — string key = pair.Substring(0, idx).Trim();
2344     Если !Regex.IsMatch(key, @"[a-zA-Z0-9_\.]+")
2346       Вызывает LogError(element, "Invalid annotation key '{Pair}'", pair)
2347       Переходит к следующей итерации — continue;
2349     Если pairMap.ContainsKey(key)
2351       Вызывает LogError(element, "Annotation key '{Key}' was specified twice", key)
2352       Переходит к следующей итерации — continue;
2355     Вызывает pairMap.Add(key, pair.Substring(idx + 1).Trim())
2358 Возвращает pairMap
```

<a id="sym-4619"></a>

## ReadBooleanAttribute

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2368 · method

```
ReadBooleanAttribute(BgScriptElement element, string name, bool defaultValue)
```

AST · строки 2368–2388

```
2370 Объявляет — bool result = defaultValue;
2371 Если element.HasAttribute(name)
2373   Объявляет — string value = ReadAttribute(element, name).Trim();
2374   Если value.Equals("true", StringComparison.OrdinalIgnoreCase)
2376     Записывает в result значение true
2378   Иначе
2378     Если value.Equals("false", StringComparison.OrdinalIgnoreCase)
2380       Записывает в result значение false
2383     Иначе
2384       Вызывает LogError(element, "Invalid boolean value '{0}' - expected 'true' or 'false'", value)
2387 Возвращает result
```

<a id="sym-4620"></a>

## ReadIntegerAttribute

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2397 · method

```
ReadIntegerAttribute(BgScriptElement element, string name, int defaultValue)
```

AST · строки 2397–2415

```
2399 Объявляет — int result = defaultValue;
2400 Если element.HasAttribute(name)
2402   Объявляет — string value = ReadAttribute(element, name).Trim();
2404   Объявляет — int intValue;
2405   Если Int32.TryParse(value, out intValue)
2407     Записывает в result значение intValue
2410   Иначе
2411     Вызывает LogError(element, "Invalid integer value '{Value}'", value)
2414 Возвращает result
```

<a id="sym-4621"></a>

## LogError

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2451 · method

```
LogError(BgScriptElement element, string format, params object[] args)
```

AST · строки 2451–2455

```
2453 Вызывает Logger.LogScriptError(element.Location, format, args)
2454 Операция — NumErrors++
```

<a id="sym-4622"></a>

## LogWarning

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2463 · method

```
LogWarning(BgScriptElement element, string format, params object[] args)
```

AST · строки 2463–2466

```
2465 Вызывает Logger.LogScriptWarning(element.Location, format, args)
```

<a id="sym-4623"></a>

## EvaluateConditionAsync

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2473 · method

```
EvaluateConditionAsync(BgScriptElement element)
```

AST · строки 2473–2493

```
2476 Объявляет — const string AttributeName = "If";
2477 Если !element.HasAttribute(AttributeName)
2479   Возвращает true
2483 Защищённый блок — try
2485   Объявляет — string text = ExpandProperties(element, element.GetAttribute("If"));
2486   Возвращает await BgCondition.EvaluateAsync(text, new BgConditionContext(_rootDir))
2488   Обработчик исключения — catch (BgConditionException ex)
2490     Вызывает LogError(element, "Error in condition: {Message}", ex.Message)
2491     Возвращает false
```

<a id="sym-4624"></a>

## ExpandProperties

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2501 · method

```
ExpandProperties(BgScriptElement element, string text)
```

AST · строки 2501–2533

```
2503 Объявляет — string result = text;
2505 Цикл — for (int idx = result.LastIndexOf("$(", StringComparison.Ordinal); idx != -1; idx = result.LastIndexOf("$(", idx, idx + 1, StringComparison.Ordinal))
2508   Объявляет — int endIdx = result.IndexOf(')', idx + 2);
2509   Если endIdx == -1
2511     Выходит из ближайшего цикла или switch — break;
2515   Объявляет — string name = result.Substring(idx + 2, endIdx - (idx + 2));
2518   Объявляет — string? value;
2519   Если !TryGetPropertyValue(name, out value)
2521     Вызывает LogWarning(element, "Property '{Name}' is not defined", name)
2522     Записывает в value значение ""
2526   Если value != null
2529     Записывает в result значение result.Substring(0, idx) + value + result.Substring(endIdx + 1)
2532 Возвращает result
```

<a id="sym-4625"></a>

## GetNativePath

Source/Programs/AutomationTool/BuildGraph/BgScriptReader.cs, строка 2536 · method

```
GetNativePath(DirectoryReference rootDir, string path)
```

AST · строки 2536–2539

```
2538 Возвращает FileReference.Combine(rootDir, path).FullName
```

<a id="sym-4626"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/BgScriptWriter.cs, строка 25 · method

```
Write(this BgGraphDef graph, FileReference file, FileReference? schemaFile)
```

AST · строки 25–117

```
27 Объявляет — XmlWriterSettings settings = new XmlWriterSettings();
28 Записывает в settings.Indent значение true
29 Записывает в settings.IndentChars значение "\t"
31 Область использования — using (XmlWriter writer = XmlWriter.Create(file.FullName, settings))
33   Вызывает writer.WriteStartElement("BuildGraph", "http://www.epicgames.com/BuildGraph")
35   Если schemaFile != null
37     Вызывает writer.WriteAttributeString("schemaLocation", "http://www.w3.org/2001/XMLSchema-instance", "http://www.epicgames.com/BuildGraph " + schemaFile.MakeRelativeTo(file.Directory))
40   Перебор — foreach (BgAgentDef agent in graph.Agents)
42     Вызывает agent.Write(writer)
45   Перебор — foreach (BgAggregateDef aggregate in graph.NameToAggregate.Values)
48     Если aggregate.RequiredNodes.Count == 0
50       Переходит к следующей итерации — continue;
53     Вызывает writer.WriteStartElement("Aggregate")
54     Вызывает writer.WriteAttributeString("Name", aggregate.Name)
55     Вызывает writer.WriteAttributeString("Requires", String.Join(";", aggregate.RequiredNodes.Select(x => x.Name)))
56     Вызывает writer.WriteEndElement()
59   Перебор — foreach (BgLabelDef label in graph.Labels)
61     Вызывает writer.WriteStartElement("Label")
62     Если label.DashboardCategory != null
64       Вызывает writer.WriteAttributeString("Category", label.DashboardCategory)
66     Вызывает writer.WriteAttributeString("Name", label.DashboardName)
67     Вызывает writer.WriteAttributeString("Requires", String.Join(";", label.RequiredNodes.Select(x => x.Name)))
69     Объявляет — HashSet<BgNodeDef> includedNodes = new HashSet<BgNodeDef>(label.IncludedNodes);
70     Вызывает includedNodes.ExceptWith(label.IncludedNodes.SelectMany(x => x.InputDependencies))
71     Вызывает includedNodes.ExceptWith(label.IncludedNodes.SelectMany(x => x.OptionalInputDependencies))
72     Вызывает includedNodes.ExceptWith(label.RequiredNodes)
73     Если includedNodes.Count > 0
75       Вызывает writer.WriteAttributeString("Include", String.Join(";", includedNodes.Select(x => x.Name)))
78     Объявляет — HashSet<BgNodeDef> excludedNodes = new HashSet<BgNodeDef>(label.IncludedNodes);
79     Вызывает excludedNodes.UnionWith(label.IncludedNodes.SelectMany(x => x.InputDependencies))
80     Вызывает excludedNodes.UnionWith(label.IncludedNodes.SelectMany(x => x.OptionalInputDependencies))
81     Вызывает excludedNodes.ExceptWith(label.IncludedNodes)
82     Вызывает excludedNodes.ExceptWith(excludedNodes.ToArray().SelectMany(x => x.InputDependencies))
83     Вызывает excludedNodes.ExceptWith(excludedNodes.ToArray().SelectMany(x => x.OptionalInputDependencies))
84     Если excludedNodes.Count > 0
86       Вызывает writer.WriteAttributeString("Exclude", String.Join(";", excludedNodes.Select(x => x.Name)))
88     Вызывает writer.WriteEndElement()
91   Перебор — foreach (BgReport report in graph.NameToReport.Values)
93     Вызывает writer.WriteStartElement("Report")
94     Вызывает writer.WriteAttributeString("Name", report.Name)
95     Вызывает writer.WriteAttributeString("Requires", String.Join(";", report.Nodes.Select(x => x.Name)))
96     Вызывает writer.WriteEndElement()
99   Перебор — foreach (BgBadgeDef badge in graph.Badges)
101     Вызывает writer.WriteStartElement("Badge")
102     Вызывает writer.WriteAttributeString("Name", badge.Name)
103     Если badge.Project != null
105       Вызывает writer.WriteAttributeString("Project", badge.Project)
107     Если badge.Change != 0
109       Вызывает writer.WriteAttributeString("Change", badge.Change.ToString())
111     Вызывает writer.WriteAttributeString("Requires", String.Join(";", badge.Nodes.Select(x => x.Name)))
112     Вызывает writer.WriteEndElement()
115   Вызывает writer.WriteEndElement()
```

<a id="sym-4627"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/BgScriptWriter.cs, строка 124 · method

```
Write(this BgAgentDef agent, XmlWriter writer)
```

AST · строки 124–134

```
126 Вызывает writer.WriteStartElement("Agent")
127 Вызывает writer.WriteAttributeString("Name", agent.Name)
128 Вызывает writer.WriteAttributeString("Type", String.Join(";", agent.PossibleTypes))
129 Перебор — foreach (BgNodeDef node in agent.Nodes)
131   Вызывает node.Write(writer)
133 Вызывает writer.WriteEndElement()
```

<a id="sym-4628"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/BgScriptWriter.cs, строка 141 · method

```
Write(this BgNodeDef node, XmlWriter writer)
```

AST · строки 141–197

```
143 Вызывает writer.WriteStartElement("Node")
144 Вызывает writer.WriteAttributeString("Name", node.Name)
146 Объявляет — string[] requireNames = node.Inputs.Select(x => x.TagName).ToArray();
147 Если requireNames.Length > 0
149   Вызывает writer.WriteAttributeString("Requires", String.Join(";", requireNames))
152 Объявляет — string[] optionalRequireNames = node.OptionalInputs.Select(x => x.TagName).ToArray();
153 Если optionalRequireNames.Length > 0
155   Вызывает writer.WriteAttributeString("OptionalRequires", String.Join(";", optionalRequireNames))
158 Объявляет — string[] producesNames = node.Outputs.Where(x => x != node.DefaultOutput).Select(x => x.TagName).ToArray();
159 Если producesNames.Length > 0
161   Вызывает writer.WriteAttributeString("Produces", String.Join(";", producesNames))
164 Объявляет — string[] afterNames = node.GetDirectOrderDependencies().Except(node.InputDependencies).Except(node.OptionalInputDependencies).Select(x => x.Name).ToArray();
165 Если afterNames.Length > 0
167   Вызывает writer.WriteAttributeString("After", String.Join(";", afterNames))
170 Если !node.NotifyOnWarnings
172   Вызывает writer.WriteAttributeString("NotifyOnWarnings", node.NotifyOnWarnings.ToString())
175 Если node.RunEarly
177   Вызывает writer.WriteAttributeString("RunEarly", node.RunEarly.ToString())
180 Если !node.AllowRetry
182   Вызывает writer.WriteAttributeString("AllowRetry", node.AllowRetry.ToString())
185 Если node.IgnoreModified.Count > 0
187   Вызывает writer.WriteAttributeString("IgnoreModified", String.Join(";", node.IgnoreModified))
190 Объявляет — BgScriptNode scriptNode = (BgScriptNode)node;
191 Перебор — foreach (BgTask task in scriptNode.Tasks)
193   Вызывает task.Write(writer)
196 Вызывает writer.WriteEndElement()
```

<a id="sym-4629"></a>

## BgTask

Source/Programs/AutomationTool/BuildGraph/BgTask.cs, строка 33 · method

```
BgTask(BgScriptLocation location, string name)
```

Границы Ctags · строки 33–37

```
35 Записывает в Location значение location
36 Записывает в Name значение name
```

<a id="sym-4630"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/BgTask.cs, строка 43 · method

```
Write(XmlWriter writer)
```

AST · строки 43–51

```
45 Вызывает writer.WriteStartElement(Name)
46 Перебор — foreach (KeyValuePair<string, string> argument in Arguments)
48   Вызывает writer.WriteAttributeString(argument.Key, argument.Value)
50 Вызывает writer.WriteEndElement()
```

<a id="sym-4631"></a>

## ScriptTaskParameterBinding

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 34 · method

```
ScriptTaskParameterBinding(string name, Type valueType, TaskParameterValidationType validationType, bool optional)
```

Границы Ctags · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-4632"></a>

## GetXmlDocName

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 39 · method

```
GetXmlDocName()
```

Явное объявление · строки 39–39

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4633"></a>

## GetValue

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 40 · method

```
GetValue(object sourceObject)
```

Явное объявление · строки 40–40

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4634"></a>

## SetValue

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 41 · method

```
SetValue(object targetObject, object? value)
```

Явное объявление · строки 41–41

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4635"></a>

## ScriptTaskParameterPropertyBinding

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 48 · method

```
ScriptTaskParameterPropertyBinding(string name, PropertyInfo propertyInfo, TaskParameterValidationType validationType, bool optional)
```

Границы Ctags · строки 48–52

```
51 Записывает в _propertyInfo значение propertyInfo
```

<a id="sym-4636"></a>

## GetXmlDocName

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 57 · method

```
GetXmlDocName()
```

AST · строки 57–58

```
58 Результат выражения — "P:" + _propertyInfo.DeclaringType!.FullName + "." + Name
```

<a id="sym-4637"></a>

## SetValue

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 63 · method

```
SetValue(object targetObject, object? value)
```

AST · строки 63–64

```
64 Результат выражения — _propertyInfo.SetValue(targetObject, value)
```

<a id="sym-4638"></a>

## ScriptTaskParameterFieldBinding

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 71 · method

```
ScriptTaskParameterFieldBinding(string name, FieldInfo fieldInfo, TaskParameterValidationType validationType, bool optional)
```

Границы Ctags · строки 71–75

```
74 Записывает в _fieldInfo значение fieldInfo
```

<a id="sym-4639"></a>

## GetXmlDocName

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 80 · method

```
GetXmlDocName()
```

AST · строки 80–81

```
81 Результат выражения — "F:" + _fieldInfo.DeclaringType!.FullName + "." + Name
```

<a id="sym-4640"></a>

## SetValue

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 86 · method

```
SetValue(object targetObject, object? value)
```

AST · строки 86–87

```
87 Результат выражения — _fieldInfo.SetValue(targetObject, value)
```

<a id="sym-4641"></a>

## ScriptTaskBinding

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 116 · method

```
ScriptTaskBinding(string name, Type taskClass, Type parametersClass)
```

Границы Ctags · строки 116–119

```
118 Пустое тело функции.
```

<a id="sym-4642"></a>

## ScriptTaskBinding

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 124 · method

```
ScriptTaskBinding(string name, Type taskClass, Type parametersClass, List<ScriptTaskParameterBinding> parameters)
```

Границы Ctags · строки 124–130

```
127 Записывает в TaskClass значение taskClass
128 Записывает в ParametersClass значение parametersClass
129 Записывает в NameToParameter значение parameters.ToDictionary(x => x.Name, x => x)
```

<a id="sym-4643"></a>

## CreateParameters

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 132 · method

```
CreateParameters(Type parametersClass)
```

AST · строки 132–155

```
134 Объявляет — List<ScriptTaskParameterBinding> scriptTaskParameters = new List<ScriptTaskParameterBinding>();
135 Перебор — foreach (FieldInfo field in parametersClass.GetFields())
137   Если field.MemberType == MemberTypes.Field
139     Объявляет — TaskParameterAttribute? parameterAttribute = field.GetCustomAttribute<TaskParameterAttribute>();
140     Если parameterAttribute != null
142       Вызывает scriptTaskParameters.Add(new ScriptTaskParameterFieldBinding(field.Name, field, parameterAttribute.ValidationType, parameterAttribute.Optional))
146 Перебор — foreach (PropertyInfo property in parametersClass.GetProperties(BindingFlags.Public | BindingFlags.Instance))
148   Объявляет — TaskParameterAttribute? parameterAttribute = property.GetCustomAttribute<TaskParameterAttribute>();
149   Если parameterAttribute != null
151     Вызывает scriptTaskParameters.Add(new ScriptTaskParameterPropertyBinding(property.Name, property, parameterAttribute.ValidationType, parameterAttribute.Optional))
154 Возвращает scriptTaskParameters
```

<a id="sym-4644"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 221 · method

```
ExecuteAsync()
```

AST · строки 221–763

```
224 Объявляет — string? className = ParseParamValue("Class", null);
225 Объявляет — string? scriptFileName = ParseParamValue("Script", null);
226 Объявляет — string[] targetNames = ParseParamValues("Target").SelectMany(x => x.Split(';', '+').Select(y => y.Trim()).Where(y => y.Length > 0)).ToArray();
227 Объявляет — string? documentationFileName = ParseParamValue("Documentation", null);
228 Объявляет — string? schemaFileName = ParseParamValue("Schema", null);
229 Объявляет — string? importSchemaFileName = ParseParamValue("ImportSchema", null);
230 Объявляет — string? exportFileName = ParseParamValue("Export", null);
231 Объявляет — string? hordeExportFileName = ParseParamValue("HordeExport", null);
232 Объявляет — string? preprocessedFileName = ParseParamValue("Preprocess", null);
233 Объявляет — string? sharedStorageDir = ParseParamValue("SharedStorageDir", null);
234 Объявляет — string? singleNodeName = ParseParamValue("SingleNode", null);
235 Объявляет — string? triggerName = ParseParamValue("Trigger", null);
236 Объявляет — string? tokenSignature = ParseParamValue("TokenSignature", null);
237 Объявляет — bool skipTargetsWithoutTokens = ParseParam("SkipTargetsWithoutTokens");
238 Объявляет — bool resume = singleNodeName != null || ParseParam("Resume");
239 Объявляет — bool listOnly = ParseParam("ListOnly");
240 Объявляет — bool showDiagnostics = ParseParam("ShowDiagnostics");
241 Объявляет — bool writeToSharedStorage = ParseParam("WriteToSharedStorage") || CommandUtils.IsBuildMachine;
242 Объявляет — bool publicTasksOnly = ParseParam("PublicTasksOnly");
243 Объявляет — bool skipValidation = ParseParam("SkipValidation");
244 Объявляет — bool ignoreOptionalNodeFailures = ParseParam("IgnoreOptionalNodeFailures");
245 Объявляет — string? reportName = ParseParamValue("ReportName", null);
246 Объявляет — string? branchOverride = ParseParamValue("Branch", null);
248 Объявляет — GraphPrintOptions printOptions = GraphPrintOptions.ShowCommandLineOptions;
249 Если ParseParam("ShowDeps")
251   Обновляет printOptions операцией |= с GraphPrintOptions.ShowDependencies
253 Если ParseParam("ShowNotifications")
255   Обновляет printOptions операцией |= с GraphPrintOptions.ShowNotifications
258 Если schemaFileName == null && ParseParam("Schema")
260   Записывает в schemaFileName значение FileReference.Combine(Unreal.EngineDirectory, "Build", "Graph", "Schema.xsd").FullName
264 Объявляет — List<string> cleanNodes = new List<string>();
265 Перебор — foreach (string nodeList in ParseParamValues("CleanNode"))
267   Перебор — foreach (string nodeName in nodeList.Split('+', ';'))
269     Вызывает cleanNodes.Add(nodeName)
274 Объявляет — string? branch = P4Enabled ? P4Env.Branch : GetEnvVarOrNull(EnvVarNames.BuildRootP4);
275 Объявляет — int? change = P4Enabled ? P4Env.Changelist : GetEnvVarIntOrNull(EnvVarNames.Changelist);
276 Объявляет — int? codeChange = P4Enabled ? P4Env.CodeChangelist : GetEnvVarIntOrNull(EnvVarNames.CodeChangelist);
279 Объявляет — Dictionary<string, string?> defaultProperties = new Dictionary<string, string?>(StringComparer.InvariantCultureIgnoreCase);
280 Записывает в defaultProperties["Branch"] значение branch ?? "Unknown"
281 Записывает в defaultProperties["Depot"] значение (branch != null && branch.StartsWith("//", StringComparison.Ordinal)) ? branch.Substring(2).Split('/').First() : "Unknown"
282 Записывает в defaultProperties["EscapedBranch"] значение String.IsNullOrEmpty(branch) ? "Unknown" : CommandUtils.EscapePath(branch)
283 Записывает в defaultProperties["Change"] значение (change ?? 0).ToString()
284 Записывает в defaultProperties["CodeChange"] значение (codeChange ?? 0).ToString()
285 Записывает в defaultProperties["IsBuildMachine"] значение IsBuildMachine ? "true" : "false"
286 Записывает в defaultProperties["HostPlatform"] значение HostPlatform.Current.HostEditorPlatform.ToString()
287 Записывает в defaultProperties["HostArchitecture"] значение RuntimeInformation.ProcessArchitecture.ToString()
288 Записывает в defaultProperties["RestrictedFolderNames"] значение String.Join(";", RestrictedFolder.GetNames())
289 Записывает в defaultProperties["RestrictedFolderFilter"] значение String.Join(";", RestrictedFolder.GetNames().Select(x => String.Format(".../{0}/...", x)))
290 Записывает в defaultProperties["DataDrivenPlatforms"] значение String.Join(";", DataDrivenPlatformInfo.GetAllPlatformInfos().Keys)
293 Если !String.IsNullOrEmpty(branchOverride)
295   Вызывает Logger.LogInformation("Overriding default branch '{Branch}' with '{BranchOverride}'", defaultProperties["Branch"], branchOverride)
296   Записывает в defaultProperties["Branch"] значение branchOverride
297   Записывает в defaultProperties["EscapedBranch"] значение CommandUtils.EscapePath(defaultProperties["Branch"])
301 Если preprocessedFileName == null
303   Записывает в defaultProperties["RootDir"] значение Unreal.RootDirectory.FullName
306 Иначе
307   Записывает в defaultProperties["RootDir"] значение null
311 Объявляет — BuildVersion? version;
312 Если BuildVersion.TryRead(BuildVersion.GetDefaultFileName(), out version)
314   Записывает в defaultProperties["EngineMajorVersion"] значение version.MajorVersion.ToString()
315   Записывает в defaultProperties["EngineMinorVersion"] значение version.MinorVersion.ToString()
316   Записывает в defaultProperties["EnginePatchVersion"] значение version.PatchVersion.ToString()
317   Записывает в defaultProperties["EngineCompatibleChange"] значение version.CompatibleChangelist.ToString()
321 Вызывает ParseProjectIdParams(out FileReference? projectFile, out string? projectName, out DirectoryReference? projectDir)
323 Если projectFile != null
325   Записывает в defaultProperties["ProjectFile"] значение projectFile.FullName
327 Если projectName != null
329   Записывает в defaultProperties["ProjectName"] значение projectName
331 Если projectDir != null
333   Записывает в defaultProperties["ProjectDir"] значение projectDir.FullName
337 Объявляет — Dictionary<string, string> arguments = new Dictionary<string, string>(StringComparer.InvariantCultureIgnoreCase);
338 Перебор — foreach (string param in Params)
340   Объявляет — const string SetPrefix = "set:";
341   Если param.StartsWith(SetPrefix, StringComparison.InvariantCultureIgnoreCase)
343     Объявляет — int equalsIdx = param.IndexOf('=', StringComparison.Ordinal);
344     Если equalsIdx >= 0
346       Записывает в arguments[param.Substring(SetPrefix.Length, equalsIdx - SetPrefix.Length)] значение param.Substring(equalsIdx + 1)
349     Иначе
350       Вызывает Logger.LogWarning("Missing value for '{Arg0}'", param.Substring(SetPrefix.Length))
354   Объявляет — const string AppendPrefix = "append:";
355   Если param.StartsWith(AppendPrefix, StringComparison.InvariantCultureIgnoreCase)
357     Объявляет — int equalsIdx = param.IndexOf('=', StringComparison.Ordinal);
358     Если equalsIdx >= 0
360       Объявляет — string property = param.Substring(AppendPrefix.Length, equalsIdx - AppendPrefix.Length);
361       Объявляет — string value = param.Substring(equalsIdx + 1);
362       Если arguments.ContainsKey(property)
364         Записывает в arguments[property] значение arguments[property] + ";" + value
367       Иначе
368         Записывает в arguments[property] значение value
372     Иначе
373       Вызывает Logger.LogWarning("Missing value for '{Arg0}'", param.Substring(AppendPrefix.Length))
379 Объявляет — Dictionary<string, ScriptTaskBinding> nameToTask = new Dictionary<string, ScriptTaskBinding>();
380 Если !FindAvailableTasks(nameToTask, publicTasksOnly)
382   Возвращает ExitCode.Error_Unknown
386 Если documentationFileName != null
388   Вызывает WriteDocumentation(nameToTask, new FileReference(documentationFileName))
389   Возвращает ExitCode.Success
393 Объявляет — BgGraphDef? graph;
394 Если className != null
397   Объявляет — Dictionary<string, Type> nameToType = new Dictionary<string, Type>();
398   Вызывает FindAvailableGraphs(nameToType)
400   Объявляет — Type? builderType;
401   Если !nameToType.TryGetValue(className, out builderType)
403     Вызывает Logger.LogError("Unable to find graph '{GraphName}'", className)
404     Вызывает Logger.LogInformation("")
405     Вызывает Logger.LogInformation("Available graphs:")
406     Перебор — foreach (string name in nameToType.Keys.OrderBy(x => x))
408       Вызывает Logger.LogInformation("  {GraphName}", name)
410     Возвращает ExitCode.Error_Unknown
413   Объявляет — BgGraphBuilder builder = (BgGraphBuilder)Activator.CreateInstance(builderType)!;
414   Объявляет — BgGraph graphSpec = builder.CreateGraph();
416   Записывает в (byte[] data, BgThunkDef[] methods) значение BgCompiler.Compile(graphSpec)
418   Объявляет — BgInterpreter interpreter = new BgInterpreter(data, methods, arguments);
420   Записывает в graph значение ((BgObjectDef)interpreter.Evaluate()).Deserialize<BgGraphExpressionDef>().ToGraphDef()
423 Иначе
425   Объявляет — BgScriptSchema? schema;
426   Если !String.IsNullOrWhiteSpace(importSchemaFileName)
428     Записывает в schema значение BgScriptSchema.Import(new(importSchemaFileName))
431   Иначе
433     Объявляет — List<(Type, ScriptSchemaStandardType)> primitiveTypes = new List<(Type, ScriptSchemaStandardType)>();
434     Вызывает primitiveTypes.Add((typeof(FileReference), ScriptSchemaStandardType.BalancedString))
435     Вызывает primitiveTypes.Add((typeof(DirectoryReference), ScriptSchemaStandardType.BalancedString))
436     Вызывает primitiveTypes.Add((typeof(UnrealTargetPlatform), ScriptSchemaStandardType.BalancedString))
437     Вызывает primitiveTypes.Add((typeof(MCPPlatform), ScriptSchemaStandardType.BalancedString))
440     Записывает в schema значение new BgScriptSchema(nameToTask.Values, primitiveTypes)
441     Если schemaFileName != null
443       Объявляет — FileReference fullSchemaFileName = new FileReference(schemaFileName);
444       Вызывает Logger.LogInformation("Writing schema to {Arg0}...", fullSchemaFileName.FullName)
445       Вызывает schema.Export(fullSchemaFileName)
446       Если scriptFileName == null
448         Возвращает ExitCode.Success
454   Если scriptFileName == null
456     Вызывает Logger.LogError("Missing -Script= parameter for BuildGraph")
457     Возвращает ExitCode.Error_Unknown
461   Объявляет — FileReference fullScriptFile = FileReference.Combine(Unreal.RootDirectory, scriptFileName);
464   Записывает в graph значение await BgScriptReader.ReadAsync(fullScriptFile, Unreal.RootDirectory, arguments, defaultProperties, schema, Logger, singleNodeName)
465   Если graph == null
467     Возвращает ExitCode.Error_Unknown
473 Объявляет — DirectoryReference rootDir = new DirectoryReference(CommandUtils.CmdEnv.LocalRoot);
474 Объявляет — DirectoryReference manifestDir = DirectoryReference.Combine(rootDir, "Engine", "Saved", CmdEnv.IsChildInstance? "BuildGraphChildInstance" : "BuildGraph");
477 Объявляет — TempStorage storage = new TempStorage(rootDir, manifestDir, (sharedStorageDir == null) ? null : new DirectoryReference(sharedStorageDir), writeToSharedStorage);
478 Если !resume
480   Вызывает storage.CleanLocal()
482 Перебор — foreach (string cleanNode in cleanNodes)
484   Вызывает storage.CleanLocalNode(cleanNode)
488 Объявляет — HashSet<BgNodeDef> targetNodes = new HashSet<BgNodeDef>();
489 Если targetNames.Length == 0
491   Если !listOnly && singleNodeName == null
493     Вызывает Logger.LogError("Missing -Target= parameter for BuildGraph")
494     Возвращает ExitCode.Error_Unknown
496   Вызывает targetNodes.UnionWith(graph.Agents.SelectMany(x => x.Nodes))
499 Иначе
500   Объявляет — IEnumerable<string>? nodesToResolve = null;
504   Если singleNodeName != null && preprocessedFileName != null
506     Записывает в nodesToResolve значение new List<string> { singleNodeName }
509   Иначе
510     Записывает в nodesToResolve значение targetNames
513   Перебор — foreach (string targetName in nodesToResolve)
515     Объявляет — BgNodeDef[]? nodes;
516     Если !graph.TryResolveReference(targetName, out nodes)
518       Вызывает Logger.LogError("Target '{TargetName}' is not in graph", targetName)
519       Возвращает ExitCode.Error_Unknown
521     Вызывает targetNodes.UnionWith(nodes)
526 Если tokenSignature != null
529   Объявляет — HashSet<FileReference> requiredTokens = new HashSet<FileReference>(targetNodes.SelectMany(x => x.RequiredTokens));
532   Если singleNodeName == null
534     Вызывает Logger.LogInformation("Required tokens:")
535     Перебор — foreach (BgNodeDef node in targetNodes)
537       Перебор — foreach (FileReference requiredToken in node.RequiredTokens)
539         Вызывает Logger.LogInformation("  '{Node}' requires {RequiredToken}", node, requiredToken)
545   Объявляет — List<FileReference> createdTokens = new List<FileReference>();
546   Если !listOnly
548     Вызывает createdTokens.AddRange(requiredTokens.Where(x => WriteTokenFile(x, tokenSignature)))
552   Объявляет — Dictionary<FileReference, string> missingTokens = new Dictionary<FileReference, string>();
553   Перебор — foreach (FileReference requiredToken in requiredTokens)
555     Объявляет — string? currentOwner = ReadTokenFile(requiredToken);
556     Если currentOwner != null && currentOwner != tokenSignature
558       Вызывает missingTokens.Add(requiredToken, currentOwner)
563   Если missingTokens.Count > 0
565     Если skipTargetsWithoutTokens
568       Объявляет — HashSet<BgNodeDef> skipNodes = new HashSet<BgNodeDef>();
569       Перебор — foreach (IGrouping<string, FileReference> missingTokensForBuild in missingTokens.GroupBy(x => x.Value, x => x.Key))
571         Вызывает Logger.LogInformation("Skipping the following nodes due to {Arg0}:", missingTokensForBuild.Key)
572         Перебор — foreach (FileReference missingToken in missingTokensForBuild)
574           Перебор — foreach (BgNodeDef skipNode in targetNodes.Where(x => x.RequiredTokens.Contains(missingToken) && skipNodes.Add(x)))
576             Вызывает Logger.LogInformation("    {SkipNode}", skipNode)
582       Если skipNodes.Count > 0
584         Вызывает targetNodes.ExceptWith(skipNodes)
585         Вызывает Logger.LogInformation("Remaining target nodes:")
586         Перебор — foreach (BgNodeDef targetNode in targetNodes)
588           Вызывает Logger.LogInformation("    {TargetNode}", targetNode)
590         Если targetNodes.Count == 0
592           Вызывает Logger.LogInformation("    None.")
597     Иначе
598       Перебор — foreach (KeyValuePair<FileReference, string> pair in missingTokens)
600         Объявляет — List<BgNodeDef> skipNodes = targetNodes.Where(x => x.RequiredTokens.Contains(pair.Key)).ToList();
601         Вызывает Logger.LogError("Cannot run {Arg0} due to previous build: {Arg1}", String.Join(", ", skipNodes), pair.Value)
603       Перебор — foreach (FileReference createdToken in createdTokens)
605         Вызывает FileReference.Delete(createdToken)
607       Возвращает ExitCode.Error_Unknown
613 Вызывает graph.Select(targetNodes)
616 Если reportName != null
618   Объявляет — BgReport newReport = new BgReport(reportName);
619   Вызывает newReport.Nodes.UnionWith(graph.Agents.SelectMany(x => x.Nodes))
620   Вызывает graph.NameToReport.Add(reportName, newReport)
624 Если hordeExportFileName != null
626   Вызывает graph.ExportForHorde(new FileReference(hordeExportFileName))
630 Если preprocessedFileName != null
632   Объявляет — FileReference preprocessedFileLocation = new FileReference(preprocessedFileName);
633   Вызывает Logger.LogInformation("Writing {PreprocessedFileLocation}...", preprocessedFileLocation)
634   Вызывает graph.Write(preprocessedFileLocation, (schemaFileName != null) ? new FileReference(schemaFileName) : null)
635   Записывает в listOnly значение true
639 Объявляет — BgNodeDef? singleNode = null;
640 Если singleNodeName != null && !graph.NameToNode.TryGetValue(singleNodeName, out singleNode)
642   Вызывает Logger.LogError("Node '{SingleNodeName}' is not in the trimmed graph", singleNodeName)
643   Возвращает ExitCode.Error_Unknown
647 Если listOnly
649   Объявляет — HashSet<BgNodeDef> completedNodes = FindCompletedNodes(graph, storage);
650   Вызывает graph.Print(completedNodes, printOptions, Log.Logger)
654 Если singleNode == null && (!listOnly || showDiagnostics)
656   Объявляет — List<BgDiagnosticDef> diagnostics = graph.GetAllDiagnostics();
657   Перебор — foreach (BgDiagnosticDef diagnostic in diagnostics)
659     Если diagnostic.Level == LogLevel.Information
661       Вызывает Logger.LogInformation("{Arg0}({Arg1}): {Arg2}", diagnostic.File, diagnostic.Line, diagnostic.Message)
663     Иначе
663       Если diagnostic.Level == LogLevel.Warning
665         Вызывает Logger.LogWarning("{Arg0}({Arg1}): warning: {Arg2}", diagnostic.File, diagnostic.Line, diagnostic.Message)
668       Иначе
669         Вызывает Logger.LogError("{Arg0}({Arg1}): error: {Arg2}", diagnostic.File, diagnostic.Line, diagnostic.Message)
672   Если diagnostics.Any(x => x.Level == LogLevel.Error)
674     Возвращает ExitCode.Error_Unknown
677 Иначе
677   Если singleNode != null || listOnly
679     Объявляет — List<BgDiagnosticDef> diagnostics = [];
680     Перебор — foreach (BgDiagnosticDef diagnostic in graph.GetAllDiagnostics())
682       Если diagnostic.ReportOnExecution
684         Если singleNode != null && diagnostic.ReportOnNodes.Length > 0
686           Если diagnostic.ReportOnNodes.Contains(singleNode.Name, StringComparer.OrdinalIgnoreCase)
688             Вызывает diagnostics.Add(diagnostic)
692         Иначе
693           Вызывает diagnostics.Add(diagnostic)
697     Перебор — foreach (BgDiagnosticDef diagnostic in diagnostics)
699       Если diagnostic.Level == LogLevel.Information
701         Вызывает Logger.LogInformation("{File}({LineNumber}): {Message}", diagnostic.File, diagnostic.Line, diagnostic.Message)
703       Иначе
703         Если diagnostic.Level == LogLevel.Warning
705           Вызывает Logger.LogWarning("{File}({LineNumber}): warning: {Message}", diagnostic.File, diagnostic.Line, diagnostic.Message)
708         Иначе
709           Вызывает Logger.LogError("{File}({LineNumber}): error: {Message}", diagnostic.File, diagnostic.Line, diagnostic.Message)
712     Если diagnostics.Any(x => x.Level == LogLevel.Error)
714       Возвращает ExitCode.Error_Unknown
719 Если exportFileName != null
721   Объявляет — HashSet<BgNodeDef> completedNodes = FindCompletedNodes(graph, storage);
722   Вызывает graph.Print(completedNodes, printOptions, Log.Logger)
723   Вызывает graph.Export(new FileReference(exportFileName), completedNodes)
724   Возвращает ExitCode.Success
728 Объявляет — Dictionary<BgNodeDef, BgNodeExecutor> nodeToExecutor = new Dictionary<BgNodeDef, BgNodeExecutor>();
729 Если skipValidation && singleNode != null
731   Если !await BindNodesAsync(singleNode, nameToTask, graph.TagNameToNodeOutput, nodeToExecutor)
733     Возвращает ExitCode.Error_Unknown
737 Иначе
738   Если !await BindNodesAsync(graph, nameToTask, nodeToExecutor)
740     Возвращает ExitCode.Error_Unknown
745 Если !listOnly
747   Если singleNode != null
749     Если !await BuildNodeAsync(graph, singleNode, nodeToExecutor, storage, withBanner: true)
751       Возвращает ExitCode.Error_Unknown
755   Иначе
756     Если !await BuildAllNodesAsync(graph, nodeToExecutor, storage, ignoreOptionalNodeFailures)
758       Возвращает ExitCode.Error_Unknown
762 Возвращает ExitCode.Success
```

<a id="sym-4645"></a>

## BindNodesAsync

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 765 · method

```
BindNodesAsync(BgGraphDef graph, Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<BgNodeDef, BgNodeExecutor> nodeToExecutor)
```

AST · строки 765–776

```
767 Объявляет — bool result = true;
768 Перебор — foreach (BgAgentDef agent in graph.Agents)
770   Перебор — foreach (BgNodeDef node in agent.Nodes)
772     Обновляет result операцией &= с await BindNodesAsync(node, nameToTask, graph.TagNameToNodeOutput, nodeToExecutor)
775 Возвращает result
```

<a id="sym-4646"></a>

## BindNodesAsync

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 778 · method

```
BindNodesAsync(BgNodeDef node, Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<string, BgNodeOutput> tagNameToNodeOutput, Dictionary<BgNodeDef, BgNodeExecutor> nodeToExecutor)
```

AST · строки 778–796

```
780 Если node is BgScriptNode scriptNode
782   Объявляет — BgScriptNodeExecutor executor = new BgScriptNodeExecutor(scriptNode);
783   Записывает в nodeToExecutor[node] значение executor
784   Возвращает await executor.BindAsync(nameToTask, tagNameToNodeOutput, Logger)
786 Иначе
786   Если node is BgNodeExpressionDef bytecodeNode
788     Объявляет — BgBytecodeNodeExecutor executor = new BgBytecodeNodeExecutor(bytecodeNode);
789     Записывает в nodeToExecutor[node] значение executor
790     Возвращает BgBytecodeNodeExecutor.Bind(Logger)
793   Иначе
794     Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-4647"></a>

## FindAvailableGraphs

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 798 · method

```
FindAvailableGraphs(Dictionary<string, Type> nameToType)
```

AST · строки 798–821

```
800 Перебор — foreach (Assembly loadedAssembly in ScriptManager.AllScriptAssemblies)
802   Объявляет — Type[] types;
803   Защищённый блок — try
805     Записывает в types значение loadedAssembly.GetTypes()
807     Обработчик исключения — catch (ReflectionTypeLoadException ex)
809       Вызывает Logger.LogWarning(ex, "Exception {Ex} while trying to get types from assembly {LoadedAssembly}. LoaderExceptions: {Arg2}", ex, loadedAssembly, String.Join("\n", ex.LoaderExceptions.Select(x => x?.Message)))
810       Переходит к следующей итерации — continue;
813   Перебор — foreach (Type type in types)
815     Если type.IsSubclassOf(typeof(BgGraphBuilder))
817       Вызывает nameToType.Add(type.Name, type)
```

<a id="sym-4648"></a>

## FindAvailableTasks

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 828 · method

```
FindAvailableTasks(Dictionary<string, ScriptTaskBinding> nameToTask, bool publicTasksOnly)
```

AST · строки 828–868

```
830 Объявляет — IEnumerable<Assembly> loadedScriptAssemblies = ScriptManager.AllScriptAssemblies;
832 Если publicTasksOnly
834   Записывает в loadedScriptAssemblies значение loadedScriptAssemblies.Where(x => IsPublicAssembly(new FileReference(x.Location)))
836 Перебор — foreach (Assembly loadedAssembly in loadedScriptAssemblies)
838   Объявляет — Type[] types;
839   Защищённый блок — try
841     Записывает в types значение loadedAssembly.GetTypes()
843     Обработчик исключения — catch (ReflectionTypeLoadException ex)
845       Вызывает Logger.LogWarning(ex, "Exception {Ex} while trying to get types from assembly {LoadedAssembly}. LoaderExceptions: {Arg2}", ex, loadedAssembly, String.Join("\n", ex.LoaderExceptions.Select(x => x?.Message)))
846       Переходит к следующей итерации — continue;
849   Перебор — foreach (Type type in types)
851     Перебор — foreach (TaskElementAttribute elementAttribute in type.GetCustomAttributes<TaskElementAttribute>())
853       Если !type.IsSubclassOf(typeof(BgTaskImpl))
855         Вызывает Logger.LogError("Class '{Arg0}' has TaskElementAttribute, but is not derived from 'BgTaskImpl'", type.Name)
856         Возвращает false
858       Если nameToTask.ContainsKey(elementAttribute.Name)
860         Вызывает Logger.LogError("Found multiple handlers for task elements called '{Arg0}'", elementAttribute.Name)
861         Возвращает false
863       Вызывает nameToTask.Add(elementAttribute.Name, new ScriptTaskBinding(elementAttribute.Name, type, elementAttribute.ParametersType))
867 Возвращает true
```

<a id="sym-4649"></a>

## ReadTokenFile

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 874 · method

```
ReadTokenFile(FileReference location)
```

AST · строки 874–877

```
876 Возвращает FileReference.Exists(location) ? File.ReadAllText(location.FullName) : null
```

<a id="sym-4650"></a>

## WriteTokenFile

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 883 · method

```
WriteTokenFile(FileReference location, string signature)
```

AST · строки 883–938

```
886 Если FileReference.Exists(location)
888   Возвращает false
892 Защищённый блок — try
894   Вызывает DirectoryReference.CreateDirectory(location.Directory)
896   Обработчик исключения — catch (Exception ex)
898     Выбрасывает исключение — throw new AutomationException(ex, "Unable to create '{0}'", location.Directory);
902 Объявляет — string tempFileName;
903 Цикл — for (int idx = 0; ; idx++)
905   Записывает в tempFileName значение String.Format("{0}.{1}.tmp", location.FullName, idx)
906   Защищённый блок — try
908     Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(signature);
909     Область использования — using (FileStream stream = File.Open(tempFileName, FileMode.CreateNew, FileAccess.Write, FileShare.None))
911       Вызывает stream.Write(bytes, 0, bytes.Length)
913     Выходит из ближайшего цикла или switch — break;
915     Обработчик исключения — catch (IOException)
917       Если !File.Exists(tempFileName)
919         Выбрасывает исключение — throw;
925 Защищённый блок — try
927   Вызывает File.Move(tempFileName, location.FullName)
928   Возвращает true
930   Обработчик исключения — catch
932     Если !File.Exists(tempFileName)
934       Выбрасывает исключение — throw;
936     Возвращает false
```

<a id="sym-4651"></a>

## IsPublicAssembly

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 945 · method

```
IsPublicAssembly(FileReference file)
```

AST · строки 945–957

```
947 Объявляет — DirectoryReference engineDirectory = Unreal.EngineDirectory;
948 Если file.IsUnderDirectory(engineDirectory)
950   Объявляет — string[] pathFragments = file.MakeRelativeTo(engineDirectory).Split(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
951   Если pathFragments.All(x => !x.Equals("NotForLicensees", StringComparison.OrdinalIgnoreCase) && !x.Equals("NoRedist", StringComparison.OrdinalIgnoreCase) && !x.Equals("LimitedAccess", StringComparison.OrdinalIgnoreCase))
953     Возвращает true
956 Возвращает false
```

<a id="sym-4652"></a>

## FindCompletedNodes

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 964 · method

```
FindCompletedNodes(BgGraphDef graph, TempStorage storage)
```

AST · строки 964–975

```
966 Объявляет — HashSet<BgNodeDef> completedNodes = new HashSet<BgNodeDef>();
967 Перебор — foreach (BgNodeDef node in graph.Agents.SelectMany(x => x.Nodes))
969   Если storage.IsComplete(node.Name)
971     Вызывает completedNodes.Add(node)
974 Возвращает completedNodes
```

<a id="sym-4653"></a>

## BuildAllNodesAsync

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 985 · method

```
BuildAllNodesAsync(BgGraphDef graph, Dictionary<BgNodeDef, BgNodeExecutor> nodeToExecutor, TempStorage storage, bool ignoreOptionalNodeFailures)
```

AST · строки 985–1052

```
988 Объявляет — BgNodeDef[] nodesToExecute = graph.Agents.SelectMany(x => x.Nodes).ToArray();
992 Объявляет — HashSet<BgNodeDef> cleanedNodes = new HashSet<BgNodeDef>();
993 Перебор — foreach (BgNodeDef nodeToExecute in nodesToExecute)
995   Объявляет — FileFilter ignoreModifiedFilter = new FileFilter(nodeToExecute.IgnoreModified);
996   Если nodeToExecute.InputDependencies.Any(x => cleanedNodes.Contains(x)) || nodeToExecute.OptionalInputDependencies.Any(x => cleanedNodes.Contains(x)) || !storage.CheckLocalIntegrity(nodeToExecute.Name, nodeToExecute.Outputs.Select(x => x.TagName), ignoreModifiedFilter)
1000     Вызывает storage.CleanLocalNode(nodeToExecute.Name)
1001     Вызывает cleanedNodes.Add(nodeToExecute)
1006 Объявляет — HashSet<BgNodeDef> nodesThatCanFail = [];
1007 Перебор — foreach (BgNodeDef node in nodesToExecute)
1009   Вызывает nodesThatCanFail.UnionWith(node.OptionalInputDependencies)
1013 Перебор — foreach (BgNodeDef node in nodesToExecute)
1015   Вызывает nodesThatCanFail.ExceptWith(node.InputDependencies)
1018   Вызывает nodesThatCanFail.ExceptWith(node.GetDirectOrderDependencies().Except(node.InputDependencies).Except(node.OptionalInputDependencies))
1021 Объявляет — bool hasErrors = false;
1024 Объявляет — int nodeIdx = 0;
1025 Перебор — foreach (BgNodeDef nodeToExecute in nodesToExecute)
1027   Вызывает Logger.LogInformation("****** [{Arg0}/{Arg1}] {Arg2}", ++nodeIdx, nodesToExecute.Length, nodeToExecute.Name)
1028   Если !storage.IsComplete(nodeToExecute.Name)
1030     Вызывает Logger.LogInformation("")
1032     Защищённый блок — try
1036       Если !await BuildNodeAsync(graph, nodeToExecute, nodeToExecutor, storage, withBanner: false)
1038         Возвращает false
1041       Обработчик исключения — catch (AutomationException ex) when (ignoreOptionalNodeFailures && nodesThatCanFail.Contains(nodeToExecute))
1043         Вызывает Logger.LogError(ex, "Node '{Node}' failed {Message}. Continuing because node is only an optional dependency", nodeToExecute, ex.Message)
1044         Записывает в hasErrors значение true
1047     Вызывает Logger.LogInformation("")
1051 Возвращает !hasErrors
```

<a id="sym-4654"></a>

## CleanupScriptRunner

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1062 · method

```
CleanupScriptRunner(ILogger logger)
```

Границы Ctags · строки 1062–1074

```
1064 Записывает в _logger значение logger
1066 Объявляет — string? cleanupScriptEnvVar = Environment.GetEnvironmentVariable(CustomTask.CleanupScriptEnvVarName);
1067 Если String.IsNullOrEmpty(cleanupScriptEnvVar)
1069   Объявляет — string extension = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "bat" : "sh";
1070   Записывает в _scriptFile значение FileReference.Combine(Unreal.EngineDirectory, "Intermediate", $"OnExit.{extension}")
1071   Вызывает FileReference.Delete(_scriptFile)
1072   Вызывает Environment.SetEnvironmentVariable(CustomTask.CleanupScriptEnvVarName, _scriptFile.FullName)
```

<a id="sym-4655"></a>

## Dispose

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1076 · method

```
Dispose()
```

AST · строки 1076–1094

```
1078 Если _scriptFile != null
1080   Если FileReference.Exists(_scriptFile)
1082     Вызывает _logger.LogInformation("Executing cleanup commands from {ScriptFile}", _scriptFile)
1083     Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
1085       Вызывает CommandUtils.Run(BuildHostPlatform.Current.Shell.FullName, $"/C {CommandLineArguments.Quote(_scriptFile.FullName)}")
1088     Иначе
1089       Вызывает CommandUtils.Run(BuildHostPlatform.Current.Shell.FullName, CommandLineArguments.Quote(_scriptFile.FullName))
1092   Вызывает Environment.SetEnvironmentVariable(CustomTask.CleanupScriptEnvVarName, null)
```

<a id="sym-4656"></a>

## BuildNodeAsync

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1106 · method

```
BuildNodeAsync(BgGraphDef graph, BgNodeDef node, Dictionary<BgNodeDef, BgNodeExecutor> nodeToExecutor, TempStorage storage, bool withBanner)
```

AST · строки 1106–1357

```
1108 Объявляет — DirectoryReference rootDir = new DirectoryReference(CommandUtils.CmdEnv.LocalRoot);
1111 Объявляет — using CleanupScriptRunner cleanupRunner = new CleanupScriptRunner(Logger);
1114 Объявляет — FileFilter ignoreModifiedFilter = new FileFilter(node.IgnoreModified);
1117 Объявляет — Dictionary<string, HashSet<FileReference>> tagNameToFileSet = new Dictionary<string, HashSet<FileReference>>();
1120 Объявляет — HashSet<TempStorageBlockRef> inputStorageBlocks = new HashSet<TempStorageBlockRef>();
1121 Перебор — foreach (BgNodeOutput input in node.Inputs)
1123   Объявляет — TempStorageTagManifest fileList = storage.ReadTagFileList(input.ProducingNode.Name, input.TagName) ?? throw new InvalidOperationException();
1124   Записывает в tagNameToFileSet[input.TagName] значение fileList.ToFileSet(rootDir)
1125   Вызывает inputStorageBlocks.UnionWith(fileList.Blocks)
1129 Перебор — foreach (BgNodeOutput optionalInput in node.OptionalInputs)
1131   Защищённый блок — try
1133     Объявляет — TempStorageTagManifest? fileList = storage.ReadTagFileList(optionalInput.ProducingNode.Name, optionalInput.TagName);
1134     Если fileList != null
1136       Записывает в tagNameToFileSet[optionalInput.TagName] значение fileList.ToFileSet(rootDir)
1137       Вызывает inputStorageBlocks.UnionWith(fileList.Blocks)
1140     Обработчик исключения — catch (AutomationException ex)
1142       Вызывает Logger.LogWarning(ex, "Failed to read optional tagged input {Input} from temp storage: {Message}. The producing step may have failed. Continuing without it", optionalInput, ex.Message)
1147 Объявляет — Dictionary<TempStorageBlockRef, TempStorageBlockManifest> inputManifests = new Dictionary<TempStorageBlockRef, TempStorageBlockManifest>();
1148 Область использования — using (IScope scope = GlobalTracer.Instance.BuildSpan("TempStorage").WithTag("resource", "read").StartActive())
1150   Вызывает scope.Span.SetTag("blocks", inputStorageBlocks.Count)
1151   Перебор — foreach (TempStorageBlockRef inputStorageBlock in inputStorageBlocks)
1153     Объявляет — TempStorageBlockManifest manifest = storage.Retrieve(inputStorageBlock.NodeName, inputStorageBlock.OutputName, ignoreModifiedFilter);
1154     Записывает в inputManifests[inputStorageBlock] значение manifest
1156   Вызывает scope.Span.SetTag("size", inputManifests.Sum(x => x.Value.GetTotalSize()))
1160 Объявляет — Dictionary<string, (TempStorageFile, TempStorageBlockRef)> inputFiles = new Dictionary<string, (TempStorageFile, TempStorageBlockRef)>(FileReference.Comparer);
1161 Перебор — foreach (KeyValuePair<TempStorageBlockRef, TempStorageBlockManifest> pair in inputManifests)
1163   Перебор — foreach (TempStorageFile newFile in pair.Value.Files)
1165     Объявляет — (TempStorageFile File, TempStorageBlockRef Block) existingItem;
1166     Если inputFiles.TryGetValue(newFile.RelativePath, out existingItem) && !ignoreModifiedFilter.Matches(newFile.ToFileReference(rootDir).FullName) && !TempStorage.IsDuplicateBuildProduct(newFile.ToFileReference(rootDir))
1170       Если existingItem.File.LastWriteTimeUtcTicks != newFile.LastWriteTimeUtcTicks
1172         Вызывает Logger.LogError("File '{File}' was produced by {InputStorageBlock} and {CurrentStorageBlock}", newFile.RelativePath, existingItem.Block, pair.Key)
1175     Записывает в inputFiles[newFile.RelativePath] значение (newFile, pair.Key)
1180 Перебор — foreach (BgNodeOutput output in node.Outputs)
1182   Вызывает tagNameToFileSet.Add(output.TagName, new HashSet<FileReference>())
1186 Если withBanner
1188   Вызывает Console.WriteLine()
1189   Вызывает Logger.LogInformation("========== Starting: {Arg0} ==========", node.Name)
1191 Если !await nodeToExecutor[node].Execute(new JobContext(node.Name, this), tagNameToFileSet)
1193   Возвращает false
1195 Если withBanner
1197   Вызывает Logger.LogInformation("========== Finished: {Arg0} ==========", node.Name)
1198   Вызывает Console.WriteLine()
1202 Объявляет — Dictionary<string, string> modifiedFiles = new Dictionary<string, string>(StringComparer.InvariantCultureIgnoreCase);
1203 Перебор — foreach (TempStorageFile file in inputManifests.Values.SelectMany(x => x.Files))
1205   Объявляет — string? message;
1206   Если !modifiedFiles.ContainsKey(file.RelativePath) && !ignoreModifiedFilter.Matches(file.ToFileReference(Unreal.RootDirectory).FullName) && !file.Compare(Unreal.RootDirectory, out message)
1209     Объявляет — List<string> previousNodeNames = inputManifests.Where(x => x.Value.Files.Contains(file)) .Select(x => x.Key.NodeName) .ToList();
1212     Если previousNodeNames.Count > 0
1214       Обновляет message операцией += с $" (previous {(previousNodeNames.Count == 1 ? "step" : "steps")}: {String.Join(" + ", previousNodeNames)})"
1217     Вызывает modifiedFiles.Add(file.RelativePath, message)
1220 Если modifiedFiles.Count > 0
1222   Объявляет — string modifiedFileList = "";
1223   Если modifiedFiles.Count < 100
1225     Записывает в modifiedFileList значение String.Join("\n", modifiedFiles.Select(x => $"  {x.Value}"))
1228   Иначе
1229     Записывает в modifiedFileList значение String.Join("\n", modifiedFiles.Take(100).Select(x => $"  {x.Value}"))
1230     Обновляет modifiedFileList операцией += с $"\n  ...and {modifiedFiles.Count - 100} more."
1232   Выбрасывает исключение — throw new AutomationException("Build {0} from a previous step have been modified:\n{1}\nOutput overlapping artifacts to a different location, or ignore them using the Node's IgnoreModified attribute.", (modifiedFiles.Count == 1) ? "product" : "products", modifiedFileList);
1236 Объявляет — HashSet<FileReference> referencedOutputFiles = new HashSet<FileReference>();
1237 Перебор — foreach (BgAgentDef agent in graph.Agents)
1239   Объявляет — bool sameAgent = agent.Nodes.Contains(node);
1240   Перебор — foreach (BgNodeDef otherNode in agent.Nodes)
1242     Если !sameAgent
1244       Перебор — foreach (BgNodeOutput input in otherNode.Inputs.Where(x => x.ProducingNode == node))
1246         Вызывает referencedOutputFiles.UnionWith(tagNameToFileSet[input.TagName])
1249       Перебор — foreach (BgNodeOutput optionalInput in otherNode.OptionalInputs.Where(x => x.ProducingNode == node))
1251         Если tagNameToFileSet.TryGetValue(optionalInput.TagName, out HashSet<FileReference>? fileSet)
1253           Вызывает referencedOutputFiles.UnionWith(fileSet)
1261 Объявляет — Dictionary<FileReference, string> fileToOutputName = new Dictionary<FileReference, string>();
1262 Перебор — foreach (BgNodeOutput output in node.Outputs)
1264   Объявляет — HashSet<FileReference> files = tagNameToFileSet[output.TagName];
1265   Перебор — foreach (FileReference file in files)
1267     Если file.IsUnderDirectory(rootDir)
1269       Если output == node.DefaultOutput
1271         Если !fileToOutputName.ContainsKey(file)
1273           Записывает в fileToOutputName[file] значение ""
1277       Иначе
1278         Объявляет — string? outputName;
1279         Если fileToOutputName.TryGetValue(file, out outputName) && outputName.Length > 0
1281           Записывает в fileToOutputName[file] значение String.Format("{0}+{1}", outputName, output.TagName.Substring(1))
1284         Иначе
1285           Записывает в fileToOutputName[file] значение output.TagName.Substring(1)
1293 Объявляет — Dictionary<string, HashSet<FileReference>> outputStorageBlockToFiles = new Dictionary<string, HashSet<FileReference>>();
1294 Перебор — foreach (KeyValuePair<FileReference, string> pair in fileToOutputName)
1296   Объявляет — HashSet<FileReference>? files;
1297   Если !outputStorageBlockToFiles.TryGetValue(pair.Value, out files)
1299     Записывает в files значение new HashSet<FileReference>()
1300     Вызывает outputStorageBlockToFiles.Add(pair.Value, files)
1302   Вызывает files.Add(pair.Key)
1306 Область использования — using (GlobalTracer.Instance.BuildSpan("TempStorage").WithTag("resource", "Write").StartActive())
1308   Объявляет — Dictionary<FileReference, TempStorageBlockRef> outputFileToStorageBlock = new Dictionary<FileReference, TempStorageBlockRef>();
1309   Перебор — foreach (KeyValuePair<string, HashSet<FileReference>> pair in outputStorageBlockToFiles)
1311     Объявляет — TempStorageBlockRef outputBlock = new TempStorageBlockRef(node.Name, pair.Key);
1312     Перебор — foreach (FileReference file in pair.Value)
1314       Вызывает outputFileToStorageBlock.Add(file, outputBlock)
1316     Вызывает storage.Archive(node.Name, pair.Key, pair.Value.ToArray(), pair.Value.Any(x => referencedOutputFiles.Contains(x)))
1320   Объявляет — Dictionary<string, BgArtifactDef> outputNameToArtifact = new Dictionary<string, BgArtifactDef>(StringComparer.OrdinalIgnoreCase);
1321   Перебор — foreach (BgArtifactDef artifact in graph.Artifacts)
1323     Если artifact.TagName != null
1325       Вызывает outputNameToArtifact.Add(artifact.TagName, artifact)
1330   Перебор — foreach (BgNodeOutput output in node.Outputs)
1332     Объявляет — HashSet<FileReference> files = tagNameToFileSet[output.TagName];
1334     Объявляет — HashSet<TempStorageBlockRef> storageBlocks = new HashSet<TempStorageBlockRef>();
1335     Перебор — foreach (FileReference file in files)
1337       Объявляет — TempStorageBlockRef? storageBlock;
1338       Если outputFileToStorageBlock.TryGetValue(file, out storageBlock)
1340         Вызывает storageBlocks.Add(storageBlock)
1344     Объявляет — IEnumerable<string> keys = Enumerable.Empty<string>();
1345     Если outputNameToArtifact.TryGetValue(output.TagName, out BgArtifactDef? artifact)
1347       Записывает в keys значение artifact.Keys
1350     Вызывает storage.WriteFileList(node.Name, output.TagName, files, storageBlocks.ToArray(), keys)
1355 Вызывает storage.MarkAsComplete(node.Name)
1356 Возвращает true
```

<a id="sym-4657"></a>

## GetEnvVarOrNull

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1362 · method

```
GetEnvVarOrNull(string name)
```

AST · строки 1362–1366

```
1364 Объявляет — string? envVar = Environment.GetEnvironmentVariable(name);
1365 Возвращает String.IsNullOrEmpty(envVar) ? null : envVar
```

<a id="sym-4658"></a>

## GetEnvVarIntOrNull

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1371 · method

```
GetEnvVarIntOrNull(string name)
```

AST · строки 1371–1379

```
1373 Объявляет — string? envVar = GetEnvVarOrNull(name);
1374 Если envVar != null && Int32.TryParse(envVar, out int value)
1376   Возвращает value
1378 Возвращает null
```

<a id="sym-4659"></a>

## WriteDocumentation

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1386 · method

```
WriteDocumentation(Dictionary<string, ScriptTaskBinding> nameToTask, FileReference outputFile)
```

AST · строки 1386–1434

```
1389 Объявляет — Assembly[] taskAssemblies = nameToTask.Values.Select(x => x.ParametersClass.Assembly).Distinct().ToArray();
1392 Объявляет — Dictionary<string, XmlElement> memberNameToElement = new Dictionary<string, XmlElement>();
1393 Перебор — foreach (Assembly taskAssembly in taskAssemblies)
1395   Объявляет — string xmlFileName = Path.ChangeExtension(taskAssembly.Location, ".xml");
1396   Если File.Exists(xmlFileName)
1399     Объявляет — XmlDocument document = new XmlDocument();
1400     Вызывает document.Load(xmlFileName)
1403     Перебор — foreach (XmlElement element in document.SelectNodes("/doc/members/member")!)
1405       Объявляет — string name = element.GetAttribute("name");
1406       Вызывает memberNameToElement.Add(name, element)
1412 Если FileReference.Exists(outputFile)
1414   Вызывает FileReference.MakeWriteable(outputFile)
1417 Иначе
1418   Вызывает DirectoryReference.CreateDirectory(outputFile.Directory)
1422 Если outputFile.HasExtension(".udn")
1424   Вызывает WriteDocumentationUdn(nameToTask, memberNameToElement, outputFile)
1426 Иначе
1426   Если outputFile.HasExtension(".html")
1428     Вызывает WriteDocumentationHtml(nameToTask, memberNameToElement, outputFile)
1431   Иначе
1432     Выбрасывает исключение — throw new BuildException("Unable to detect format from extension of output file ({0})", outputFile);
```

<a id="sym-4660"></a>

## WriteDocumentationUdn

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1442 · method

```
WriteDocumentationUdn(Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<string, XmlElement> memberNameToElement, FileReference outputFile)
```

AST · строки 1442–1541

```
1444 Область использования — using (StreamWriter writer = new StreamWriter(outputFile.FullName))
1446   Вызывает writer.WriteLine("Availability: NoPublish")
1447   Вызывает writer.WriteLine("Title: BuildGraph Predefined Tasks")
1448   Вызывает writer.WriteLine("Crumbs: %ROOT%, Programming, Programming/Development, Programming/Development/BuildGraph, Programming/Development/BuildGraph/BuildGraphScriptTasks")
1449   Вызывает writer.WriteLine("Description: This is a procedurally generated markdown page.")
1450   Вызывает writer.WriteLine("version: {0}.{1}", ReadOnlyBuildVersion.Current.MajorVersion, ReadOnlyBuildVersion.Current.MinorVersion)
1451   Вызывает writer.WriteLine("parent:Programming/Development/BuildGraph/BuildGraphScriptTasks")
1452   Вызывает writer.WriteLine()
1453   Перебор — foreach (string taskName in nameToTask.Keys.OrderBy(x => x))
1456     Объявляет — ScriptTaskBinding task = nameToTask[taskName];
1459     Объявляет — XmlElement? taskElement;
1460     Если memberNameToElement.TryGetValue("T:" + task.TaskClass.FullName, out taskElement)
1463       Вызывает writer.WriteLine("### {0}", taskName)
1464       Вызывает writer.WriteLine()
1465       Вызывает writer.WriteLine(ConvertToMarkdown(taskElement.SelectSingleNode("summary")!))
1466       Вызывает writer.WriteLine()
1469       Объявляет — List<string[]> rows = new List<string[]>();
1470       Перебор — foreach (string parameterName in task.NameToParameter.Keys)
1473         Объявляет — ScriptTaskParameterBinding parameter = task.NameToParameter[parameterName];
1476         Объявляет — XmlElement? parameterElement;
1477         Если memberNameToElement.TryGetValue(parameter.GetXmlDocName(), out parameterElement)
1479           Объявляет — Type fieldType = parameter.ParameterType;
1480           Если fieldType.IsGenericType && fieldType.GetGenericTypeDefinition() == typeof(Nullable<>)
1482             Записывает в fieldType значение fieldType.GetGenericArguments()[0]
1485           Объявляет — string typeName;
1486           Если parameter.ValidationType != TaskParameterValidationType.Default
1488             Записывает в typeName значение parameter.ValidationType.ToString()
1490           Иначе
1490             Если fieldType == typeof(int)
1492               Записывает в typeName значение "Integer"
1494             Иначе
1494               Если fieldType == typeof(HashSet<DirectoryReference>)
1496                 Записывает в typeName значение "DirectoryList"
1499               Иначе
1500                 Записывает в typeName значение fieldType.Name
1503           Объявляет — string[] columns = new string[4];
1504           Записывает в columns[0] значение parameterName
1505           Записывает в columns[1] значение typeName
1506           Записывает в columns[2] значение parameter.Optional ? "Optional" : "Required"
1507           Записывает в columns[3] значение ConvertToMarkdown(parameterElement.SelectSingleNode("summary")!)
1508           Вызывает rows.Add(columns)
1513       Объявляет — string[] ifColumns = new string[4];
1514       Записывает в ifColumns[0] значение "If"
1515       Записывает в ifColumns[1] значение "Condition"
1516       Записывает в ifColumns[2] значение "Optional"
1517       Записывает в ifColumns[3] значение "Whether to execute this task. It is ignored if this condition evaluates to false."
1518       Вызывает rows.Add(ifColumns)
1521       Объявляет — int[] widths = new int[4];
1522       Цикл — for (int idx = 0; idx < 4; idx++)
1524         Записывает в widths[idx] значение rows.Max(x => x[idx].Length)
1528       Объявляет — string format = String.Format("| {{0,-{0}}} | {{1,-{1}}} | {{2,-{2}}} | {{3,-{3}}} |", widths[0], widths[1], widths[2], widths[3]);
1529       Вызывает writer.WriteLine(format, "", "", "", "")
1530       Вызывает writer.WriteLine(format, new string('-', widths[0]), new string('-', widths[1]), new string('-', widths[2]), new string('-', widths[3]))
1531       Цикл — for (int idx = 0; idx < rows.Count; idx++)
1533         Вызывает writer.WriteLine(format, rows[idx][0], rows[idx][1], rows[idx][2], rows[idx][3])
1537       Вызывает writer.WriteLine()
```

<a id="sym-4661"></a>

## WriteDocumentationHtml

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1549 · method

```
WriteDocumentationHtml(Dictionary<string, ScriptTaskBinding> nameToTask, Dictionary<string, XmlElement> memberNameToElement, FileReference outputFile)
```

AST · строки 1549–1633

```
1551 Вызывает Logger.LogInformation("Writing {OutputFile}...", outputFile)
1552 Область использования — using (StreamWriter writer = new StreamWriter(outputFile.FullName))
1554   Вызывает writer.WriteLine("<html>")
1555   Вызывает writer.WriteLine("  <head>")
1556   Вызывает writer.WriteLine("    <style>")
1557   Вызывает writer.WriteLine("      table { border-collapse: collapse }")
1558   Вызывает writer.WriteLine("      table, th, td { border: 1px solid black; }")
1559   Вызывает writer.WriteLine("    </style>")
1560   Вызывает writer.WriteLine("  </head>")
1561   Вызывает writer.WriteLine("  <body>")
1562   Вызывает writer.WriteLine("    <h1>BuildGraph Tasks</h1>")
1563   Перебор — foreach (string taskName in nameToTask.Keys.OrderBy(x => x))
1566     Объявляет — ScriptTaskBinding task = nameToTask[taskName];
1569     Объявляет — XmlElement? taskElement;
1570     Если memberNameToElement.TryGetValue("T:" + task.TaskClass.FullName, out taskElement)
1573       Вызывает writer.WriteLine("    <h2>{0}</h2>", taskName)
1574       Вызывает writer.WriteLine("    <p>{0}</p>", taskElement.SelectSingleNode("summary")!.InnerXml.Trim())
1577       Вызывает writer.WriteLine("    <table>")
1578       Вызывает writer.WriteLine("      <tr>")
1579       Вызывает writer.WriteLine("        <th>Attribute</th>")
1580       Вызывает writer.WriteLine("        <th>Type</th>")
1581       Вызывает writer.WriteLine("        <th>Usage</th>")
1582       Вызывает writer.WriteLine("        <th>Description</th>")
1583       Вызывает writer.WriteLine("      </tr>")
1586       Перебор — foreach (string parameterName in task.NameToParameter.Keys)
1589         Объявляет — ScriptTaskParameterBinding parameter = task.NameToParameter[parameterName];
1592         Объявляет — XmlElement? parameterElement;
1593         Если memberNameToElement.TryGetValue(parameter.GetXmlDocName(), out parameterElement)
1595           Объявляет — string typeName = parameter.ParameterType.Name;
1596           Если parameter.ValidationType != TaskParameterValidationType.Default
1598             Объявляет — StringBuilder newTypeName = new StringBuilder(parameter.ValidationType.ToString());
1599             Цикл — for (int idx = 1; idx < newTypeName.Length; idx++)
1601               Если Char.IsLower(newTypeName[idx - 1]) && Char.IsUpper(newTypeName[idx])
1603                 Вызывает newTypeName.Insert(idx, ' ')
1606             Записывает в typeName значение newTypeName.ToString()
1609           Вызывает writer.WriteLine("      <tr>")
1610           Вызывает writer.WriteLine("         <td>{0}</td>", parameterName)
1611           Вызывает writer.WriteLine("         <td>{0}</td>", typeName)
1612           Вызывает writer.WriteLine("         <td>{0}</td>", parameter.Optional ? "Optional" : "Required")
1613           Вызывает writer.WriteLine("         <td>{0}</td>", parameterElement.SelectSingleNode("summary")!.InnerXml.Trim())
1614           Вызывает writer.WriteLine("      </tr>")
1619       Вызывает writer.WriteLine("     <tr>")
1620       Вызывает writer.WriteLine("       <td>If</td>")
1621       Вызывает writer.WriteLine("       <td>Condition</td>")
1622       Вызывает writer.WriteLine("       <td>Optional</td>")
1623       Вызывает writer.WriteLine("       <td>Whether to execute this task. It is ignored if this condition evaluates to false.</td>")
1624       Вызывает writer.WriteLine("     </tr>")
1627       Вызывает writer.WriteLine("    <table>")
1630   Вызывает writer.WriteLine("  </body>")
1631   Вызывает writer.WriteLine("</html>")
```

<a id="sym-4662"></a>

## ConvertToMarkdown

Source/Programs/AutomationTool/BuildGraph/BuildGraph.cs, строка 1640 · method

```
ConvertToMarkdown(XmlNode node)
```

AST · строки 1640–1661

```
1642 Объявляет — string text = node.InnerXml;
1644 Объявляет — StringBuilder result = new StringBuilder();
1645 Цикл — for (int idx = 0; idx < text.Length; idx++)
1647   Если Char.IsWhiteSpace(text[idx])
1649     Вызывает result.Append(' ')
1650     Цикл с условием — while (idx + 1 < text.Length && Char.IsWhiteSpace(text[idx + 1]))
1652       Операция — idx++
1656   Иначе
1657     Вызывает result.Append(text[idx])
1660 Возвращает result.ToString().Trim()
```

<a id="sym-4663"></a>

## JobContext

Source/Programs/AutomationTool/BuildGraph/JobContext.cs, строка 26 · method

```
JobContext(BuildCommand inOwnerCommand)
```

Границы Ctags · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-4664"></a>

## JobContext

Source/Programs/AutomationTool/BuildGraph/JobContext.cs, строка 35 · method

```
JobContext(string inCurrentNode, BuildCommand inOwnerCommand)
```

Границы Ctags · строки 35–39

```
37 Записывает в CurrentNode значение inCurrentNode
38 Записывает в OwnerCommand значение inOwnerCommand
```

<a id="sym-4665"></a>

## GetDdcProjects

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 49 · method

```
GetDdcProjects(UnrealTargetPlatform platform)
```

AST · строки 49–76

```
51 Объявляет — List<string> projects = new List<string>();
52 Вызывает projects.Add("Templates/TP_AEC_ArchvisBP/TP_AEC_ArchvisBP.uproject")
53 Вызывает projects.Add("Templates/TP_AEC_BlankBP/TP_AEC_BlankBP.uproject")
54 Вызывает projects.Add("Templates/TP_AEC_CollabBP/TP_AEC_CollabBP.uproject")
55 Вызывает projects.Add("Templates/TP_AEC_ProdConfigBP/TP_AEC_ProdConfigBP.uproject")
56 Вызывает projects.Add("Templates/TP_FirstPersonBP/TP_FirstPersonBP.uproject")
57 Вызывает projects.Add("Templates/TP_HandheldARBP/TP_HandheldARBP.uproject")
58 Вызывает projects.Add("Templates/TP_AEC_HandheldARBP/TP_AEC_HandheldARBP.uproject")
59 Вызывает projects.Add("Templates/TP_MFG_HandheldARBP/TP_MFG_HandheldARBP.uproject")
60 Вызывает projects.Add("Templates/TP_MFG_CollabBP/TP_MFG_CollabBP.uproject")
61 Вызывает projects.Add("Templates/TP_MFG_ProdConfigBP/TP_MFG_ProdConfigBP.uproject")
62 Вызывает projects.Add("Templates/TP_PhotoStudioBP/TP_PhotoStudioBP.uproject")
63 Вызывает projects.Add("Templates/TP_PuzzleBP/TP_PuzzleBP.uproject")
64 Вызывает projects.Add("Templates/TP_ThirdPersonBP/TP_ThirdPersonBP.uproject")
65 Вызывает projects.Add("Templates/TP_TopDownBP/TP_TopDownBP.uproject")
66 Вызывает projects.Add("Templates/TP_VehicleAdvBP/TP_VehicleAdvBP.uproject")
67 Вызывает projects.Add("Templates/TP_VirtualRealityBP/TP_VirtualRealityBP.uproject")
68 Вызывает projects.Add("Templates/TP_DMXBP/TP_DMXBP.uproject")
71 Если platform == UnrealTargetPlatform.Win64
73   Вызывает projects.Add("Templates/TP_InCamVFXBP/TP_InCamVFXBP.uproject")
75 Возвращает projects
```

<a id="sym-4666"></a>

## CreateGraph

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 78 · method

```
CreateGraph()
```

AST · строки 78–214

```
80 Объявляет — string rootDir = CommandUtils.CmdEnv.LocalRoot;
82 Объявляет — BgBoolOption hostPlatformOnly = new BgBoolOption("HostPlatformOnly", "A helper option to make an installed build for your host platform only, so that you don't have to disable each platform individually", false);
83 Объявляет — BgBoolOption hostPlatformEditorOnly = new BgBoolOption("HostPlatformEditorOnly", "A helper option to make an installed build for your host platform only, so that you don't have to disable each platform individually", false);
84 Объявляет — BgBoolOption allPlatforms = new BgBoolOption("AllPlatforms", "Include all target platforms by default", false);
85 Объявляет — BgBoolOption compileDatasmithPlugins = new BgBoolOption("CompileDatasmithPlugins", "If Datasmith plugins should be compiled on a separate node.", false);
87 Объявляет — UnrealTargetPlatform currentHostPlatform = HostPlatform.Current.HostEditorPlatform;
89 Объявляет — BgBool defaultWithWin64 = !(hostPlatformEditorOnly | (hostPlatformOnly & (currentHostPlatform != UnrealTargetPlatform.Win64)));
90 Объявляет — BgBool defaultWithMac = !(hostPlatformEditorOnly | (hostPlatformOnly & (currentHostPlatform != UnrealTargetPlatform.Mac)));
91 Объявляет — BgBool defaultWithLinux = !(hostPlatformEditorOnly | (hostPlatformOnly & (currentHostPlatform != UnrealTargetPlatform.Linux)));
92 Объявляет — BgBool defaultWithLinuxArm64 = !(hostPlatformEditorOnly | (hostPlatformOnly & (currentHostPlatform != UnrealTargetPlatform.Linux)));
93 Объявляет — BgBool defaultWithPlatform = !(hostPlatformEditorOnly | hostPlatformOnly);
94 Объявляет — BgBool defaultWithIos = !((currentHostPlatform != UnrealTargetPlatform.Mac) & !allPlatforms);
96 Объявляет — BgBoolOption withWin64 = new BgBoolOption("WithWin64", "Include the Win64 target platform", defaultWithWin64);
97 Объявляет — BgBoolOption withMac = new BgBoolOption("WithMac", "Include the Mac target platform", defaultWithMac);
98 Объявляет — BgBoolOption withAndroid = new BgBoolOption("WithAndroid", "Include the Android target platform", defaultWithPlatform);
99 Объявляет — BgBoolOption withIos = new BgBoolOption("WithIOS", "Include the iOS target platform", defaultWithIos);
100 Объявляет — BgBoolOption withTvos = new BgBoolOption("WithTVOS", "Include the tvOS target platform", defaultWithIos);
101 Объявляет — BgBoolOption withLinux = new BgBoolOption("WithLinux", "Include the Linux target platform", defaultWithLinux);
102 Объявляет — BgBoolOption withLinuxArm64 = new BgBoolOption("WithLinuxArm64", "Include the Linux AArch64 target platform", defaultWithLinuxArm64);
104 Объявляет — BgBoolOption withClient = new BgBoolOption("WithClient", "Include precompiled client targets", false);
105 Объявляет — BgBoolOption withServer = new BgBoolOption("WithServer", "Include precompiled server targets", false);
106 Объявляет — BgBoolOption withDdc = new BgBoolOption("WithDDC", "Build a standalone derived-data cache for the engine content and templates", true);
107 Объявляет — BgBoolOption hostPlatformDdcOnly = new BgBoolOption("HostPlatformDDCOnly", "Whether to include DDC for the host platform only", true);
108 Объявляет — BgBoolOption signExecutables = new BgBoolOption("SignExecutables", "Sign the executables produced where signing is available", false);
110 Объявляет — BgStringOption analyticsTypeOverride = new BgStringOption("AnalyticsTypeOverride", "Identifier for analytic events to send", "");
111 Объявляет — BgBool embedSrcSrvInfo = new BgBoolOption("EmbedSrcSrvInfo", "Whether to add Source indexing to Windows game apps so they can be added to a symbol server", false);
113 Объявляет — BgList<BgString> defaultGameConfigurations = BgList<BgString>.Create(nameof(UnrealTargetConfiguration.DebugGame), nameof(UnrealTargetConfiguration.Development), nameof(UnrealTargetConfiguration.Shipping));
114 Объявляет — BgList<BgString> gameConfigurationStrings = new BgListOption("GameConfigurations", description: "Which game configurations to include for packaged applications", style: BgListOptionStyle.CheckList, values: defaultGameConfigurations);
115 Объявляет — BgList<BgEnum<UnrealTargetConfiguration>> gameConfigurations = gameConfigurationStrings.Select(x => BgEnum<UnrealTargetConfiguration>.Parse(x));
117 Объявляет — BgBoolOption withFullDebugInfo = new BgBoolOption("WithFullDebugInfo", "Generate full debug info for binary editor and packaged application builds", false);
119 Объявляет — BgStringOption builtDirectory = new BgStringOption("BuiltDirectory", "Directory for outputting the built engine", rootDir + "/LocalBuilds/Engine");
121 Объявляет — BgStringOption crashReporterApiurl = new BgStringOption("CrashReporterAPIURL", "The URL to use to talk to the CrashReporterClient API.", "");
122 Объявляет — BgStringOption crashReporterApiKey = new BgStringOption("CrashReporterAPIKey", "The API key to use to talk to the CrashReporterClient API.", "");
123 Объявляет — BgStringOption buildId = new BgStringOption("BuildId", "The unique build identifier to associate with this installed build", "");
125 Объявляет — BgString crashReporterCompileArgs = "";
126 Записывает в crashReporterCompileArgs значение crashReporterCompileArgs.If(crashReporterApiurl != "" & crashReporterApiKey != "", BgString.Format("-define:CRC_TELEMETRY_URL=\"{0}\" -define:CRC_TELEMETRY_KEY_DEV=\"{1}\" -define:CRC_TELEMETRY_KEY_RELEASE=\"{1}\" -OverrideBuildEnvironment", crashReporterApiurl, crashReporterApiKey))
128 Объявляет — List<BgAggregate> aggregates = new List<BgAggregate>();
133 Объявляет — BgAgent editorWin64 = new BgAgent("Editor Win64", "Win64_Licensee");
135 Объявляет — BgNode versionFilesNode = editorWin64 .AddNode(x => UpdateVersionFilesAsync(x));
138 Объявляет — BgNode<BgFileSet> winEditorNode = editorWin64 .AddNode(x => CompileUnrealEditorWin64Async(x, crashReporterCompileArgs, embedSrcSrvInfo, compileDatasmithPlugins, withFullDebugInfo, signExecutables)) .Requires(versionFilesNode);
142 Вызывает aggregates.Add(new BgAggregate("Win64 Editor", winEditorNode, label: "Editors/Win64"))
148 Объявляет — BgAgent targetWin64 = new BgAgent("Target Win64", "Win64_Licensee");
150 Объявляет — BgNode<BgFileSet> winGame = targetWin64 .AddNode(x => CompileUnrealGameWin64Async(x, gameConfigurations, embedSrcSrvInfo, withFullDebugInfo, signExecutables)) .Requires(versionFilesNode);
154 Вызывает aggregates.Add(new BgAggregate("TargetPlatforms_Win64", winGame))
160 Объявляет — BgAgent buildRules = new BgAgent("BuildRules", "Win64_Licensee");
162 Объявляет — BgNode rulesAssemblies = buildRules .AddNode(x => CompileRulesAssembliesAsync(x));
167 Объявляет — BgAgent toolsGroupWin64 = new BgAgent("Tools Group Win64", "Win64_Licensee");
169 Объявляет — BgNode<BgFileSet> winTools = toolsGroupWin64 .AddNode(x => BuildToolsWin64Async(x, crashReporterCompileArgs)) .Requires(versionFilesNode);
173 Объявляет — BgNode<BgFileSet> csTools = toolsGroupWin64 .AddNode(x => BuildToolsCsAsync(x, signExecutables)) .Requires(versionFilesNode);
179 Объявляет — BgAgent ddcGroupWin64 = new BgAgent("DDC Group Win64", "Win64_Licensee");
181 Объявляет — BgList<BgString> ddcPlatformsWin64 = BgList<BgString>.Create("WindowsEditor");
182 Записывает в ddcPlatformsWin64 значение ddcPlatformsWin64.If(withWin64, x => x.Add("Windows"))
184 Объявляет — BgNode ddcNode = ddcGroupWin64 .AddNode(x => BuildDdcWin64Async(x, ddcPlatformsWin64, BgList<BgFileSet>.Create(winEditorNode.Output, winTools.Output))) .Requires(winEditorNode, winTools);
191 Объявляет — BgAgent winStageAgent = new BgAgent("Installed Build Group Win64", "Win64_Licensee");
193 Объявляет — BgList<BgFileSet> winInstalledFiles = BgList<BgFileSet>.Empty;
194 Записывает в winInstalledFiles значение winInstalledFiles.Add(winEditorNode.Output)
195 Записывает в winInstalledFiles значение winInstalledFiles.Add(winTools.Output)
196 Записывает в winInstalledFiles значение winInstalledFiles.Add(csTools.Output)
197 Записывает в winInstalledFiles значение winInstalledFiles.If(withWin64, x => x.Add(winGame.Output))
199 Объявляет — BgList<BgString> winPlatforms = BgList<BgString>.Empty;
200 Записывает в winPlatforms значение winPlatforms.If(withWin64, x => x.Add("Win64"))
202 Объявляет — BgList<BgString> winContentOnlyPlatforms = BgList<BgString>.Empty;
204 Объявляет — BgString winOutputDir = "LocalBuilds/Engine/Windows";
205 Объявляет — BgString winFinalizeArgs = BgString.Format("-OutputDir=\"{0}\" -Platforms={1} -ContentOnlyPlatforms={2}", winOutputDir, BgString.Join(";", winPlatforms), BgString.Join(";", winContentOnlyPlatforms));
207 Объявляет — BgNode winInstalledNode = winStageAgent .AddNode(x => MakeInstalledBuildWin64Async(x, winInstalledFiles, winFinalizeArgs, winOutputDir)) .Requires(winInstalledFiles);
211 Вызывает aggregates.Add(new BgAggregate("HostPlatforms_Win64", winInstalledNode, label: "Builds/Win64"))
213 Возвращает new BgGraph(BgList<BgNode>.Empty, aggregates)
```

<a id="sym-4667"></a>

## UpdateVersionFilesAsync

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 219 · method

```
UpdateVersionFilesAsync(BgContext state)
```

AST · строки 219–225

```
221 Если state.IsBuildMachine
223   Операция — await SetVersionAsync(state.Change, state.Stream.Replace('/', '+'))
```

<a id="sym-4668"></a>

## CompileUnrealEditorWin64Async

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 231 · method

```
CompileUnrealEditorWin64Async(BgContext state, BgString crashReporterCompileArgs, BgBool embedSrcSrvInfo, BgBool compileDatasmithPlugins, BgBool withFullDebugInfo, BgBool signExecutables)
```

AST · строки 231–266

```
233 Записывает в _ значение compileDatasmithPlugins
235 Объявляет — FileSet outputFiles = FileSet.Empty;
236 Обновляет outputFiles операцией += с await CompileAsync("UnrealEditor", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.DebugGame, arguments: $"-precompile -allmodules {state.Get(crashReporterCompileArgs)}")
237 Обновляет outputFiles операцией += с await CompileAsync("UnrealEditor", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development, arguments: $"-precompile -allmodules {state.Get(crashReporterCompileArgs)}")
239 Если state.Get(embedSrcSrvInfo)
242   Вызывает Logger.LogInformation("Embedding source file information into PDB files...")
243   Объявляет — FileSet sourceFiles = Workspace.Filter("Engine/Source/...;Engine/Plugins/...").Except("Engine/Source/ThirdParty/...").Filter("*.c;*.h;*.cpp;*.hpp;*.inl");
245   Записывает в _ значение sourceFiles
248 Если !state.Get(withFullDebugInfo)
250   Объявляет — FileSet unstrippedFiles = outputFiles.Filter(s_winStripFilter);
251   Обновляет outputFiles операцией += с await StripAsync(unstrippedFiles, UnrealTargetPlatform.Win64, baseDir: RootDir, outputDir: TempMiscDir)
252   Обновляет outputFiles операцией -= с unstrippedFiles
255 Если state.Get(signExecutables)
265 Возвращает outputFiles
```

<a id="sym-4669"></a>

## CompileUnrealGameWin64Async

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 272 · method

```
CompileUnrealGameWin64Async(BgContext state, BgList<BgEnum<UnrealTargetConfiguration>> configurations, BgBool embedSrcSrvInfo, BgBool withFullDebugInfo, BgBool signExecutables)
```

AST · строки 272–288

```
274 Записывает в _ значение embedSrcSrvInfo
275 Записывает в _ значение withFullDebugInfo
276 Записывает в _ значение signExecutables
278 Объявляет — FileSet files = FileSet.Empty;
280 Объявляет — List<UnrealTargetConfiguration> configurationsValue = state.Get(configurations);
281 Перебор — foreach (UnrealTargetConfiguration configuration in configurationsValue)
283   Обновляет files операцией += с await CompileAsync("UnrealGame", UnrealTargetPlatform.Win64, configuration, arguments: "-precompile -allmodules -nolink")
284   Обновляет files операцией += с await CompileAsync("UnrealGame", UnrealTargetPlatform.Win64, configuration, arguments: "-precompile", clean: false)
287 Возвращает files
```

<a id="sym-4670"></a>

## CompileRulesAssembliesAsync

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 290 · method

```
CompileRulesAssembliesAsync(BgContext state)
```

AST · строки 290–299

```
292 Записывает в _ значение state
294 Объявляет — FileReference unrealBuildToolDll = FileReference.Combine(RootDir, "Engine/Binaries/DotNET/UnrealBuildTool/UnrealBuildTool.dll");
296 Операция — await SpawnAsync(Unreal.DotnetPath.FullName, arguments: $"\"{unrealBuildToolDll}\" -Mode=QueryTargets")
298 Возвращает Workspace.Filter("Engine/Intermediate/Build/BuildRules/...")
```

<a id="sym-4671"></a>

## BuildToolsWin64Async

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 301 · method

```
BuildToolsWin64Async(BgContext state, BgString crashReporterCompileArgs)
```

AST · строки 301–327

```
303 Объявляет — string crashReportClientArgs = state.Get(crashReporterCompileArgs);
307 Объявляет — FileSet files = FileSet.Empty;
308 Обновляет files операцией += с await CompileAsync("CrashReportClient", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Shipping, arguments: crashReportClientArgs)
309 Обновляет files операцией += с await CompileAsync("CrashReportClientEditor", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Shipping, arguments: crashReportClientArgs)
310 Обновляет files операцией += с await CompileAsync("ShaderCompileWorker", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
311 Обновляет files операцией += с await CompileAsync("EpicWebHelper", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
312 Обновляет files операцией += с await CompileAsync("UnrealInsights", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
313 Обновляет files операцией += с await CompileAsync("UnrealFrontend", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
314 Обновляет files операцией += с await CompileAsync("UnrealLightmass", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
315 Обновляет files операцией += с await CompileAsync("InterchangeWorker", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
316 Обновляет files операцией += с await CompileAsync("UnrealPak", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
317 Обновляет files операцией += с await CompileAsync("UnrealMultiUserServer", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
318 Обновляет files операцией += с await CompileAsync("UnrealRecoverySvc", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
319 Обновляет files операцией += с await CompileAsync("LiveCodingConsole", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
320 Обновляет files операцией += с await CompileAsync("BootstrapPackagedGame", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Shipping)
321 Обновляет files операцией += с await CompileAsync("BuildPatchTool", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Shipping)
322 Обновляет files операцией += с await CompileAsync("SwitchboardListener", UnrealTargetPlatform.Win64, UnrealTargetConfiguration.Development)
323 Обновляет files операцией += с FileSet.FromFile(RootDir, "Engine/Binaries/Win64/XGEControlWorker.exe")
324 Обновляет files операцией += с FileSet.FromFile(RootDir, "Engine/Saved/UnrealBuildTool/BuildConfiguration.Schema.xsd")
326 Возвращает files
```

<a id="sym-4672"></a>

## BuildToolsCsAsync

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 330 · method

```
BuildToolsCsAsync(BgContext state, BgBool signExecutables)
```

AST · строки 330–368

```
332 Вызывает FileUtils.ForceDeleteDirectory(TempCsToolsDir)
335 Объявляет — FileSet uatProjects = Workspace.Filter("Engine/Source/Programs/AutomationTool/....csproj");
336 Записывает в _ значение uatProjects
338 Объявляет — FileSet redistUatSource = Workspace.Filter("Engine/Binaries/DotNET/...;Engine/Binaries/ThirdParty/Newtonsoft/...;Engine/Binaries/ThirdParty/IOS/...;Engine/Binaries/ThirdParty/VisualStudio/...;Engine/Source/Programs/...;Engine/Platforms/*/Source/Programs/...;Engine/Source/Editor/SwarmInterface/...");
339 Операция — await redistUatSource.CopyToAsync(Unreal.RootDirectory)
342 Объявляет — CsCompileOutput output = CsCompileOutput.Empty;
343 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64
345   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Programs/UnrealSwarm/SwarmCoordinator/SwarmCoordinator.csproj"), platform: "AnyCPU", configuration: "Development")
346   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Programs/UnrealSwarm/Agent/Agent.csproj"), platform: "AnyCPU", configuration: "Development")
347   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Editor/SwarmInterface/DotNET/SwarmInterface.csproj"), platform: "AnyCPU", configuration: "Development")
348   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Programs/UnrealControls/UnrealControls.csproj"), platform: "AnyCPU", configuration: "Development")
349   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Programs/IOS/iPhonePackager/iPhonePackager.csproj"), platform: "AnyCPU", configuration: "Development", arguments: "/verbosity:minimal /target:Rebuild")
350   Обновляет output операцией += с await CsCompileAsync(FileReference.Combine(TempCsToolsDir, "Engine/Source/Programs/NetworkProfiler/NetworkProfiler/NetworkProfiler.csproj"), platform: "AnyCPU", configuration: "Development")
353 Объявляет — FileSet binaries = output.Binaries + output.References;
356 Обновляет binaries операцией += с FileSet.FromDirectory(TempCsToolsDir).Filter("Engine/Binaries/DotNET/AutomationTool/...")
357 Обновляет binaries операцией += с FileSet.FromDirectory(TempCsToolsDir).Filter("Engine/Binaries/DotNET/UnrealBuildTool/...")
360 Обновляет binaries операцией += с FileSet.FromDirectory(TempCsToolsDir).Filter("Engine/Intermediate/ScriptModules/...")
362 Если state.Get(signExecutables)
367 Возвращает binaries
```

<a id="sym-4673"></a>

## BuildDdcWin64Async

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 374 · method

```
BuildDdcWin64Async(BgContext state, BgList<BgString> platforms, BgList<BgFileSet> dependencies)
```

AST · строки 374–413

```
377 Объявляет — FileSet toCopy = state.Get(dependencies);
378 Обновляет toCopy операцией += с await CsCompileAsync(FileReference.Combine(RootDir, "Engine/Source/Programs/UnrealBuildTool/UnrealBuildTool.csproj"), platform: "AnyCPU", configuration: "Development", enumerateOnly: true).MergeAsync()
379 Обновляет toCopy операцией += с await toCopy.Filter("*.target").TagReceiptsAsync(runtimeDependencies: true)
380 Обновляет toCopy операцией += с FileSet.FromFile(RootDir, "Engine/Binaries/DotNET/Ionic.Zip.Reduced.dll")
381 Обновляет toCopy операцией += с FileSet.FromFile(RootDir, "Engine/Binaries/DotNET/OneSky.dll")
382 Обновляет toCopy операцией += с FileSet.FromDirectory(RootDir).Filter("Templates/TemplateResources/...")
384 Перебор — foreach (DirectoryReference extensionDir in Unreal.GetExtensionDirs(Unreal.EngineDirectory))
386   Обновляет toCopy операцией += с FileSet.FromDirectory(extensionDir).Filter("Content/...").Except("....psd;....pdn;....fbx;....po")
387   Обновляет toCopy операцией += с FileSet.FromDirectory(extensionDir).Filter("Config/...").Except("....vdf")
388   Обновляет toCopy операцией += с FileSet.FromDirectory(extensionDir).Filter("Shaders/...")
390   Объявляет — DirectoryReference extensionPluginsDir = DirectoryReference.Combine(extensionDir, "Plugins");
391   Обновляет toCopy операцией += с FileSet.FromDirectory(extensionPluginsDir).Filter("....uplugin;.../Config/...;.../Content/...;.../Resources/...;.../Shaders/...;.../Templates/...").Except(".../TwitchLiveStreaming/...")
395 Объявляет — FileSet filteredCopyList = toCopy.Except(".../Source/...;.../Intermediate/...");
397 Объявляет — Dictionary<FileReference, FileReference> targetFileToSourceFile = new Dictionary<FileReference, FileReference>();
398 Вызывает MapFilesToOutputDir(filteredCopyList, TempDdcDir, targetFileToSourceFile)
400 Вызывает FileUtils.ForceDeleteDirectoryContents(TempDdcDir)
401 Операция — await filteredCopyList.CopyToAsync(TempDdcDir)
404 Объявляет — List<string> arguments = new List<string>();
405 Вызывает arguments.Add($"-TempDir=\"{TempDdcDir}\"")
406 Вызывает arguments.Add($"-FeaturePacks=\"{String.Join(";", GetDdcProjects(UnrealTargetPlatform.Win64))}\"")
407 Вызывает arguments.Add($"-TargetPlatforms={String.Join("+", state.Get(platforms))}")
408 Вызывает arguments.Add($"-HostPlatform=Win64")
409 Операция — await state.CommandAsync("BuildDerivedDataCache", arguments: String.Join(" ", arguments))
412 Возвращает FileSet.FromFile(TempDdcDir, "Engine/DerivedDataCache/Compressed.ddp")
```

<a id="sym-4674"></a>

## MakeInstalledBuildWin64Async

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 419 · method

```
MakeInstalledBuildWin64Async(BgContext state, BgList<BgFileSet> inputFiles, BgString finalizeArgs, BgString outputDir)
```

AST · строки 419–456

```
422 Объявляет — FileSet sourceFiles = state.Get(inputFiles);
423 Обновляет sourceFiles операцией += с await sourceFiles.Filter("*.target").TagReceiptsAsync(runtimeDependencies: true)
426 Объявляет — FileSet dependencyListFiles = sourceFiles.Filter(".../DependencyList.txt;.../DependencyList-AllModules.txt");
427 Перебор — foreach (FileReference dependencyListFile in dependencyListFiles)
429   Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(dependencyListFile);
430   Перебор — foreach (string line in lines)
432     Объявляет — string trimLine = line.Trim();
433     Если trimLine.Length > 0
435       Обновляет sourceFiles операцией += с FileSet.FromFile(Unreal.RootDirectory, trimLine)
439 Обновляет sourceFiles операцией -= с dependencyListFiles
442 Объявляет — DirectoryReference outputDirRef = new DirectoryReference(state.Get(outputDir));
443 Вызывает FileUtils.ForceDeleteDirectoryContents(outputDirRef)
444 Объявляет — FileSet installedFiles = await sourceFiles.CopyToAsync(outputDirRef);
447 Операция — await state.CommandAsync("FinalizeInstalledBuild", arguments: state.Get(finalizeArgs))
450 Обновляет installedFiles операцией += с FileSet.FromFile(outputDirRef, "Engine/Build/InstalledEngine.txt")
453 Операция — await installedFiles.Filter("*.target").SanitizeReceiptsAsync()
455 Возвращает installedFiles
```

<a id="sym-4675"></a>

## MapFilesToOutputDir

Source/Programs/AutomationTool/BuildGraph/Scripts/InstalledBuild.cs, строка 458 · method

```
MapFilesToOutputDir(IEnumerable<FileReference> sourceFiles, DirectoryReference targetDir, Dictionary<FileReference, FileReference> targetFileToSourceFile)
```

AST · строки 458–483

```
460 Перебор — foreach (FileReference sourceFile in sourceFiles)
462   Объявляет — DirectoryReference baseDir;
463   Если sourceFile.IsUnderDirectory(TempCsToolsDir)
465     Записывает в baseDir значение TempCsToolsDir
467   Иначе
467     Если sourceFile.IsUnderDirectory(TempMiscDir)
469       Записывает в baseDir значение TempMiscDir
471     Иначе
471       Если sourceFile.IsUnderDirectory(TempDdcDir)
473         Записывает в baseDir значение TempDdcDir
476       Иначе
477         Записывает в baseDir значение Unreal.RootDirectory
480   Объявляет — FileReference targetFile = FileReference.Combine(targetDir, sourceFile.MakeRelativeTo(baseDir));
481   Записывает в targetFileToSourceFile[targetFile] значение sourceFile
```

<a id="sym-4676"></a>

## TaskElementAttribute

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 66 · method

```
TaskElementAttribute(string name, Type parametersType)
```

Границы Ctags · строки 66–70

```
68 Записывает в Name значение name
69 Записывает в ParametersType значение parametersType
```

<a id="sym-4677"></a>

## Add

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 84 · method

```
Add(BgTaskImpl task)
```

Комментарий исходника

```
<summary>
Adds another task to this executor
</summary>
<param name="task">Task to add</param>
<returns>True if the task could be added, false otherwise</returns>
```

<a id="sym-4678"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 93 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

Комментарий исходника

```
<summary>
ExecuteAsync all the tasks added to this executor.
</summary>
<param name="job">Information about the current job</param>
<param name="buildProducts">Set of build products produced by this node.</param>
<param name="tagNameToFileSet">Mapping from tag names to the set of files they include</param>
<returns>Whether the task succeeded or not. Exiting with an exception will be caught and treated as a failure.</returns>
```

<a id="sym-4679"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 118 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

Явное объявление · строки 118–118

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4680"></a>

## GetExecutor

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 124 · method

```
GetExecutor()
```

AST · строки 124–127

```
126 Возвращает null
```

<a id="sym-4681"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 132 · method

```
Write(XmlWriter writer)
```

Явное объявление · строки 132–132

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4682"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 139 · method

```
Write(XmlWriter writer, object parameters)
```

AST · строки 139–173

```
141 Объявляет — TaskElementAttribute element = GetType().GetCustomAttribute<TaskElementAttribute>() ?? throw new InvalidOperationException();
142 Вызывает writer.WriteStartElement(element.Name)
144 Перебор — foreach (FieldInfo field in parameters.GetType().GetFields())
146   Если field.MemberType == MemberTypes.Field
148     Объявляет — TaskParameterAttribute? parameterAttribute = field.GetCustomAttribute<TaskParameterAttribute>();
149     Если parameterAttribute != null
151       Объявляет — object? value = field.GetValue(parameters);
152       Если value != null
154         Вызывает writer.WriteAttributeString(field.Name, value.ToString())
159 Перебор — foreach (PropertyInfo property in parameters.GetType().GetProperties())
161   Объявляет — TaskParameterAttribute? parameterAttribute = property.GetCustomAttribute<TaskParameterAttribute>();
162   Если parameterAttribute != null
164     Объявляет — object? value = property.GetValue(parameters);
165     Если value != null
167       Вызывает writer.WriteAttributeString(property.Name, value.ToString())
172 Вызывает writer.WriteEndElement()
```

<a id="sym-4683"></a>

## GetTraceString

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 178 · method

```
GetTraceString()
```

AST · строки 178–186

```
180 Объявляет — StringBuilder builder = new StringBuilder();
181 Область использования — using (XmlWriter writer = XmlWriter.Create(new StringWriter(builder), new XmlWriterSettings() { OmitXmlDeclaration = true }))
183   Вызывает Write(writer)
185 Возвращает builder.ToString()
```

<a id="sym-4684"></a>

## GetTraceName

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 192 · method

```
GetTraceName()
```

AST · строки 192–196

```
194 Объявляет — TaskElementAttribute? taskElement = GetType().GetCustomAttribute<TaskElementAttribute>();
195 Возвращает (taskElement != null) ? taskElement.Name : "unknown"
```

<a id="sym-4685"></a>

## GetTraceMetadata

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 203 · method

```
GetTraceMetadata(ITraceSpan span, string prefix)
```

AST · строки 203–210

```
205 Если SourceLocation != null
207   Вызывает span.AddMetadata(prefix + "source.file", SourceLocation.File.FullName)
208   Вызывает span.AddMetadata(prefix + "source.line", SourceLocation.LineNumber.ToString())
```

<a id="sym-4686"></a>

## GetTraceMetadata

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 217 · method

```
GetTraceMetadata(ISpan span, string prefix)
```

AST · строки 217–224

```
219 Если SourceLocation != null
221   Вызывает span.SetTag(prefix + "source.file", SourceLocation.File.FullName)
222   Вызывает span.SetTag(prefix + "source.line", SourceLocation.LineNumber)
```

<a id="sym-4687"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 230 · method

```
FindConsumedTagNames()
```

Явное объявление · строки 230–230

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4688"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 236 · method

```
FindProducedTagNames()
```

Явное объявление · строки 236–236

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4689"></a>

## FindTagNamesFromFilespec

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 243 · method

```
FindTagNamesFromFilespec(string filespec)
```

AST · строки 243–255

```
245 Если !String.IsNullOrEmpty(filespec)
247   Перебор — foreach (string pattern in SplitDelimitedList(filespec))
249     Если pattern.StartsWith("#", StringComparison.Ordinal)
251       Передаёт управление итератору — yield return pattern;
```

<a id="sym-4690"></a>

## FindTagNamesFromList

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 262 · method

```
FindTagNamesFromList(string? tagList)
```

AST · строки 262–271

```
264 Если !String.IsNullOrEmpty(tagList)
266   Перебор — foreach (string tagName in SplitDelimitedList(tagList))
268     Передаёт управление итератору — yield return tagName;
```

<a id="sym-4691"></a>

## ResolveFile

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 278 · method

```
ResolveFile(string name)
```

AST · строки 278–288

```
280 Если Path.IsPathRooted(name)
282   Возвращает new FileReference(name)
285 Иначе
286   Возвращает new FileReference(Path.Combine(CommandUtils.CmdEnv.LocalRoot, name))
```

<a id="sym-4692"></a>

## ResolveDirectory

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 295 · method

```
ResolveDirectory(string? name)
```

AST · строки 295–309

```
297 Если String.IsNullOrEmpty(name)
299   Возвращает Unreal.RootDirectory
301 Иначе
301   Если Path.IsPathRooted(name)
303     Возвращает new DirectoryReference(name)
306   Иначе
307     Возвращает DirectoryReference.Combine(Unreal.RootDirectory, name)
```

<a id="sym-4693"></a>

## FindOrAddTagSet

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 317 · method

```
FindOrAddTagSet(Dictionary<string, HashSet<FileReference>> tagNameToFileSet, string tagName)
```

AST · строки 317–347

```
320 Если tagName.LastIndexOf('#') != 0
322   Выбрасывает исключение — throw new AutomationException("Tag name '{0}' is not valid - should contain a single leading '#' character", tagName);
326 Если tagName.IndexOf(' ', StringComparison.Ordinal) == 1
328   Выбрасывает исключение — throw new AutomationException("Tag name '{0}' is not valid - spaces should only be used to separate words", tagName);
332 Объявляет — HashSet<FileReference>? files;
333 Если !tagNameToFileSet.TryGetValue(tagName, out files)
335   Записывает в files значение new HashSet<FileReference>()
336   Вызывает tagNameToFileSet.Add(tagName, files)
340 Если files == null
342   Вызывает Logger.LogError("Attempt to reference tag '{TagName}', which is not listed as a dependency of this node.", tagName)
343   Записывает в files значение new HashSet<FileReference>()
344   Вызывает tagNameToFileSet.Add(tagName, files)
346 Возвращает files
```

<a id="sym-4694"></a>

## ResolveFilespec

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 361 · method

```
ResolveFilespec(DirectoryReference defaultDirectory, string delimitedPatterns, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 361–365

```
363 Объявляет — List<string> excludePatterns = new List<string>();
364 Возвращает ResolveFilespecWithExcludePatterns(defaultDirectory, delimitedPatterns, excludePatterns, tagNameToFileSet)
```

<a id="sym-4695"></a>

## ResolveFilespecWithExcludePatterns

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 375 · method

```
ResolveFilespecWithExcludePatterns(DirectoryReference defaultDirectory, string delimitedPatterns, List<string> excludePatterns, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 375–380

```
378 Объявляет — List<string> patterns = SplitDelimitedList(delimitedPatterns);
379 Возвращает ResolveFilespecWithExcludePatterns(defaultDirectory, patterns, excludePatterns, tagNameToFileSet)
```

<a id="sym-4696"></a>

## ResolveFilespecWithExcludePatterns

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 390 · method

```
ResolveFilespecWithExcludePatterns(DirectoryReference defaultDirectory, List<string> filePatterns, List<string> excludePatterns, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 390–440

```
393 Объявляет — HashSet<FileReference> files = new HashSet<FileReference>();
394 Перебор — foreach (string pattern in filePatterns)
397   Если pattern.StartsWith("#", StringComparison.Ordinal)
399     Вызывает files.UnionWith(FindOrAddTagSet(tagNameToFileSet, pattern))
400     Переходит к следующей итерации — continue;
404   Объявляет — int wildcardIdx = FileFilter.FindWildcardIndex(pattern);
405   Если wildcardIdx == -1
407     Вызывает files.Add(FileReference.Combine(defaultDirectory, pattern))
408     Переходит к следующей итерации — continue;
413   Объявляет — int lastDirectoryIdx = pattern.LastIndexOfAny(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar }, wildcardIdx);
414   Объявляет — DirectoryReference baseDir = DirectoryReference.Combine(defaultDirectory, pattern.Substring(0, lastDirectoryIdx + 1));
417   Объявляет — string includePattern = baseDir.FullName.TrimEnd(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar }) + "/" + pattern.Substring(lastDirectoryIdx + 1);
420   Если DirectoryReference.Exists(baseDir)
422     Объявляет — FileFilter filter = new FileFilter();
423     Вызывает filter.AddRule(includePattern, FileFilterType.Include)
424     Если excludePatterns != null && excludePatterns.Count > 0
426       Вызывает filter.AddRules(excludePatterns, FileFilterType.Exclude)
428     Вызывает files.UnionWith(filter.ApplyToDirectory(baseDir, baseDir.FullName, true))
433 Если excludePatterns != null && excludePatterns.Count > 0
435   Объявляет — FileFilter filter = new FileFilter(FileFilterType.Include);
436   Вызывает filter.AddRules(excludePatterns, FileFilterType.Exclude)
437   Вызывает files.RemoveWhere(x => !filter.Matches(x.FullName))
439 Возвращает files
```

<a id="sym-4697"></a>

## SplitDelimitedList

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 447 · method

```
SplitDelimitedList(string text)
```

AST · строки 447–450

```
449 Возвращает text.Split(';').Select(x => x.Trim()).Where(x => x.Length > 0).ToList()
```

<a id="sym-4698"></a>

## AddCleanupCommandsAsync

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 467 · method

```
AddCleanupCommandsAsync(IEnumerable<string> newLines, bool lease = false)
```

AST · строки 467–475

```
469 Объявляет — string? cleanupScriptEnvVar = Environment.GetEnvironmentVariable(lease ? LeaseCleanupScriptEnvVarName : CleanupScriptEnvVarName);
470 Если !String.IsNullOrEmpty(cleanupScriptEnvVar)
472   Объявляет — FileReference cleanupScript = new FileReference(cleanupScriptEnvVar);
473   Операция — await FileReference.AppendAllLinesAsync(cleanupScript, newLines)
```

<a id="sym-4699"></a>

## UpdateGraphForHorde

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 486 · method

```
UpdateGraphForHorde(JobContext job)
```

AST · строки 486–503

```
488 Объявляет — string? exportGraphFile = Environment.GetEnvironmentVariable(GraphUpdateEnvVarName);
489 Если String.IsNullOrEmpty(exportGraphFile)
491   Выбрасывает исключение — throw new Exception($"Missing environment variable {GraphUpdateEnvVarName}. This is required to update graphs on Horde.");
494 Объявляет — List<string> newParams = new List<string>();
495 Вызывает newParams.Add("BuildGraph")
496 Вызывает newParams.AddRange(job.OwnerCommand.Params.Select(x => $"-{x}"))
497 Вызывает newParams.RemoveAll(x => x.StartsWith("-SingleNode=", StringComparison.OrdinalIgnoreCase))
498 Вызывает newParams.Add($"-HordeExport={exportGraphFile}")
499 Вызывает newParams.Add($"-ListOnly")
501 Объявляет — string newCommandLine = CommandLineArguments.Join(newParams);
502 Вызывает CommandUtils.RunUAT(CommandUtils.CmdEnv, newCommandLine, "bg")
```

<a id="sym-4700"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 512 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 512–516

```
514 Вызывает Execute(job, buildProducts, tagNameToFileSet)
515 Возвращает Task.CompletedTask
```

<a id="sym-4701"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/Task.cs, строка 525 · method

```
Execute(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

Явное объявление · строки 525–525

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-4702"></a>

## AgeStoreTask

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 69 · method

```
AgeStoreTask(AgeStoreTaskParameters parameters)
```

Границы Ctags · строки 69–72

```
71 Записывает в _parameters значение parameters
```

<a id="sym-4703"></a>

## TryDelete

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 74 · method

```
TryDelete(DirectoryInfo directory)
```

AST · строки 74–85

```
76 Защищённый блок — try
78   Вызывает directory.Delete(true)
79   Вызывает Logger.LogInformation("Removed '{Arg0}'", directory.FullName)
81   Обработчик исключения — catch
83     Вызывает Logger.LogWarning("Couldn't delete '{Arg0}' - skipping", directory.FullName)
```

<a id="sym-4704"></a>

## TryDelete

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 87 · method

```
TryDelete(FileInfo file)
```

AST · строки 87–98

```
89 Защищённый блок — try
91   Вызывает file.Delete()
92   Вызывает Logger.LogInformation("Removed '{Arg0}'", file.FullName)
94   Обработчик исключения — catch
96     Вызывает Logger.LogWarning("Couldn't delete '{Arg0}' - skipping", file.FullName)
```

<a id="sym-4705"></a>

## CheckCanDeleteFromVersionFile

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 101 · method

```
CheckCanDeleteFromVersionFile(HashSet<string> existingBuilds, DirectoryInfo directory, FileInfo individualFile = null)
```

AST · строки 101–131

```
104 Перебор — foreach (FileInfo buildVersionFile in directory.EnumerateFiles("*.version"))
107   Объявляет — string buildVersion = Path.GetFileNameWithoutExtension(buildVersionFile.Name);
108   Если existingBuilds.Contains(buildVersion)
112     Если individualFile != null
114       Объявляет — string individualFilePath = individualFile.FullName;
115       Объявляет — string filePointerName = File.ReadAllText(buildVersionFile.FullName).Trim();
116       Если filePointerName == Path.GetFileNameWithoutExtension(individualFilePath)
118         Вызывает Logger.LogInformation("Found existing build {BuildVersion} in the BuildDir with matching individual file {IndividualFilePath} - skipping.", buildVersion, individualFilePath)
119         Возвращает false
124     Иначе
125       Вызывает Logger.LogInformation("Found existing build {BuildVersion} in the BuildDir - skipping.", buildVersion)
126       Возвращает false
130 Возвращает true
```

<a id="sym-4706"></a>

## RecurseDirectory

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 133 · method

```
RecurseDirectory(DateTime expireTimeUtc, DirectoryInfo currentDirectory, string[] directoryStructure, int level, string filter, HashSet<string> existingBuilds, bool deleteIndividualFiles)
```

AST · строки 133–175

```
136 Если level == directoryStructure.Length
138   Если deleteIndividualFiles
141     Перебор — foreach (FileInfo outdatedFile in currentDirectory.EnumerateFiles().Where(x => x.LastWriteTimeUtc < expireTimeUtc && x.Extension != ".version"))
144       Если CheckCanDeleteFromVersionFile(existingBuilds, currentDirectory, outdatedFile)
146         Вызывает TryDelete(outdatedFile)
151   Иначе
151     Если currentDirectory.EnumerateFiles().Where(x => x.Extension != ".version").All(x => x.LastWriteTimeUtc < expireTimeUtc) && CheckCanDeleteFromVersionFile(existingBuilds, currentDirectory)
153       Вызывает TryDelete(currentDirectory)
157 Иначе
158   Объявляет — string[] patterns = directoryStructure[level].Split(';');
159   Перебор — foreach (string pattern in patterns)
161     Объявляет — string replacedPattern = String.Format(pattern, filter);
163     Перебор — foreach (DirectoryInfo childDirectory in currentDirectory.GetDirectories(replacedPattern, SearchOption.TopDirectoryOnly))
165       Вызывает RecurseDirectory(expireTimeUtc, childDirectory, directoryStructure, level + 1, filter, existingBuilds, deleteIndividualFiles)
170   Если level > 0 && !currentDirectory.EnumerateFileSystemInfos().Any()
172     Вызывает TryDelete(currentDirectory)
```

<a id="sym-4707"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 183 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 183–227

```
186 Объявляет — Platform targetPlatform = Platform.GetPlatform(_parameters.Platform);
187 Объявляет — string[] directoryStructure = targetPlatform.SymbolServerDirectoryStructure;
188 Если directoryStructure == null
190   Выбрасывает исключение — throw new AutomationException("Platform does not specify the symbol server structure. Cannot age the symbol server.");
193 Объявляет — string filter = String.IsNullOrWhiteSpace(_parameters.Filter) ? String.Empty : _parameters.Filter.Trim();
199 Объявляет — HashSet<string> existingBuilds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
200 Если !String.IsNullOrWhiteSpace(_parameters.BuildDir)
202   Объявляет — DirectoryReference buildDir = new DirectoryReference(_parameters.BuildDir);
203   Если DirectoryReference.Exists(buildDir)
205     Перебор — foreach (string buildName in DirectoryReference.EnumerateDirectories(buildDir).Select(build => build.GetDirectoryName()))
207       Вызывает existingBuilds.Add(buildName)
211   Иначе
212     Вызывает Logger.LogWarning("BuildDir of {Arg0} was provided but it doesn't exist! Will not check buildversions against it.", _parameters.BuildDir)
217 Объявляет — DateTime expireTimeUtc = DateTime.UtcNow - TimeSpan.FromDays(_parameters.Days);
218 Вызывает Logger.LogInformation("Expiring all files before {ExpireTimeUtc}...", expireTimeUtc)
221 Объявляет — DirectoryReference symbolServerDirectory = ResolveDirectory(_parameters.StoreDir);
222 Вызывает CommandUtils.OptionallyTakeLock(targetPlatform.SymbolServerRequiresLock, symbolServerDirectory, TimeSpan.FromMinutes(15), () => { RecurseDirectory(expireTimeUtc, new DirectoryInfo(symbolServerDirectory.FullName), directoryStructure, 0, filter, existingBuilds, targetPlatform.SymbolServerDeleteIndividualFiles); })
226 Возвращает Task.CompletedTask
```

<a id="sym-4708"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 232 · method

```
Write(XmlWriter writer)
```

AST · строки 232–235

```
234 Вызывает Write(writer, _parameters)
```

<a id="sym-4709"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 241 · method

```
FindConsumedTagNames()
```

AST · строки 241–244

```
243 Передаёт управление итератору — yield break;
```

<a id="sym-4710"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 250 · method

```
FindProducedTagNames()
```

AST · строки 250–253

```
252 Передаёт управление итератору — yield break;
```

<a id="sym-4711"></a>

## AgeStoreAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/AgeStoreTask.cs, строка 267 · method

```
AgeStoreAsync(UnrealTargetPlatform platform, string storeDir, int days, string buildDir, string filter = null)
```

AST · строки 267–279

```
269 Объявляет — AgeStoreTaskParameters parameters = new AgeStoreTaskParameters() { Platform = platform, StoreDir = storeDir, Days = days, BuildDir = buildDir, Filter = filter };
278 Возвращает await ExecuteAsync(new AgeStoreTask(parameters))
```

<a id="sym-4712"></a>

## AwsAssumeRoleTask

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsAssumeRoleTask.cs, строка 79 · method

```
AwsAssumeRoleTask(AwsAssumeRoleTaskParameters parameters)
```

Границы Ctags · строки 79–82

```
81 Записывает в _parameters значение parameters
```

<a id="sym-4713"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsAssumeRoleTask.cs, строка 90 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 90–129

```
92 Объявляет — StringBuilder arguments = new StringBuilder("sts assume-role");
93 Если _parameters.Arn != null
95   Вызывает arguments.Append($" --role-arn {_parameters.Arn}")
97 Если _parameters.Session != null
99   Вызывает arguments.Append($" --role-session-name {_parameters.Session}")
101 Вызывает arguments.Append($" --duration-seconds {_parameters.Duration}")
103 Объявляет — Dictionary<string, string> environment = SpawnTaskBase.ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile);
104 Объявляет — IProcessResult result = await SpawnTaskBase.ExecuteAsync("aws", arguments.ToString(), envVars: environment, logOutput: false);
106 Объявляет — JsonSerializerOptions options = new JsonSerializerOptions();
107 Записывает в options.PropertyNameCaseInsensitive значение true
109 Объявляет — AwsSettings settings = JsonSerializer.Deserialize<AwsSettings>(result.Output, options);
110 Если settings.Credentials != null
112   Если settings.Credentials.AccessKeyId != null
114     Записывает в environment["AWS_ACCESS_KEY_ID"] значение settings.Credentials.AccessKeyId
116   Если settings.Credentials.SecretAccessKey != null
118     Записывает в environment["AWS_SECRET_ACCESS_KEY"] значение settings.Credentials.SecretAccessKey
120   Если settings.Credentials.SessionToken != null
122     Записывает в environment["AWS_SESSION_TOKEN"] значение settings.Credentials.SessionToken
126 Объявляет — FileReference outputFile = ResolveFile(_parameters.OutputFile);
127 Вызывает DirectoryReference.CreateDirectory(outputFile.Directory)
128 Операция — await FileReference.WriteAllLinesAsync(outputFile, environment.OrderBy(x => x.Key).Select(x => $"{x.Key}={x.Value}"))
```

<a id="sym-4714"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsAssumeRoleTask.cs, строка 134 · method

```
Write(XmlWriter writer)
```

AST · строки 134–137

```
136 Вызывает Write(writer, _parameters)
```

<a id="sym-4715"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsAssumeRoleTask.cs, строка 143 · method

```
FindConsumedTagNames()
```

AST · строки 143–146

```
145 Передаёт управление итератору — yield break;
```

<a id="sym-4716"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsAssumeRoleTask.cs, строка 152 · method

```
FindProducedTagNames()
```

AST · строки 152–155

```
154 Передаёт управление итератору — yield break;
```

<a id="sym-4717"></a>

## AwsEcsDeployTask

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsEcsDeployTask.cs, строка 85 · method

```
AwsEcsDeployTask(AwsEcsDeployTaskParameters parameters)
```

Границы Ctags · строки 85–88

```
87 Записывает в _parameters значение parameters
```

<a id="sym-4718"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsEcsDeployTask.cs, строка 96 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 96–119

```
98 Объявляет — string taskDefTemplate = await File.ReadAllTextAsync(ResolveFile(_parameters.TaskDefinitionFile).FullName);
99 Объявляет — string taskDefRendered = taskDefTemplate.Replace("%%DOCKER_IMAGE%%", _parameters.DockerImage, StringComparison.Ordinal);
100 Если _parameters.Version != null
102   Записывает в taskDefRendered значение taskDefRendered.Replace("%%VERSION%%", _parameters.Version, StringComparison.Ordinal)
105 Объявляет — FileReference tempTaskDefFile = FileReference.Combine(Unreal.RootDirectory, "Engine", "Intermediate", "Build", "AwsEcsDeployTaskTemp.json");
106 Вызывает DirectoryReference.CreateDirectory(tempTaskDefFile.Directory)
107 Операция — await File.WriteAllTextAsync(tempTaskDefFile.FullName, taskDefRendered, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false))
109 Объявляет — IProcessResult createTaskDefResult = await SpawnTaskBase.ExecuteAsync("aws", $"ecs register-task-definition --cli-input-json \"file://{tempTaskDefFile.FullName}\"", envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput);
111 Объявляет — JsonDocument taskDefJson = JsonDocument.Parse(createTaskDefResult.Output);
112 Объявляет — string taskDefFamily = taskDefJson.RootElement.GetProperty("taskDefinition").GetProperty("family").GetString();
113 Объявляет — string taskDefRevision = taskDefJson.RootElement.GetProperty("taskDefinition").GetProperty("revision").ToString();
115 Объявляет — string @params = $"ecs update-service --cluster {_parameters.Cluster} --service {_parameters.Service} --task-definition {taskDefFamily}:{taskDefRevision}";
116 Операция — await SpawnTaskBase.ExecuteAsync("aws", @params, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput)
118 Вызывает Logger.LogInformation("Service {Service} updated to use new task def {TaskDefFamily}:{TaskDefRevision}", _parameters.Service, taskDefFamily, taskDefRevision)
```

<a id="sym-4719"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsEcsDeployTask.cs, строка 124 · method

```
Write(XmlWriter writer)
```

AST · строки 124–127

```
126 Вызывает Write(writer, _parameters)
```

<a id="sym-4720"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsEcsDeployTask.cs, строка 133 · method

```
FindConsumedTagNames()
```

AST · строки 133–136

```
135 Передаёт управление итератору — yield break;
```

<a id="sym-4721"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsEcsDeployTask.cs, строка 142 · method

```
FindProducedTagNames()
```

AST · строки 142–145

```
144 Передаёт управление итератору — yield break;
```

<a id="sym-4722"></a>

## AwsTask

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsTask.cs, строка 52 · method

```
AwsTask(AwsTaskParameters parameters)
```

Границы Ctags · строки 52–55

```
54 Записывает в _parameters значение parameters
```

<a id="sym-4723"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsTask.cs, строка 63 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 63–66

```
65 Операция — await SpawnTaskBase.ExecuteAsync("aws", _parameters.Arguments, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput)
```

<a id="sym-4724"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsTask.cs, строка 71 · method

```
Write(XmlWriter writer)
```

AST · строки 71–74

```
73 Вызывает Write(writer, _parameters)
```

<a id="sym-4725"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsTask.cs, строка 80 · method

```
FindConsumedTagNames()
```

AST · строки 80–83

```
82 Передаёт управление итератору — yield break;
```

<a id="sym-4726"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/AwsTask.cs, строка 89 · method

```
FindProducedTagNames()
```

AST · строки 89–92

```
91 Передаёт управление итератору — yield break;
```

<a id="sym-4727"></a>

## CheckMarkdownTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CheckMarkdownTask.cs, строка 39 · method

```
CheckMarkdownTask(CheckMarkdownTaskParameters parameters)
```

Границы Ctags · строки 39–42

```
41 Записывает в _parameters значение parameters
```

<a id="sym-4728"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CheckMarkdownTask.cs, строка 45 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 45–133

```
47 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
49 Объявляет — HashSet<FileReference> markdownFiles = files.Where(x => x.HasExtension(".md")).ToHashSet();
50 Вызывает Logger.LogInformation("Checking {NumFiles} markdown files...", markdownFiles.Count)
53 Объявляет — HashSet<string> validLinks = new HashSet<string>(StringComparer.Ordinal);
54 Перебор — foreach (FileReference file in files)
56   Вызывает validLinks.Add(file.FullName)
60 Перебор — foreach (FileReference file in markdownFiles)
62   Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(file);
63   Перебор — foreach (string line in lines)
65     Объявляет — Match match = Regex.Match(line, @"^#+\s+(.*)");
66     Если match.Success
68       Объявляет — string anchor = match.Groups[1].Value.ToLowerInvariant().Trim();
69       Записывает в anchor значение Regex.Replace(anchor, @"\s+", "-")
70       Записывает в anchor значение Regex.Replace(anchor, @"[^a-z0-9-]", "")
71       Вызывает validLinks.Add($"{file.FullName}#{anchor}")
77 Перебор — foreach (FileReference file in files)
79   Если file.HasExtension(".png") || file.HasExtension(".jpg") || file.HasExtension(".jpeg") || file.HasExtension(".gif")
81     Вызывает validLinks.Add($"{file.FullName}#gh-dark-mode-only")
82     Вызывает validLinks.Add($"{file.FullName}#gh-light-mode-only")
87 Перебор — foreach (FileReference file in markdownFiles)
89   Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(file);
90   Цикл — for (int lineIdx = 0; lineIdx < lines.Length; lineIdx++)
92     Объявляет — string line = lines[lineIdx];
93     Перебор — foreach (Match match in Regex.Matches(line, @"\[([^\]]+)\]\(([^\)]*)\)"))
95       Объявляет — string link = match.Groups[2].Value;
96       Если !Regex.IsMatch(link, "^(?:[a-z]+:/)?/")
98         Если !link.Contains('\\', StringComparison.Ordinal)
100           Объявляет — int hashIdx = link.IndexOf('#', StringComparison.Ordinal);
101           Если hashIdx == -1
103             Записывает в link значение FileReference.Combine(file.Directory, link).FullName
105           Иначе
105             Если hashIdx == 0
107               Записывает в link значение $"{file}{link[hashIdx..]}"
110             Иначе
111               Записывает в link значение $"{FileReference.Combine(file.Directory, link[0..hashIdx])}{link[hashIdx..]}"
115         Объявляет — bool validLink;
116         Защищённый блок — try
118           Записывает в validLink значение validLinks.Contains(link)
120           Обработчик исключения — catch
122             Записывает в validLink значение false
125         Если !validLink
127           Вызывает Logger.LogWarning("{File}({Line}): Invalid link '{Link}'", file, lineIdx + 1, match.Groups[0].Value)
```

<a id="sym-4729"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CheckMarkdownTask.cs, строка 140 · method

```
FindConsumedTagNames()
```

AST · строки 140–141

```
141 Результат выражения — FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4730"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CheckMarkdownTask.cs, строка 144 · method

```
FindProducedTagNames()
```

AST · строки 144–145

```
145 Результат выражения — Array.Empty<string>()
```

<a id="sym-4731"></a>

## CaseInsensitiveContains

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 17 · method

```
CaseInsensitiveContains(this string text, string value)
```

AST · строки 17–20

```
19 Возвращает System.Globalization.CultureInfo.InvariantCulture.CompareInfo.IndexOf(text, value, System.Globalization.CompareOptions.IgnoreCase) >= 0
```

<a id="sym-4732"></a>

## CommandTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 62 · method

```
CommandTask(CommandTaskParameters parameters)
```

Границы Ctags · строки 62–65

```
64 Записывает в _parameters значение parameters
```

<a id="sym-4733"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 73 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 73–136

```
76 Объявляет — FileReference telemetryFile = null;
77 Если _parameters.MergeTelemetryWithPrefix != null
79   Записывает в telemetryFile значение FileReference.Combine(Unreal.RootDirectory, "Engine", "Intermediate", "UAT", "Telemetry.json")
80   Вызывает DirectoryReference.CreateDirectory(telemetryFile.Directory)
84 Объявляет — StringBuilder commandLine = new StringBuilder();
85 Если _parameters.Arguments == null || (!_parameters.Arguments.CaseInsensitiveContains("-p4") && !_parameters.Arguments.CaseInsensitiveContains("-nop4"))
87   Вызывает commandLine.AppendFormat("{0} ", CommandUtils.P4Enabled ? "-p4" : "-nop4")
89 Если _parameters.Arguments == null || (!_parameters.Arguments.CaseInsensitiveContains("-submit") && !_parameters.Arguments.CaseInsensitiveContains("-nosubmit"))
91   Если GlobalCommandLine.Submit
93     Вызывает commandLine.Append("-submit ")
95   Если GlobalCommandLine.NoSubmit
97     Вызывает commandLine.Append("-nosubmit ")
100 Если _parameters.Arguments == null || !_parameters.Arguments.CaseInsensitiveContains("-uselocalbuildstorage")
102   Если GlobalCommandLine.UseLocalBuildStorage
104     Вызывает commandLine.Append("-uselocalbuildstorage ")
108 Вызывает commandLine.Append("-NoCompile ")
109 Вызывает commandLine.Append(_parameters.Name)
110 Если !String.IsNullOrEmpty(_parameters.Arguments)
112   Вызывает commandLine.AppendFormat(" {0}", _parameters.Arguments)
114 Если telemetryFile != null
116   Вызывает commandLine.AppendFormat(" -Telemetry={0}", CommandUtils.MakePathSafeToUseWithCommandLine(telemetryFile.FullName))
118 Вызывает CommandUtils.RunUAT(CommandUtils.CmdEnv, commandLine.ToString(), Identifier: _parameters.Name)
121 Если telemetryFile != null && FileReference.Exists(telemetryFile)
123   Вызывает Logger.LogDebug("Merging telemetry from {TelemetryFile}", telemetryFile)
125   Объявляет — TelemetryData newTelemetry;
126   Если TelemetryData.TryRead(telemetryFile, out newTelemetry)
128     Вызывает CommandUtils.Telemetry.Merge(_parameters.MergeTelemetryWithPrefix, newTelemetry)
131   Иначе
132     Вызывает Logger.LogWarning("Unable to read UAT telemetry file from {TelemetryFile}", telemetryFile)
135 Возвращает Task.CompletedTask
```

<a id="sym-4734"></a>

## GetTraceName

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 142 · method

```
GetTraceName()
```

AST · строки 142–145

```
144 Возвращает String.Format("{0}.{1}", base.GetTraceName(), _parameters.Name.ToLowerInvariant())
```

<a id="sym-4735"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 150 · method

```
Write(XmlWriter writer)
```

AST · строки 150–153

```
152 Вызывает Write(writer, _parameters)
```

<a id="sym-4736"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 159 · method

```
FindConsumedTagNames()
```

AST · строки 159–162

```
161 Передаёт управление итератору — yield break;
```

<a id="sym-4737"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 168 · method

```
FindProducedTagNames()
```

AST · строки 168–171

```
170 Передаёт управление итератору — yield break;
```

<a id="sym-4738"></a>

## CommandAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 183 · method

```
CommandAsync(this BgContext state, string name, string arguments = null, string mergeTelemetryWithPrefix = null)
```

AST · строки 183–193

```
185 Записывает в _ значение state
187 Объявляет — CommandTaskParameters parameters = new CommandTaskParameters();
188 Записывает в parameters.Name значение name
189 Записывает в parameters.Arguments значение arguments ?? parameters.Arguments
190 Записывает в parameters.MergeTelemetryWithPrefix значение mergeTelemetryWithPrefix ?? parameters.MergeTelemetryWithPrefix
192 Операция — await ExecuteAsync(new CommandTask(parameters))
```

<a id="sym-4739"></a>

## CommandAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandTask.cs, строка 201 · method

```
CommandAsync(string name, string arguments = null, string mergeTelemetryWithPrefix = null)
```

AST · строки 201–209

```
203 Объявляет — CommandTaskParameters parameters = new CommandTaskParameters();
204 Записывает в parameters.Name значение name
205 Записывает в parameters.Arguments значение arguments ?? parameters.Arguments
206 Записывает в parameters.MergeTelemetryWithPrefix значение mergeTelemetryWithPrefix ?? parameters.MergeTelemetryWithPrefix
208 Операция — await ExecuteAsync(new CommandTask(parameters))
```

<a id="sym-4740"></a>

## CommandletTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 62 · method

```
CommandletTask(CommandletTaskParameters parameters)
```

Границы Ctags · строки 62–65

```
64 Записывает в _parameters значение parameters
```

<a id="sym-4741"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 73 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 73–104

```
76 Объявляет — FileReference projectFile = null;
77 Если !String.IsNullOrEmpty(_parameters.Project)
79   Если _parameters.Project.EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
81     Записывает в projectFile значение ResolveFile(_parameters.Project)
84   Иначе
85     Записывает в projectFile значение NativeProjects.EnumerateProjectFiles(Log.Logger).FirstOrDefault(x => x.GetFileNameWithoutExtension().Equals(_parameters.Project, StringComparison.OrdinalIgnoreCase))
88   Если projectFile == null || !FileReference.Exists(projectFile)
90     Выбрасывает исключение — throw new BuildException("Unable to resolve project '{0}'", _parameters.Project);
95 Объявляет — FileSystemReference editorExe = _parameters.EditorExe;
96 Если editorExe == null
98   Записывает в editorExe значение ProjectUtils.GetEditorForProject(projectFile)
102 Вызывает CommandUtils.RunCommandlet(projectFile, editorExe.FullName, _parameters.Name, _parameters.Arguments, _parameters.ErrorLevel)
103 Возвращает Task.CompletedTask
```

<a id="sym-4742"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 109 · method

```
Write(XmlWriter writer)
```

AST · строки 109–112

```
111 Вызывает Write(writer, _parameters)
```

<a id="sym-4743"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 118 · method

```
FindConsumedTagNames()
```

AST · строки 118–121

```
120 Передаёт управление итератору — yield break;
```

<a id="sym-4744"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 127 · method

```
FindProducedTagNames()
```

AST · строки 127–130

```
129 Передаёт управление итератору — yield break;
```

<a id="sym-4745"></a>

## CommandletAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CommandletTask.cs, строка 147 · method

```
CommandletAsync(this BgContext state, string name, FileReference project = null, string arguments = null, FileReference editorExe = null, int errorLevel = 1)
```

AST · строки 147–158

```
149 Записывает в _ значение state
151 Объявляет — CommandletTaskParameters parameters = new CommandletTaskParameters();
152 Записывает в parameters.Name значение name
153 Записывает в parameters.Project значение project?.FullName
154 Записывает в parameters.Arguments значение arguments
155 Записывает в parameters.EditorExe значение editorExe
156 Записывает в parameters.ErrorLevel значение errorLevel
157 Операция — await ExecuteAsync(new CommandletTask(parameters))
```

<a id="sym-4746"></a>

## CompileTaskExecutor

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 121 · method

```
CompileTaskExecutor(CompileTask task)
```

Границы Ctags · строки 121–124

```
123 Вызывает Add(task)
```

<a id="sym-4747"></a>

## Add

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 131 · method

```
Add(BgTaskImpl task)
```

AST · строки 131–166

```
133 Объявляет — CompileTask compileTask = task as CompileTask;
134 Если compileTask == null
136   Возвращает false
139 Объявляет — CompileTaskParameters parameters = compileTask.Parameters;
140 Если _targets.Count > 0
142   Если _allowXge != parameters.AllowXGE || _skipBuild != parameters.SkipBuild
145     Возвращает false
149 Иначе
150   Записывает в _allowXge значение parameters.AllowXGE
151   Записывает в _allowAllCores значение parameters.AllowAllCores
152   Записывает в _skipBuild значение parameters.SkipBuild
155 Обновляет _allowXge операцией &= с parameters.AllowXGE
156 Обновляет _allowAllCores операцией &= с parameters.AllowAllCores
158 Объявляет — UnrealBuild.BuildTarget target = new UnrealBuild.BuildTarget { TargetName = parameters.Target, Platform = parameters.Platform, Config = parameters.Configuration, UprojectPath = compileTask.FindProjectFile(), UBTArgs = (parameters.Arguments ?? ""), Clean = parameters.Clean };
159 Если !String.IsNullOrEmpty(parameters.Tag)
161   Вызывает _targetToTagName.Add(target, parameters.Tag)
163 Вызывает _targets.Add(target)
165 Возвращает true
```

<a id="sym-4748"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 175 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 175–233

```
178 Объявляет — UnrealBuild.BuildAgenda agenda = new UnrealBuild.BuildAgenda();
179 Вызывает agenda.Targets.AddRange(_targets)
182 Объявляет — Dictionary<UnrealBuild.BuildTarget, BuildManifest> targetToManifest = new Dictionary<UnrealBuild.BuildTarget, BuildManifest>();
183 Объявляет — UnrealBuild builder = new UnrealBuild(job.OwnerCommand);
185 Объявляет — bool allCores = (CommandUtils.IsBuildMachine || _allowAllCores);
186 Вызывает builder.Build(agenda, InDeleteBuildProducts: null, InUpdateVersionFiles: false, InForceNoXGE: !_allowXge, InAllCores: allCores, InTargetToManifest: targetToManifest, InSkipBuild: _skipBuild)
188 Вызывает UnrealBuild.CheckBuildProducts(builder.BuildProductFiles)
191 Перебор — foreach (KeyValuePair<UnrealBuild.BuildTarget, string> targetTagName in _targetToTagName)
193   Объявляет — BuildManifest manifest;
194   Если !targetToManifest.TryGetValue(targetTagName.Key, out manifest)
196     Выбрасывает исключение — throw new AutomationException("Missing manifest for target {0} {1} {2}", targetTagName.Key.TargetName, targetTagName.Key.Platform, targetTagName.Key.Config);
199   Объявляет — HashSet<FileReference> manifestBuildProducts = manifest.BuildProducts.Select(x => new FileReference(x)).ToHashSet();
203   Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
205     Объявляет — HashSet<string> appBundleLocations = new();
206     Перебор — foreach (FileReference file in manifestBuildProducts)
209       Объявляет — int appLocation = file.FullName.IndexOf(".app/", StringComparison.InvariantCultureIgnoreCase);
210       Если appLocation > 0
212         Вызывает appBundleLocations.Add(file.FullName.Substring(0, appLocation + 4))
217     Перебор — foreach (string appBundleLocation in appBundleLocations)
219       Вызывает manifestBuildProducts.UnionWith(DirectoryReference.EnumerateFiles(new DirectoryReference(appBundleLocation), "*", System.IO.SearchOption.AllDirectories))
223   Перебор — foreach (string tagName in CustomTask.SplitDelimitedList(targetTagName.Value))
225     Объявляет — HashSet<FileReference> fileSet = CustomTask.FindOrAddTagSet(tagNameToFileSet, tagName);
226     Вызывает fileSet.UnionWith(manifestBuildProducts)
231 Вызывает buildProducts.UnionWith(builder.BuildProductFiles.Select(x => new FileReference(x)))
232 Возвращает Task.CompletedTask
```

<a id="sym-4749"></a>

## CompileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 256 · method

```
CompileTask(CompileTaskParameters parameters)
```

Границы Ctags · строки 256–259

```
258 Записывает в Parameters значение parameters
```

<a id="sym-4750"></a>

## FindProjectFile

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 264 · method

```
FindProjectFile()
```

AST · строки 264–287

```
266 Объявляет — FileReference projectFile = null;
269 Если !String.IsNullOrEmpty(Parameters.Project)
271   Если Parameters.Project.EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
273     Записывает в projectFile значение CustomTask.ResolveFile(Parameters.Project)
276   Иначе
277     Записывает в projectFile значение NativeProjects.EnumerateProjectFiles(Log.Logger).FirstOrDefault(x => x.GetFileNameWithoutExtension().Equals(Parameters.Project, StringComparison.OrdinalIgnoreCase))
280   Если projectFile == null || !FileReference.Exists(projectFile)
282     Выбрасывает исключение — throw new BuildException("Unable to resolve project '{0}'", Parameters.Project);
286 Возвращает projectFile
```

<a id="sym-4751"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 295 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 295–302

```
301 Возвращает GetExecutor().ExecuteAsync(job, buildProducts, tagNameToFileSet)
```

<a id="sym-4752"></a>

## GetExecutor

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 308 · method

```
GetExecutor()
```

AST · строки 308–311

```
310 Возвращает new CompileTaskExecutor(this)
```

<a id="sym-4753"></a>

## GetTraceMetadata

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 318 · method

```
GetTraceMetadata(ITraceSpan span, string prefix)
```

AST · строки 318–330

```
320 Вызывает base.GetTraceMetadata(span, prefix)
322 Вызывает span.AddMetadata(prefix + "target.name", Parameters.Target)
323 Вызывает span.AddMetadata(prefix + "target.config", Parameters.Configuration.ToString())
324 Вызывает span.AddMetadata(prefix + "target.platform", Parameters.Platform.ToString())
326 Если Parameters.Project != null
328   Вызывает span.AddMetadata(prefix + "target.project", Parameters.Project)
```

<a id="sym-4754"></a>

## GetTraceMetadata

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 337 · method

```
GetTraceMetadata(ISpan span, string prefix)
```

AST · строки 337–349

```
339 Вызывает base.GetTraceMetadata(span, prefix)
341 Вызывает span.SetTag(prefix + "target.name", Parameters.Target)
342 Вызывает span.SetTag(prefix + "target.config", Parameters.Configuration.ToString())
343 Вызывает span.SetTag(prefix + "target.platform", Parameters.Platform.ToString())
345 Если Parameters.Project != null
347   Вызывает span.SetTag(prefix + "target.project", Parameters.Project)
```

<a id="sym-4755"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 354 · method

```
Write(XmlWriter writer)
```

AST · строки 354–357

```
356 Вызывает Write(writer, Parameters)
```

<a id="sym-4756"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 363 · method

```
FindConsumedTagNames()
```

AST · строки 363–366

```
365 Передаёт управление итератору — yield break;
```

<a id="sym-4757"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 372 · method

```
FindProducedTagNames()
```

AST · строки 372–375

```
374 Возвращает FindTagNamesFromList(Parameters.Tag)
```

<a id="sym-4758"></a>

## CompileAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CompileTask.cs, строка 391 · method

```
CompileAsync(string target, UnrealTargetPlatform platform, UnrealTargetConfiguration configuration, FileReference project = null, string arguments = null, bool allowXge = true, bool? clean = null)
```

AST · строки 391–402

```
393 Объявляет — CompileTaskParameters parameters = new CompileTaskParameters();
394 Записывает в parameters.Target значение target
395 Записывает в parameters.Platform значение platform
396 Записывает в parameters.Configuration значение configuration
397 Записывает в parameters.Project значение project?.FullName
398 Записывает в parameters.Arguments значение arguments
399 Записывает в parameters.AllowXGE значение allowXge
400 Записывает в parameters.Clean значение clean
401 Возвращает await ExecuteAsync(new CompileTask(parameters))
```

<a id="sym-4759"></a>

## CookTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CookTask.cs, строка 82 · method

```
CookTask(CookTaskParameters parameters)
```

Границы Ctags · строки 82–85

```
84 Записывает в _parameters значение parameters
```

<a id="sym-4760"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CookTask.cs, строка 93 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 93–146

```
96 Объявляет — FileReference projectFile = null;
97 Если _parameters.Project != null
99   Записывает в projectFile значение new FileReference(_parameters.Project)
100   Если !FileReference.Exists(projectFile)
102     Выбрасывает исключение — throw new AutomationException("Missing project file - {0}", projectFile.FullName);
107 Область использования — using (IScope scope = GlobalTracer.Instance.BuildSpan("Cook").StartActive())
109   Вызывает scope.Span.SetTag("project", projectFile == null ? "UE4" : projectFile.GetFileNameWithoutExtension())
110   Вызывает scope.Span.SetTag("platform", _parameters.Platform)
111   Объявляет — string[] maps = (_parameters.Maps == null) ? null : _parameters.Maps.Split(new char[] { '+' });
112   Объявляет — string arguments = (_parameters.Versioned ? "" : "-Unversioned ") + _parameters.Arguments;
113   Объявляет — string editorExe = (System.String.IsNullOrWhiteSpace(_parameters.EditorExe) ? ProjectUtils.GetEditorForProject(projectFile).FullName : _parameters.EditorExe);
114   Вызывает CommandUtils.CookCommandlet(projectFile, editorExe, maps, null, null, null, _parameters.Platform, arguments)
118 Объявляет — List<FileReference> cookedFiles = new List<FileReference>();
119 Если _parameters.TagOutput
121   Перебор — foreach (string platform in _parameters.Platform.Split('+'))
123     Объявляет — DirectoryReference platformCookedDirectory = DirectoryReference.Combine(projectFile.Directory, "Saved", "Cooked", platform);
124     Если !DirectoryReference.Exists(platformCookedDirectory)
126       Выбрасывает исключение — throw new AutomationException("Cook output directory not found ({0})", platformCookedDirectory.FullName);
128     Объявляет — List<FileReference> platformCookedFiles = DirectoryReference.EnumerateFiles(platformCookedDirectory, "*", System.IO.SearchOption.AllDirectories).ToList();
129     Если platformCookedFiles.Count == 0
131       Выбрасывает исключение — throw new AutomationException("Cooking did not produce any files in {0}", platformCookedDirectory.FullName);
133     Вызывает cookedFiles.AddRange(platformCookedFiles)
138 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
140   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(cookedFiles)
144 Вызывает buildProducts.UnionWith(cookedFiles)
145 Возвращает Task.CompletedTask
```

<a id="sym-4761"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CookTask.cs, строка 151 · method

```
Write(XmlWriter writer)
```

AST · строки 151–154

```
153 Вызывает Write(writer, _parameters)
```

<a id="sym-4762"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CookTask.cs, строка 160 · method

```
FindConsumedTagNames()
```

AST · строки 160–163

```
162 Передаёт управление итератору — yield break;
```

<a id="sym-4763"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CookTask.cs, строка 169 · method

```
FindProducedTagNames()
```

AST · строки 169–172

```
171 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4764"></a>

## CopyDDCTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyDDCTask.cs, строка 115 · method

```
CopyDDCTask(CopyDDCTaskParameters parameters)
```

Границы Ctags · строки 115–118

```
117 Записывает в _parameters значение parameters
```

<a id="sym-4765"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyDDCTask.cs, строка 126 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 126–210

```
128 Объявляет — FileReference projectFile = null;
129 Если !String.IsNullOrEmpty(_parameters.Project)
131   Если _parameters.Project.EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
133     Записывает в projectFile значение ResolveFile(_parameters.Project)
136   Иначе
137     Записывает в projectFile значение NativeProjects.EnumerateProjectFiles(Log.Logger).FirstOrDefault(x => x.GetFileNameWithoutExtension().Equals(_parameters.Project, StringComparison.OrdinalIgnoreCase))
140   Если projectFile == null || !FileReference.Exists(projectFile)
142     Выбрасывает исключение — throw new BuildException("Unable to resolve project '{0}'", _parameters.Project);
146 Если String.IsNullOrEmpty(_parameters.Source)
148   Выбрасывает исключение — throw new BuildException("Missing or empty Source '{0}'", _parameters.Source);
151 Если String.IsNullOrEmpty(_parameters.Replay)
153   Выбрасывает исключение — throw new BuildException("Missing or empty Replay '{0}'", _parameters.Replay);
157 Объявляет — FileReference derivedDataToolExe = ResolveFile(String.Format("Engine/Binaries/{0}/DerivedDataTool{1}", HostPlatform.Current.HostEditorPlatform.ToString(), RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""));
159 Если !FileReference.Exists(derivedDataToolExe)
161   Выбрасывает исключение — throw new BuildException("Unable to resolve DerivedDataTool '{0}' (has it been built?)", derivedDataToolExe);
164 Объявляет — StringBuilder args = new StringBuilder();
165 Вызывает args.AppendFormat("{0}Copy -Source=\"{1}\"", projectFile != null ? $"\"{projectFile.FullName}\" " : "", _parameters.Source)
167 Перебор — foreach (string target in _parameters.Targets.Split('+'))
169   Если !String.IsNullOrEmpty(target)
171     Вызывает args.Append($" -Target=\"{target}\"")
175 Если _parameters.Replay.StartsWith("#", StringComparison.OrdinalIgnoreCase)
177   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Replay, tagNameToFileSet);
178   Перебор — foreach (FileReference file in files)
180     Вызывает args.Append($" -Replay=\"{file}\"")
184 Иначе
185   Вызывает args.Append($"{args} -Replay=\"{_parameters.Replay}\"")
188 Если _parameters.Preview
190   Вызывает args.Append(" -Preview")
193 Если _parameters.Overwrite
195   Вызывает args.Append(" -Overwrite")
198 Если _parameters.ForceOverwrite
200   Вызывает args.Append(" -ForceOverwrite")
203 Вызывает args.AppendFormat(" {0}", _parameters.Arguments)
204 Если CommandUtils.IsBuildMachine
206   Вызывает args.Append(" -buildmachine")
209 Операция — await ExecuteAsync(derivedDataToolExe.FullName, args.ToString(), _parameters.WorkingDir, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput, errorLevel: _parameters.ErrorLevel)
```

<a id="sym-4766"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyDDCTask.cs, строка 215 · method

```
Write(XmlWriter writer)
```

AST · строки 215–218

```
217 Вызывает Write(writer, _parameters)
```

<a id="sym-4767"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyDDCTask.cs, строка 224 · method

```
FindConsumedTagNames()
```

AST · строки 224–227

```
226 Передаёт управление итератору — yield break;
```

<a id="sym-4768"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyDDCTask.cs, строка 233 · method

```
FindProducedTagNames()
```

AST · строки 233–236

```
235 Передаёт управление итератору — yield break;
```

<a id="sym-4769"></a>

## CopyTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 80 · method

```
CopyTask(CopyTaskParameters parameters)
```

Границы Ctags · строки 80–83

```
82 Записывает в _parameters значение parameters
```

<a id="sym-4770"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 91 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 91–177

```
94 Объявляет — FilePattern sourcePattern = new FilePattern(Unreal.RootDirectory, _parameters.From);
97 Объявляет — FilePattern targetPattern = new FilePattern(Unreal.RootDirectory, _parameters.To);
100 Объявляет — HashSet<FileReference> files = null;
101 Если !String.IsNullOrEmpty(_parameters.Files)
103   Записывает в sourcePattern значение sourcePattern.AsDirectoryPattern()
104   Записывает в files значение ResolveFilespec(sourcePattern.BaseDirectory, _parameters.Files, tagNameToFileSet)
107 Защищённый блок — try
110   Объявляет — Dictionary<FileReference, FileReference> targetFileToSourceFile = FilePattern.CreateMapping(files, ref sourcePattern, ref targetPattern);
112   Если !String.IsNullOrEmpty(_parameters.Exclude)
114     Объявляет — FileFilter excludeFilter = new FileFilter();
115     Перебор — foreach (string excludeRule in SplitDelimitedList(_parameters.Exclude))
118       Вызывает excludeFilter.Include(excludeRule)
121     Объявляет — List<FileReference> excludedFiles = new List<FileReference>();
122     Перебор — foreach (KeyValuePair<FileReference, FileReference> filePair in targetFileToSourceFile)
124       Если excludeFilter.Matches(filePair.Value.ToString())
126         Вызывает excludedFiles.Add(filePair.Key)
130     Перебор — foreach (FileReference excludedFile in excludedFiles)
132       Вызывает targetFileToSourceFile.Remove(excludedFile)
137   Если targetFileToSourceFile.Count == 0
139     Если _parameters.ErrorIfNotFound
141       Выбрасывает исключение — throw new AutomationException("No files found matching '{0}'", sourcePattern);
144     Иначе
145       Вызывает Logger.LogInformation("No files found matching '{SourcePattern}'", sourcePattern)
147     Завершает вызов без значения
151   Вызывает Logger.LogInformation("Copying {Arg0} file{Arg1} from {Arg2} to {Arg3}...", targetFileToSourceFile.Count, (targetFileToSourceFile.Count == 1) ? "" : "s", sourcePattern.BaseDirectory, targetPattern.BaseDirectory)
152   Операция — await ExecuteAsync(targetFileToSourceFile, _parameters.Overwrite)
155   Если _parameters.TagInDefaultSet
157     Вызывает buildProducts.UnionWith(targetFileToSourceFile.Keys)
161   Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
163     Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(targetFileToSourceFile.Keys)
166   Обработчик исключения — catch (FilePatternSourceFileMissingException ex)
168     Если _parameters.ErrorIfNotFound
170       Выбрасывает исключение — throw new AutomationException(ex, "Error while trying to create file pattern match for '{0}': {1}", sourcePattern, ex.Message);
173     Иначе
174       Вызывает Logger.LogInformation(ex, "Error while trying to create file pattern match for '{SourcePattern}': {Message}", sourcePattern, ex.Message)
```

<a id="sym-4771"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 185 · method

```
ExecuteAsync(Dictionary<FileReference, FileReference> targetFileToSourceFile, bool overwrite)
```

AST · строки 185–256

```
188 Если !overwrite
190   Объявляет — Dictionary<FileReference, FileReference> filteredTargetToSourceFile = new Dictionary<FileReference, FileReference>();
191   Перебор — foreach (KeyValuePair<FileReference, FileReference> file in targetFileToSourceFile)
193     Если FileReference.Exists(file.Key)
195       Вызывает Logger.LogInformation("Not copying existing file {Arg0}", file.Key)
196       Переходит к следующей итерации — continue;
198     Вызывает filteredTargetToSourceFile.Add(file.Key, file.Value)
200   Если filteredTargetToSourceFile.Count == 0
202     Вызывает Logger.LogInformation("All files already exist, exiting early.")
203     Завершает вызов без значения
205   Записывает в targetFileToSourceFile значение filteredTargetToSourceFile
209 Объявляет — DirectoryReference firstTargetDirectory = targetFileToSourceFile.First().Key.Directory;
210 Если !DirectoryReference.Exists(firstTargetDirectory)
212   Объявляет — const int MaxNumRetries = 15;
213   Цикл — for (int numRetries = 0; ; numRetries++)
215     Защищённый блок — try
217       Вызывает DirectoryReference.CreateDirectory(firstTargetDirectory)
218       Если numRetries == 1
220         Вызывает Logger.LogInformation("Created target directory {FirstTargetDirectory} after 1 retry.", firstTargetDirectory)
222       Иначе
222         Если numRetries > 1
224           Вызывает Logger.LogInformation("Created target directory {FirstTargetDirectory} after {NumRetries} retries.", firstTargetDirectory, numRetries)
226       Выходит из ближайшего цикла или switch — break;
228       Обработчик исключения — catch (Exception ex)
230         Операция — #pragma warning disable CA1508 // False positive about NumRetries alwayws being zero
231         Если numRetries == 0
233           Вызывает Logger.LogInformation("Unable to create directory '{FirstTargetDirectory}' on first attempt. Retrying {MaxNumRetries} times...", firstTargetDirectory, MaxNumRetries)
235         Операция — #pragma warning restore CA1508
237         Вызывает Logger.LogDebug("  {Ex}", ex)
239         Если numRetries >= 15
241           Выбрасывает исключение — throw new AutomationException(ex, "Unable to create target directory '{0}' after {1} retries.", firstTargetDirectory, numRetries);
244         Операция — await Task.Delay(2000)
250 Объявляет — KeyValuePair<FileReference, FileReference>[] filePairs = targetFileToSourceFile.ToArray();
251 Перебор — foreach (KeyValuePair<FileReference, FileReference> filePair in filePairs)
253   Вызывает Logger.LogDebug("  {Arg0} -> {Arg1}", filePair.Value, filePair.Key)
255 Вызывает CommandUtils.ThreadedCopyFiles(filePairs.Select(x => x.Value.FullName).ToList(), filePairs.Select(x => x.Key.FullName).ToList(), bQuiet: true, bRetry: true)
```

<a id="sym-4772"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 261 · method

```
Write(XmlWriter writer)
```

AST · строки 261–264

```
263 Вызывает Write(writer, _parameters)
```

<a id="sym-4773"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 270 · method

```
FindConsumedTagNames()
```

AST · строки 270–276

```
272 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Files))
274   Передаёт управление итератору — yield return tagName;
```

<a id="sym-4774"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 282 · method

```
FindProducedTagNames()
```

AST · строки 282–285

```
284 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4775"></a>

## CopyToAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CopyTask.cs, строка 299 · method

```
CopyToAsync(this FileSet files, DirectoryReference targetDir, bool? overwrite = null)
```

AST · строки 299–311

```
302 Объявляет — Dictionary<FileReference, FileReference> targetFileToSourceFile = files.Flatten(targetDir);
303 Если targetFileToSourceFile.Count == 0
305   Возвращает FileSet.Empty
308 Вызывает Log.Logger.LogInformation("Copying {NumFiles} file(s) to {TargetDir}...", targetFileToSourceFile.Count, targetDir)
309 Операция — await CopyTask.ExecuteAsync(targetFileToSourceFile, overwrite ?? true)
310 Возвращает FileSet.FromFiles(targetFileToSourceFile.Keys.Select(x => (x.MakeRelativeTo(targetDir), x)))
```

<a id="sym-4776"></a>

## CreateArtifactTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 122 · method

```
CreateArtifactTask(CreateArtifactTaskParameters parameters)
```

Границы Ctags · строки 122–127

```
124 Записывает в _parameters значение parameters
125 Записывает в Name значение new ArtifactName(_parameters.Name)
126 Записывает в Type значение new ArtifactType(_parameters.Type)
```

<a id="sym-4777"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 135 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 135–281

```
137 Объявляет — List<string> keys = (_parameters.Keys ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).ToList();
138 Объявляет — List<string> metadata = (_parameters.Metadata ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).ToList();
141 Объявляет — string? jobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
142 Если !String.IsNullOrEmpty(jobId)
144   Вызывает keys.Add($"job:{jobId}")
146   Объявляет — string? stepId = Environment.GetEnvironmentVariable("UE_HORDE_STEPID");
147   Если !String.IsNullOrEmpty(stepId)
149     Вызывает keys.Add($"job:{jobId}/step:{stepId}")
154 Если !String.IsNullOrEmpty(_parameters.StreamId)
156   Записывает в StreamId значение new StreamId(_parameters.StreamId)
159 Иначе
160   Объявляет — string? streamIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_STREAMID");
161   Если !String.IsNullOrEmpty(streamIdEnvVar)
163     Записывает в StreamId значение new StreamId(streamIdEnvVar)
166   Иначе
167     Выбрасывает исключение — throw new AutomationException("Missing UE_HORDE_STREAMID environment variable; unable to determine current stream.");
172 Если !String.IsNullOrEmpty(_parameters.Commit)
174   Записывает в CommitId значение new CommitId(_parameters.Commit)
177 Иначе
178   Объявляет — int change = CommandUtils.P4Env.Changelist;
179   Если change > 0
181     Записывает в CommitId значение CommitId.FromPerforceChange(CommandUtils.P4Env.Changelist)
184   Иначе
185     Выбрасывает исключение — throw new AutomationException("Unknown changelist. Please run with -P4.");
190 Объявляет — DirectoryReference baseDir = ResolveDirectory(_parameters.BaseDir);
191 Объявляет — List<FileReference> files = BgTaskImpl.ResolveFilespec(baseDir, _parameters.Files, tagNameToFileSet).ToList();
193 Объявляет — bool validFiles = true;
194 Перебор — foreach (FileReference file in files)
196   Если !file.IsUnderDirectory(baseDir)
198     Вызывает Logger.LogError("Artifact file {File} is not under {BaseDir}", file, baseDir)
199     Записывает в validFiles значение false
203 Если !validFiles
205   Выбрасывает исключение — throw new AutomationException($"Unable to create artifact {Name} with given file list.");
209 Объявляет — long totalSize = files.Sum(x => x.ToFileInfo().Length);
212 Объявляет — IHordeClient hordeClient = CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>();
213 Объявляет — IArtifactBuilder artifact = await hordeClient.Artifacts.CreateAsync(Name, Type, _parameters.Description, StreamId.Value, CommitId, keys, metadata);
214 Вызывает Logger.LogInformation("Creating artifact {ArtifactId} '{ArtifactName}' ({ArtifactType}) from {NumFiles} files ({TotalSize:n1}mb). Namespace: {NamespaceId}, ref {RefName} ({Link})", artifact.Id, Name, Type, files.Count, totalSize / (1024.0 * 1024.0), artifact.NamespaceId, artifact.RefName, new Uri(hordeClient.ServerUrl, $"/api/v1/storage/{artifact.NamespaceId}/refs/{artifact.RefName}").ToString())
217 Объявляет — Stopwatch timer = Stopwatch.StartNew();
219 Объявляет — IHashedBlobRef<DirectoryNode> rootRef;
220 Область использования — await using (IBlobWriter blobWriter = artifact.CreateBlobWriter())
222   Если _parameters.Dedupe
224     Объявляет — await using DedupeBlobWriter dedupeWriter = new DedupeBlobWriter(blobWriter);
225     Защищённый блок — try
227       Объявляет — IArtifact? prevArtifact = await hordeClient.Artifacts.FindAsync(StreamId, maxCommitId: CommitId, name: Name, type: Type).FirstOrDefaultAsync(x => x.CommitId != CommitId);
228       Если prevArtifact == null
230         Вызывает Logger.LogInformation("Could not find a previous artifact; dedupe will be disabled")
232       Иначе
232         Если prevArtifact.NamespaceId != artifact.NamespaceId
234           Вызывает Logger.LogInformation("Previous artifact {ArtifactId} is from namespace {PrevNamespaceId}, not {NamespaceId}. Will disable dedupe.", artifact.Id, prevArtifact.NamespaceId, artifact.NamespaceId)
237         Иначе
238           Вызывает Logger.LogInformation("Caching blobs from previous artifact ({ArtifactId})", prevArtifact.Id)
239           Операция — await dedupeWriter.AddToCacheAsync(prevArtifact.Content)
242       Обработчик исключения — catch (RefNameNotFoundException ex)
244         Вызывает Logger.LogInformation(ex, "Unable to read ref for previous artifact ({RefName}).", ex.Name)
246       Обработчик исключения — catch (Exception ex)
248         Вызывает Logger.LogInformation(ex, "Unable to read previous artifact: {Message}", ex.Message)
251     Записывает в rootRef значение await dedupeWriter.AddFilesAsync(baseDir, files)
253     Объявляет — StorageStats stats = dedupeWriter.GetStats();
254     Вызывает Logger.LogInformation("Stats:")
255     Вызывает stats.Print(Logger)
258   Иначе
259     Записывает в rootRef значение await blobWriter.AddFilesAsync(baseDir, files)
262 Объявляет — double uploadTimeSecs = timer.Elapsed.TotalSeconds;
265 Если _parameters.Symbols
268   Объявляет — ConcurrentBag<(IBlobRef Blob, string Alias)> aliases = new ConcurrentBag<(IBlobRef Blob, string Alias)>();
269   Операция — await Parallel.ForEachAsync(files, (file, cancellationToken) => ComputeHashAsync(baseDir, file, rootRef, aliases, cancellationToken))
272   Перебор — foreach ((IBlobRef blob, string alias) in aliases)
274     Операция — await artifact.AddAliasAsync(alias, blob)
279 Операция — await artifact.CompleteAsync(rootRef)
280 Вызывает Logger.LogInformation("Uploaded artifact {ArtifactId} in {Time:n1}s ({Rate:n1}mb/s, {RateMbps:n1}mbps)", artifact.Id, timer.Elapsed.TotalSeconds, totalSize / (uploadTimeSecs * 1024.0 * 1024.0), (totalSize * 8.0) / (uploadTimeSecs * 1024.0 * 1024.0))
```

<a id="sym-4778"></a>

## ComputeHashAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 283 · method

```
ComputeHashAsync(DirectoryReference baseDir, FileReference file, IBlobRef<DirectoryNode> rootRef, ConcurrentBag<(IBlobRef, string)> aliases, CancellationToken cancellationToken)
```

AST · строки 283–303

```
285 Объявляет — string? hash = await SymStore.GetHashAsync(file, Logger, cancellationToken);
286 Если hash != null
288   Объявляет — string path = file.MakeRelativeTo(baseDir);
290   Объявляет — FileEntry? fileEntry = await FindFileAsync(rootRef, path, cancellationToken);
291   Если fileEntry == null
293     Вызывает Logger.LogWarning("Unable to find file {Path} in uploaded data.", path)
296   Иначе
297     Объявляет — string fileName = file.GetFileName().ToUpperInvariant();
298     Объявляет — string alias = $"sym:{fileName}/{hash}/{fileName}";
299     Вызывает Logger.LogInformation("Adding symbol alias: {Alias}", alias)
300     Вызывает aliases.Add((fileEntry.Target, alias))
```

<a id="sym-4779"></a>

## FindFileAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 305 · method

```
FindFileAsync(IBlobRef<DirectoryNode> rootDir, string path, CancellationToken cancellationToken = default)
```

AST · строки 305–340

```
307 Объявляет — string[] fragments = path.Split('/', '\\');
308 Если fragments.Length == 0
310   Возвращает null
313 Объявляет — IBlobRef<DirectoryNode> directoryRef = rootDir;
314 Цикл — for (int idx = 0; ; idx++)
316   Объявляет — DirectoryNode directory = await directoryRef.ReadBlobAsync(cancellationToken);
317   Если idx + 1 < fragments.Length
319     Если directory.TryGetDirectoryEntry(fragments[idx], out DirectoryEntry? directoryEntry)
321       Записывает в directoryRef значение directoryEntry.Handle
324     Иначе
325       Возвращает null
329   Иначе
330     Если directory.TryGetFileEntry(fragments[idx], out FileEntry? fileEntry)
332       Возвращает fileEntry
335     Иначе
336       Возвращает null
```

<a id="sym-4780"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 347 · method

```
FindConsumedTagNames()
```

AST · строки 347–348

```
348 Результат выражения — FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4781"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateArtifactTask.cs, строка 351 · method

```
FindProducedTagNames()
```

AST · строки 351–352

```
352 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4782"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 209 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 209–642

```
211 Если String.IsNullOrEmpty(_parameters.Name) && String.IsNullOrEmpty(_parameters.HordeArtifactID)
213   Выбрасывает исключение — throw new AutomationException("No name set in either Name or HordeArtifactID");
216 Объявляет — string name = String.IsNullOrEmpty(_parameters.Name) ? _parameters.HordeArtifactID : _parameters.Name;
217 Объявляет — ArtifactType type = new ArtifactType(_parameters.Type);
218 Объявляет — string sanitizedHordeArtifactParam = ICloudStorage.SanitizeBucketValue(String.IsNullOrEmpty(_parameters.HordeArtifactID) ? name : _parameters.HordeArtifactID);
219 Объявляет — ArtifactName hordeArtifactID = new ArtifactName(sanitizedHordeArtifactParam);
220 Объявляет — List<string> metadataParam = (_parameters.Metadata ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).ToList();
222 Объявляет — Dictionary<string, object> metadata = new Dictionary<string, object>();
223 Объявляет — string platform = ICloudStorage.SanitizeBucketValue(_parameters.Platform);
225 Объявляет — FileReference? projectPath = _parameters.Project;
226 Объявляет — string project = projectPath != null ? projectPath.GetFileNameWithoutExtension() : "";
228 Объявляет — bool projectPathExists = projectPath != null && File.Exists(projectPath.FullName);
229 Если !projectPathExists
231   Записывает в projectPath значение null
232   Вызывает Logger.LogInformation("\'{Project}\' is not a valid uproject file. Unable to load inis, you will need to specify project options explicitly.", _parameters.Project)
233   Записывает в project значение _parameters.ProjectNameOverride
234   Если String.IsNullOrEmpty(project)
236     Вызывает Logger.LogError("No project name override set and unable to locate uproject file '{Project}'. Unable to determine what the project name should be.", _parameters.Project)
237     Выбрасывает исключение — throw new AutomationException("Unable to determine what the project name should be");
241 Если !String.IsNullOrEmpty(_parameters.ProjectNameOverride)
243   Записывает в project значение _parameters.ProjectNameOverride
246 Объявляет — bool foundConfig = false;
247 Объявляет — CloudConfiguration? cloudConfig = null;
248 Если projectPath != null
250   Записывает в (Dictionary<UnrealTargetPlatform, ConfigHierarchy> engineConfigs, Dictionary<UnrealTargetPlatform, ConfigHierarchy> _) значение GetIniConfigs(projectPath)
251   Объявляет — ConfigHierarchy config = engineConfigs[HostPlatform.Current.HostEditorPlatform];
252   Записывает в foundConfig значение config.TryGetValueGeneric("StorageServers", "Cloud", out CloudConfiguration foundCloudConfig)
253   Записывает в cloudConfig значение foundCloudConfig
256 Перебор — foreach (string line in metadataParam)
258   Объявляет — int sep = line.IndexOf('=', StringComparison.OrdinalIgnoreCase);
259   Если sep != -1
261     Объявляет — string k = line[..sep];
262     Объявляет — string v = line[(sep + 1)..];
263     Вызывает metadata.Add(k, v)
264     Переходит к следующей итерации — continue;
266   Вызывает Logger.LogWarning("Unable to convert metadata line: \'{Line}\' to key-value. Please use = to separate key and value. Ignoring.", line)
269 Вызывает metadata.Add("type", type)
270 Если !String.IsNullOrEmpty(_parameters.Description)
272   Вызывает metadata.Add("description", _parameters.Description)
276 Объявляет — string? stepId = null;
277 Объявляет — string? jobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
278 Если !String.IsNullOrEmpty(jobId)
280   Вызывает metadata.Add("job", jobId)
282   Записывает в stepId значение Environment.GetEnvironmentVariable("UE_HORDE_STEPID")
283   Если !String.IsNullOrEmpty(stepId)
285     Вызывает metadata.Add("step", stepId)
289 Объявляет — string? hordeUrl = Environment.GetEnvironmentVariable("UE_HORDE_URL");
291 Если !String.IsNullOrEmpty(hordeUrl) && !String.IsNullOrEmpty(jobId) && !String.IsNullOrEmpty(stepId)
293   Вызывает metadata.Add("buildurl", $"{hordeUrl}job/{jobId}?step={stepId}")
296 Если !String.IsNullOrEmpty(_parameters.BuildGroup)
298   Вызывает metadata.Add("buildgroup", _parameters.BuildGroup)
301 Объявляет — string httpVersion = _parameters.HttpVersion;
302 Если String.IsNullOrEmpty(httpVersion) || httpVersion == "None"
304   Объявляет — string? httpVersionEnvironmentVariable = Environment.GetEnvironmentVariable("UE-CloudPublishHttpVersion");
305   Если !String.IsNullOrEmpty(httpVersionEnvironmentVariable)
307     Записывает в httpVersion значение httpVersionEnvironmentVariable
312 Объявляет — StreamId streamIdTyped;
313 Если !String.IsNullOrEmpty(_parameters.StreamId)
315   Записывает в streamIdTyped значение new StreamId(_parameters.StreamId)
318 Иначе
319   Объявляет — string? streamIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_STREAMID");
320   Если !String.IsNullOrEmpty(streamIdEnvVar)
322     Записывает в streamIdTyped значение new StreamId(streamIdEnvVar)
325   Иначе
326     Выбрасывает исключение — throw new AutomationException("Missing UE_HORDE_STREAMID environment variable; unable to determine current stream.");
329 Объявляет — string streamId = ICloudStorage.SanitizeBucketValue(streamIdTyped.ToString());
330 Вызывает metadata.Add("stream", streamId)
332 Объявляет — string baselineBranch =_parameters.BaselineBranch;
333 Если foundConfig && cloudConfig != null && String.IsNullOrEmpty(baselineBranch)
336   Записывает в baselineBranch значение cloudConfig.Value.BuildsBaselineBranch
338 Если String.IsNullOrEmpty(baselineBranch)
340   Вызывает Logger.LogWarning("No baseline branch set, falling back to current stream as baseline. This will generate in-optimal de-dup for branches, make sure to set this to your mainline by specifying the property or setting this in your StorageServer section in your engine ini")
341   Записывает в baselineBranch значение streamId
344 Записывает в baselineBranch значение ICloudStorage.SanitizeBucketValue(baselineBranch)
346 Объявляет — CommitId commitId = CommitId.Empty;
348 Если !String.IsNullOrEmpty(_parameters.Commit)
350   Записывает в commitId значение new CommitId(_parameters.Commit)
351   Вызывает metadata.Add("commit", commitId)
354 Иначе
355   Защищённый блок — try
357     Объявляет — int change = CommandUtils.P4Env.Changelist;
358     Если change > 0
360       Записывает в commitId значение CommitId.FromPerforceChange(CommandUtils.P4Env.Changelist)
361       Вызывает metadata.Add("commit", commitId.GetPerforceChange())
364     Обработчик исключения — catch (AutomationException)
372 Объявляет — string publishHostEnvVar = "UE-CloudPublishHost";
373 Объявляет — string descriptorHostEnvVar = "UE-CloudPublishDescriptorHost";
374 Если !OperatingSystem.IsWindows()
376   Записывает в publishHostEnvVar значение publishHostEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
377   Записывает в descriptorHostEnvVar значение descriptorHostEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
381 Объявляет — string? descriptorHost = null;
382 Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(descriptorHostEnvVar))
384   Записывает в descriptorHost значение Environment.GetEnvironmentVariable(descriptorHostEnvVar)
387 Объявляет — string? cloudConfigHost = null;
388 Если foundConfig && cloudConfig != null && !String.IsNullOrEmpty(cloudConfig.Value.Host)
390   Записывает в cloudConfigHost значение cloudConfig.Value.Host
391   Если cloudConfigHost.Contains(';', StringComparison.OrdinalIgnoreCase)
394     Записывает в cloudConfigHost значение cloudConfigHost.Split(";").First()
398   Если descriptorHost == null
400     Записывает в descriptorHost значение cloudConfigHost
404 Объявляет — string host;
405 Если !String.IsNullOrEmpty(_parameters.Host)
407   Записывает в host значение _parameters.Host
409 Иначе
409   Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(publishHostEnvVar))
411     Записывает в host значение Environment.GetEnvironmentVariable(publishHostEnvVar)!
413   Иначе
413     Если !String.IsNullOrEmpty(cloudConfigHost)
415       Записывает в host значение cloudConfigHost
418     Иначе
419       Выбрасывает исключение — throw new AutomationException("Missing UE-CloudPublishHost environment variable; unable to determine cloud host. Please specify this environment variable or define it in your StorageServer section in your engine ini");
423 Если descriptorHost == null
425   Записывает в descriptorHost значение host
428 Объявляет — string publishNamespaceEnvVar = "UE-CloudPublishNamespace";
429 Если !OperatingSystem.IsWindows()
431   Записывает в publishNamespaceEnvVar значение publishNamespaceEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
433 Объявляет — string ns;
434 Если !String.IsNullOrEmpty(_parameters.Namespace)
436   Записывает в ns значение _parameters.Namespace
438 Иначе
438   Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(publishNamespaceEnvVar))
440     Записывает в ns значение Environment.GetEnvironmentVariable(publishNamespaceEnvVar)!
442   Иначе
442     Если foundConfig && cloudConfig != null && !String.IsNullOrEmpty(cloudConfig.Value.BuildsNamespace)
444       Записывает в ns значение cloudConfig.Value.BuildsNamespace
447     Иначе
448       Выбрасывает исключение — throw new AutomationException("Missing UE-CloudPublishNamespace environment variable; unable to default namespace please specify it in the task or define it in your StorageServer section in your engine ini");
451 Объявляет — string accessTokenEnvVar = "UE-CloudDataCacheAccessToken";
452 Если !OperatingSystem.IsWindows()
454   Записывает в accessTokenEnvVar значение accessTokenEnvVar.Replace("-", "_", StringComparison.OrdinalIgnoreCase)
456 Объявляет — string accessToken;
457 Если !String.IsNullOrEmpty(_parameters.AccessToken)
459   Записывает в accessToken значение _parameters.AccessToken
461 Иначе
461   Если !String.IsNullOrEmpty(Environment.GetEnvironmentVariable(accessTokenEnvVar))
463     Записывает в accessToken значение Environment.GetEnvironmentVariable(accessTokenEnvVar)!
466   Иначе
467     Выбрасывает исключение — throw new AutomationException("Missing UE-CloudDataCacheAccessToken environment variable; unable to find access token to use.");
470 Объявляет — DirectoryReference baseDir = ResolveDirectory(_parameters.BaseDir);
472 Если !Directory.Exists(baseDir.FullName)
474   Вызывает Directory.CreateDirectory(baseDir.FullName)
477 Объявляет — long totalSize = 0;
479 Объявляет — FileReference manifestFile = FileReference.Combine(baseDir, "zen-manifest.json");
481 Объявляет — using JsonWriter writer = new JsonWriter(manifestFile);
483 Вложенное определение — void WriteFilesArray(string filePattern, Predicate<string>? filter = null)
525 Вызывает writer.WriteObjectStart()
527 Вызывает writer.WriteObjectStart("parts")
529 Вызывает writer.WriteObjectStart("default")
531 Вызывает writer.WriteValue("partId", CbObjectId.NewObjectId().ToString())
532 Вызывает WriteFilesArray(_parameters.Files)
534 Вызывает writer.WriteObjectEnd()
536 Если !String.IsNullOrEmpty(_parameters.SymbolFiles)
538   Вызывает writer.WriteObjectStart("symbols")
540   Вызывает writer.WriteValue("partId", CbObjectId.NewObjectId().ToString())
541   Вызывает WriteFilesArray(_parameters.SymbolFiles!, filter: fileName => _supportedSymbolsExtensions.Contains(Path.GetExtension(fileName).ToLowerInvariant()))
544   Вызывает writer.WriteObjectEnd()
547 Вызывает writer.WriteObjectEnd()
549 Вызывает writer.WriteObjectEnd()
552 Объявляет — string bucketId = $"{project}.{type}.{streamId}.{platform}";
554 Вызывает metadata.Add("totalSize", totalSize)
555 Объявляет — string createdAtString = DateTime.UtcNow.ToString("O");
556 Вызывает metadata.Add("createdAt", createdAtString)
558 Объявляет — Uri? buildUri = null;
560 Объявляет — const int MaxAttempts = 3;
561 Объявляет — const int WarnAtAttempts = MaxAttempts - 1;
562 Цикл — for (int countOfRetries = 0; countOfRetries < MaxAttempts; countOfRetries++)
565   Объявляет — CbObjectId buildId = CbObjectId.NewObjectId();
567   Объявляет — FileReference? traceFile = null;
568   Если _parameters.EnableTracing
571     Записывает в traceFile значение FileReference.Combine(Unreal.RootDirectory, $"Engine/Programs/AutomationTool/Saved/Logs/build-upload-{buildId}.utrace")
574   Защищённый блок — try
576     Вызывает BuildUploader.UploadBuild(host, baseDir, ns, bucketId, buildId, manifestFile, metadata, accessToken, new BuildUploader.BuildInfo { Name = name.ToString(), ProjectName = project, Branch = streamId, BaselineBranch = baselineBranch, Platform = platform }, allowMultipart: _parameters.AllowMultipart, assumeHttp2: String.Equals(httpVersion, "http2-only", StringComparison.OrdinalIgnoreCase), forceClean: _parameters.Force, verify: _parameters.Verify, verbose: _parameters.Verbose, boostWorkers: _parameters.BoostWorkers, traceFile: traceFile)
585     Записывает в buildUri значение new Uri($"{descriptorHost}/api/v2/builds/{ns}/{bucketId}/{buildId}")
588     Выходит из ближайшего цикла или switch — break;
590     Обработчик исключения — catch (CommandUtils.CommandFailedException e)
593       Объявляет — int[] waitDurationSeconds = [60, 300, 900];
594       Объявляет — int waitDuration = waitDurationSeconds[countOfRetries];
595       Объявляет — int exitCode = (int)e.ErrorCode;
603       Если exitCode is 502 or 504 or 69 or 92 or 93 or 84
606         Вызывает Logger.LogInformation("Http Status code {ExitCode} returned from zen. Waiting {WaitDuration}s before trying.", exitCode, waitDuration)
607         Если countOfRetries+1 == MaxAttempts
610           Вызывает Logger.LogError("Zen returned http status code {ExitCode} after {RetryAttempts} retries. Giving up.", exitCode, countOfRetries)
611           Выбрасывает исключение — throw;
614         Иначе
615           Если countOfRetries + 1 == WarnAtAttempts
617             Вызывает Logger.LogWarning("Zen returned http status code {ExitCode} after {RetryAttempts} retries. This is a indication of an infrastructure issue.", exitCode, countOfRetries)
619           Вызывает Thread.Sleep(TimeSpan.FromSeconds(waitDuration))
620           Переходит к следующей итерации — continue;
624       Иначе
625         Вызывает Logger.LogWarning("Unknown exit code from zen when command failed: {ExitCode} . Not retrying.", exitCode)
626         Выбрасывает исключение — throw;
631 Если buildUri != null
633   Защищённый блок — try
635     Операция — await RegisterHordeArtifactAsync(buildUri, hordeArtifactID, type, streamIdTyped, commitId, metadata)
637     Обработчик исключения — catch (Exception ex)
639       Вызывает Logger.LogWarning(ex, "Exception registering Horde artifact: {Message}", ex.Message)
```

<a id="sym-4783"></a>

## GetIniConfigs

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 644 · method

```
GetIniConfigs(FileReference projectPath)
```

AST · строки 644–660

```
646 Вызывает Logger.LogDebug("Loading ini files for {RawProjectPath}", projectPath)
648 Объявляет — Dictionary<UnrealTargetPlatform, ConfigHierarchy> engineConfigs = new Dictionary<UnrealTargetPlatform, ConfigHierarchy>();
649 Объявляет — Dictionary<UnrealTargetPlatform, ConfigHierarchy> gameConfigs = new Dictionary<UnrealTargetPlatform, ConfigHierarchy>();
650 Перебор — foreach (UnrealTargetPlatform targetPlatformType in UnrealTargetPlatform.GetValidPlatforms())
652   Объявляет — ConfigHierarchy engineConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, projectPath.Directory, targetPlatformType);
653   Вызывает engineConfigs.Add(targetPlatformType, engineConfig)
655   Объявляет — ConfigHierarchy gameConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, projectPath.Directory, targetPlatformType);
656   Вызывает gameConfigs.Add(targetPlatformType, gameConfig)
659 Возвращает (engineConfigs, gameConfigs)
```

<a id="sym-4784"></a>

## RegisterHordeArtifactAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 662 · method

```
RegisterHordeArtifactAsync(Uri buildUri, ArtifactName name, ArtifactType type, StreamId streamId, CommitId commitId, Dictionary<string, object> metadata)
```

AST · строки 662–706

```
665 Объявляет — List<string> keys = new List<string>();
668 Объявляет — string? jobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
669 Если !String.IsNullOrEmpty(jobId)
671   Вызывает keys.Add($"job:{jobId}")
673   Объявляет — string? stepId = Environment.GetEnvironmentVariable("UE_HORDE_STEPID");
674   Если !String.IsNullOrEmpty(stepId)
676     Вызывает keys.Add($"job:{jobId}/step:{stepId}")
680 Объявляет — List<string> metadataList = new List<string>();
682 Вызывает metadataList.Add("Backend=Zen")
683 Вызывает metadataList.Add($"ZenBuildUri={buildUri.ToString()}")
685 Перебор — foreach (KeyValuePair<string, object> pair in metadata)
687   Вызывает metadataList.Add($"{pair.Key}={pair.Value.ToString()}")
691 Объявляет — IHordeClient hordeClient = CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>();
692 Объявляет — IArtifactBuilder artifact = await hordeClient.Artifacts.CreateAsync(name, type, _parameters.Description, streamId, commitId, keys, metadataList);
694 Вызывает Logger.LogInformation("Registering cloud artifact with Horde, artifact {ArtifactId} '{ArtifactName}' ({ArtifactType}). Namespace: {NamespaceId}, ref {RefName}", artifact.Id, name, type, artifact.NamespaceId, artifact.RefName)
697 Объявляет — IHashedBlobRef<DirectoryNode> rootRef;
698 Область использования — await using (IBlobWriter blobWriter = artifact.CreateBlobWriter())
700   Объявляет — DirectoryReference baseDir = ResolveDirectory("");
701   Объявляет — List<FileReference> files = new List<FileReference>();
702   Записывает в rootRef значение await blobWriter.AddFilesAsync(baseDir, files)
705 Операция — await artifact.CompleteAsync(rootRef)
```

<a id="sym-4785"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 713 · method

```
FindConsumedTagNames()
```

AST · строки 713–714

```
714 Результат выражения — FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4786"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 717 · method

```
FindProducedTagNames()
```

AST · строки 717–718

```
718 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4787"></a>

## UploadBuild

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 731 · method

```
UploadBuild(string host, DirectoryReference baseDir, string namespaceId, string bucketId, CbObjectId buildId, FileReference manifestFile, Dictionary<string, object> metadata, string accessToken, BuildInfo info, bool allowMultipart = false, bool assumeHttp2 = false, bool forceClean = false, bool verify = false, bool verbose = false, bool boostWorkers = false, FileReference? traceFile = null)
```

AST · строки 731–805

```
736 Объявляет — string metadataJsonPath = Path.Combine(Path.GetTempPath(), Path.GetTempFileName());
737 Защищённый блок — try
739   Объявляет — FileInfo zenExe = new FileInfo("Engine/Binaries/Win64/zen.exe");
742   Объявляет — using JsonWriter jsonWriter = new JsonWriter(metadataJsonPath);
743   Вызывает jsonWriter.WriteObjectStart()
744   Вызывает jsonWriter.WriteValue("project", info.ProjectName)
745   Вызывает jsonWriter.WriteValue("branch", info.Branch)
746   Вызывает jsonWriter.WriteValue("baselineBranch", info.BaselineBranch)
747   Вызывает jsonWriter.WriteValue("platform", info.Platform)
748   Вызывает jsonWriter.WriteValue("name", info.Name)
750   Объявляет — string[] notAllowedKeys = ["name", "branch", "baselineBranch", "platform", "project"];
752   Перебор — foreach (KeyValuePair<string, object> pair in metadata)
754     Если notAllowedKeys.Contains(pair.Key.ToLower())
756       Вызывает Log.Logger.LogWarning("Metadata contained key '{Key}' which is not allowed as its specified by the system. Ignoring.", pair.Key)
757       Переходит к следующей итерации — continue;
762     Если pair.Value is IConvertible conv
764       Объявляет — TypeCode tc = conv.GetTypeCode();
765       Если tc is >= TypeCode.SByte and <= TypeCode.Decimal
767         Вызывает jsonWriter.WriteValue(pair.Key, conv.ToDouble(null))
768         Переходит к следующей итерации — continue;
771     Вызывает jsonWriter.WriteValue(pair.Key, pair.Value.ToString())
774   Вызывает jsonWriter.WriteObjectEnd()
777   Объявляет — string metadataString = File.ReadAllText(metadataJsonPath);
778   Объявляет — string http2Options = assumeHttp2 ? "--assume-http2" : "";
779   Объявляет — string verifyOption = verify ? "--verify" : "";
780   Объявляет — string verboseOption = verbose ? "--verbose" : "";
781   Объявляет — string boostWorkersOption = boostWorkers ? "--boost-workers" : "";
783   Объявляет — string traceOption = traceFile != null ? $"--tracefile={traceFile.FullName} " : "";
785   Объявляет — string cmdline = $"{traceOption}builds upload --url {host} --namespace {namespaceId} --bucket {bucketId} --build-id {buildId} --metadata-path \"{metadataJsonPath}\" --manifest-path \"{manifestFile}\" --access-token-env UE-CloudDataCacheAccessToken --create-build --plain-progress --allow-multipart={allowMultipart} {http2Options} {boostWorkersOption} --clean={forceClean} {verifyOption} {verboseOption} \"{baseDir}\"";
786   Вызывает Log.Logger.LogInformation("Using metadata '{Metadata}'", metadataString)
788   Защищённый блок — try
793     Вызывает Log.WriteLine(LogEventType.Console, "<-- Suspend Log Parsing -->")
794     Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, zenExe.FullName, cmdline, Options: CommandUtils.ERunOptions.Default, EnvVars: new Dictionary<string, string> { { "UE-CloudDataCacheAccessToken", accessToken } })
796   finally
798     Вызывает Log.WriteLine(LogEventType.Console, "<-- Resume Log Parsing -->")
801 finally
803   Вызывает File.Delete(metadataJsonPath)
```

<a id="sym-4788"></a>

## NeedsResponse

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 837 · method

```
NeedsResponse()
```

Границы Ctags · строки 837–840

```
839 Записывает в Needs значение new List<IoHash>()
```

<a id="sym-4789"></a>

## NeedsResponse

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateCloudArtifactTask.cs, строка 842 · method

```
NeedsResponse(List<IoHash> needs)
```

Границы Ctags · строки 842–845

```
844 Записывает в Needs значение needs
```

<a id="sym-4790"></a>

## CreateSummaryArtifactTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateSummaryArtifactTask.cs, строка 71 · method

```
CreateSummaryArtifactTask(CreateSummaryArtifactTaskParameters parameters)
```

AST файла · строки 71–72

```
71 Инициализирует — : base(parameters)
72 Результат выражения — _summaryParameters = parameters
```

<a id="sym-4791"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateSummaryArtifactTask.cs, строка 75 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 75–135

```
77 Операция — await base.ExecuteAsync(job, buildProducts, tagNameToFileSet)
79 Объявляет — IHordeClient hordeClient = CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>();
80 Объявляет — string uploadedArtifactid = String.Empty;
81 Защищённый блок — try
84   Объявляет — IArtifact? uploadedArtifact = await hordeClient.Artifacts.FindAsync(StreamId, minCommitId: CommitId, maxCommitId: CommitId, name: Name, type: Type).FirstOrDefaultAsync();
85   Если uploadedArtifact == null
87     Вызывает Logger.LogError("Could not find the uploaded artifact of {Name}", Name)
90   Иначе
91     Записывает в uploadedArtifactid значение uploadedArtifact.Id.ToString()
94   Обработчик исключения — catch (RefNameNotFoundException ex)
96     Вызывает Logger.LogInformation(ex, "Unable to read ref for artifact ({RefName}).", ex.Name)
98   Обработчик исключения — catch (Exception ex)
100     Вызывает Logger.LogInformation(ex, "Unable to read artifact: {Message}", ex.Message)
102 Если String.IsNullOrEmpty(uploadedArtifactid)
104   Вызывает Logger.LogError("Unable to find artifact id for uploaded data. Unable to create report.")
105   Завершает вызов без значения
109 Объявляет — string hordeUrl = (Environment.GetEnvironmentVariable("UE_HORDE_URL") ?? "").TrimEnd('/');
110 Объявляет — string text = _summaryParameters.ReportText .Replace("{ArtifactId}", uploadedArtifactid, StringComparison.Ordinal) .Replace("{HordeUrl}", hordeUrl, StringComparison.Ordinal);
115 Объявляет — DirectoryReference logDir = new DirectoryReference(CommandUtils.CmdEnv.LogFolder);
116 Объявляет — string reportName = _summaryParameters.ReportName;
118 Объявляет — FileReference mdFile = FileReference.Combine(logDir, $"{reportName}.md");
119 Объявляет — FileReference jsonFile = FileReference.Combine(logDir, $"{reportName}.report.json");
121 Операция — await FileReference.WriteAllTextAsync(mdFile, text)
123 Область использования — using (FileStream jsonStream = FileReference.Open(jsonFile, FileMode.Create, FileAccess.Write, FileShare.Read))
124   Область использования — using (Utf8JsonWriter writer = new Utf8JsonWriter(jsonStream))
126     Вызывает writer.WriteStartObject()
127     Вызывает writer.WriteString("scope", _summaryParameters.Scope)
128     Вызывает writer.WriteString("name", reportName)
129     Вызывает writer.WriteString("placement", _summaryParameters.ReportPlacement)
130     Вызывает writer.WriteString("fileName", mdFile.GetFileName())
131     Вызывает writer.WriteEndObject()
134 Вызывает Logger.LogInformation("Written summary report '{Name}' for artifact {ArtifactId}", reportName, uploadedArtifactid)
```

<a id="sym-4792"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateSummaryArtifactTask.cs, строка 141 · method

```
FindConsumedTagNames()
```

AST · строки 141–141

```
141 Результат выражения — FindTagNamesFromFilespec(_summaryParameters.Files)
```

<a id="sym-4793"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CreateSummaryArtifactTask.cs, строка 144 · method

```
FindProducedTagNames()
```

AST · строки 144–144

```
144 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4794"></a>

## CsCompileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 92 · method

```
CsCompileTask(CsCompileTaskParameters parameters)
```

Границы Ctags · строки 92–95

```
94 Записывает в _parameters значение parameters
```

<a id="sym-4795"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 103 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 103–214

```
106 Объявляет — HashSet<FileReference> projectFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Project, tagNameToFileSet);
107 Перебор — foreach (FileReference projectFile in projectFiles)
109   Если !FileReference.Exists(projectFile)
111     Выбрасывает исключение — throw new AutomationException("Couldn't find project file '{0}'", projectFile.FullName);
113   Если !projectFile.HasExtension(".csproj")
115     Выбрасывает исключение — throw new AutomationException("File '{0}' is not a C# project", projectFile.FullName);
120 Объявляет — Dictionary<string, string> properties = new Dictionary<string, string>(StringComparer.InvariantCultureIgnoreCase);
121 Если !String.IsNullOrEmpty(_parameters.Platform)
123   Записывает в properties["Platform"] значение _parameters.Platform
125 Если !String.IsNullOrEmpty(_parameters.Configuration)
127   Записывает в properties["Configuration"] значение _parameters.Configuration
129 Если !String.IsNullOrEmpty(_parameters.Properties)
131   Перебор — foreach (string property in _parameters.Properties.Split(';'))
133     Если !String.IsNullOrWhiteSpace(property)
135       Объявляет — int equalsIdx = property.IndexOf('=', StringComparison.Ordinal);
136       Если equalsIdx == -1
138         Вызывает Logger.LogWarning("Missing '=' in property assignment")
141       Иначе
142         Записывает в properties[property.Substring(0, equalsIdx).Trim()] значение property.Substring(equalsIdx + 1).Trim()
149 Если !_parameters.EnumerateOnly
151   Объявляет — List<string> arguments = new List<string>();
152   Перебор — foreach (KeyValuePair<string, string> propertyPair in properties)
154     Вызывает arguments.Add(String.Format("/property:{0}={1}", CommandUtils.MakePathSafeToUseWithCommandLine(propertyPair.Key), CommandUtils.MakePathSafeToUseWithCommandLine(propertyPair.Value)))
156   Если !String.IsNullOrEmpty(_parameters.Arguments)
158     Вызывает arguments.Add(_parameters.Arguments)
160   Если !String.IsNullOrEmpty(_parameters.Target)
162     Вызывает arguments.Add(String.Format("/target:{0}", CommandUtils.MakePathSafeToUseWithCommandLine(_parameters.Target)))
165   Вызывает arguments.Add("/restore")
166   Вызывает arguments.Add("/verbosity:minimal")
167   Вызывает arguments.Add("/nologo")
169   Объявляет — string joinedArguments = String.Join(" ", arguments);
171   Перебор — foreach (FileReference projectFile in projectFiles)
173     Если !FileReference.Exists(projectFile)
175       Выбрасывает исключение — throw new AutomationException("Project {0} does not exist!", projectFile);
178     Если _parameters.UseSystemCompiler
180       Вызывает CommandUtils.MsBuild(CommandUtils.CmdEnv, projectFile.FullName, joinedArguments, null)
183     Иначе
184       Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, CommandUtils.CmdEnv.DotnetMsbuildPath, $"msbuild {CommandUtils.MakePathSafeToUseWithCommandLine(projectFile.FullName)} {joinedArguments}")
190 Объявляет — HashSet<FileReference> projectBuildProducts;
191 Объявляет — HashSet<FileReference> projectReferences;
192 Записывает в properties["EngineDirectory"] значение Unreal.EngineDirectory.FullName
193 Вызывает FindBuildProductsAndReferences(projectFiles, properties, out projectBuildProducts, out projectReferences)
196 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
198   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(projectBuildProducts)
202 Если !String.IsNullOrEmpty(_parameters.TagReferences)
204   Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.TagReferences))
206     Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(projectReferences)
211 Вызывает buildProducts.UnionWith(projectBuildProducts)
212 Вызывает buildProducts.UnionWith(projectReferences)
213 Возвращает Task.CompletedTask
```

<a id="sym-4796"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 219 · method

```
Write(XmlWriter writer)
```

AST · строки 219–222

```
221 Вызывает Write(writer, _parameters)
```

<a id="sym-4797"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 228 · method

```
FindConsumedTagNames()
```

AST · строки 228–231

```
230 Возвращает FindTagNamesFromFilespec(_parameters.Project)
```

<a id="sym-4798"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 237 · method

```
FindProducedTagNames()
```

AST · строки 237–248

```
239 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
241   Передаёт управление итератору — yield return tagName;
244 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.TagReferences))
246   Передаёт управление итератору — yield return tagName;
```

<a id="sym-4799"></a>

## FindBuildProductsAndReferences

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 257 · method

```
FindBuildProductsAndReferences(HashSet<FileReference> projectFiles, Dictionary<string, string> initialProperties, out HashSet<FileReference> outBuildProducts, out HashSet<FileReference> outReferences)
```

AST · строки 257–289

```
260 Записывает в outBuildProducts значение new HashSet<FileReference>()
261 Записывает в outReferences значение new HashSet<FileReference>()
264 Объявляет — Dictionary<FileReference, IDotnetProjectInfo> fileToProjectInfo = [];
265 Перебор — foreach (FileReference projectFile in projectFiles)
268   Вызывает ReadProjectsRecursively(projectFile, initialProperties, fileToProjectInfo)
271   Перебор — foreach (KeyValuePair<FileReference, IDotnetProjectInfo> pair in fileToProjectInfo)
273     Объявляет — IDotnetProjectInfo projectInfo = pair.Value;
276     Объявляет — DirectoryReference outputDir = projectInfo.GetOutputDir(pair.Key.Directory);
277     Вызывает projectInfo.FindBuildProducts(outputDir, outBuildProducts, fileToProjectInfo)
280     Перебор — foreach (KeyValuePair<FileReference, bool> reference in projectInfo.References)
282       Вызывает projectInfo.AddReferencedAssemblyAndSupportFiles(reference.Key, outReferences)
287 Вызывает outBuildProducts.RemoveWhere(x => !FileReference.Exists(x))
288 Вызывает outReferences.RemoveWhere(x => !FileReference.Exists(x))
```

<a id="sym-4800"></a>

## ReadProjectsRecursively

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 298 · method

```
ReadProjectsRecursively(FileReference file, Dictionary<string, string> initialProperties, Dictionary<FileReference, IDotnetProjectInfo> fileToProjectInfo)
```

AST · строки 298–321

```
301 Если !fileToProjectInfo.ContainsKey(file)
304   Объявляет — DotnetProjectInfo projectInfo;
305   Если !DotnetProjectInfo.TryRead(file, initialProperties, out projectInfo)
307     Выбрасывает исключение — throw new AutomationException("Couldn't read project '{0}'", file.FullName);
311   Вызывает fileToProjectInfo.Add(file, projectInfo)
312   Перебор — foreach (FileReference projectReference in projectInfo.ProjectReferences.Keys)
314     Если !FileReference.Exists(projectReference)
316       Выбрасывает исключение — throw new AutomationException("Unable to find project '{0}' referenced by '{1}'", projectReference, file);
318     Вызывает ReadProjectsRecursively(projectReference, initialProperties, fileToProjectInfo)
```

<a id="sym-4801"></a>

## CsCompileOutput

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 347 · method

```
CsCompileOutput(FileSet binaries, FileSet references)
```

Границы Ctags · строки 347–351

```
349 Записывает в Binaries значение binaries
350 Записывает в References значение references
```

<a id="sym-4802"></a>

## Merge

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 357 · method

```
Merge()
```

AST · строки 357–360

```
359 Возвращает Binaries + References
```

<a id="sym-4803"></a>

## operator +

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 365 · method

```
operator +(CsCompileOutput lhs, CsCompileOutput rhs)
```

Границы Ctags · строки 365–368

```
367 Возвращает new CsCompileOutput(lhs.Binaries + rhs.Binaries, lhs.References + rhs.References)
```

<a id="sym-4804"></a>

## MergeAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 381 · method

```
MergeAsync(this Task<CsCompileOutput> task)
```

AST · строки 381–384

```
383 Возвращает (await task).Merge()
```

<a id="sym-4805"></a>

## CsCompileAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/CsCompileTask.cs, строка 399 · method

```
CsCompileAsync(FileReference project, string platform = null, string configuration = null, string target = null, string properties = null, string arguments = null, bool? enumerateOnly = null)
```

AST · строки 399–428

```
401 Объявляет — CsCompileTaskParameters parameters = new CsCompileTaskParameters();
402 Записывает в parameters.Project значение project.FullName
403 Записывает в parameters.Platform значение platform
404 Записывает в parameters.Configuration значение configuration
405 Записывает в parameters.Target значение target
406 Записывает в parameters.Properties значение properties
407 Записывает в parameters.Arguments значение arguments
408 Записывает в parameters.EnumerateOnly значение enumerateOnly ?? parameters.EnumerateOnly
409 Записывает в parameters.Tag значение "#Out"
410 Записывает в parameters.TagReferences значение "#Refs"
412 Объявляет — HashSet<FileReference> buildProducts = new HashSet<FileReference>();
413 Объявляет — Dictionary<string, HashSet<FileReference>> tagNameToFileSet = new Dictionary<string, HashSet<FileReference>>();
414 Операция — await new CsCompileTask(parameters).ExecuteAsync(new JobContext(null!, null!), buildProducts, tagNameToFileSet)
416 Объявляет — FileSet binaries = FileSet.Empty;
417 Объявляет — FileSet references = FileSet.Empty;
418 Если tagNameToFileSet.TryGetValue(parameters.Tag, out HashSet<FileReference> binaryFiles)
420   Записывает в binaries значение FileSet.FromFiles(Unreal.RootDirectory, binaryFiles)
422 Если tagNameToFileSet.TryGetValue(parameters.TagReferences, out HashSet<FileReference> referenceFiles)
424   Записывает в references значение FileSet.FromFiles(Unreal.RootDirectory, referenceFiles)
427 Возвращает new CsCompileOutput(binaries, references)
```

<a id="sym-4806"></a>

## DDCReplayLoadTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DDCReplayLoadTask.cs, строка 89 · method

```
DDCReplayLoadTask(DDCReplayLoadTaskParameters parameters)
```

Границы Ctags · строки 89–92

```
91 Записывает в _parameters значение parameters
```

<a id="sym-4807"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DDCReplayLoadTask.cs, строка 100 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 100–136

```
102 Объявляет — FileReference projectFile = null;
103 Если !String.IsNullOrEmpty(_parameters.Project)
105   Если _parameters.Project.EndsWith(".uproject", StringComparison.OrdinalIgnoreCase)
107     Записывает в projectFile значение ResolveFile(_parameters.Project)
110   Иначе
111     Записывает в projectFile значение NativeProjects.EnumerateProjectFiles(Log.Logger).FirstOrDefault(x => x.GetFileNameWithoutExtension().Equals(_parameters.Project, StringComparison.OrdinalIgnoreCase))
114   Если projectFile == null || !FileReference.Exists(projectFile)
116     Выбрасывает исключение — throw new BuildException("Unable to resolve project '{0}'", _parameters.Project);
120 Объявляет — string commonArgs = String.Format("{0}CreateCache {1}{2}", projectFile != null ? $"{projectFile.FullName} " : "", _parameters.Arguments, CommandUtils.IsBuildMachine ? " -buildmachine" : "");
122 Если _parameters.DDCReplayFile.StartsWith("#", StringComparison.OrdinalIgnoreCase)
124   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.DDCReplayFile, tagNameToFileSet);
125   Перебор — foreach (FileReference file in files)
127     Объявляет — string taskArguments = $"{commonArgs} -DDC-ReplayLoad={file}";
128     Операция — await ExecuteAsync(_parameters.Exe, taskArguments, _parameters.WorkingDir, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput, errorLevel: _parameters.ErrorLevel)
132 Иначе
133   Объявляет — string taskArguments = $"{commonArgs} -DDC-ReplayLoad={_parameters.DDCReplayFile}";
134   Операция — await ExecuteAsync(_parameters.Exe, taskArguments, _parameters.WorkingDir, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput, errorLevel: _parameters.ErrorLevel)
```

<a id="sym-4808"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DDCReplayLoadTask.cs, строка 141 · method

```
Write(XmlWriter writer)
```

AST · строки 141–144

```
143 Вызывает Write(writer, _parameters)
```

<a id="sym-4809"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DDCReplayLoadTask.cs, строка 150 · method

```
FindConsumedTagNames()
```

AST · строки 150–153

```
152 Передаёт управление итератору — yield break;
```

<a id="sym-4810"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DDCReplayLoadTask.cs, строка 159 · method

```
FindProducedTagNames()
```

AST · строки 159–162

```
161 Передаёт управление итератору — yield break;
```

<a id="sym-4811"></a>

## DeleteTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 57 · method

```
DeleteTask(DeleteTaskParameters parameters)
```

Границы Ctags · строки 57–60

```
59 Записывает в _parameters значение parameters
```

<a id="sym-4812"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 68 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 68–128

```
70 Если _parameters.Files != null
73   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
74   Перебор — foreach (FileReference file in files)
76     Если _parameters.Verbose
78       Вызывает Logger.LogInformation("Deleting {File}", file.FullName)
80     Если !InternalUtils.SafeDeleteFile(file.FullName)
82       Вызывает Logger.LogWarning("Couldn't delete file {Arg0}", file.FullName)
87   Если _parameters.DeleteEmptyDirectories
90     Объявляет — HashSet<DirectoryReference> parentDirectories = new HashSet<DirectoryReference>();
91     Перебор — foreach (FileReference file in files)
93       Вызывает parentDirectories.Add(file.Directory)
97     Перебор — foreach (DirectoryReference parentDirectory in parentDirectories)
99       Цикл — for (DirectoryReference currentDirectory = parentDirectory; currentDirectory != Unreal.RootDirectory; currentDirectory = currentDirectory.ParentDirectory)
101         Если !TryDeleteEmptyDirectory(currentDirectory)
103           Выходит из ближайшего цикла или switch — break;
109 Если _parameters.Directories != null
111   Перебор — foreach (string directory in _parameters.Directories.Split(';'))
113     Если !String.IsNullOrEmpty(directory)
115       Если _parameters.Verbose
117         Вызывает Logger.LogInformation("Deleting {Directory}", directory)
119       Объявляет — DirectoryReference fullDir = new DirectoryReference(directory);
120       Если DirectoryReference.Exists(fullDir)
122         Вызывает FileUtils.ForceDeleteDirectory(fullDir)
127 Возвращает Task.CompletedTask
```

<a id="sym-4813"></a>

## TryDeleteEmptyDirectory

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 135 · method

```
TryDeleteEmptyDirectory(DirectoryReference candidateDirectory)
```

AST · строки 135–160

```
138 Если !DirectoryReference.Exists(candidateDirectory)
140   Возвращает false
144 Если Directory.EnumerateFiles(candidateDirectory.FullName).Any() || Directory.EnumerateDirectories(candidateDirectory.FullName).Any()
146   Возвращает false
150 Защищённый блок — try
152   Вызывает Directory.Delete(candidateDirectory.FullName)
153   Возвращает true
155   Обработчик исключения — catch (Exception ex)
157     Вызывает Logger.LogWarning("Couldn't delete directory {Arg0} ({Arg1})", candidateDirectory.FullName, ex.Message)
158     Возвращает false
```

<a id="sym-4814"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 165 · method

```
Write(XmlWriter writer)
```

AST · строки 165–168

```
167 Вызывает Write(writer, _parameters)
```

<a id="sym-4815"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 174 · method

```
FindConsumedTagNames()
```

AST · строки 174–177

```
176 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4816"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DeleteTask.cs, строка 183 · method

```
FindProducedTagNames()
```

AST · строки 183–186

```
185 Передаёт управление итератору — yield break;
```

<a id="sym-4817"></a>

## DeployToolTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DeployToolTask.cs, строка 99 · method

```
DeployToolTask(DeployToolTaskParameters parameters)
```

Границы Ctags · строки 99–102

```
101 Записывает в _parameters значение parameters
```

<a id="sym-4818"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DeployToolTask.cs, строка 110 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 110–204

```
112 Объявляет — DeploySettings? settings = null;
113 Если !String.IsNullOrEmpty(_parameters.Settings)
115   Объявляет — FileReference settingsFile = ResolveFile(_parameters.Settings);
116   Если !FileReference.Exists(settingsFile)
118     Выбрасывает исключение — throw new AutomationException($"Settings file '{settingsFile}' does not exist");
121   Объявляет — byte[] settingsData = await FileReference.ReadAllBytesAsync(settingsFile);
122   Объявляет — JsonSerializerOptions jsonOptions = new JsonSerializerOptions { AllowTrailingCommas = true, ReadCommentHandling = JsonCommentHandling.Skip, PropertyNameCaseInsensitive = true };
124   Записывает в settings значение JsonSerializer.Deserialize<DeploySettings>(settingsData, jsonOptions)
125   Если settings == null
127     Выбрасывает исключение — throw new AutomationException($"Unable to read settings file {settingsFile}");
129   Иначе
129     Если settings.Server == null
131       Выбрасывает исключение — throw new AutomationException($"Missing 'server' key from {settingsFile}");
135 Объявляет — ToolId toolId = new ToolId(_parameters.Id);
137 Объявляет — ServiceCollection serviceCollection = new ServiceCollection();
138 Вызывает serviceCollection.Configure<HordeOptions>(options => { if (!String.IsNullOrEmpty(settings?.Server)) { options.ServerUrl = new Uri(settings.Server); } if (!String.IsNullOrEmpty(settings?.Token)) { options.AccessToken = settings.Token; } })
149 Вызывает serviceCollection.AddLogging(builder => builder.AddProvider(CommandUtils.ServiceProvider.GetRequiredService<ILoggerProvider>()))
150 Вызывает serviceCollection.AddHttpClient()
151 Вызывает serviceCollection.AddHorde()
153 Объявляет — await using ServiceProvider serviceProvider = serviceCollection.BuildServiceProvider();
154 Объявляет — IHordeClient hordeClient = (settings == null) ? CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>() : serviceProvider.GetRequiredService<IHordeClient>();
158 Объявляет — using HordeHttpClient hordeHttpClient = hordeClient.CreateHttpClient();
160 Объявляет — GetServerInfoResponse infoResponse = await hordeHttpClient.GetServerInfoAsync();
161 Вызывает Logger.LogInformation("Uploading {ToolId} to {ServerUrl} (Version: {Version}, API v{ApiVersion})...", toolId, hordeClient.ServerUrl, infoResponse.ServerVersion, (int)infoResponse.ApiVersion)
163 Объявляет — BlobSerializerOptions serializerOptions = BlobSerializerOptions.Create(infoResponse.ApiVersion);
165 Объявляет — IHashedBlobRef handle;
167 Объявляет — IStorageNamespace storageNamespace = hordeClient.GetStorageNamespace(toolId);
168 Область использования — await using (IBlobWriter blobWriter = storageNamespace.CreateBlobWriter($"{toolId}", serializerOptions: serializerOptions))
170   Объявляет — DirectoryNode sandbox = new DirectoryNode();
171   Если _parameters.File != null
173     Объявляет — using FileStream stream = FileReference.Open(ResolveFile(_parameters.File), FileMode.Open, FileAccess.Read);
174     Операция — await sandbox.CopyFromZipStreamAsync(stream, blobWriter, new ChunkingOptions())
176   Иначе
176     Если _parameters.Directory != null
178       Объявляет — DirectoryInfo directoryInfo = ResolveDirectory(_parameters.Directory).ToDirectoryInfo();
179       Операция — await sandbox.AddFilesAsync(directoryInfo, blobWriter)
182     Иначе
183       Выбрасывает исключение — throw new AutomationException("Either File=... or Directory=... must be specified");
185   Записывает в handle значение await blobWriter.WriteBlobAsync(sandbox)
186   Операция — await blobWriter.FlushAsync()
189 Объявляет — double? duration = null;
190 Если _parameters.Duration != 0
192   Записывает в duration значение _parameters.Duration
195 Объявляет — bool? createPaused = null;
196 Если _parameters.Paused
198   Записывает в createPaused значение true
201 Объявляет — HashedBlobRefValue locator = handle.GetRefValue();
202 Объявляет — ToolDeploymentId deploymentId = await hordeHttpClient.CreateToolDeploymentAsync(toolId, _parameters.Version, duration, createPaused, locator);
203 Вызывает Logger.LogInformation("Created {ToolId} deployment {DeploymentId}", toolId, deploymentId)
```

<a id="sym-4819"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DeployToolTask.cs, строка 209 · method

```
Write(XmlWriter writer)
```

AST · строки 209–212

```
211 Вызывает Write(writer, _parameters)
```

<a id="sym-4820"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DeployToolTask.cs, строка 218 · method

```
FindConsumedTagNames()
```

AST · строки 218–221

```
220 Передаёт управление итератору — yield break;
```

<a id="sym-4821"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DeployToolTask.cs, строка 227 · method

```
FindProducedTagNames()
```

AST · строки 227–230

```
229 Передаёт управление итератору — yield break;
```

<a id="sym-4822"></a>

## DockerBuildTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 118 · method

```
DockerBuildTask(DockerBuildTaskParameters parameters)
```

Границы Ctags · строки 118–121

```
120 Записывает в _parameters значение parameters
```

<a id="sym-4823"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 129 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 129–209

```
131 Вызывает Logger.LogInformation("Building Docker image")
132 Область использования — using (LogIndentScope scope = new LogIndentScope("  "))
134   Объявляет — DirectoryReference baseDir = ResolveDirectory(_parameters.BaseDir);
135   Объявляет — List<FileReference> sourceFiles = ResolveFilespec(baseDir, _parameters.Files, tagNameToFileSet).ToList();
136   Объявляет — bool isStagingEnabled = sourceFiles.Count > 0;
138   Объявляет — DirectoryReference stagingDir = DirectoryReference.Combine(Unreal.EngineDirectory, "Intermediate", "Docker");
139   Вызывает FileUtils.ForceDeleteDirectoryContents(stagingDir)
141   Объявляет — List<FileReference> targetFiles = sourceFiles.ConvertAll(x => FileReference.Combine(stagingDir, x.MakeRelativeTo(baseDir)));
142   Вызывает CommandUtils.ThreadedCopyFiles(sourceFiles, baseDir, stagingDir)
144   Объявляет — FileReference dockerIgnoreFileInBaseDir = FileReference.Combine(baseDir, ".dockerignore");
145   Вызывает FileReference.Delete(dockerIgnoreFileInBaseDir)
147   Если !String.IsNullOrEmpty(_parameters.OverlayDirs)
149     Перебор — foreach (string overlayDir in _parameters.OverlayDirs.Split(';'))
151       Вызывает CommandUtils.ThreadedCopyFiles(ResolveDirectory(overlayDir), stagingDir)
155   Объявляет — StringBuilder arguments = new StringBuilder("build .");
156   Если _parameters.Tag != null
158     Вызывает arguments.Append($" -t {_parameters.Tag}")
160   Если _parameters.Target != null
162     Вызывает arguments.Append($" --target {_parameters.Target}")
164   Если _parameters.Output != null
166     Если !_parameters.UseBuildKit
168       Выбрасывает исключение — throw new AutomationException($"{nameof(_parameters.UseBuildKit)} must be enabled to use '{nameof(_parameters.Output)}' parameter");
170     Вызывает arguments.Append($" --output {_parameters.Output}")
172   Если _parameters.DockerFile != null
174     Объявляет — FileReference dockerFile = ResolveFile(_parameters.DockerFile);
175     Если !dockerFile.IsUnderDirectory(baseDir)
177       Выбрасывает исключение — throw new AutomationException($"Dockerfile '{dockerFile}' is not under base directory ({baseDir})");
179     Вызывает arguments.Append($" -f {dockerFile.MakeRelativeTo(baseDir).QuoteArgument()}")
181   Если _parameters.DockerIgnoreFile != null
183     Объявляет — FileReference dockerIgnoreFile = ResolveFile(_parameters.DockerIgnoreFile);
184     Вызывает FileReference.Copy(dockerIgnoreFile, dockerIgnoreFileInBaseDir)
186   Если _parameters.ProgressOutput != null
188     Вызывает arguments.Append($" --progress={_parameters.ProgressOutput}")
190   Если _parameters.Ulimit != null && _parameters.Ulimit.Length > 1
192     Вызывает arguments.Append($" --ulimit={_parameters.Ulimit}")
194   Если _parameters.Arguments != null
196     Вызывает arguments.Append($" {_parameters.Arguments}")
199   Объявляет — Dictionary<string, string> envVars = ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile);
200   Если _parameters.UseBuildKit
202     Записывает в envVars["DOCKER_BUILDKIT"] значение "1"
205   Объявляет — string workingDir = isStagingEnabled ? stagingDir.FullName : baseDir.FullName;
206   Объявляет — string exe = DockerTask.GetDockerExecutablePath();
207   Операция — await SpawnTaskBase.ExecuteAsync(exe, arguments.ToString(), envVars: envVars, workingDir: workingDir, spewFilterCallback: FilterOutput)
```

<a id="sym-4824"></a>

## FilterOutput

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 213 · method

```
FilterOutput(string line)
```

AST · строки 213–213

```
213 Результат выражения — s_filterOutputPattern.Replace(line, "")
```

<a id="sym-4825"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 218 · method

```
Write(XmlWriter writer)
```

AST · строки 218–221

```
220 Вызывает Write(writer, _parameters)
```

<a id="sym-4826"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 227 · method

```
FindConsumedTagNames()
```

AST · строки 227–233

```
229 Объявляет — List<string> tagNames = new List<string>();
230 Вызывает tagNames.AddRange(FindTagNamesFromFilespec(_parameters.DockerFile))
231 Вызывает tagNames.AddRange(FindTagNamesFromFilespec(_parameters.Files))
232 Возвращает tagNames
```

<a id="sym-4827"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerBuildTask.cs, строка 239 · method

```
FindProducedTagNames()
```

AST · строки 239–242

```
241 Передаёт управление итератору — yield break;
```

<a id="sym-4828"></a>

## DockerComposeDownTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeDownTask.cs, строка 47 · method

```
DockerComposeDownTask(DockerComposeDownTaskParameters parameters)
```

Границы Ctags · строки 47–50

```
49 Записывает в _parameters значение parameters
```

<a id="sym-4829"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeDownTask.cs, строка 58 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 58–76

```
60 Объявляет — StringBuilder arguments = new StringBuilder("--ansi never ");
61 Если !String.IsNullOrEmpty(_parameters.File)
63   Вызывает arguments.Append($"--file {_parameters.File.QuoteArgument()} ")
65 Вызывает arguments.Append("down")
66 Если !String.IsNullOrEmpty(_parameters.Arguments)
68   Вызывает arguments.Append($" {_parameters.Arguments}")
71 Вызывает Logger.LogInformation("Running docker compose {Arguments}", arguments.ToString())
72 Область использования — using (LogIndentScope scope = new LogIndentScope("  "))
74   Операция — await SpawnTaskBase.ExecuteAsync("docker-compose", arguments.ToString())
```

<a id="sym-4830"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeDownTask.cs, строка 81 · method

```
Write(XmlWriter writer)
```

AST · строки 81–84

```
83 Вызывает Write(writer, _parameters)
```

<a id="sym-4831"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeDownTask.cs, строка 90 · method

```
FindConsumedTagNames()
```

AST · строки 90–93

```
92 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4832"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeDownTask.cs, строка 99 · method

```
FindProducedTagNames()
```

AST · строки 99–102

```
101 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4833"></a>

## DockerComposeUpTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeUpTask.cs, строка 45 · method

```
DockerComposeUpTask(DockerComposeUpTaskParameters parameters)
```

Границы Ctags · строки 45–48

```
47 Записывает в _parameters значение parameters
```

<a id="sym-4834"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeUpTask.cs, строка 56 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 56–82

```
58 Объявляет — FileReference logFile = FileReference.Combine(Unreal.RootDirectory, "Engine/Programs/AutomationTool/Saved/Logs/docker-compose-logs.txt");
59 Объявляет — string[] lines = { $"docker-compose -f {_parameters.File.QuoteArgument()} logs --no-color > {logFile.FullName.QuoteArgument()}", $"docker-compose -f {_parameters.File.QuoteArgument()} down" };
64 Операция — await AddCleanupCommandsAsync(lines)
66 Объявляет — StringBuilder arguments = new StringBuilder("--ansi never ");
67 Если !String.IsNullOrEmpty(_parameters.File)
69   Вызывает arguments.Append($"--file {_parameters.File.QuoteArgument()} ")
71 Вызывает arguments.Append("up --detach")
72 Если !String.IsNullOrEmpty(_parameters.Arguments)
74   Вызывает arguments.Append($" {_parameters.Arguments}")
77 Вызывает Logger.LogInformation("Running docker compose {Arguments}", arguments.ToString())
78 Область использования — using (LogIndentScope scope = new LogIndentScope("  "))
80   Операция — await SpawnTaskBase.ExecuteAsync("docker-compose", arguments.ToString())
```

<a id="sym-4835"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeUpTask.cs, строка 87 · method

```
Write(XmlWriter writer)
```

AST · строки 87–90

```
89 Вызывает Write(writer, _parameters)
```

<a id="sym-4836"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeUpTask.cs, строка 96 · method

```
FindConsumedTagNames()
```

AST · строки 96–99

```
98 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4837"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerComposeUpTask.cs, строка 105 · method

```
FindProducedTagNames()
```

AST · строки 105–108

```
107 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4838"></a>

## DockerPushTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerPushTask.cs, строка 73 · method

```
DockerPushTask(DockerPushTaskParameters parameters)
```

Границы Ctags · строки 73–76

```
75 Записывает в _parameters значение parameters
```

<a id="sym-4839"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerPushTask.cs, строка 84 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 84–108

```
86 Вызывает Logger.LogInformation("Pushing Docker image")
87 Область использования — using (LogIndentScope scope = new LogIndentScope("  "))
89   Объявляет — string exe = DockerTask.GetDockerExecutablePath();
90   Объявляет — Dictionary<string, string> environment = ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile);
92   Если _parameters.AwsEcr
94     Объявляет — IProcessResult result = await SpawnTaskBase.ExecuteAsync("aws", "ecr get-login-password", envVars: environment, logOutput: false);
95     Операция — await ExecuteAsync(exe, $"login {_parameters.Repository} --username AWS --password-stdin", input: result.Output)
97   Если !String.IsNullOrEmpty(_parameters.RepositoryAuthFile)
99     Объявляет — string repositoryText = CommandUtils.ReadAllText(_parameters.RepositoryAuthFile);
100     Объявляет — Dictionary<string, string> authDict = JsonSerializer.Deserialize<Dictionary<string, string>>(repositoryText);
101     Операция — await ExecuteAsync(exe, $"login {_parameters.Repository} --username {authDict["Username"]} --password-stdin", input: authDict["Token"])
104   Объявляет — string targetImage = _parameters.TargetImage ?? _parameters.Image;
105   Операция — await ExecuteAsync(exe, $"tag {_parameters.Image} {_parameters.Repository}/{targetImage}", envVars: environment)
106   Операция — await ExecuteAsync(exe, $"push {_parameters.Repository}/{targetImage}", envVars: environment)
```

<a id="sym-4840"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerPushTask.cs, строка 113 · method

```
Write(XmlWriter writer)
```

AST · строки 113–116

```
115 Вызывает Write(writer, _parameters)
```

<a id="sym-4841"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerPushTask.cs, строка 122 · method

```
FindConsumedTagNames()
```

AST · строки 122–125

```
124 Передаёт управление итератору — yield break;
```

<a id="sym-4842"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerPushTask.cs, строка 131 · method

```
FindProducedTagNames()
```

AST · строки 131–134

```
133 Передаёт управление итератору — yield break;
```

<a id="sym-4843"></a>

## DockerTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 56 · method

```
DockerTask(DockerTaskParameters parameters)
```

Границы Ctags · строки 56–59

```
58 Записывает в _parameters значение parameters
```

<a id="sym-4844"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 67 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 67–70

```
69 Операция — await ExecuteAsync(GetDockerExecutablePath(), _parameters.Arguments, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), workingDir: _parameters.WorkingDir)
```

<a id="sym-4845"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 75 · method

```
Write(XmlWriter writer)
```

AST · строки 75–78

```
77 Вызывает Write(writer, _parameters)
```

<a id="sym-4846"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 84 · method

```
FindConsumedTagNames()
```

AST · строки 84–87

```
86 Передаёт управление итератору — yield break;
```

<a id="sym-4847"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 93 · method

```
FindProducedTagNames()
```

AST · строки 93–96

```
95 Передаёт управление итератору — yield break;
```

<a id="sym-4848"></a>

## GetDockerExecutablePath

Source/Programs/AutomationTool/BuildGraph/Tasks/DockerTask.cs, строка 103 · method

```
GetDockerExecutablePath()
```

AST · строки 103–106

```
105 Возвращает Environment.GetEnvironmentVariable("UE_DOCKER_EXEC_PATH") ?? "docker"
```

<a id="sym-4849"></a>

## DotNetTask

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 69 · method

```
DotNetTask(DotNetTaskParameters parameters)
```

Границы Ctags · строки 69–72

```
71 Записывает в _parameters значение parameters
```

<a id="sym-4850"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 80 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 80–150

```
82 Объявляет — FileReference dotNetFile = _parameters.DotNetPath == null ? Unreal.DotnetPath : _parameters.DotNetPath;
83 Если !FileReference.Exists(dotNetFile)
85   Выбрасывает исключение — throw new AutomationException("DotNet is missing from {0}", dotNetFile);
89 Объявляет — string dotNetRoot = dotNetFile.Directory.FullName;
91 Объявляет — Dictionary<string, string> envVars = ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile);
95 Объявляет — string currentPath = Environment.GetEnvironmentVariable("PATH") ?? "";
96 Объявляет — string cleanPath = String.Join(Path.PathSeparator.ToString(), currentPath .Split(Path.PathSeparator) .Where(p => !p.Contains("dotnet", StringComparison.OrdinalIgnoreCase)));
101 Записывает в envVars["PATH"] значение $"{dotNetRoot}{Path.PathSeparator}{cleanPath}"
104 Записывает в envVars["DOTNET_ROOT"] значение dotNetRoot
107 Записывает в envVars["DOTNET_MULTILEVEL_LOOKUP"] значение "0"
110 Записывает в envVars["DOTNET_HOST_PATH"] значение dotNetFile.FullName
113 Записывает в envVars["DOTNET_MSBUILD_SDK_RESOLVER_CLI_DIR"] значение dotNetRoot
116 Записывает в envVars["DOTNET_ROLL_FORWARD"] значение "Major"
119 Объявляет — DirectoryReference sdkDir = DirectoryReference.Combine(dotNetFile.Directory, "sdk");
120 Если DirectoryReference.Exists(sdkDir)
122   Перебор — foreach (DirectoryReference versionDir in DirectoryReference.EnumerateDirectories(sdkDir).Reverse())
124     Объявляет — DirectoryReference sdksPath = DirectoryReference.Combine(versionDir, "Sdks");
125     Если DirectoryReference.Exists(sdksPath)
127       Записывает в envVars["DOTNET_MSBUILD_SDK_RESOLVER_SDKS_DIR"] значение sdksPath.FullName
128       Записывает в envVars["MSBuildSDKsPath"] значение sdksPath.FullName
129       Записывает в envVars["MSBuildExtensionsPath"] значение versionDir.FullName
130       Записывает в envVars["MSBUILD_EXE_PATH"] значение FileReference.Combine(versionDir, "MSBuild.dll").FullName
133       Записывает в envVars["DOTNET_MSBUILD_SDK_RESOLVER_SDKS_VER"] значение versionDir.GetDirectoryName()
135       Выходит из ближайшего цикла или switch — break;
142 Записывает в envVars["MSBuildEnableWorkloadResolver"] значение "false"
144 Объявляет — IProcessResult result = await ExecuteAsync(dotNetFile.FullName, _parameters.Arguments, workingDir: _parameters.BaseDir, envVars: envVars);
145 Если result.ExitCode < 0 || result.ExitCode >= _parameters.ErrorLevel
147   Вызывает Logger.LogError(KnownLogEvents.ExitCode, "Docker terminated with an exit code indicating an error ({ExitCode})", result.ExitCode)
148   Выбрасывает исключение — throw new AutomationException("Docker terminated with an exit code indicating an error ({0})", result.ExitCode) { OutputFormat = AutomationExceptionOutputFormat.Silent };
```

<a id="sym-4851"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 155 · method

```
Write(XmlWriter writer)
```

AST · строки 155–158

```
157 Вызывает Write(writer, _parameters)
```

<a id="sym-4852"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 164 · method

```
FindConsumedTagNames()
```

AST · строки 164–167

```
166 Передаёт управление итератору — yield break;
```

<a id="sym-4853"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 173 · method

```
FindProducedTagNames()
```

AST · строки 173–176

```
175 Передаёт управление итератору — yield break;
```

<a id="sym-4854"></a>

## DotNetAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/DotNetTask.cs, строка 190 · method

```
DotNetAsync(string arguments = null, DirectoryReference baseDir = null, string environment = null, FileReference environmentFile = null, int errorLevel = 1, FileReference dotNetPath = null)
```

AST · строки 190–201

```
192 Объявляет — DotNetTaskParameters parameters = new DotNetTaskParameters();
193 Записывает в parameters.Arguments значение arguments
194 Записывает в parameters.BaseDir значение baseDir?.FullName
195 Записывает в parameters.Environment значение environment
196 Записывает в parameters.EnvironmentFile значение environmentFile?.FullName
197 Записывает в parameters.ErrorLevel значение errorLevel
198 Записывает в parameters.DotNetPath значение dotNetPath
200 Операция — await ExecuteAsync(new DotNetTask(parameters))
```

<a id="sym-4855"></a>

## FindModifiedFilesTask

Source/Programs/AutomationTool/BuildGraph/Tasks/FindModifiedFiles.cs, строка 66 · method

```
FindModifiedFilesTask(FindModifiedFilesTaskParameters parameters)
```

Границы Ctags · строки 66–69

```
68 Записывает в _parameters значение parameters
```

<a id="sym-4856"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/FindModifiedFiles.cs, строка 77 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 77–138

```
79 Объявляет — using IPerforceConnection connection = await PerforceConnection.CreateAsync(CommandUtils.P4Settings, Log.Logger);
81 Объявляет — SortedSet<string> allLocalFiles = new SortedSet<string>();
82 Перебор — foreach (string path in _parameters.Path.Split(";"))
84   Объявляет — StringBuilder filter = new StringBuilder($"//{connection.Settings.ClientName}/{path}");
85   Если _parameters.Change > 0
87     Вызывает filter.Append($"@={_parameters.Change}")
89   Иначе
89     Если _parameters.MinChange > 0
91       Если _parameters.MaxChange > 0
93         Вызывает filter.Append($"@{_parameters.MinChange},{_parameters.MaxChange}")
96       Иначе
97         Вызывает filter.Append($"@>={_parameters.MinChange}")
101     Иначе
102       Выбрасывает исключение — throw new AutomationException("Change or MinChange must be specified to FindModifiedFiles task");
105   Объявляет — StreamRecord streamRecord = await connection.GetStreamAsync(CommandUtils.P4Env.Branch, true);
106   Объявляет — PerforceViewMap viewMap = PerforceViewMap.Parse(streamRecord.View);
108   Объявляет — HashSet<string> localFiles = new HashSet<string>();
110   Объявляет — List<FilesRecord> files = await connection.FilesAsync(FilesOptions.None, filter.ToString());
111   Перебор — foreach (FilesRecord file in files)
113     Объявляет — string localFile;
114     Если viewMap.TryMapFile(file.DepotFile, StringComparison.OrdinalIgnoreCase, out localFile)
116       Вызывает localFiles.Add(localFile)
119     Иначе
120       Вызывает Logger.LogInformation("Unable to map {DepotFile} to workspace; skipping.", file.DepotFile)
124   Вызывает Logger.LogInformation("Found {NumFiles} modified files matching {Filter}", localFiles.Count, filter.ToString())
125   Перебор — foreach (string localFile in localFiles)
127     Вызывает Logger.LogInformation("  {LocalFile}", localFile)
129   Вызывает allLocalFiles.UnionWith(localFiles)
132 Вызывает Logger.LogInformation("Found {NumFiles} total modified files", allLocalFiles.Count)
133 Если _parameters.Output != null
135   Операция — await FileReference.WriteAllLinesAsync(_parameters.Output, allLocalFiles)
136   Вызывает Logger.LogInformation("Written {OutputFile}", _parameters.Output)
```

<a id="sym-4857"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/FindModifiedFiles.cs, строка 143 · method

```
Write(XmlWriter writer)
```

AST · строки 143–146

```
145 Вызывает Write(writer, _parameters)
```

<a id="sym-4858"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/FindModifiedFiles.cs, строка 152 · method

```
FindConsumedTagNames()
```

AST · строки 152–156

```
155 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4859"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/FindModifiedFiles.cs, строка 162 · method

```
FindProducedTagNames()
```

AST · строки 162–174

```
164 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4860"></a>

## GatherBuildProductsFromFileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/GatherBuildProductsFromFileTask.cs, строка 34 · method

```
GatherBuildProductsFromFileTask(GatherBuildProductsFromFileTaskParameters parameters)
```

Границы Ctags · строки 34–37

```
36 Записывает в _parameters значение parameters
```

<a id="sym-4861"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/GatherBuildProductsFromFileTask.cs, строка 39 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 39–61

```
41 Вызывает Logger.LogInformation("Gathering BuildProducts from {Arg0}...", _parameters.BuildProductsFile)
43 Защищённый блок — try
45   Объявляет — string[] fileBuildProducts = await File.ReadAllLinesAsync(_parameters.BuildProductsFile);
46   Перебор — foreach (string buildProduct in fileBuildProducts)
48     Объявляет — string fullPath = buildProduct;
49     Если !String.IsNullOrEmpty(_parameters.BaseDirectory) && !Path.IsPathRooted(buildProduct)
51       Записывает в fullPath значение Path.Combine(_parameters.BaseDirectory, buildProduct)
53     Вызывает Logger.LogInformation("Adding file to build products: {BuildProduct}", fullPath)
54     Вызывает buildProducts.Add(new FileReference(fullPath))
57   Обработчик исключения — catch (Exception ex)
59     Вызывает Logger.LogInformation("Failed to gather build products: {Arg0}", ex.Message)
```

<a id="sym-4862"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/GatherBuildProductsFromFileTask.cs, строка 63 · method

```
Write(XmlWriter writer)
```

AST · строки 63–66

```
65 Вызывает Write(writer, _parameters)
```

<a id="sym-4863"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GatherBuildProductsFromFileTask.cs, строка 68 · method

```
FindConsumedTagNames()
```

AST · строки 68–71

```
70 Передаёт управление итератору — yield break;
```

<a id="sym-4864"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GatherBuildProductsFromFileTask.cs, строка 73 · method

```
FindProducedTagNames()
```

AST · строки 73–76

```
75 Передаёт управление итератору — yield break;
```

<a id="sym-4865"></a>

## GitCloneTask

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 57 · method

```
GitCloneTask(GitCloneTaskParameters parameters)
```

Границы Ctags · строки 57–60

```
59 Записывает в _parameters значение parameters
```

<a id="sym-4866"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 68 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 68–100

```
70 Объявляет — FileReference gitExe = CommandUtils.FindToolInPath("git");
71 Если gitExe == null
73   Выбрасывает исключение — throw new AutomationException("Unable to find path to Git. Check you have it installed, and it is on your PATH.");
76 Объявляет — DirectoryReference dir = ResolveDirectory(_parameters.Dir);
77 Вызывает Logger.LogInformation("Cloning Git repository into {Dir}", _parameters.Dir)
78 Область использования — using (LogIndentScope scope = new LogIndentScope("  "))
80   Объявляет — DirectoryReference gitDir = DirectoryReference.Combine(dir, ".git");
81   Если !FileReference.Exists(FileReference.Combine(gitDir, "HEAD"))
83     Операция — await RunGit(gitExe, $"init \"{dir}\"", Unreal.RootDirectory)
86   Если _parameters.ConfigFile != null
88     Вызывает CommandUtils.CopyFile(_parameters.ConfigFile, FileReference.Combine(gitDir, "config").FullName)
91   Если _parameters.Remote != null
93     Операция — await RunGit(gitExe, $"remote add origin {_parameters.Remote}", dir)
96   Операция — await RunGit(gitExe, "clean -dxf", dir)
97   Операция — await RunGit(gitExe, "fetch --all", dir)
98   Операция — await RunGit(gitExe, $"reset --hard {_parameters.Branch}", dir)
```

<a id="sym-4867"></a>

## RunGit

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 108 · method

```
RunGit(FileReference toolFile, string arguments, DirectoryReference workingDir)
```

AST · строки 108–116

```
110 Объявляет — IProcessResult result = CommandUtils.Run(toolFile.FullName, arguments, WorkingDir: workingDir.FullName);
111 Если result.ExitCode != 0
113   Выбрасывает исключение — throw new AutomationException("Git terminated with an exit code indicating an error ({0})", result.ExitCode);
115 Возвращает Task.CompletedTask
```

<a id="sym-4868"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 121 · method

```
Write(XmlWriter writer)
```

AST · строки 121–124

```
123 Вызывает Write(writer, _parameters)
```

<a id="sym-4869"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 130 · method

```
FindConsumedTagNames()
```

AST · строки 130–133

```
132 Передаёт управление итератору — yield break;
```

<a id="sym-4870"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GitCloneTask.cs, строка 139 · method

```
FindProducedTagNames()
```

AST · строки 139–142

```
141 Передаёт управление итератору — yield break;
```

<a id="sym-4871"></a>

## GitTask

Source/Programs/AutomationTool/BuildGraph/Tasks/GitTask.cs, строка 46 · method

```
GitTask(GitTaskParameters parameters)
```

Границы Ctags · строки 46–49

```
48 Записывает в _parameters значение parameters
```

<a id="sym-4872"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/GitTask.cs, строка 57 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 57–72

```
59 Объявляет — FileReference toolFile = CommandUtils.FindToolInPath("git");
60 Если toolFile == null
62   Выбрасывает исключение — throw new AutomationException("Unable to find path to Git. Check you have it installed, and it is on your PATH.");
65 Объявляет — IProcessResult result = CommandUtils.Run(toolFile.FullName, _parameters.Arguments, WorkingDir: _parameters.BaseDir);
66 Если result.ExitCode < 0 || result.ExitCode >= _parameters.ErrorLevel
68   Выбрасывает исключение — throw new AutomationException("Git terminated with an exit code indicating an error ({0})", result.ExitCode);
71 Возвращает Task.CompletedTask
```

<a id="sym-4873"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/GitTask.cs, строка 77 · method

```
Write(XmlWriter writer)
```

AST · строки 77–80

```
79 Вызывает Write(writer, _parameters)
```

<a id="sym-4874"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GitTask.cs, строка 86 · method

```
FindConsumedTagNames()
```

AST · строки 86–89

```
88 Передаёт управление итератору — yield break;
```

<a id="sym-4875"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/GitTask.cs, строка 95 · method

```
FindProducedTagNames()
```

AST · строки 95–98

```
97 Передаёт управление итератору — yield break;
```

<a id="sym-4876"></a>

## HelmTask

Source/Programs/AutomationTool/BuildGraph/Tasks/HelmTask.cs, строка 96 · method

```
HelmTask(HelmTaskParameters parameters)
```

Границы Ctags · строки 96–99

```
98 Записывает в _parameters значение parameters
```

<a id="sym-4877"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/HelmTask.cs, строка 107 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 107–151

```
111 Объявляет — List<string> arguments = new List<string>();
112 Вызывает arguments.Add("upgrade")
113 Вызывает arguments.Add(_parameters.Deployment)
114 Вызывает arguments.Add(new FileReference(_parameters.Chart).FullName)
115 Вызывает arguments.Add("--install")
116 Вызывает arguments.Add("--reset-values")
117 Если _parameters.Namespace != null
119   Вызывает arguments.Add("--namespace")
120   Вызывает arguments.Add(_parameters.Namespace)
122 Если _parameters.KubeContext != null
124   Вызывает arguments.Add("--kube-context")
125   Вызывает arguments.Add(_parameters.KubeContext)
127 Если _parameters.KubeConfig != null
129   Вызывает arguments.Add("--kubeconfig")
130   Вызывает arguments.Add(_parameters.KubeConfig)
132 Если !String.IsNullOrEmpty(_parameters.Values)
134   Перебор — foreach (string value in SplitDelimitedList(_parameters.Values))
136     Вызывает arguments.Add("--set")
137     Вызывает arguments.Add(value)
140 Если !String.IsNullOrEmpty(_parameters.ValuesFile)
142   Перебор — foreach (FileReference valuesFile in ResolveFilespec(Unreal.RootDirectory, _parameters.ValuesFile, tagNameToFileSet))
144     Вызывает arguments.Add("--values")
145     Вызывает arguments.Add(valuesFile.FullName)
149 Объявляет — string additionalArguments = String.IsNullOrEmpty(_parameters.Arguments) ? String.Empty : $" {_parameters.Arguments}";
150 Операция — await SpawnTaskBase.ExecuteAsync("helm", CommandLineArguments.Join(arguments) + additionalArguments, workingDir: _parameters.WorkingDir, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile))
```

<a id="sym-4878"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/HelmTask.cs, строка 156 · method

```
Write(XmlWriter writer)
```

AST · строки 156–159

```
158 Вызывает Write(writer, _parameters)
```

<a id="sym-4879"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HelmTask.cs, строка 165 · method

```
FindConsumedTagNames()
```

AST · строки 165–168

```
167 Передаёт управление итератору — yield break;
```

<a id="sym-4880"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HelmTask.cs, строка 174 · method

```
FindProducedTagNames()
```

AST · строки 174–177

```
176 Передаёт управление итератору — yield break;
```

<a id="sym-4881"></a>

## HordeCreateReportTask

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 59 · method

```
HordeCreateReportTask(HordeCreateReportTaskParameters parameters)
```

Границы Ctags · строки 59–62

```
61 Записывает в _parameters значение parameters
```

<a id="sym-4882"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 70 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 70–90

```
72 Объявляет — FileReference reportTextFile = FileReference.Combine(new DirectoryReference(CommandUtils.CmdEnv.LogFolder), $"{_parameters.Name}.md");
73 Операция — await FileReference.WriteAllTextAsync(reportTextFile, _parameters.Text)
75 Объявляет — FileReference reportJsonFile = FileReference.Combine(new DirectoryReference(CommandUtils.CmdEnv.LogFolder), $"{_parameters.Name}.report.json");
76 Область использования — using (FileStream reportJsonStream = FileReference.Open(reportJsonFile, FileMode.Create, FileAccess.Write, FileShare.Read))
78   Область использования — using (Utf8JsonWriter writer = new Utf8JsonWriter(reportJsonStream))
80     Вызывает writer.WriteStartObject()
81     Вызывает writer.WriteString("scope", _parameters.Scope)
82     Вызывает writer.WriteString("name", _parameters.Name)
83     Вызывает writer.WriteString("placement", _parameters.Placement)
84     Вызывает writer.WriteString("fileName", reportTextFile.GetFileName())
85     Вызывает writer.WriteEndObject()
89 Вызывает Logger.LogInformation("Written report to {TextFile} and {JsonFile}: \"{Text}\"", reportTextFile, reportJsonFile, _parameters.Text)
```

<a id="sym-4883"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 95 · method

```
Write(XmlWriter writer)
```

AST · строки 95–98

```
97 Вызывает Write(writer, _parameters)
```

<a id="sym-4884"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 104 · method

```
FindConsumedTagNames()
```

AST · строки 104–104

```
104 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4885"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 110 · method

```
FindProducedTagNames()
```

AST · строки 110–110

```
110 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4886"></a>

## HordeCreateReportAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeCreateReportTask.cs, строка 123 · method

```
HordeCreateReportAsync(string name, string scope, string placement, string text)
```

AST · строки 123–133

```
125 Объявляет — HordeCreateReportTaskParameters parameters = new() { Name = name, Scope = scope, Placement = placement, Text = text };
132 Возвращает await ExecuteAsync(new HordeCreateReportTask(parameters))
```

<a id="sym-4887"></a>

## ReplacementInfo

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 50 · method

```
ReplacementInfo(string Property, string Variable)
```

Явное объявление · строки 50–50

```
50 Первичный конструктор типа ReplacementInfo. При создании экземпляра передаются параметры (string Property, string Variable). Вид объявления — record_declaration.
```

<a id="sym-4888"></a>

## HordeGetSecretsTask

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 58 · method

```
HordeGetSecretsTask(HordeGetSecretsTaskParameters parameters)
```

Границы Ctags · строки 58–61

```
60 Записывает в _parameters значение parameters
```

<a id="sym-4889"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 69 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 69–184

```
71 Объявляет — FileReference file = ResolveFile(_parameters.File);
74 Объявляет — string? text = _parameters.Text;
75 Если String.IsNullOrEmpty(text)
77   Записывает в text значение await FileReference.ReadAllTextAsync(file)
81 Объявляет — Dictionary<SecretId, List<ReplacementInfo>> secretToReplacementInfo = new Dictionary<SecretId, List<ReplacementInfo>>();
82 Если String.IsNullOrEmpty(_parameters.Replace)
84   Объявляет — int pos = 0;
85   Цикл — for (; ; )
87     Записывает в pos значение text.IndexOf("{{", pos, StringComparison.Ordinal)
88     Если pos == -1
90       Выходит из ближайшего цикла или switch — break;
93     Обновляет pos операцией += с 2
95     Объявляет — int endPos = text.IndexOf("}}", pos, StringComparison.Ordinal);
96     Если endPos == -1
98       Переходит к следующей итерации — continue;
101     Объявляет — string variable = text.Substring(pos - 2, (endPos + 2) - (pos - 2));
102     Объявляет — string replacement = text.Substring(pos, endPos - pos);
103     Если !ParseReplacementInfo(variable, replacement, secretToReplacementInfo)
105       Выбрасывает исключение — throw new AutomationException($"Invalid replacement clause for secret in Horde-GetSecrets task: {replacement} (expected VARIABLE=Secret.Property)");
108     Записывает в pos значение endPos + 2
112 Иначе
113   Перебор — foreach (string replacement in _parameters.Replace.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
115     Объявляет — int idx = replacement.LastIndexOf('=');
116     Если idx == -1
118       Выбрасывает исключение — throw new AutomationException($"Invalid replacement clause in Horde-GetSecrets task: {replacement} (expected VARIABLE=Secret.Property)");
121     Объявляет — string variable = replacement.Substring(0, idx);
122     Если !text.Contains(variable, StringComparison.Ordinal)
124       Вызывает Logger.LogWarning("Variable '{Variable}' not found in {File}", variable, file)
125       Переходит к следующей итерации — continue;
128     Если !ParseReplacementInfo(variable, replacement.Substring(idx + 1), secretToReplacementInfo)
130       Выбрасывает исключение — throw new AutomationException($"Invalid replacement clause for secret in Horde-GetSecrets task: {replacement} (expected VARIABLE=Secret.Property)");
136 Если secretToReplacementInfo.Count > 0
138   Объявляет — ServiceCollection serviceCollection = new ServiceCollection();
139   Вызывает serviceCollection.AddLogging(builder => builder.AddEpicDefault())
140   Вызывает serviceCollection.AddHorde(options => options.AllowAuthPrompt = !CommandUtils.IsBuildMachine)
142   Область использования — await using (ServiceProvider serviceProvider = serviceCollection.BuildServiceProvider())
144     Объявляет — IHordeClient hordeClient = serviceProvider.GetRequiredService<IHordeClient>();
146     Объявляет — using HordeHttpClient hordeHttpClient = hordeClient.CreateHttpClient();
148     Перебор — foreach ((SecretId secretId, List<ReplacementInfo> replacements) in secretToReplacementInfo)
150       Объявляет — GetSecretResponse secret;
151       Защищённый блок — try
153         Записывает в secret значение await hordeHttpClient.GetSecretAsync(secretId)
155         Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.NotFound)
157           Выбрасывает исключение — throw new AutomationException(ex, $"Secret '{secretId}' was not found on {hordeClient.ServerUrl}");
159         Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.Forbidden)
161           Выбрасывает исключение — throw new AutomationException(ex, $"User does not have permissions to read '{secretId}' on {hordeClient.ServerUrl}");
164       Перебор — foreach (ReplacementInfo replacement in replacements)
166         Объявляет — string? value;
167         Если secret.Data.TryGetValue(replacement.Property, out value)
169           Записывает в text значение text.Replace(replacement.Variable, value, StringComparison.Ordinal)
172         Иначе
173           Вызывает Logger.LogWarning("Property '{PropertyName}' not found in secret {SecretId}", replacement.Property, secretId)
181 Вызывает DirectoryReference.CreateDirectory(file.Directory)
182 Операция — await FileReference.WriteAllTextAsync(file, text)
183 Вызывает Logger.LogInformation("Updated {File} with secrets from Horde.", file)
```

<a id="sym-4890"></a>

## ParseReplacementInfo

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 186 · method

```
ParseReplacementInfo(string variable, string replacement, Dictionary<SecretId, List<ReplacementInfo>> secretToReplacementInfo)
```

AST · строки 186–206

```
188 Объявляет — int propertyIdx = replacement.IndexOf('.', StringComparison.Ordinal);
189 Если propertyIdx == -1
191   Возвращает false
194 Объявляет — SecretId secretId = new SecretId(replacement.Substring(0, propertyIdx));
195 Объявляет — string propertyName = replacement.Substring(propertyIdx + 1);
197 Объявляет — List<ReplacementInfo>? replacements;
198 Если !secretToReplacementInfo.TryGetValue(secretId, out replacements)
200   Записывает в replacements значение new List<ReplacementInfo>()
201   Вызывает secretToReplacementInfo.Add(secretId, replacements)
204 Вызывает replacements.Add(new ReplacementInfo(propertyName, variable))
205 Возвращает true
```

<a id="sym-4891"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 211 · method

```
Write(XmlWriter writer)
```

AST · строки 211–214

```
213 Вызывает Write(writer, _parameters)
```

<a id="sym-4892"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 220 · method

```
FindConsumedTagNames()
```

AST · строки 220–220

```
220 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4893"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeGetSecretsTask.cs, строка 226 · method

```
FindProducedTagNames()
```

AST · строки 226–226

```
226 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4894"></a>

## HordeSetSecretEnvVarTask

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeSetSecretEnvVarTask.cs, строка 50 · method

```
HordeSetSecretEnvVarTask(HordeSetSecretEnvVarTaskParameters parameters)
```

Границы Ctags · строки 50–53

```
52 Записывает в _parameters значение parameters
```

<a id="sym-4895"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeSetSecretEnvVarTask.cs, строка 61 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 61–105

```
63 Объявляет — Match match = Regex.Match(_parameters.Secret, @"^([^\.]+)\.([^\.]+)$");
64 Если !match.Success
66   Выбрасывает исключение — throw new AutomationException($"Invalid secret name '{_parameters.Secret}'. Expected a secret id followed by property name, eg. 'my-secret.property'.");
69 Объявляет — SecretId secretId = new SecretId(match.Groups[1].Value);
70 Объявляет — string propertyName = match.Groups[2].Value;
72 Объявляет — ServiceCollection serviceCollection = new ServiceCollection();
73 Вызывает serviceCollection.AddLogging(builder => builder.AddEpicDefault())
74 Вызывает serviceCollection.AddHorde(options => options.AllowAuthPrompt = !CommandUtils.IsBuildMachine)
76 Область использования — await using (ServiceProvider serviceProvider = serviceCollection.BuildServiceProvider())
78   Объявляет — IHordeClient hordeClient = serviceProvider.GetRequiredService<IHordeClient>();
80   Объявляет — using HordeHttpClient hordeHttpClient = hordeClient.CreateHttpClient();
82   Объявляет — GetSecretResponse secret;
83   Защищённый блок — try
85     Записывает в secret значение await hordeHttpClient.GetSecretAsync(secretId)
87     Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.NotFound)
89       Выбрасывает исключение — throw new AutomationException(ex, $"Secret '{secretId}' was not found on {hordeClient.ServerUrl}");
91     Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.Forbidden)
93       Выбрасывает исключение — throw new AutomationException(ex, $"User does not have permissions to read '{secretId}' on {hordeClient.ServerUrl}");
96   Объявляет — string? value;
97   Если !secret.Data.TryGetValue(propertyName, out value)
99     Выбрасывает исключение — throw new AutomationException($"Property '{propertyName}' not found in secret {secretId}");
102   Вызывает Logger.LogInformation("Setting environment variable {Name} to value of secret {Secret}", _parameters.Name, _parameters.Secret)
103   Вызывает Environment.SetEnvironmentVariable(_parameters.Name, value)
```

<a id="sym-4896"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeSetSecretEnvVarTask.cs, строка 110 · method

```
Write(XmlWriter writer)
```

AST · строки 110–113

```
112 Вызывает Write(writer, _parameters)
```

<a id="sym-4897"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeSetSecretEnvVarTask.cs, строка 119 · method

```
FindConsumedTagNames()
```

AST · строки 119–119

```
119 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4898"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/HordeSetSecretEnvVarTask.cs, строка 125 · method

```
FindProducedTagNames()
```

AST · строки 125–125

```
125 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4899"></a>

## KubectlTask

Source/Programs/AutomationTool/BuildGraph/Tasks/KubectlTask.cs, строка 40 · method

```
KubectlTask(KubectlTaskParameters parameters)
```

Границы Ctags · строки 40–43

```
42 Записывает в _parameters значение parameters
```

<a id="sym-4900"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/KubectlTask.cs, строка 51 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 51–66

```
53 Объявляет — FileReference kubectlExe = CommandUtils.FindToolInPath("kubectl");
54 Если kubectlExe == null
56   Выбрасывает исключение — throw new AutomationException("Unable to find path to Kubectl. Check you have it installed, and it is on your PATH.");
59 Объявляет — IProcessResult result = CommandUtils.Run(kubectlExe.FullName, _parameters.Arguments, null, WorkingDir: _parameters.BaseDir);
60 Если result.ExitCode != 0
62   Выбрасывает исключение — throw new AutomationException("Kubectl terminated with an exit code indicating an error ({0})", result.ExitCode);
65 Возвращает Task.CompletedTask
```

<a id="sym-4901"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/KubectlTask.cs, строка 71 · method

```
Write(XmlWriter writer)
```

AST · строки 71–74

```
73 Вызывает Write(writer, _parameters)
```

<a id="sym-4902"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/KubectlTask.cs, строка 80 · method

```
FindConsumedTagNames()
```

AST · строки 80–83

```
82 Передаёт управление итератору — yield break;
```

<a id="sym-4903"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/KubectlTask.cs, строка 89 · method

```
FindProducedTagNames()
```

AST · строки 89–92

```
91 Передаёт управление итератору — yield break;
```

<a id="sym-4904"></a>

## LogTask

Source/Programs/AutomationTool/BuildGraph/Tasks/LogTask.cs, строка 53 · method

```
LogTask(LogTaskParameters parameters)
```

Границы Ctags · строки 53–56

```
55 Записывает в _parameters значение parameters
```

<a id="sym-4905"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/LogTask.cs, строка 64 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 64–89

```
67 Если !String.IsNullOrEmpty(_parameters.Message)
69   Вызывает Logger.LogInformation("{Text}", _parameters.Message)
73 Если !String.IsNullOrEmpty(_parameters.Files)
75   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
76   Перебор — foreach (FileReference file in files.OrderBy(x => x.FullName))
78     Вызывает Logger.LogInformation("  {Arg0}", file.FullName)
79     Если _parameters.IncludeContents
81       Объявляет — string[] lines = await System.IO.File.ReadAllLinesAsync(file.FullName);
82       Перебор — foreach (string line in lines)
84         Вызывает Logger.LogInformation("    {Line}", line)
```

<a id="sym-4906"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/LogTask.cs, строка 94 · method

```
Write(XmlWriter writer)
```

AST · строки 94–97

```
96 Вызывает Write(writer, _parameters)
```

<a id="sym-4907"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/LogTask.cs, строка 103 · method

```
FindConsumedTagNames()
```

AST · строки 103–106

```
105 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4908"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/LogTask.cs, строка 112 · method

```
FindProducedTagNames()
```

AST · строки 112–115

```
114 Передаёт управление итератору — yield break;
```

<a id="sym-4909"></a>

## ModifyConfigTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyConfigTask.cs, строка 60 · method

```
ModifyConfigTask(ModifyConfigTaskParameters parameters)
```

Границы Ctags · строки 60–63

```
62 Записывает в _parameters значение parameters
```

<a id="sym-4910"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyConfigTask.cs, строка 71 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 71–101

```
73 Объявляет — FileReference configFileLocation = ResolveFile(_parameters.File);
75 Объявляет — ConfigFile configFile;
76 Если FileReference.Exists(configFileLocation)
78   Записывает в configFile значение new ConfigFile(configFileLocation)
81 Иначе
82   Записывает в configFile значение new ConfigFile()
85 Объявляет — ConfigFileSection section = configFile.FindOrAddSection(_parameters.Section);
86 Вызывает section.Lines.RemoveAll(x => String.Equals(x.Key, _parameters.Key, StringComparison.OrdinalIgnoreCase))
87 Вызывает section.Lines.Add(new ConfigLine(ConfigLineAction.Set, _parameters.Key, _parameters.Value))
89 Вызывает FileReference.MakeWriteable(configFileLocation)
90 Вызывает configFile.Write(configFileLocation)
93 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
95   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).Add(configFileLocation)
99 Вызывает buildProducts.Add(configFileLocation)
100 Возвращает Task.CompletedTask
```

<a id="sym-4911"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyConfigTask.cs, строка 106 · method

```
Write(XmlWriter writer)
```

AST · строки 106–109

```
108 Вызывает Write(writer, _parameters)
```

<a id="sym-4912"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyConfigTask.cs, строка 115 · method

```
FindConsumedTagNames()
```

AST · строки 115–118

```
117 Возвращает FindTagNamesFromFilespec(_parameters.File)
```

<a id="sym-4913"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyConfigTask.cs, строка 124 · method

```
FindProducedTagNames()
```

AST · строки 124–127

```
126 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4914"></a>

## ModifyJsonValue

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyJsonValue.cs, строка 51 · method

```
ModifyJsonValue(ModifyJsonValueParameters parameters)
```

Границы Ctags · строки 51–54

```
53 Записывает в _parameters значение parameters
```

<a id="sym-4915"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyJsonValue.cs, строка 59 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 59–86

```
61 Объявляет — string[] keys = _parameters.KeyPath.Split('.');
62 Если keys.Length == 0
64   Завершает вызов без значения
66 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
67 Перебор — foreach (string jsonFile in files.Select(f => f.FullName))
69   Объявляет — string oldContents = await File.ReadAllTextAsync(jsonFile);
70   Объявляет — IDictionary<string, object> paramObj = fastJSON.JSON.Instance.Parse(oldContents) as IDictionary<string, object>;
71   Объявляет — IDictionary<string, object> currObj = paramObj;
72   Цикл — for (int i = 0; i < keys.Length - 1; i++)
74     Если !currObj.TryGetValue(keys[i], out object nextNode)
76       Записывает в currObj[keys[i]] значение nextNode = new Dictionary<string, object>()
78     Записывает в currObj значение (IDictionary<string, object>)nextNode
81   Записывает в currObj[keys[keys.Length - 1]] значение _parameters.NewValue
83   Объявляет — string newContents = JsonSerializer.Serialize(paramObj, new JsonSerializerOptions { WriteIndented = true });
84   Операция — await File.WriteAllTextAsync(jsonFile, newContents, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false))
```

<a id="sym-4916"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyJsonValue.cs, строка 91 · method

```
Write(XmlWriter writer)
```

AST · строки 91–94

```
93 Вызывает Write(writer, _parameters)
```

<a id="sym-4917"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyJsonValue.cs, строка 99 · method

```
FindConsumedTagNames()
```

AST · строки 99–105

```
101 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Files))
103   Передаёт управление итератору — yield return tagName;
```

<a id="sym-4918"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ModifyJsonValue.cs, строка 110 · method

```
FindProducedTagNames()
```

AST · строки 110–113

```
112 Передаёт управление итератору — yield break;
```

<a id="sym-4919"></a>

## MoveTask

Source/Programs/AutomationTool/BuildGraph/Tasks/MoveTask.cs, строка 68 · method

```
MoveTask(MoveTaskParameters parameters)
```

Границы Ctags · строки 68–71

```
70 Записывает в _parameters значение parameters
```

<a id="sym-4920"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/MoveTask.cs, строка 79 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 79–141

```
82 Объявляет — FilePattern sourcePattern = new FilePattern(Unreal.RootDirectory, _parameters.From);
85 Объявляет — FilePattern targetPattern = new FilePattern(Unreal.RootDirectory, _parameters.To);
88 Объявляет — HashSet<FileReference> files = null;
89 Если !String.IsNullOrEmpty(_parameters.Files)
91   Записывает в sourcePattern значение sourcePattern.AsDirectoryPattern()
92   Записывает в files значение ResolveFilespec(sourcePattern.BaseDirectory, _parameters.Files, tagNameToFileSet)
96 Объявляет — Dictionary<FileReference, FileReference> targetFileToSourceFile;
98 Защищённый блок — try
100   Записывает в targetFileToSourceFile значение FilePattern.CreateMapping(files, ref sourcePattern, ref targetPattern)
103   Если targetFileToSourceFile.Count == 0
105     Если _parameters.ErrorIfNotFound
107       Выбрасывает исключение — throw new AutomationException("No files found matching '{0}'", sourcePattern);
110     Иначе
111       Вызывает Logger.LogInformation("No files found matching '{SourcePattern}'", sourcePattern)
113     Возвращает Task.CompletedTask
116   Вызывает Logger.LogInformation("Moving {Arg0} file{Arg1} from {Arg2} to {Arg3}...", targetFileToSourceFile.Count, (targetFileToSourceFile.Count == 1) ? "" : "s", sourcePattern.BaseDirectory, targetPattern.BaseDirectory)
117   Вызывает CommandUtils.ParallelMoveFiles(targetFileToSourceFile.Select(x => new KeyValuePair<FileReference, FileReference>(x.Value, x.Key)), _parameters.Overwrite)
120   Вызывает buildProducts.UnionWith(targetFileToSourceFile.Keys)
123   Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
125     Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(targetFileToSourceFile.Keys)
128   Обработчик исключения — catch (FilePatternSourceFileMissingException ex)
130     Если _parameters.ErrorIfNotFound
132       Выбрасывает исключение — throw new AutomationException(ex, "Error while trying to create file pattern match for '{0}': {1}", sourcePattern, ex.Message);
135     Иначе
136       Вызывает Logger.LogInformation(ex, "Error while trying to create file pattern match for '{SourcePattern}': {Message}", sourcePattern, ex.Message)
140 Возвращает Task.CompletedTask
```

<a id="sym-4921"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/MoveTask.cs, строка 146 · method

```
Write(XmlWriter writer)
```

AST · строки 146–149

```
148 Вызывает Write(writer, _parameters)
```

<a id="sym-4922"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/MoveTask.cs, строка 155 · method

```
FindConsumedTagNames()
```

AST · строки 155–161

```
157 Перебор — foreach (string tagName in FindTagNamesFromFilespec(_parameters.Files))
159   Передаёт управление итератору — yield return tagName;
```

<a id="sym-4923"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/MoveTask.cs, строка 167 · method

```
FindProducedTagNames()
```

AST · строки 167–170

```
169 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4924"></a>

## MsBuildTask

Source/Programs/AutomationTool/BuildGraph/Tasks/MsBuildTask.cs, строка 64 · method

```
MsBuildTask(MsBuildTaskParameters parameters)
```

Границы Ctags · строки 64–67

```
66 Записывает в _parameters значение parameters
```

<a id="sym-4925"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/MsBuildTask.cs, строка 75 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 75–114

```
78 Объявляет — HashSet<FileReference> projectFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Project, tagNameToFileSet);
79 Перебор — foreach (FileReference projectFile in projectFiles)
81   Если !FileReference.Exists(projectFile)
83     Выбрасывает исключение — throw new AutomationException("Couldn't find project file '{0}'", projectFile.FullName);
88 Объявляет — List<string> arguments = new List<string>();
89 Если !String.IsNullOrEmpty(_parameters.Platform)
91   Вызывает arguments.Add(String.Format("/p:Platform={0}", CommandUtils.MakePathSafeToUseWithCommandLine(_parameters.Platform)))
93 Если !String.IsNullOrEmpty(_parameters.Configuration)
95   Вызывает arguments.Add(String.Format("/p:Configuration={0}", CommandUtils.MakePathSafeToUseWithCommandLine(_parameters.Configuration)))
97 Если !String.IsNullOrEmpty(_parameters.Arguments)
99   Вызывает arguments.Add(_parameters.Arguments)
101 Если !String.IsNullOrEmpty(_parameters.Verbosity)
103   Вызывает arguments.Add(String.Format("/verbosity:{0}", _parameters.Verbosity))
105 Вызывает arguments.Add("/nologo")
108 Перебор — foreach (FileReference projectFile in projectFiles)
110   Вызывает CommandUtils.MsBuild(CommandUtils.CmdEnv, projectFile.FullName, String.Join(" ", arguments), null)
113 Возвращает Task.CompletedTask
```

<a id="sym-4926"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/MsBuildTask.cs, строка 119 · method

```
Write(XmlWriter writer)
```

AST · строки 119–122

```
121 Вызывает Write(writer, _parameters)
```

<a id="sym-4927"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/MsBuildTask.cs, строка 128 · method

```
FindConsumedTagNames()
```

AST · строки 128–131

```
130 Возвращает FindTagNamesFromFilespec(_parameters.Project)
```

<a id="sym-4928"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/MsBuildTask.cs, строка 137 · method

```
FindProducedTagNames()
```

AST · строки 137–140

```
139 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4929"></a>

## NotarizeTask

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 64 · method

```
NotarizeTask(NotarizeTaskParameters parameters)
```

Границы Ctags · строки 64–67

```
66 Записывает в _parameters значение parameters
```

<a id="sym-4930"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 75 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 75–176

```
78 Если BuildHostPlatform.Current.Platform != UnrealTargetPlatform.Mac
80   Выбрасывает исключение — throw new AutomationException("Notarization can only be run on a Mac!");
84 Объявляет — FileReference dmg = new FileReference(_parameters.DmgPath);
85 Если !FileReference.Exists(dmg)
87   Выбрасывает исключение — throw new AutomationException("Couldn't find a file to notarize at {0}", dmg.FullName);
90 Объявляет — int exitCode;
91 Вызывает Logger.LogInformation("Uploading {Arg0} to the notarization server...", dmg.FullName)
94 Объявляет — const int MaxNumRetries = 5;
95 Объявляет — const int MaxTimeoutInMilliseconds = 3600000;
96 Объявляет — long timeoutInMilliseconds = MaxTimeoutInMilliseconds;
97 Объявляет — string output = "";
99 Объявляет — System.Diagnostics.Stopwatch timeoutStopwatch = System.Diagnostics.Stopwatch.StartNew();
101 Цикл — for (int numRetries = 0; numRetries < MaxNumRetries; numRetries++)
103   Объявляет — string commandLine = String.Format("notarytool submit \"{0}\" --keychain-profile \"{1}\" --wait --timeout \"{2}\"", dmg.FullName, _parameters.KeyChainID, timeoutInMilliseconds);
104   Записывает в output значение CommandUtils.RunAndLog("xcrun", commandLine, out exitCode)
106   Если exitCode == 0
108     Выходит из ближайшего цикла или switch — break;
111   Если timeoutStopwatch.ElapsedMilliseconds >= timeoutInMilliseconds
113     Вызывает Logger.LogInformation("notarytool timed out after {TimeoutInMilliseconds}ms.", timeoutInMilliseconds)
114     Вызывает timeoutStopwatch.Stop()
116   Иначе
116     Если numRetries < MaxNumRetries
118       Вызывает Logger.LogInformation("notarytool failed with exit {ExitCode} attempting retry {NumRetries} of {MaxNumRetries}", exitCode, numRetries, MaxNumRetries)
119       Операция — await Task.Delay(2000)
120       Записывает в timeoutInMilliseconds значение MaxTimeoutInMilliseconds - timeoutStopwatch.ElapsedMilliseconds
121       Переходит к следующей итерации — continue;
124   Вызывает Logger.LogInformation("Retries have been exhausted")
125   Выбрасывает исключение — throw new AutomationException("notarytool failed with exit {0}", exitCode);
129 Объявляет — string requestUuid;
130 Защищённый блок — try
132   Записывает в requestUuid значение Regex.Match(output, "id: ([a-zA-Z0-9]{8}-[a-zA-Z0-9]{4}-[a-zA-Z0-9]{4}-[a-zA-Z0-9]{4}-[a-zA-Z0-9]{12})").Groups[1].Value.Trim()
134   Обработчик исключения — catch (Exception ex)
136     Выбрасывает исключение — throw new AutomationException(ex, "Couldn't get UUID from the log output {0}", output);
139 Защищённый блок — try
141   Объявляет — MatchCollection statusMatches = Regex.Matches(output, "(?<=status: ).+");
143   Объявляет — string status = statusMatches[statusMatches.Count - 1].Value.ToLower();
145   Если status == "accepted"
147     Если _parameters.RequireStapling
150       Вызывает Logger.LogInformation("{Text}", GetRequestLogs(requestUuid))
151       Объявляет — string commandLine = String.Format("stapler staple {0}", dmg.FullName);
152       Записывает в output значение CommandUtils.RunAndLog("xcrun", commandLine, out exitCode)
153       Если exitCode != 0
155         Выбрасывает исключение — throw new AutomationException("stapler failed with exit {0}", exitCode);
160   Иначе
161     Вызывает Logger.LogError("{Text}", GetRequestLogs(requestUuid))
162     Выбрасывает исключение — throw new AutomationException($"Could not notarize the app. Request status: {0}. See log output above.", status);
165   Обработчик исключения — catch (Exception ex)
167     Если ex is AutomationException
169       Выбрасывает исключение — throw;
172     Иначе
173       Выбрасывает исключение — throw new AutomationException(ex, "Querying for the notarization result failed, output: {0}", output);
```

<a id="sym-4931"></a>

## GetRequestLogs

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 178 · method

```
GetRequestLogs(string requestUuid)
```

AST · строки 178–197

```
180 Защищённый блок — try
182   Объявляет — string logCommand = String.Format("notarytool log {0} --keychain-profile \"{1}\"", requestUuid, _parameters.KeyChainID);
183   Объявляет — IProcessResult logResult = CommandUtils.Run("xcrun", logCommand);
185   Объявляет — string responseContent = null;
186   Если logResult.bExitCodeSuccess
188     Записывает в responseContent значение logResult.Output
191   Возвращает responseContent
193   Обработчик исключения — catch (Exception ex)
195     Выбрасывает исключение — throw new AutomationException(ex, String.Format("Couldn't complete the request, error: {0}", ex.Message));
```

<a id="sym-4932"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 202 · method

```
Write(XmlWriter writer)
```

AST · строки 202–205

```
204 Вызывает Write(writer, _parameters)
```

<a id="sym-4933"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 211 · method

```
FindConsumedTagNames()
```

AST · строки 211–214

```
213 Передаёт управление итератору — yield break;
```

<a id="sym-4934"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/NotarizeTask.cs, строка 220 · method

```
FindProducedTagNames()
```

AST · строки 220–223

```
222 Передаёт управление итератору — yield break;
```

<a id="sym-4935"></a>

## NuGetLicenseCheckTask

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 73 · method

```
NuGetLicenseCheckTask(NuGetLicenseCheckTaskParameters parameters)
```

Границы Ctags · строки 73–76

```
75 Записывает в _parameters значение parameters
```

<a id="sym-4936"></a>

## FindOrAddLicense

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 108 · method

```
FindOrAddLicense(Dictionary<IoHash, LicenseInfo> licenses, string text, string extension)
```

AST · строки 108–132

```
110 Объявляет — string normalizedText = text;
111 Записывает в normalizedText значение Regex.Replace(normalizedText, @"^\s+", "", RegexOptions.Multiline)
112 Записывает в normalizedText значение Regex.Replace(normalizedText, @"\s+$", "", RegexOptions.Multiline)
113 Записывает в normalizedText значение Regex.Replace(normalizedText, "^(?:MIT License|The MIT License \\(MIT\\))\n", "", RegexOptions.Multiline)
114 Записывает в normalizedText значение Regex.Replace(normalizedText, "^Copyright \\(c\\)[^\n]*\\s*(?:All rights reserved\\.?\\s*)?", "", RegexOptions.Multiline)
115 Записывает в normalizedText значение Regex.Replace(normalizedText, @"\s+", " ")
116 Записывает в normalizedText значение normalizedText.Trim()
118 Объявляет — byte[] data = Encoding.UTF8.GetBytes(normalizedText);
119 Объявляет — IoHash hash = IoHash.Compute(data);
121 Объявляет — LicenseInfo licenseInfo;
122 Если !licenses.TryGetValue(hash, out licenseInfo)
124   Записывает в licenseInfo значение new LicenseInfo()
125   Записывает в licenseInfo._hash значение hash
126   Записывает в licenseInfo._text значение text
127   Записывает в licenseInfo._normalizedText значение normalizedText
128   Записывает в licenseInfo._extension значение extension
129   Вызывает licenses.Add(hash, licenseInfo)
131 Возвращает licenseInfo
```

<a id="sym-4937"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 140 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 140–413

```
142 Объявляет — FileReference dotNetPath = _parameters.DotNetPath ?? Unreal.DotnetPath;
144 Объявляет — IProcessResult nuGetOutput = await ExecuteAsync(dotNetPath.FullName, $"nuget locals global-packages --list", logOutput: false);
145 Если nuGetOutput.ExitCode != 0
147   Выбрасывает исключение — throw new AutomationException("DotNet terminated with an exit code indicating an error ({0})", nuGetOutput.ExitCode);
150 Объявляет — List<DirectoryReference> nuGetPackageDirs = new List<DirectoryReference>();
151 Перебор — foreach (string line in nuGetOutput.Output.Split('\n'))
153   Объявляет — int colonIdx = line.IndexOf(':', StringComparison.Ordinal);
154   Если colonIdx != -1
156     Объявляет — DirectoryReference nuGetPackageDir = new DirectoryReference(line.Substring(colonIdx + 1).Trim());
157     Вызывает Logger.LogInformation("Using NuGet package directory: {Path}", nuGetPackageDir)
158     Вызывает nuGetPackageDirs.Add(nuGetPackageDir)
162 Объявляет — const string UnknownPrefix = "Unknown-";
164 Объявляет — IProcessResult packageListOutput = await ExecuteAsync(dotNetPath.FullName, "list package --include-transitive", workingDir: _parameters.BaseDir, logOutput: false);
165 Если packageListOutput.ExitCode != 0
167   Выбрасывает исключение — throw new AutomationException("DotNet terminated with an exit code indicating an error ({0})", packageListOutput.ExitCode);
170 Объявляет — Dictionary<string, PackageInfo> packages = new Dictionary<string, PackageInfo>();
171 Перебор — foreach (string line in packageListOutput.Output.Split('\n'))
173   Объявляет — Match match = Regex.Match(line, @"^\s*>\s*([^\s]+)\s+(?:[^\s]+\s+)?([^\s]+)\s*$");
174   Если match.Success
176     Объявляет — PackageInfo info = new PackageInfo();
177     Записывает в info._name значение match.Groups[1].Value
178     Записывает в info._version значение match.Groups[2].Value
179     Вызывает packages.TryAdd($"{info._name}@{info._version}", info)
183 Объявляет — DirectoryReference packageRootDir = DirectoryReference.Combine(DirectoryReference.GetSpecialFolder(Environment.SpecialFolder.UserProfile), ".nuget", "packages");
184 Если !DirectoryReference.Exists(packageRootDir)
186   Выбрасывает исключение — throw new AutomationException("Missing NuGet package cache at {0}", packageRootDir);
189 Объявляет — HashSet<string> licenseUrls = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
191 Объявляет — Dictionary<IoHash, LicenseInfo> licenses = new Dictionary<IoHash, LicenseInfo>();
192 Если _parameters.LicenseDir != null
194   Вызывает Logger.LogInformation("Reading allowed licenses from {LicenseDir}", _parameters.LicenseDir)
195   Перебор — foreach (FileReference file in DirectoryReference.EnumerateFiles(_parameters.LicenseDir))
197     Если !file.GetFileName().StartsWith(UnknownPrefix, StringComparison.OrdinalIgnoreCase)
199       Защищённый блок — try
201         Если file.HasExtension(".json")
203           Объявляет — byte[] data = await FileReference.ReadAllBytesAsync(file);
204           Объявляет — LicenseConfig config = JsonSerializer.Deserialize<LicenseConfig>(data, new JsonSerializerOptions { PropertyNameCaseInsensitive = true, AllowTrailingCommas = true, ReadCommentHandling = JsonCommentHandling.Skip });
205           Вызывает licenseUrls.UnionWith(config.Urls)
207         Иначе
207           Если file.HasExtension(".txt") || file.HasExtension(".html") || file.HasExtension(".md")
209             Объявляет — string text = await FileReference.ReadAllTextAsync(file);
210             Объявляет — LicenseInfo license = FindOrAddLicense(licenses, text, file.GetFileNameWithoutExtension());
211             Записывает в license._file значение file
212             Записывает в license._approved значение true
215         Обработчик исключения — catch (Exception ex)
217           Выбрасывает исключение — throw new AutomationException(ex, $"Error parsing {file}: {ex.Message}");
223 Объявляет — HashSet<string> ignorePackages = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
224 Если _parameters.IgnorePackages != null
226   Вызывает ignorePackages.UnionWith(_parameters.IgnorePackages.Split(';'))
229 Объявляет — Dictionary<string, LicenseInfo> licenseUrlToInfo = new Dictionary<string, LicenseInfo>(StringComparer.OrdinalIgnoreCase);
230 Перебор — foreach (PackageInfo info in packages.Values)
232   Если ignorePackages.Contains(info._name) || ignorePackages.Contains($"{info._name}@{info._version}")
234     Записывает в info._state значение PackageState.IgnoredViaArgs
235     Переходит к следующей итерации — continue;
238   Объявляет — DirectoryReference packageDir = nuGetPackageDirs.Select(x => DirectoryReference.Combine(x, info._name.ToLowerInvariant(), info._version.ToLowerInvariant())).FirstOrDefault(x => DirectoryReference.Exists(x));
239   Если packageDir == null
241     Записывает в info._state значение PackageState.MissingPackageFolder
242     Переходит к следующей итерации — continue;
245   Записывает в info._descriptor значение FileReference.Combine(packageDir, $"{info._name.ToLowerInvariant()}.nuspec")
246   Если !FileReference.Exists(info._descriptor)
248     Записывает в info._state значение PackageState.MissingPackageDescriptor
249     Переходит к следующей итерации — continue;
252   Область использования — using (Stream stream = FileReference.Open(info._descriptor, FileMode.Open, FileAccess.Read, FileShare.Read))
254     Объявляет — using XmlTextReader xmlReader = new XmlTextReader(stream);
255     Записывает в xmlReader.Namespaces значение false
257     Объявляет — XmlDocument xmlDocument = new XmlDocument();
258     Вызывает xmlDocument.Load(xmlReader)
260     Объявляет — XmlNode projectUrlNode = xmlDocument.SelectSingleNode("/package/metadata/projectUrl");
261     Записывает в info._projectUrl значение projectUrlNode?.InnerText
263     Если info._license == null
265       Объявляет — XmlNode licenseNode = xmlDocument.SelectSingleNode("/package/metadata/license");
266       Если licenseNode?.Attributes["type"]?.InnerText?.Equals("file", StringComparison.Ordinal) ?? false
268         Объявляет — FileReference licenseFile = FileReference.Combine(packageDir, licenseNode.InnerText);
269         Если FileReference.Exists(licenseFile)
271           Объявляет — string text = await FileReference.ReadAllTextAsync(licenseFile);
272           Записывает в info._license значение FindOrAddLicense(licenses, text, licenseFile.GetExtension())
273           Записывает в info._licenseSource значение licenseFile.FullName
278     Если info._license == null
280       Объявляет — XmlNode licenseUrlNode = xmlDocument.SelectSingleNode("/package/metadata/licenseUrl");
282       Объявляет — string licenseUrl = licenseUrlNode?.InnerText;
283       Если licenseUrl != null
285         Записывает в licenseUrl значение Regex.Replace(licenseUrl, @"^https://github.com/(.*)/blob/(.*)$", @"https://raw.githubusercontent.com/$1/$2")
286         Записывает в info._licenseSource значение licenseUrl
288         Если !licenseUrlToInfo.TryGetValue(licenseUrl, out info._license)
290           Область использования — using (HttpClient client = new HttpClient())
292             Объявляет — using HttpResponseMessage response = await client.GetAsync(licenseUrl);
293             Если !response.IsSuccessStatusCode
295               Вызывает Logger.LogError("Unable to fetch license from {LicenseUrl}", licenseUrl)
298             Иначе
299               Объявляет — string text = await response.Content.ReadAsStringAsync();
300               Объявляет — string type = (response.Content.Headers.ContentType?.MediaType == "text/html") ? ".html" : ".txt";
301               Записывает в info._license значение FindOrAddLicense(licenses, text, type)
302               Если !info._license._approved
304                 Записывает в info._license._approved значение licenseUrls.Contains(licenseUrl)
306               Вызывает licenseUrlToInfo.Add(licenseUrl, info._license)
314   Записывает в info._state значение PackageState.Valid
317 Вызывает Logger.LogInformation("Referenced Packages:")
318 Вызывает Logger.LogInformation("")
319 Перебор — foreach (PackageInfo info in packages.Values.OrderBy(x => x._name).ThenBy(x => x._version))
321   Выбор ветви — switch (info._state)
322     Операция — { case PackageState.IgnoredViaArgs: Logger.LogInformation("  {Name,-60} {Version,-10} Explicitly ignored via task arguments", info._name, info._version); break; case PackageState.MissingPackageFolder: Logger.LogInformation("  {Name,-60} {Version,-10} NuGet package not found", info._name, info._version); break; case PackageState.MissingPackageDescriptor: Logger.LogWarning("  {Name,-60} {Version,-10} Missing package descriptor: {NuSpecFile}", info._name, info._version, info._descriptor); break; case PackageState.Valid: if (info._license == null) { Logger.LogError("  {Name,-60} {Version,-10} No license metadata found", info._name, info._version); } else if (!info._license._approved) { Logger.LogWarning("  {Name,-60} {Version,-10} {Hash}", info._name, info._version, info._license._hash); } else { Logger.LogInformation("  {Name,-60} {Version,-10} {Hash}", info._name, info._version, info._license._hash); } break; default: Logger.LogError("  {Name,-60} {Version,-10} Unhandled state: {State}", info._name, info._version, info._state); break; }
352 Объявляет — Dictionary<LicenseInfo, List<PackageInfo>> missingLicenses = new Dictionary<LicenseInfo, List<PackageInfo>>();
353 Перебор — foreach (PackageInfo packageInfo in packages.Values)
355   Если packageInfo._license != null && !packageInfo._license._approved
357     Объявляет — List<PackageInfo> licensePackages;
358     Если !missingLicenses.TryGetValue(packageInfo._license, out licensePackages)
360       Записывает в licensePackages значение new List<PackageInfo>()
361       Вызывает missingLicenses.Add(packageInfo._license, licensePackages)
363     Вызывает licensePackages.Add(packageInfo)
367 Если missingLicenses.Count > 0
369   Объявляет — DirectoryReference licenseDir = _parameters.LicenseDir ?? DirectoryReference.Combine(Unreal.RootDirectory, "Engine", "Saved", "Licenses");
370   Вызывает DirectoryReference.CreateDirectory(licenseDir)
372   Вызывает Logger.LogInformation("")
373   Вызывает Logger.LogInformation("Missing licenses:")
374   Перебор — foreach ((LicenseInfo missingLicense, List<PackageInfo> missingLicensePackages) in missingLicenses.OrderBy(x => x.Key._hash))
376     Объявляет — FileReference outputFile = FileReference.Combine(licenseDir, $"{UnknownPrefix}{missingLicense._hash}{missingLicense._extension}");
377     Операция — await FileReference.WriteAllTextAsync(outputFile, missingLicense._text)
379     Вызывает Logger.LogInformation("")
380     Вызывает Logger.LogInformation("  {LicenseFile}", outputFile)
381     Перебор — foreach (PackageInfo licensePackage in missingLicensePackages)
383       Вызывает Logger.LogInformation("  -> {Name} {Version} ({Source})", licensePackage._name, licensePackage._version, licensePackage._licenseSource)
388 Если _parameters.CsvFile != null
390   Вызывает Logger.LogInformation("Writing {File}", _parameters.CsvFile)
391   Вызывает DirectoryReference.CreateDirectory(_parameters.CsvFile.Directory)
392   Область использования — using (StreamWriter writer = new StreamWriter(_parameters.CsvFile.FullName))
394     Операция — await writer.WriteLineAsync($"Package,Version,Project Url,License Url,License Hash,License File")
395     Перебор — foreach (PackageInfo packageInfo in packages.Values)
397       Объявляет — string relativeLicensePath = "";
398       Если packageInfo._license?._file != null
400         Записывает в relativeLicensePath значение packageInfo._license._file.MakeRelativeTo(_parameters.CsvFile.Directory)
403       Объявляет — string licenseUrl = "";
404       Если packageInfo._licenseSource != null && packageInfo._licenseSource.StartsWith("http", StringComparison.OrdinalIgnoreCase)
406         Записывает в licenseUrl значение packageInfo._licenseSource
409       Операция — await writer.WriteLineAsync($"\"{packageInfo._name}\",\"{packageInfo._version}\",{packageInfo._projectUrl},{licenseUrl},{packageInfo._license?._hash},{relativeLicensePath}")
```

<a id="sym-4938"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 418 · method

```
Write(XmlWriter writer)
```

AST · строки 418–421

```
420 Вызывает Write(writer, _parameters)
```

<a id="sym-4939"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 427 · method

```
FindConsumedTagNames()
```

AST · строки 427–430

```
429 Передаёт управление итератору — yield break;
```

<a id="sym-4940"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/NuGetLicenseCheckTask.cs, строка 436 · method

```
FindProducedTagNames()
```

AST · строки 436–439

```
438 Передаёт управление итератору — yield break;
```

<a id="sym-4941"></a>

## OnExitTask

Source/Programs/AutomationTool/BuildGraph/Tasks/OnExitTask.cs, строка 42 · method

```
OnExitTask(OnExitTaskParameters parameters)
```

Границы Ctags · строки 42–45

```
44 Записывает в _parameters значение parameters
```

<a id="sym-4942"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/OnExitTask.cs, строка 48 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 48–52

```
50 Объявляет — string[] commands = _parameters.Command.Split('\n').Select(x => x.Trim()).ToArray();
51 Операция — await AddCleanupCommandsAsync(commands, _parameters.Lease)
```

<a id="sym-4943"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/OnExitTask.cs, строка 55 · method

```
Write(XmlWriter writer)
```

AST · строки 55–58

```
57 Вызывает Write(writer, _parameters)
```

<a id="sym-4944"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/OnExitTask.cs, строка 61 · method

```
FindConsumedTagNames()
```

AST · строки 61–64

```
63 Передаёт управление итератору — yield break;
```

<a id="sym-4945"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/OnExitTask.cs, строка 67 · method

```
FindProducedTagNames()
```

AST · строки 67–70

```
69 Передаёт управление итератору — yield break;
```

<a id="sym-4946"></a>

## PakFileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 88 · method

```
PakFileTask(PakFileTaskParameters parameters)
```

Границы Ctags · строки 88–91

```
90 Записывает в _parameters значение parameters
```

<a id="sym-4947"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 99 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 99–177

```
102 Объявляет — HashSet<DirectoryReference> rebaseDirs = new HashSet<DirectoryReference> { Unreal.RootDirectory };
103 Если _parameters.RebaseDir != null
105   Вызывает rebaseDirs.UnionWith(_parameters.RebaseDir)
109 Объявляет — FileReference outputFile = _parameters.Output;
112 Объявляет — FileReference responseFile = _parameters.ResponseFile;
113 Если responseFile == null
116   Записывает в responseFile значение FileReference.Combine(new DirectoryReference(CommandUtils.CmdEnv.LogFolder), String.Format("PakList_{0}.txt", outputFile.GetFileNameWithoutExtension()))
117   Цикл — for (int idx = 2; FileReference.Exists(responseFile); idx++)
119     Записывает в responseFile значение FileReference.Combine(responseFile.Directory, String.Format("PakList_{0}_{1}.txt", outputFile.GetFileNameWithoutExtension(), idx))
123   Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
124   Область использования — using (StreamWriter writer = new StreamWriter(responseFile.FullName, false, new System.Text.UTF8Encoding(true)))
126     Перебор — foreach (FileReference file in files)
128       Объявляет — string relativePath = FindShortestRelativePath(file, rebaseDirs);
129       Если relativePath == null
131         Выбрасывает исключение — throw new AutomationException("Couldn't find relative path for '{0}' - not under any rebase directories", file.FullName);
134       Объявляет — string compressArg = _parameters.Compress ? " -compress" : "";
135       Операция — await writer.WriteLineAsync($"\"{file.FullName}\" \"{relativePath}\"{compressArg}")
141 Объявляет — StringBuilder commandLine = new StringBuilder();
142 Вызывает commandLine.AppendFormat("{0} -create={1}", CommandUtils.MakePathSafeToUseWithCommandLine(outputFile.FullName), CommandUtils.MakePathSafeToUseWithCommandLine(responseFile.FullName))
143 Если _parameters.Sign != null
145   Вызывает commandLine.AppendFormat(" -sign={0}", CommandUtils.MakePathSafeToUseWithCommandLine(_parameters.Sign.FullName))
147 Если _parameters.Order != null
149   Вызывает commandLine.AppendFormat(" -order={0}", CommandUtils.MakePathSafeToUseWithCommandLine(_parameters.Order.FullName))
151 Если Unreal.IsEngineInstalled()
153   Вызывает commandLine.Append(" -installed")
157 Объявляет — FileReference unrealPakExe;
158 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64
160   Записывает в unrealPakExe значение ResolveFile("Engine/Binaries/Win64/UnrealPak.exe")
163 Иначе
164   Записывает в unrealPakExe значение ResolveFile(String.Format("Engine/Binaries/{0}/UnrealPak", HostPlatform.Current.HostEditorPlatform.ToString()))
168 Вызывает Logger.LogInformation("Running '{Arg0} {Arg1}'", CommandUtils.MakePathSafeToUseWithCommandLine(unrealPakExe.FullName), commandLine.ToString())
169 Вызывает CommandUtils.RunAndLog(CommandUtils.CmdEnv, unrealPakExe.FullName, commandLine.ToString(), Options: CommandUtils.ERunOptions.Default | CommandUtils.ERunOptions.UTF8Output)
170 Вызывает buildProducts.Add(outputFile)
173 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
175   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).Add(outputFile)
```

<a id="sym-4948"></a>

## FindShortestRelativePath

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 185 · method

```
FindShortestRelativePath(FileReference file, IEnumerable<DirectoryReference> rebaseDirs)
```

AST · строки 185–200

```
187 Объявляет — string relativePath = null;
188 Перебор — foreach (DirectoryReference rebaseDir in rebaseDirs)
190   Если file.IsUnderDirectory(rebaseDir)
192     Объявляет — string newRelativePath = file.MakeRelativeTo(rebaseDir);
193     Если relativePath == null || newRelativePath.Length < relativePath.Length
195       Записывает в relativePath значение newRelativePath
199 Возвращает relativePath
```

<a id="sym-4949"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 205 · method

```
Write(XmlWriter writer)
```

AST · строки 205–208

```
207 Вызывает Write(writer, _parameters)
```

<a id="sym-4950"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 214 · method

```
FindConsumedTagNames()
```

AST · строки 214–217

```
216 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4951"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/PakFileTask.cs, строка 223 · method

```
FindProducedTagNames()
```

AST · строки 223–226

```
225 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4952"></a>

## QueryTargetsTask

Source/Programs/AutomationTool/BuildGraph/Tasks/QueryTargetsTask.cs, строка 60 · method

```
QueryTargetsTask(QueryTargetsTaskParameters parameters)
```

Границы Ctags · строки 60–63

```
62 Записывает в _parameters значение parameters
```

<a id="sym-4953"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/QueryTargetsTask.cs, строка 71 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 71–115

```
74 Объявляет — FileReference? outputFile = _parameters.OutputFile;
75 Если outputFile == null
77   Если _parameters.ProjectFile == null
79     Записывает в outputFile значение FileReference.Combine(Unreal.EngineDirectory, "Intermediate", "TargetInfo.json")
82   Иначе
83     Записывает в outputFile значение FileReference.Combine(_parameters.ProjectFile.Directory, "Intermediate", "TargetInfo.json")
86 Вызывает FileUtils.ForceDeleteFile(outputFile)
89 Объявляет — List<string> arguments = new List<string> { "-Mode=QueryTargets" };
90 Если _parameters.ProjectFile != null
92   Вызывает arguments.Add($"-Project={_parameters.ProjectFile}")
94 Если _parameters.IncludeAllTargets
96   Вызывает arguments.Add("-IncludeAllTargets")
98 Вызывает CommandUtils.RunUBT(CommandUtils.CmdEnv, Unreal.UnrealBuildToolDllPath, CommandLineArguments.Join(arguments))
101 Если !FileReference.Exists(outputFile)
103   Выбрасывает исключение — throw new BuildException($"Missing {outputFile}");
107 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
109   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).Add(outputFile)
113 Вызывает buildProducts.Add(outputFile)
114 Возвращает Task.CompletedTask
```

<a id="sym-4954"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/QueryTargetsTask.cs, строка 120 · method

```
Write(XmlWriter writer)
```

AST · строки 120–123

```
122 Вызывает Write(writer, _parameters)
```

<a id="sym-4955"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/QueryTargetsTask.cs, строка 129 · method

```
FindConsumedTagNames()
```

AST · строки 129–132

```
131 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4956"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/QueryTargetsTask.cs, строка 138 · method

```
FindProducedTagNames()
```

AST · строки 138–141

```
140 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4957"></a>

## RandomDataTask

Source/Programs/AutomationTool/BuildGraph/Tasks/RandomDataTask.cs, строка 66 · method

```
RandomDataTask(RandomDataTaskParameters parameters)
```

Границы Ctags · строки 66–69

```
68 Записывает в _parameters значение parameters
```

<a id="sym-4958"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/RandomDataTask.cs, строка 77 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 77–113

```
79 Объявляет — DirectoryReference outputDir = ResolveDirectory(_parameters.OutputDir);
80 Вызывает DirectoryReference.CreateDirectory(outputDir)
82 Объявляет — Random random;
83 Если _parameters.Seed >= 0
85   Записывает в random значение new Random(_parameters.Seed)
88 Иначе
89   Записывает в random значение new Random()
92 Объявляет — byte[] buffer = Array.Empty<byte>();
93 Цикл — for (int idx = 0; idx < _parameters.Count; idx++)
95   Если idx == 0 || _parameters.Different
97     Записывает в buffer значение new byte[_parameters.Size]
98     Вызывает random.NextBytes(buffer)
101   Объявляет — FileReference file = FileReference.Combine(outputDir, $"test-{_parameters.Size}-{idx}.dat");
102   Операция — await FileReference.WriteAllBytesAsync(file, buffer)
103   Вызывает buildProducts.Add(file)
106 Вызывает Logger.LogInformation("Created {NumFiles:n0} files of {Size:n0} bytes in {OutputDir} (Different={Different})", _parameters.Count, _parameters.Size, outputDir, _parameters.Different)
109 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
111   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(buildProducts)
```

<a id="sym-4959"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/RandomDataTask.cs, строка 118 · method

```
Write(XmlWriter writer)
```

AST · строки 118–121

```
120 Вызывает Write(writer, _parameters)
```

<a id="sym-4960"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RandomDataTask.cs, строка 127 · method

```
FindConsumedTagNames()
```

AST · строки 127–130

```
129 Передаёт управление итератору — yield break;
```

<a id="sym-4961"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RandomDataTask.cs, строка 136 · method

```
FindProducedTagNames()
```

AST · строки 136–139

```
138 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4962"></a>

## ReconcileTask

Source/Programs/AutomationTool/BuildGraph/Tasks/ReconcileTask.cs, строка 96 · method

```
ReconcileTask(ReconcileTaskParameters parameters)
```

Границы Ctags · строки 96–99

```
98 Записывает в _parameters значение parameters
```

<a id="sym-4963"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/ReconcileTask.cs, строка 107 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 107–188

```
109 Объявляет — HashSet<FileReference> files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files ?? String.Empty, tagNameToFileSet);
110 Если files.Count == 0 && String.IsNullOrEmpty(_parameters.Directories)
112   Выбрасывает исключение — throw new AutomationException("No file(s) or directory path(s) specified to reconcile.");
115 Если !CommandUtils.AllowSubmit
117   Вызывает Logger.LogWarning("Submitting to Perforce is disabled by default. Run with the -submit argument to allow.")
120 Защищённый блок — try
123   Объявляет — P4Connection submitP4 = CommandUtils.P4;
124   Если _parameters.Workspace != null
127     Объявляет — P4ClientInfo client = new P4ClientInfo();
128     Записывает в client.Owner значение CommandUtils.P4Env.User
129     Записывает в client.Host значение Environment.MachineName
130     Записывает в client.RootPath значение _parameters.RootDir.FullName ?? Unreal.RootDirectory.FullName
131     Записывает в client.Name значение $"{_parameters.Workspace}_{Regex.Replace(client.Host, "[^a-zA-Z0-9]", "-")}_{ContentHash.MD5((CommandUtils.P4Env.ServerAndPort ?? "").ToUpperInvariant())}"
132     Записывает в client.Options значение P4ClientOption.NoAllWrite | P4ClientOption.Clobber | P4ClientOption.NoCompress | P4ClientOption.Unlocked | P4ClientOption.NoModTime | P4ClientOption.RmDir
133     Записывает в client.LineEnd значение P4LineEnd.Local
134     Если !String.IsNullOrEmpty(_parameters.Branch)
136       Вызывает client.View.Add(new KeyValuePair<string, string>($"{_parameters.Branch}/...", "/..."))
139     Иначе
140       Записывает в client.Stream значение _parameters.Stream ?? CommandUtils.P4Env.Branch
142     Вызывает CommandUtils.P4.CreateClient(client, AllowSpew: _parameters.P4Verbose)
145     Записывает в submitP4 значение new P4Connection(client.Owner, client.Name)
148   Объявляет — StringBuilder p4Path = new StringBuilder();
149   Вызывает p4Path.Append(String.Join(" ", files))
150   Вызывает p4Path.Append(String.Join(" ", SplitDelimitedList(_parameters.Directories)))
153   Если CommandUtils.AllowSubmit && !_parameters.Preview
155     Объявляет — int newCL = submitP4.CreateChange(Description: _parameters.Description.Replace("\\n", "\n", StringComparison.Ordinal));
156     Вызывает submitP4.Reconcile(newCL, p4Path.ToString())
158     Объявляет — int filesChanged = submitP4.ChangeFiles(newCL, out bool bPending).Count;
159     Если filesChanged == 0
162       Вызывает Logger.LogInformation("No changes to submit.")
163       Вызывает submitP4.DeleteChange(newCL)
166     Иначе
168       Вызывает submitP4.Submit(newCL, out int submittedCL, Force: _parameters.Force)
169       Если submittedCL <= 0
171         Выбрасывает исключение — throw new AutomationException("Submit failed.");
174       Вызывает Logger.LogInformation("Submitted in changelist {SubmittedCL}", submittedCL)
178   Иначе
179     Вызывает submitP4.ReconcilePreview(p4Path.ToString())
182   Обработчик исключения — catch (P4Exception ex)
184     Вызывает Logger.LogError(KnownLogEvents.Systemic_Perforce, "{Message}", ex.Message)
185     Выбрасывает исключение — throw new AutomationException(ex.ErrorCode, ex, ex.Message) { OutputFormat = AutomationExceptionOutputFormat.Silent };
187 Возвращает Task.CompletedTask
```

<a id="sym-4964"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/ReconcileTask.cs, строка 193 · method

```
Write(XmlWriter writer)
```

AST · строки 193–196

```
195 Вызывает Write(writer, _parameters)
```

<a id="sym-4965"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ReconcileTask.cs, строка 202 · method

```
FindConsumedTagNames()
```

AST · строки 202–205

```
204 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4966"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/ReconcileTask.cs, строка 211 · method

```
FindProducedTagNames()
```

AST · строки 211–214

```
213 Передаёт управление итератору — yield break;
```

<a id="sym-4967"></a>

## RenameTask

Source/Programs/AutomationTool/BuildGraph/Tasks/RenameTask.cs, строка 57 · method

```
RenameTask(RenameTaskParameters parameters)
```

Границы Ctags · строки 57–60

```
59 Записывает в _parameters значение parameters
```

<a id="sym-4968"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/RenameTask.cs, строка 68 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 68–143

```
71 Объявляет — string fromPattern = _parameters.From;
72 Если fromPattern == null
74   Объявляет — List<string> patterns = SplitDelimitedList(_parameters.Files);
75   Если patterns.Count != 1 || patterns[0].StartsWith("#", StringComparison.Ordinal)
77     Выбрасывает исключение — throw new AutomationException("Missing 'From' attribute specifying pattern to match source files against");
80   Записывает в fromPattern значение patterns[0]
82   Объявляет — int slashIdx = fromPattern.LastIndexOfAny(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar });
83   Если slashIdx != -1
85     Записывает в fromPattern значение fromPattern.Substring(slashIdx + 1)
87   Если fromPattern.StartsWith("...", StringComparison.Ordinal)
89     Записывает в fromPattern значение "*" + fromPattern.Substring(3)
94 Объявляет — string escapedFromPattern = "^" + Regex.Escape(fromPattern) + "$";
95 Записывает в escapedFromPattern значение escapedFromPattern.Replace("\\*", "(.*)", StringComparison.Ordinal)
96 Записывает в escapedFromPattern значение escapedFromPattern.Replace("\\?", "(.)", StringComparison.Ordinal)
97 Объявляет — Regex fromRegex = new Regex(escapedFromPattern, RegexOptions.IgnoreCase | RegexOptions.CultureInvariant);
100 Объявляет — string[] fromFragments = fromPattern.Split('*', '?');
101 Объявляет — string[] toFragments = _parameters.To.Split('*', '?');
102 Если fromFragments.Length < toFragments.Length
104   Выбрасывает исключение — throw new AutomationException("Too few capture groups in source pattern '{0}' to rename to '{1}'", fromPattern, _parameters.To);
108 Объявляет — HashSet<FileReference> inputFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
111 Объявляет — Dictionary<FileReference, FileReference> renameFiles = new Dictionary<FileReference, FileReference>();
112 Перебор — foreach (FileReference inputFile in inputFiles)
114   Объявляет — Match match = fromRegex.Match(inputFile.GetFileName());
115   Если match.Success
117     Объявляет — StringBuilder outputName = new StringBuilder(toFragments[0]);
118     Цикл — for (int idx = 1; idx < toFragments.Length; idx++)
120       Вызывает outputName.Append(match.Groups[idx].Value)
121       Вызывает outputName.Append(toFragments[idx])
123     Записывает в renameFiles[inputFile] значение FileReference.Combine(inputFile.Directory, outputName.ToString())
128 Перебор — foreach (KeyValuePair<FileReference, FileReference> pair in renameFiles)
130   Вызывает CommandUtils.RenameFile(pair.Key.FullName, pair.Value.FullName, true)
134 Вызывает buildProducts.UnionWith(renameFiles.Values)
137 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
139   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(renameFiles.Values)
142 Возвращает Task.CompletedTask
```

<a id="sym-4969"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/RenameTask.cs, строка 148 · method

```
Write(XmlWriter writer)
```

AST · строки 148–151

```
150 Вызывает Write(writer, _parameters)
```

<a id="sym-4970"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RenameTask.cs, строка 157 · method

```
FindConsumedTagNames()
```

AST · строки 157–160

```
159 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4971"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RenameTask.cs, строка 166 · method

```
FindProducedTagNames()
```

AST · строки 166–169

```
168 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4972"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/RetrieveArtifactTask.cs, строка 100 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST файла · строки 100–222

```
102 Если !String.IsNullOrEmpty(_parameters.Commit) && !String.IsNullOrEmpty(_parameters.MaxCommit)
104   Выбрасывает исключение — throw new AutomationException("Cannot specify both Commit and MaxCommit parameters for retrieving an artifact.");
108 Объявляет — StreamId streamId;
109 Если !String.IsNullOrEmpty(_parameters.Stream)
111   Записывает в streamId значение new StreamId(_parameters.Stream)
114 Иначе
115   Объявляет — string? streamIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_STREAMID");
116   Если !String.IsNullOrEmpty(streamIdEnvVar)
118     Записывает в streamId значение new StreamId(streamIdEnvVar)
121   Иначе
122     Выбрасывает исключение — throw new AutomationException("Missing UE_HORDE_STREAMID environment variable; unable to determine current stream.");
127 Объявляет — CommitId? minCommitId = null;
128 Объявляет — CommitId maxCommitId;
129 Если !String.IsNullOrEmpty(_parameters.MaxCommit)
131   Записывает в maxCommitId значение new CommitId(_parameters.MaxCommit)
133 Иначе
133   Если !String.IsNullOrEmpty(_parameters.Commit)
135     Записывает в minCommitId значение maxCommitId = new CommitId(_parameters.Commit)
138   Иначе
139     Объявляет — int change = CommandUtils.P4Env.Changelist;
140     Если change > 0
142       Записывает в minCommitId значение maxCommitId = CommitId.FromPerforceChange(CommandUtils.P4Env.Changelist)
145     Иначе
146       Выбрасывает исключение — throw new AutomationException("Unknown changelist. Please run with -P4.");
151 Объявляет — ArtifactName? name = null;
152 Если !String.IsNullOrEmpty(_parameters.Name)
154   Записывает в name значение new ArtifactName(_parameters.Name)
157 Объявляет — ArtifactType type = new ArtifactType(_parameters.Type);
158 Объявляет — List<string> keys = (_parameters.Keys ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).ToList();
160 Если _parameters.ScopeToJobId
162   Объявляет — string? jobIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
163   Если !String.IsNullOrEmpty(jobIdEnvVar)
165     Вызывает keys.Add($"job:{jobIdEnvVar}")
169 Объявляет — DirectoryReference outputDir = ResolveDirectory(_parameters.OutputDir);
172 Объявляет — List<string> arguments = new List<string>();
173 Вызывает arguments.Add($"Stream: {streamId}")
174 Если minCommitId == maxCommitId
176   Вызывает arguments.Add($"Commit: {maxCommitId}")
178 Иначе
178   Если minCommitId != null
180     Вызывает arguments.Add($"MinCommit: {minCommitId}")
181     Вызывает arguments.Add($"MaxCommit: {maxCommitId}")
184   Иначе
185     Вызывает arguments.Add($"MaxCommit: {maxCommitId}")
187 Если name != null
189   Вызывает arguments.Add($"Name: {name}")
191 Вызывает arguments.Add($"Type: {type}")
192 Если keys.Count > 0
194   Вызывает arguments.Add($"Keys: {String.Join(" ", keys.Select(x => $"\"{x}\""))}")
197 Объявляет — string argumentsList = String.Join(", ", arguments);
198 Вызывает Logger.LogInformation("Locating artifact ({Arguments})", argumentsList)
201 Объявляет — IHordeClient hordeClient = CommandUtils.ServiceProvider.GetRequiredService<IHordeClient>();
202 Объявляет — IArtifact? artifact = await hordeClient.Artifacts.FindAsync(streamId, minCommitId, maxCommitId, name, type, keys, 1).FirstOrDefaultAsync();
203 Если artifact == null
205   Если _parameters.ErrorIfNotFound
207     Выбрасывает исключение — throw new AutomationException("Unable to find any artifact matching given criteria.");
210   Иначе
211     Вызывает Logger.LogInformation("Unable to find any artifact matching given criteria.")
213   Завершает вызов без значения
216 Вызывает Logger.LogInformation("Found artifact {ArtifactId}", artifact.Id)
219 Объявляет — Stopwatch timer = Stopwatch.StartNew();
220 Операция — await artifact.Content.ExtractAsync(outputDir.ToDirectoryInfo(), new ExtractOptions { Progress = new ExtractStatsLogger(Logger) }, Logger, CancellationToken.None)
221 Вызывает Logger.LogInformation("Retrieved artifact {ArtifactId} in {Time:n1}s", artifact.Id, timer.Elapsed.TotalSeconds)
```

<a id="sym-4973"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/RetrieveCloudArtifactTask.cs, строка 190 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 190–424

```
192 Объявляет — string? defaultProject = job.OwnerCommand.ParseParamValue("Project");
193 Объявляет — FileReference? defaultProjectFile = null;
194 Если defaultProject != null && File.Exists(defaultProject)
196   Записывает в defaultProjectFile значение new FileReference(defaultProject)
199 Объявляет — FileReference? projectPath = _parameters.Project != null ? _parameters.Project : defaultProjectFile;
200 Объявляет — string? project = projectPath != null ? projectPath.GetFileNameWithoutExtension() : null;
201 Если projectPath == null || !File.Exists(projectPath.FullName)
204   Записывает в projectPath значение null
205   Вызывает Logger.LogInformation("\'{Project}\' is not a valid file. Not parsing ini files, config needs to be explicitly provided.", project)
208 Если project == null
210   Вызывает Logger.LogError("Project is null and no ProjectFile set for build graph. Unable to determine project for this upload.")
211   Завершает вызов без значения
213 Объявляет — string platform = _parameters.Platform;
215 Объявляет — ICloudStorage? cloudStorage = CommandUtils.ServiceScope.ServiceProvider.GetService<ICloudStorage>();
216 Объявляет — CloudBuildOptionsOverride optionsOverride = new CloudBuildOptionsOverride();
218 Если cloudStorage == null
221   Выбрасывает исключение — throw new NotImplementedException("Failed to retrieve ICloudStorage from service provider, unable to continue");
225 Объявляет — StreamId streamId;
226 Если !String.IsNullOrEmpty(_parameters.StreamId)
228   Записывает в streamId значение new StreamId(_parameters.StreamId)
231 Иначе
232   Объявляет — string? streamIdEnvVar = Environment.GetEnvironmentVariable("UE_HORDE_STREAMID");
233   Если !String.IsNullOrEmpty(streamIdEnvVar)
235     Записывает в streamId значение new StreamId(streamIdEnvVar)
238   Иначе
239     Выбрасывает исключение — throw new AutomationException("Missing UE_HORDE_STREAMID environment variable; unable to determine current stream.");
243 Объявляет — string? cloudHostEnvVar = Environment.GetEnvironmentVariable(OperatingSystem.IsWindows() ? "UE-CloudPublishHost" : "UE_CloudPublishHost");
245 Если !String.IsNullOrEmpty(_parameters.Host)
247   Записывает в optionsOverride.OverrideHost значение _parameters.Host
249 Иначе
249   Если !String.IsNullOrEmpty(cloudHostEnvVar)
251     Записывает в optionsOverride.OverrideHost значение cloudHostEnvVar
254 Объявляет — string? cloudDefaultNamespaceEnv = Environment.GetEnvironmentVariable(OperatingSystem.IsWindows() ? "UE-CloudPublishNamespace" : "UE_CloudPublishNamespace");
256 Если !String.IsNullOrEmpty(_parameters.Namespace)
258   Записывает в optionsOverride.NamespaceId значение new NamespaceId(_parameters.Namespace)
260 Иначе
260   Если !String.IsNullOrEmpty(cloudDefaultNamespaceEnv)
262     Записывает в optionsOverride.NamespaceId значение new NamespaceId(cloudDefaultNamespaceEnv)
265 Объявляет — string httpVersion = _parameters.HttpVersion;
266 Если String.IsNullOrEmpty(httpVersion) || httpVersion == "None"
268   Объявляет — string? httpVersionEnvironmentVariable = Environment.GetEnvironmentVariable(OperatingSystem.IsWindows() ? "UE-CloudPublishHttpVersion": "UE_CloudPublishHttpVersion");
269   Если !String.IsNullOrEmpty(httpVersionEnvironmentVariable)
271     Записывает в httpVersion значение httpVersionEnvironmentVariable
275 Если !String.IsNullOrEmpty(_parameters.AccessToken)
277   Записывает в optionsOverride.AccessToken значение _parameters.AccessToken
280 Иначе
281   Объявляет — string? cloudAccessTokenEnvVar = Environment.GetEnvironmentVariable(OperatingSystem.IsWindows() ? "UE-CloudDataCacheAccessToken" : "UE_CloudDataCacheAccessToken");
282   Если !String.IsNullOrEmpty(cloudAccessTokenEnvVar)
284     Записывает в optionsOverride.AccessToken значение cloudAccessTokenEnvVar
289 Объявляет — CommitId? requiredCommitId = null;
290 Если _parameters.RequireMatchingCommit.GetValueOrDefault(true)
293   Если !String.IsNullOrEmpty(_parameters.Commit)
295     Записывает в requiredCommitId значение new CommitId(_parameters.Commit)
298   Иначе
299     Защищённый блок — try
301       Объявляет — int change = CommandUtils.P4Env.Changelist;
302       Если change > 0
304         Записывает в requiredCommitId значение CommitId.FromPerforceChange(CommandUtils.P4Env.Changelist)
307       Обработчик исключения — catch (AutomationException)
314 Операция — await cloudStorage.Reconfigure(options => { if (projectPath != null && File.Exists(projectPath.FullName)) { // initialize from the explicitly defined project name property for backwards compatibility reasons, this is usually read by the -ProjectFile argument to UAT options.ReadFromIni(projectPath); } })
323 Операция — await cloudStorage.LoginAsync(unattended: true, optionsOverride)
325 Объявляет — string? name = null;
326 Если !String.IsNullOrEmpty(_parameters.Name)
328   Записывает в name значение _parameters.Name
331 Объявляет — ArtifactType type = new ArtifactType(_parameters.Type);
332 Объявляет — List<string> keys = (_parameters.Keys ?? String.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).ToList();
334 Объявляет — CloudStorageQueryBuilder queryBuilder = new();
336 Объявляет — string branch = ICloudStorage.SanitizeBucketValue(streamId.ToString());
337 Вызывает queryBuilder.Equals("platform", ICloudStorage.SanitizeBucketValue(platform))
339 Если requiredCommitId != null
341   Вызывает queryBuilder.Equals("commit", requiredCommitId.ToString())
344 Если name != null
346   Вызывает queryBuilder.Equals("name", name)
349 Если !String.IsNullOrEmpty(_parameters.BuildGroup)
351   Вызывает queryBuilder.Equals("buildgroup", _parameters.BuildGroup)
354 Вызывает queryBuilder.Equals("type", type.ToString())
356 Если keys.Count > 0
358   Вызывает queryBuilder.In("keys", keys)
361 Объявляет — DirectoryReference outputDir = ResolveDirectory(_parameters.OutputDir);
363 Объявляет — List<FilePattern>? includeFilter = null;
364 Если !String.IsNullOrEmpty(_parameters.Include)
366   Записывает в includeFilter значение new List<FilePattern>()
368   Перебор — foreach (string filter in SplitDelimitedList(_parameters.Include))
370     Вызывает includeFilter.Add(new FilePattern(outputDir, filter))
374 Объявляет — List<FilePattern>? excludeFilter = null;
375 Если !String.IsNullOrEmpty(_parameters.Exclude)
377   Записывает в excludeFilter значение new List<FilePattern>()
378   Перебор — foreach (string filter in SplitDelimitedList(_parameters.Exclude))
380     Вызывает excludeFilter.Add(new FilePattern(outputDir, filter))
384 Объявляет — CbObjectId artifact;
385 Объявляет — FindBuildResponse foundBuild;
388 Объявляет — CbObject queryObject = queryBuilder.Done();
389 Объявляет — List<FindBuildResponse> matchingBuilds = await cloudStorage.FindBuildsAsync(project.ToLower(), type: type.ToString(), branch: branch, queryObject, searchOptions: new CloudBuildSearchOptions {Limit = 2}, optionsOverride: optionsOverride, cancellationToken: CancellationToken.None).ToListAsync();
391 Если matchingBuilds.Count == 0
393   Выбрасывает исключение — throw new AutomationException($"Unable to find any artifact matching given criteria in namespace {cloudStorage.GetCurrentNamespace(optionsOverride)} for project \"{project}\" and type \"{type}\" using criteria: {queryObject.ToJson()}");
396 Если !_parameters.AllowMultipleMatches && matchingBuilds.Count != 1
398   Выбрасывает исключение — throw new AutomationException("More then one matching artifact given criteria, set \"AllowMultipleMatches\" option if you want to use the newest matching artifact or refine the search");
401 Записывает в foundBuild значение matchingBuilds.First()
402 Записывает в artifact значение foundBuild.BuildId
405 Объявляет — FileReference? traceFile = null;
406 Если _parameters.EnableTracing
409   Записывает в traceFile значение FileReference.Combine(Unreal.RootDirectory, $"Engine/Programs/AutomationTool/Saved/Logs/build-download-{artifact}.utrace")
412 Вызывает Logger.LogInformation("Downloading artifact {BuildId} from bucket {BucketId}", foundBuild.BuildId, foundBuild.BucketId)
413 Операция — await cloudStorage.DownloadBuildAsync(foundBuild.BucketId, foundBuild.BuildId, outputDir, includeFilter, excludeFilter, new CloudBuildDownloadOptions { AllowMultipart = _parameters.AllowMultipart, AssumeHttp2 = String.Equals(httpVersion, "http2-only", StringComparison.OrdinalIgnoreCase), BoostWorkers = CommandUtils.IsBuildMachine || _parameters.BoostWorkers, // boost worker memory if boosting workers as well BoostWorkerMemory = CommandUtils.IsBuildMachine || _parameters.BoostWorkers, TraceFile = traceFile, Append = _parameters.Append, Clean = _parameters.Clean }, optionsOverride: optionsOverride)
```

<a id="sym-4974"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RetrieveCloudArtifactTask.cs, строка 431 · method

```
FindConsumedTagNames()
```

AST · строки 431–432

```
432 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4975"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/RetrieveCloudArtifactTask.cs, строка 435 · method

```
FindProducedTagNames()
```

AST · строки 435–436

```
436 Результат выражения — Enumerable.Empty<string>()
```

<a id="sym-4976"></a>

## SanitizeReceiptTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 44 · method

```
SanitizeReceiptTask(SanitizeReceiptTaskParameters parameters)
```

Границы Ctags · строки 44–47

```
46 Записывает в _parameters значение parameters
```

<a id="sym-4977"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 55 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 55–63

```
58 Объявляет — DirectoryReference engineDir = _parameters.EngineDir ?? Unreal.EngineDirectory;
61 Объявляет — IEnumerable<FileReference> targetFiles = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet);
62 Операция — await Execute(targetFiles, engineDir)
```

<a id="sym-4978"></a>

## Execute

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 65 · method

```
Execute(IEnumerable<FileReference> targetFiles, DirectoryReference engineDir)
```

AST · строки 65–124

```
67 Обновляет engineDir операцией ??= с Unreal.EngineDirectory
69 Перебор — foreach (FileReference targetFile in targetFiles)
72   Если targetFile.GetExtension() != ".target"
74     Выбрасывает исключение — throw new AutomationException("Invalid file passed to TagReceipt task ({0})", targetFile.FullName);
78   Вызывает Logger.LogInformation("Sanitizing {TargetFile}", targetFile)
79   Область использования — using (new LogIndentScope("  "))
82     Объявляет — TargetReceipt receipt;
83     Если !TargetReceipt.TryRead(targetFile, engineDir, out receipt)
85       Вызывает Logger.LogWarning("Unable to load file using TagReceipt task ({Arg0})", targetFile.FullName)
86       Переходит к следующей итерации — continue;
90     Объявляет — List<BuildProduct> newBuildProducts = new List<BuildProduct>(receipt.BuildProducts.Count);
91     Перебор — foreach (BuildProduct buildProduct in receipt.BuildProducts)
93       Если FileReference.Exists(buildProduct.Path)
95         Вызывает newBuildProducts.Add(buildProduct)
98       Иначе
99         Вызывает Logger.LogInformation("Removing build product: {BuildProduct}", buildProduct.Path)
102     Записывает в receipt.BuildProducts значение newBuildProducts
105     Объявляет — RuntimeDependencyList newRuntimeDependencies = new RuntimeDependencyList();
106     Перебор — foreach (RuntimeDependency runtimeDependency in receipt.RuntimeDependencies)
108       Если FileReference.Exists(runtimeDependency.Path)
110         Вызывает newRuntimeDependencies.Add(runtimeDependency)
113       Иначе
114         Вызывает Logger.LogInformation("Removing runtime dependency: {RuntimeDependency}", runtimeDependency.Path)
117     Записывает в receipt.RuntimeDependencies значение newRuntimeDependencies
120     Вызывает receipt.Write(targetFile, engineDir)
123 Возвращает Task.CompletedTask
```

<a id="sym-4979"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 129 · method

```
Write(XmlWriter writer)
```

AST · строки 129–132

```
131 Вызывает Write(writer, _parameters)
```

<a id="sym-4980"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 138 · method

```
FindConsumedTagNames()
```

AST · строки 138–141

```
140 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4981"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 147 · method

```
FindProducedTagNames()
```

AST · строки 147–150

```
149 Возвращает Enumerable.Empty<string>()
```

<a id="sym-4982"></a>

## SanitizeReceiptsAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SanitizeReceiptTask.cs, строка 161 · method

```
SanitizeReceiptsAsync(this FileSet targetFiles, DirectoryReference engineDir = null)
```

AST · строки 161–164

```
163 Операция — await SanitizeReceiptTask.Execute(targetFiles, engineDir)
```

<a id="sym-4983"></a>

## SetVersionTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 83 · method

```
SetVersionTask(SetVersionTaskParameters parameters)
```

Границы Ctags · строки 83–86

```
85 Записывает в _parameters значение parameters
```

<a id="sym-4984"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 94 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 94–108

```
97 Объявляет — List<FileReference> versionFiles = UnrealBuild.StaticUpdateVersionFiles(_parameters.Change, _parameters.CompatibleChange, _parameters.Branch, _parameters.Build, _parameters.BuildURL, _parameters.Licensee, _parameters.Promoted, !_parameters.SkipWrite);
100 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
102   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(versionFiles)
106 Вызывает buildProducts.UnionWith(versionFiles)
107 Возвращает Task.CompletedTask
```

<a id="sym-4985"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 113 · method

```
Write(XmlWriter writer)
```

AST · строки 113–116

```
115 Вызывает Write(writer, _parameters)
```

<a id="sym-4986"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 122 · method

```
FindConsumedTagNames()
```

AST · строки 122–125

```
124 Передаёт управление итератору — yield break;
```

<a id="sym-4987"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 131 · method

```
FindProducedTagNames()
```

AST · строки 131–134

```
133 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4988"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 147 · method

```
ExecuteAsync(BgTaskImpl task)
```

AST · строки 147–152

```
149 Объявляет — HashSet<FileReference> buildProducts = new HashSet<FileReference>();
150 Операция — await task.ExecuteAsync(new JobContext(null!, null!), buildProducts, new Dictionary<string, HashSet<FileReference>>())
151 Возвращает FileSet.FromFiles(Unreal.RootDirectory, buildProducts)
```

<a id="sym-4989"></a>

## SetVersionAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SetVersionTask.cs, строка 157 · method

```
SetVersionAsync(int change, string branch, int? compatibleChange = null, string build = null, string buildUrl = null, bool? licensee = null, bool? promoted = null, bool? skipWrite = null)
```

AST · строки 157–169

```
159 Объявляет — SetVersionTaskParameters parameters = new SetVersionTaskParameters();
160 Записывает в parameters.Change значение change
161 Записывает в parameters.CompatibleChange значение compatibleChange ?? parameters.CompatibleChange
162 Записывает в parameters.Branch значение branch ?? parameters.Branch
163 Записывает в parameters.Build значение build ?? parameters.Build
164 Записывает в parameters.BuildURL значение buildUrl ?? parameters.BuildURL
165 Записывает в parameters.Licensee значение licensee ?? parameters.Licensee
166 Записывает в parameters.Promoted значение promoted ?? parameters.Promoted
167 Записывает в parameters.SkipWrite значение skipWrite ?? parameters.SkipWrite
168 Возвращает await ExecuteAsync(new SetVersionTask(parameters))
```

<a id="sym-4990"></a>

## SignTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SignTask.cs, строка 57 · method

```
SignTask(SignTaskParameters parameters)
```

Границы Ctags · строки 57–60

```
59 Записывает в _parameters значение parameters
```

<a id="sym-4991"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SignTask.cs, строка 68 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 68–85

```
71 Объявляет — FileReference[] files = ResolveFilespec(Unreal.RootDirectory, _parameters.Files, tagNameToFileSet).OrderBy(x => x.FullName).ToArray();
74 Вызывает CodeSign.SignMultipleIfEXEOrDLL(job.OwnerCommand, (files.Select(x => x.FullName).ToList()), Description: _parameters.Description, _parameters.Parallel)
77 Перебор — foreach (string tagName in FindTagNamesFromList(_parameters.Tag))
79   Вызывает FindOrAddTagSet(tagNameToFileSet, tagName).UnionWith(files)
83 Вызывает buildProducts.UnionWith(files)
84 Возвращает Task.CompletedTask
```

<a id="sym-4992"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SignTask.cs, строка 90 · method

```
Write(XmlWriter writer)
```

AST · строки 90–93

```
92 Вызывает Write(writer, _parameters)
```

<a id="sym-4993"></a>

## FindConsumedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SignTask.cs, строка 99 · method

```
FindConsumedTagNames()
```

AST · строки 99–102

```
101 Возвращает FindTagNamesFromFilespec(_parameters.Files)
```

<a id="sym-4994"></a>

## FindProducedTagNames

Source/Programs/AutomationTool/BuildGraph/Tasks/SignTask.cs, строка 108 · method

```
FindProducedTagNames()
```

AST · строки 108–111

```
110 Возвращает FindTagNamesFromList(_parameters.Tag)
```

<a id="sym-4995"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 68 · method

```
ExecuteAsync(string exe, string arguments, string workingDir = null, Dictionary<string, string> envVars = null, bool logOutput = true, int errorLevel = 1, string input = null, ProcessResult.SpewFilterCallbackType spewFilterCallback = null)
```

AST · строки 68–88

```
70 Если workingDir != null
72   Записывает в workingDir значение ResolveDirectory(workingDir).FullName
75 Объявляет — CommandUtils.ERunOptions options = CommandUtils.ERunOptions.Default;
76 Если !logOutput
78   Обновляет options операцией |= с CommandUtils.ERunOptions.SpewIsVerbose
81 Объявляет — IProcessResult result = CommandUtils.Run(exe, arguments, Env: envVars, WorkingDir: workingDir, Options: options, Input: input, SpewFilterCallback: spewFilterCallback);
82 Если result.ExitCode < 0 || result.ExitCode >= errorLevel
84   Выбрасывает исключение — throw new AutomationException("{0} terminated with an exit code indicating an error ({1})", Path.GetFileName(exe), result.ExitCode);
87 Возвращает Task.FromResult(result)
```

<a id="sym-4996"></a>

## ParseEnvVars

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 96 · method

```
ParseEnvVars(string environment, string environmentFile)
```

AST · строки 96–108

```
98 Объявляет — Dictionary<string, string> envVars = new Dictionary<string, string>();
99 Если environment != null
101   Вызывает ParseEnvironment(environment, ';', envVars)
103 Если !String.IsNullOrEmpty(environmentFile)
105   Вызывает ParseEnvironment(FileUtils.ReadAllText(ResolveFile(environmentFile)), '\n', envVars)
107 Возвращает envVars
```

<a id="sym-4997"></a>

## ParseEnvironment

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 116 · method

```
ParseEnvironment(string environment, char separator, Dictionary<string, string> envVars)
```

AST · строки 116–142

```
118 Цикл — for (int baseIdx = 0; baseIdx < environment.Length;)
120   Объявляет — int endIdx = environment.IndexOf(separator, baseIdx);
121   Если endIdx == -1
123     Записывает в endIdx значение environment.Length
126   Объявляет — string line = environment.Substring(baseIdx, endIdx - baseIdx);
127   Если !String.IsNullOrWhiteSpace(line)
129     Объявляет — int equalsIdx = line.IndexOf('=', StringComparison.Ordinal);
130     Если equalsIdx == -1
132       Выбрасывает исключение — throw new AutomationException("Missing value in environment variable string '{0}'", environment.Substring(baseIdx, endIdx - baseIdx));
135     Объявляет — string name = line.Substring(0, equalsIdx).Trim();
136     Объявляет — string value = line.Substring(equalsIdx + 1).Trim();
137     Записывает в envVars[name] значение value
140   Записывает в baseIdx значение endIdx + 1
```

<a id="sym-4998"></a>

## SpawnTask

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 160 · method

```
SpawnTask(SpawnTaskParameters parameters)
```

Границы Ctags · строки 160–163

```
162 Записывает в _parameters значение parameters
```

<a id="sym-4999"></a>

## ExecuteAsync

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 171 · method

```
ExecuteAsync(JobContext job, HashSet<FileReference> buildProducts, Dictionary<string, HashSet<FileReference>> tagNameToFileSet)
```

AST · строки 171–174

```
173 Операция — await ExecuteAsync(_parameters.Exe, _parameters.Arguments, _parameters.WorkingDir, envVars: ParseEnvVars(_parameters.Environment, _parameters.EnvironmentFile), logOutput: _parameters.LogOutput, errorLevel: _parameters.ErrorLevel)
```

<a id="sym-5000"></a>

## Write

Source/Programs/AutomationTool/BuildGraph/Tasks/SpawnTask.cs, строка 179 · method

```
Write(XmlWriter writer)
```

AST · строки 179–182

```
181 Вызывает Write(writer, _parameters)
```

